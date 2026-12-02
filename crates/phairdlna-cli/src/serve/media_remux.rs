//! Response assembly for an explicitly requested live audio remux.
//!
//! What: swaps the direct file body for the external transcoder pipe.
//! Why: remuxed output has no known length or byte-range support.
//! Example: the media route passes the already checked original-file path here.

use std::path::Path;
use std::time::Duration;

use axum::http::StatusCode;
use axum::http::{header, HeaderValue};
use axum::response::Response;
use phairdlna_core::config::TranscodeSection;
use phairdlna_core::didl::LIVE_REMUX_CONTENT_TYPE;

use super::resources::StreamToken;
use super::transcode_stream;
use super::transfers::TransferHandle;
use std::sync::Arc;
use tokio::sync::{OwnedSemaphorePermit, Semaphore};

/// Replaces the direct body and retains all transfer guards until completion.
#[allow(clippy::too_many_arguments)]
pub(super) async fn response(
    mut response: Response,
    path: &Path,
    settings: &TranscodeSection,
    start_seconds: Option<f64>,
    duration: Option<Duration>,
    transfer: TransferHandle,
    permit: OwnedSemaphorePermit,
    slots: &Arc<Semaphore>,
    token: StreamToken,
) -> Result<Response, String> {
    let process_permit = Arc::clone(slots)
        .try_acquire_owned()
        .map_err(|_| "transcoder limit reached".to_owned())?;
    *response.body_mut() = transcode_stream::start(
        path,
        settings,
        start_seconds,
        transfer,
        permit,
        process_permit,
        token,
    )
    .await?;
    apply_headers(&mut response, start_seconds, duration);
    Ok(response)
}

/// Applies live-remux HTTP headers to both `HEAD` and `GET` responses.
pub(super) fn apply_headers(
    response: &mut Response,
    start_seconds: Option<f64>,
    duration: Option<Duration>,
) {
    *response.status_mut() = StatusCode::OK;
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static(LIVE_REMUX_CONTENT_TYPE),
    );
    response.headers_mut().insert(
        axum::http::HeaderName::from_static("contentfeatures.dlna.org"),
        HeaderValue::from_static("DLNA.ORG_OP=10;DLNA.ORG_CI=1"),
    );
    if let Some(start) = start_seconds {
        let total = duration
            .map(|d| format!("{:.3}", d.as_secs_f64()))
            .unwrap_or_else(|| "*".to_owned());
        let end = duration
            .map(|d| format!("{:.3}", d.as_secs_f64()))
            .unwrap_or_default();
        let value = format!("npt={start:.3}-{end}/{total}");
        if let Ok(header_val) = HeaderValue::from_str(&value) {
            response.headers_mut().insert(
                axum::http::HeaderName::from_static("timeseekrange.dlna.org"),
                header_val,
            );
        }
    }
    response.headers_mut().remove(header::CONTENT_LENGTH);
    response.headers_mut().remove(header::ACCEPT_RANGES);
    response.headers_mut().remove(header::CONTENT_RANGE);
    response
        .headers_mut()
        .insert(header::CONNECTION, HeaderValue::from_static("close"));
}
