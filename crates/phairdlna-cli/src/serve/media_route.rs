//! The media routes of the daemon.
//!
//! What: the route that delivers a media file.
//! Why: media delivery touches the disk and must enforce containment, ranges,
//!       transfer bounds and cancellation; artwork is served by `artwork_route`.
//! The route also selects the explicit audio-remux response when requested.
//! Example: `media` answers a request for a byte range of a file of the
//!       library.

use std::sync::Arc;
use std::time::Instant;

use axum::body::Body;
use axum::extract::{Path, State};
use axum::http::{HeaderMap as AxumHeaders, HeaderValue, Method, StatusCode};
use axum::response::{IntoResponse, Response};
use phairdlna_core::catalogue::ContentSource;
use phairdlna_core::http::headers::{GET_CONTENT_FEATURES, IF_RANGE, RANGE, TRANSFER_MODE};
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
    let wants_remux = headers
        .get("x-phairdlna-transcode")
        .and_then(|value| value.to_str().ok())
        == Some("audio-remux");
    let response = media_answer(
        &answer,
        &context,
        &id,
        is_head,
        wants_remux,
        permit,
        transfer,
        token,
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
    for name in [RANGE, IF_RANGE, TRANSFER_MODE, GET_CONTENT_FEATURES] {
        if let Some(value) = headers.get(name).and_then(|value| value.to_str().ok()) {
            request.headers.set(name, value);
        }
    }
    request
}

/// Turns the answer of the delivery layer into an HTTP answer.
///
/// The file is resolved once, for every method: a file that left the root is
/// refused the same way for a `GET` and for a `HEAD` (`INT-098`).
async fn media_answer(
    answer: &phairdlna_core::http::response::MediaResponse,
    context: &ServerContext,
    id: &str,
    is_head: bool,
    wants_remux: bool,
    mut permit: Option<OwnedSemaphorePermit>,
    transfer: TransferHandle,
    token: StreamToken,
) -> Response {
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
    let path = context.media.path_of(id);
    if wants_remux && !is_head && context.transcode.enabled {
        if matches!(&answer.body, CoreBody::Whole | CoreBody::Slice { .. }) {
            if let (Some(path), Some(permit)) = (path.as_ref(), permit.take()) {
                match super::media_remux::response(
                    response,
                    path,
                    &context.transcode,
                    transfer,
                    permit,
                    token,
                )
                .await
                {
                    Ok(response) => return response,
                    Err(error) => {
                        context
                            .logger
                            .warn("audio remux could not start", &[("reason", &error)]);
                        return StatusCode::SERVICE_UNAVAILABLE.into_response();
                    }
                }
            }
        }
    }
    response = match answer.body {
        CoreBody::Whole => {
            super::media_file::with_file(
                response,
                Delivery {
                    path,
                    offset: 0,
                    length: answer.content_length,
                    id: id.to_owned(),
                    permit,
                    transfer,
                    token: Some(token),
                },
                context,
            )
            .await
        }
        CoreBody::Slice { offset, length } => {
            super::media_file::with_file(
                response,
                Delivery {
                    path,
                    offset,
                    length,
                    id: id.to_owned(),
                    permit,
                    transfer,
                    token: Some(token),
                },
                context,
            )
            .await
        }
        CoreBody::Text(text) => {
            if !is_head {
                *response.body_mut() = Body::from(text);
            }
            response
        }
        CoreBody::None => match path {
            // The answer is a `HEAD`: the file is inside a root, and the
            // length of the answer is the one of the catalogue.
            Some(_) => response,
            None => super::media_file::refused(response, context, id),
        },
    };
    response
}
