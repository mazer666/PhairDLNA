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
use axum::extract::{ConnectInfo, Extension, Path, State};
use axum::http::{HeaderMap as AxumHeaders, HeaderValue, Method, StatusCode};
use axum::response::{IntoResponse, Response};
use phairdlna_core::catalogue::ContentSource;
use phairdlna_core::didl::should_remux_item;
use phairdlna_core::http::headers::{ETAG, GET_CONTENT_FEATURES, IF_RANGE, RANGE, TRANSFER_MODE};
use phairdlna_core::http::request::{MediaRequest, Method as CoreMethod};
use phairdlna_core::http::response::Body as CoreBody;
use tokio::sync::OwnedSemaphorePermit;

use super::guard;
use super::http::{peer_address, ServerContext};
use super::limit::PeerAddress;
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
    connect: Option<Extension<ConnectInfo<PeerAddress>>>,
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
    let peer_ip = peer_address(connect.as_ref());
    let profile_matches = context.profiles.match_client(user_agent).is_some()
        || peer_ip.is_some_and(|ip| context.is_remux_client(ip));
    // Only a client that is trusted with the transcoder may start one: the
    // transcoder is a child process, and a client on the network writes its
    // own `User-Agent` (`S-01`).
    let transcode_enabled = context.transcode.enabled && context.trusts(peer_ip);
    let time_seek_seconds = headers
        .get("timeseekrange.dlna.org")
        .and_then(|value| value.to_str().ok())
        .and_then(parse_time_seek_range);
    let response = media_answer(
        &answer,
        &context,
        &id,
        is_head,
        profile_matches,
        transcode_enabled,
        time_seek_seconds,
        ResponseResources {
            permit,
            transfer,
            token,
        },
    )
    .await;
    let status_text = response.status().as_u16().to_string();
    let content_type = response
        .headers()
        .get(axum::http::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("-")
        .to_owned();
    let content_length = response
        .headers()
        .get(axum::http::header::CONTENT_LENGTH)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("-")
        .to_owned();
    let range_text = headers
        .get(axum::http::header::RANGE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("-");
    context.logger.info(
        "media request served",
        &[
            ("method", method.as_str()),
            ("status", &status_text),
            ("content_type", &content_type),
            ("content_length", &content_length),
            ("range", range_text),
            ("profile_match", if profile_matches { "true" } else { "false" }),
        ],
    );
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
    transcode_enabled: bool,
    time_seek_seconds: Option<f64>,
    response: Response,
}

/// Turns the core's delivery decision into an HTTP answer.
#[allow(clippy::too_many_arguments)]
async fn media_answer(
    answer: &phairdlna_core::http::response::MediaResponse,
    context: &ServerContext,
    id: &str,
    is_head: bool,
    profile_matches: bool,
    transcode_enabled: bool,
    time_seek_seconds: Option<f64>,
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
            transcode_enabled,
            time_seek_seconds,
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
        transcode_enabled,
        time_seek_seconds,
        response,
    } = request;
    // The rule is the one of the core, so that the document and the delivery
    // cannot drift apart: a client that reads the `res` element gets what the
    // element promised (`INT-078`).
    let item = context
        .library
        .with_catalogue(|catalogue| catalogue.item_of(id));
    let selected = item
        .as_ref()
        .is_some_and(|item| should_remux_item(transcode_enabled, item, profile_matches));
    let duration = item.and_then(|item| item.metadata.duration);
    if remux_range_rejected(&answer.body, selected) {
        return Some(StatusCode::RANGE_NOT_SATISFIABLE.into_response());
    }
    let remux_eligible = selected && matches!(&answer.body, CoreBody::Whole | CoreBody::Slice { .. } | CoreBody::None);
    if !remux_eligible {
        return None;
    }
    if is_head {
        let mut head_response = response;
        super::media_remux::apply_headers(&mut head_response, time_seek_seconds, duration);
        return Some(head_response);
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
        time_seek_seconds,
        duration,
        resources.transfer,
        permit,
        &context.transcode_slots,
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

/// Rejects non-zero byte-range requests when live audio remuxing is selected.
///
/// Many DLNA televisions send `Range: bytes=0-` on initial playback start;
/// treating offset `0` as a full-stream start avoids spurious `416` failures.
fn remux_range_rejected(body: &CoreBody, selected: bool) -> bool {
    selected && matches!(body, CoreBody::Slice { offset, .. } if *offset > 0)
}

/// Parses a DLNA `TimeSeekRange.dlna.org` header (e.g. `npt=120.5-` or `npt=01:02:03.5-`).
fn parse_time_seek_range(value: &str) -> Option<f64> {
    let npt = value.trim().strip_prefix("npt=")?;
    let start = npt.split('-').next()?.trim();
    if start.is_empty() {
        return None;
    }
    let seconds = if start.contains(':') {
        let mut parts = start.split(':').rev();
        let secs: f64 = parts.next()?.parse().ok()?;
        let mins: f64 = parts.next()?.parse().ok()?;
        let hours: f64 = parts.next().unwrap_or("0").parse().ok()?;
        if parts.next().is_some() {
            return None;
        }
        hours * 3600.0 + mins * 60.0 + secs
    } else {
        start.parse().ok()?
    };
    (seconds.is_finite() && seconds >= 0.0).then_some(seconds)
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
    use super::remux_range_rejected;
    use phairdlna_core::catalogue::{ContentItem, MediaKind};
    use phairdlna_core::didl::should_remux_item;

    /// A Matroska film with the given sound.
    fn film(codec: Option<&str>) -> ContentItem {
        let mut item = ContentItem::new("a3f1", "1", "Nightfall", MediaKind::Movie);
        item.metadata.mime_type = Some("video/x-matroska".to_owned());
        item.metadata.audio_codec = codec.map(|codec| codec.to_owned());
        item
    }

    #[test]
    fn a_playlist_cannot_trigger_remux() {
        let mut playlist = ContentItem::new("list", "1", "List", MediaKind::Playlist);
        playlist.metadata.mime_type = Some("video/x-matroska".to_owned());
        playlist.metadata.audio_codec = Some("dts".to_owned());
        assert!(!should_remux_item(true, &playlist, true));
    }

    #[test]
    fn a_client_hint_cannot_override_disabled_or_disallowed_policy() {
        assert!(!should_remux_item(false, &film(Some("dts")), true));
        assert!(!should_remux_item(true, &film(Some("aac")), true));
    }

    #[test]
    fn zero_offset_range_is_allowed_for_remux_but_nonzero_is_rejected() {
        use phairdlna_core::http::response::Body;
        assert!(!remux_range_rejected(&Body::Whole, true));
        assert!(!remux_range_rejected(
            &Body::Slice {
                offset: 0,
                length: 100
            },
            true
        ));
        assert!(remux_range_rejected(
            &Body::Slice {
                offset: 1,
                length: 100
            },
            true
        ));
        assert!(!remux_range_rejected(
            &Body::Slice {
                offset: 512,
                length: 100
            },
            false
        ));
    }

    #[test]
    fn time_seek_range_parses_seconds_and_hms() {
        use super::parse_time_seek_range;
        assert_eq!(parse_time_seek_range("npt=0-"), Some(0.0));
        assert_eq!(parse_time_seek_range("npt=125.5-"), Some(125.5));
        assert_eq!(parse_time_seek_range("npt=01:02:03.5-3600"), Some(3723.5));
        assert_eq!(parse_time_seek_range("npt=-10"), None);
        assert_eq!(parse_time_seek_range("bytes=0-"), None);
    }
}
