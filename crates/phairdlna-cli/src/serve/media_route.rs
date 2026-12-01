//! The media routes of the daemon.
//!
//! What: the route that delivers a media file.
//! Why: media delivery touches the disk and must enforce containment, ranges,
//!       transfer bounds and cancellation; artwork is served by `artwork_route`.
//! The route selects a configured remux only for a supported item and known profile.
//! Example: `media` answers a request for a byte range of a file of the
//!       library.

use std::sync::Arc;
use std::time::Instant;

use axum::body::Body;
use axum::extract::{Path, State};
use axum::http::{HeaderMap as AxumHeaders, HeaderValue, Method, StatusCode};
use axum::response::{IntoResponse, Response};
use phairdlna_core::catalogue::ContentSource;
use phairdlna_core::http::headers::{ETAG, GET_CONTENT_FEATURES, IF_RANGE, RANGE, TRANSFER_MODE};
use phairdlna_core::http::request::{MediaRequest, Method as CoreMethod};
use phairdlna_core::http::response::Body as CoreBody;
use tokio::sync::OwnedSemaphorePermit;

use super::guard;
use super::http::ServerContext;
use super::media_file::Delivery;
use super::resources::StreamToken;
use super::transfers::TransferHandle;

/// Answers a request for a media file.
///
/// A transfer takes a place out of the bound of the transfers, and gives it
/// back when the answer has been sent. A request that arrives when the bound
/// is reached is refused, and the client is told to come back later
/// (`SEC-012`).
pub(super) async fn media(
    State(context): State<Arc<ServerContext>>,
    Path(id): Path<String>,
    method: Method,
    headers: AxumHeaders,
) -> Response {
    let started = Instant::now();
    let request = media_request(&id, &method, &headers);
    let answer = phairdlna_core::http::delivery::evaluate(&request, &context.media);
    let is_head = method == Method::HEAD;
    let permit = if is_head {
        None
    } else {
        context.guard.transfer_permit()
    };
    if !is_head && permit.is_none() {
        context.logger.warn(
            "a transfer was refused: too many transfers are running",
            &[],
        );
        return guard::too_many_transfers();
    }
    // The transfer is registered before the file is opened: the status of the
    // server must show a stream that is running, even when the file cannot be
    // read (`UX-012`).
    let transfer = context
        .transfers
        .start(&client_of(&headers), &title_of(&context, &id));
    // The transfer takes a place out of the resources of the daemon, so that
    // the scheduler knows that a film is playing (`RES-001`).
    let token = context.resources.stream_started();
    let user_agent = headers
        .get(axum::http::header::USER_AGENT)
        .and_then(|value| value.to_str().ok());
    let profile_matches = context.profiles.match_client(user_agent).is_some();
    let response = media_answer(
        &answer,
        &context,
        &id,
        is_head,
        profile_matches,
        ResponseResources {
            permit,
            transfer,
            token,
        },
    )
    .await;
    // The time the server needed to prepare the answer is a hint about the
    // machine: the scheduler uses it to decide whether the background work
    // has to yield (`RES-003`).
    context
        .resources
        .note_latency(started.elapsed().as_millis() as u64);
    response
}

/// The name of the client that asks for the file.
///
/// The name comes from the header the client sends. A client that sends no
/// name is called *unknown*: the server does not guess.
fn client_of(headers: &AxumHeaders) -> String {
    headers
        .get("User-Agent")
        .and_then(|value| value.to_str().ok())
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "unknown".to_owned())
}

/// The title of the object the client asks for.
fn title_of(context: &ServerContext, id: &str) -> String {
    context
        .library
        .with_catalogue(|catalogue| catalogue.item_of(id))
        .map(|item| item.title)
        .unwrap_or_else(|| id.to_owned())
}

/// Builds the request the delivery layer of the core reads.
fn media_request(id: &str, method: &Method, headers: &AxumHeaders) -> MediaRequest {
    let core_method = match *method {
        Method::HEAD => CoreMethod::Head,
        _ => CoreMethod::Get,
    };
    let mut request = MediaRequest::new(core_method, format!("/media/{id}"), Default::default());
    for name in [RANGE, IF_RANGE, ETAG, TRANSFER_MODE, GET_CONTENT_FEATURES] {
        if let Some(value) = headers.get(name).and_then(|value| value.to_str().ok()) {
            request.headers.set(name, value);
        }
    }
    request
}

/// Resources that belong to one media response.
struct ResponseResources {
    permit: Option<OwnedSemaphorePermit>,
    transfer: TransferHandle,
    token: StreamToken,
}

/// Inputs used to decide whether a response can be remuxed.
struct RemuxRequest<'a> {
    answer: &'a phairdlna_core::http::response::MediaResponse,
    context: &'a ServerContext,
    id: &'a str,
    path: Option<&'a std::path::Path>,
    is_head: bool,
    profile_matches: bool,
    response: Response,
}

/// Turns the core's delivery decision into an HTTP answer.
async fn media_answer(
    answer: &phairdlna_core::http::response::MediaResponse,
    context: &ServerContext,
    id: &str,
    is_head: bool,
    profile_matches: bool,
    resources: ResponseResources,
) -> Response {
    let response = response_headers(answer);
    let path = context.media.path_of(id);
    let mut resources = Some(resources);
    if let Some(response) = remux_response(
        RemuxRequest {
            answer,
            context,
            id,
            path: path.as_deref(),
            is_head,
            profile_matches,
            response,
        },
        &mut resources,
    )
    .await
    {
        return response;
    }
    match resources {
        Some(resources) => media_body(answer, context, id, is_head, path, resources).await,
        None => StatusCode::SERVICE_UNAVAILABLE.into_response(),
    }
}

/// Builds the status and headers of a media answer.
fn response_headers(answer: &phairdlna_core::http::response::MediaResponse) -> Response {
    let mut response = Response::new(Body::empty());
    *response.status_mut() =
        StatusCode::from_u16(answer.status.code()).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    for (name, value) in answer.headers.iter() {
        if let (Ok(name), Ok(value)) = (
            axum::http::HeaderName::from_bytes(name.as_bytes()),
            HeaderValue::from_str(value),
        ) {
            response.headers_mut().insert(name, value);
        }
    }
    response
}

/// Tries the server-selected remux path for configured, profiled video.
async fn remux_response(
    request: RemuxRequest<'_>,
    resources: &mut Option<ResponseResources>,
) -> Option<Response> {
    let RemuxRequest {
        answer,
        context,
        id,
        path,
        is_head,
        profile_matches,
        response,
    } = request;
    let remuxable = context
        .library
        .with_catalogue(|catalogue| catalogue.item_of(id))
        .is_some_and(remuxable_item);
    let selected = should_remux(context.transcode.enabled, profile_matches, remuxable);
    if matches!(&answer.body, CoreBody::Slice { .. }) && selected {
        return Some(StatusCode::RANGE_NOT_SATISFIABLE.into_response());
    }
    let selected =
        selected && !is_head && matches!(&answer.body, CoreBody::Whole | CoreBody::Slice { .. });
    if !selected {
        return None;
    }
    if !resources
        .as_ref()
        .is_some_and(|value| value.permit.is_some())
    {
        return None;
    }
    let path = path?;
    let resources = resources.take()?;
    let permit = resources.permit?;
    match super::media_remux::response(
        response,
        path,
        &context.transcode,
        resources.transfer,
        permit,
        resources.token,
    )
    .await
    {
        Ok(response) => Some(response),
        Err(error) => {
            context
                .logger
                .warn("audio remux could not start", &[("reason", &error)]);
            Some(StatusCode::SERVICE_UNAVAILABLE.into_response())
        }
    }
}

/// Remux is restricted to video files the server knows are Matroska.
fn remuxable_item(item: phairdlna_core::catalogue::ContentItem) -> bool {
    matches!(
        item.kind,
        phairdlna_core::catalogue::MediaKind::Movie
            | phairdlna_core::catalogue::MediaKind::VideoBroadcast
    ) && item.metadata.mime_type.as_deref() == Some("video/x-matroska")
}

/// A client hint cannot bypass any server-side remux condition.
fn should_remux(enabled: bool, profile_matches: bool, remuxable: bool) -> bool {
    enabled && profile_matches && remuxable
}

/// Builds a response body from the core's delivery decision.
async fn media_body(
    answer: &phairdlna_core::http::response::MediaResponse,
    context: &ServerContext,
    id: &str,
    is_head: bool,
    path: Option<std::path::PathBuf>,
    resources: ResponseResources,
) -> Response {
    match answer.body {
        CoreBody::Whole => {
            file_body(
                answer,
                context,
                id,
                path,
                0,
                answer.content_length,
                resources,
            )
            .await
        }
        CoreBody::Slice { offset, length } => {
            file_body(answer, context, id, path, offset, length, resources).await
        }
        CoreBody::Text(text) => {
            let mut response = response_headers(answer);
            if !is_head {
                *response.body_mut() = Body::from(text);
            }
            response
        }
        CoreBody::None => match path {
            Some(_) => response_headers(answer),
            None => super::media_file::refused(response_headers(answer), context, id),
        },
    }
}

/// Streams a whole file or a byte range.
async fn file_body(
    answer: &phairdlna_core::http::response::MediaResponse,
    context: &ServerContext,
    id: &str,
    path: Option<std::path::PathBuf>,
    offset: u64,
    length: u64,
    resources: ResponseResources,
) -> Response {
    super::media_file::with_file(
        response_headers(answer),
        Delivery {
            path,
            offset,
            length,
            id: id.to_owned(),
            permit: resources.permit,
            transfer: resources.transfer,
            token: Some(resources.token),
        },
        context,
    )
    .await
}

#[cfg(test)]
mod tests {
    use super::{remuxable_item, should_remux};
    use phairdlna_core::catalogue::{ContentItem, MediaKind};

    #[test]
    fn a_playlist_cannot_trigger_remux() {
        let mut playlist = ContentItem::new("list", "1", "List", MediaKind::Playlist);
        playlist.metadata.mime_type = Some("video/x-matroska".to_owned());
        assert!(!remuxable_item(playlist));
    }

    #[test]
    fn a_client_hint_cannot_override_disabled_or_disallowed_policy() {
        assert!(!should_remux(false, true, true));
        assert!(!should_remux(true, false, true));
        assert!(!should_remux(true, true, false));
    }
}
