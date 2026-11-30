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

use super::resources::StreamToken;
use super::transcode_stream;
use super::transfers::TransferHandle;
use tokio::sync::OwnedSemaphorePermit;

/// Replaces the direct body and retains all transfer guards until completion.
pub(super) async fn response(
    mut response: Response,
    path: &Path,
    settings: &TranscodeSection,
    transfer: TransferHandle,
    permit: OwnedSemaphorePermit,
    token: StreamToken,
) -> Result<Response, String> {
    *response.body_mut() = transcode_stream::start(path, settings, transfer, permit, token).await?;
    *response.status_mut() = StatusCode::OK;
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("video/x-matroska"),
    );
    response.headers_mut().remove(header::CONTENT_LENGTH);
    response.headers_mut().remove(header::ACCEPT_RANGES);
    response.headers_mut().remove(header::CONTENT_RANGE);
    Ok(response)
}
