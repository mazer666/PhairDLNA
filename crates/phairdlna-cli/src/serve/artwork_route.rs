//! Artwork delivery from the daemon's disposable picture cache.

use axum::body::Body;
use axum::extract::{Path, State};
use axum::http::{HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use phairdlna_core::media::cache_key;
use phairdlna_core::scheduler::Priority;
use std::sync::Arc;

use super::http::ServerContext;
/// Answers a request for artwork.
///
/// The picture of an object comes from the library: the image that lies next to
/// the file, the cover that is embedded in it, or the thumbnail of a photo. A
/// file that has no picture gets a truthful `404` and never a placeholder that
/// a client would keep (`INT-065`, `F-10` § 6).
///
/// The picture is kept in the disposable cache, so that a client that asks
/// again is answered without reading the library again (`F-10` § 5).
pub(super) async fn artwork(
    State(context): State<Arc<ServerContext>>,
    Path(id): Path<String>,
) -> Response {
    artwork_body(&context, &id).await
}

/// The body of the answer for the artwork.
///
/// The lock of the catalogue is held only for the short moment in which the
/// path of the object and the cached picture are looked up. The picture
/// itself is produced without the lock, because the production reads the file
/// of the library and may take a while.
async fn artwork_body(context: &ServerContext, id: &str) -> Response {
    let (key, cached) = {
        let catalogue = context.library.catalogue();
        // The path is copied, so that the lock is not held while the picture
        // is produced.
        let Some(path) = catalogue.path_of(id).map(|path| path.to_path_buf()) else {
            return StatusCode::NOT_FOUND.into_response();
        };
        let key = cache_key(id, &path);
        let cached = context.pictures.cache().get(&key);
        (key, cached)
    };
    if let Some((mime_type, bytes)) = cached {
        return picture_response(&mime_type, bytes);
    }
    let picture = match produce_picture(context, id).await {
        Ok(picture) => picture,
        Err(error) => {
            context.logger.warn(
                "a picture could not be produced",
                &[("reason", &error.to_string())],
            );
            return StatusCode::SERVICE_UNAVAILABLE.into_response();
        }
    };
    let Some(picture) = picture else {
        return StatusCode::NOT_FOUND.into_response();
    };
    if let Err(error) = context
        .pictures
        .cache()
        .put(&key, &picture.mime_type, &picture.bytes)
    {
        context.logger.warn(
            "a picture could not be kept in the cache",
            &[("reason", &error.to_string())],
        );
    }
    picture_response(&picture.mime_type, picture.bytes)
}

/// Produces the picture of an object.
///
/// The production reads the file of the library and encodes a thumbnail, so it
/// runs in the metadata class of the scheduler: a client waits a moment for a
/// cover, but not for the scan of the library (`RES-001`).
async fn produce_picture(
    context: &ServerContext,
    id: &str,
) -> Result<Option<phairdlna_core::media::Artwork>, super::resources::TaskError> {
    let library = context.library.clone();
    let target = id.to_owned();
    context
        .resources
        .run(Priority::Media, move || {
            library.with_catalogue(|catalogue| catalogue.picture_of(&target))
        })
        .await
}

/// Builds the answer that carries a picture.
fn picture_response(mime_type: &str, bytes: Vec<u8>) -> Response {
    let mut response = Response::new(Body::from(bytes));
    if let Ok(value) = HeaderValue::from_str(mime_type) {
        response
            .headers_mut()
            .insert(axum::http::header::CONTENT_TYPE, value);
    }
    response
}
