//! Response assembly for an explicitly requested live audio remux.
//!
//! What: swaps the direct file body for the external transcoder pipe.
//! Why: remuxed output has no known length or byte-range support.
//! Example: the media route passes the already checked original-file path here.

use std::path::Path;

use axum::http::StatusCode;
use axum::http::{header, HeaderValue};
use axum::response::Response;
use phairdlna_core::config::TranscodeSection;
use phairdlna_core::didl::LIVE_REMUX_CONTENT_TYPE;

use super::resources::StreamToken;
use super::transcode_stream;
use super::transfers::TransferHandle;
use std::sync::{Arc, OnceLock};
use tokio::sync::{OwnedSemaphorePermit, Semaphore};

static TRANSCODE_SLOTS: OnceLock<Arc<Semaphore>> = OnceLock::new();

/// Tries to reserve one of the two process slots dedicated to transcoding.
pub(super) fn try_permit() -> Option<OwnedSemaphorePermit> {
    Arc::clone(TRANSCODE_SLOTS.get_or_init(|| Arc::new(Semaphore::new(2))))
        .try_acquire_owned()
        .ok()
}

/// Replaces the direct body and retains all transfer guards until completion.
pub(super) async fn response(
    mut response: Response,
    path: &Path,
    settings: &TranscodeSection,
    transfer: TransferHandle,
    permit: OwnedSemaphorePermit,
    token: StreamToken,
) -> Result<Response, String> {
    let process_permit = try_permit().ok_or_else(|| "transcoder limit reached".to_owned())?;
    *response.body_mut() =
        transcode_stream::start(path, settings, transfer, permit, process_permit, token).await?;
    *response.status_mut() = StatusCode::OK;
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static(LIVE_REMUX_CONTENT_TYPE),
    );
    response.headers_mut().insert(
        axum::http::HeaderName::from_static("contentfeatures.dlna.org"),
        HeaderValue::from_static("DLNA.ORG_OP=00;DLNA.ORG_CI=1"),
    );
    response.headers_mut().remove(header::CONTENT_LENGTH);
    response.headers_mut().remove(header::ACCEPT_RANGES);
    response.headers_mut().remove(header::CONTENT_RANGE);
    response
        .headers_mut()
        .insert(header::CONNECTION, HeaderValue::from_static("close"));
    Ok(response)
}
