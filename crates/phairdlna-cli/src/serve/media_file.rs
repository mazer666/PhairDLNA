//! Direct file-body delivery and its lifetime guards.

use std::path::PathBuf;
use std::pin::Pin;
use std::task::{Context, Poll};

use axum::body::Body;
use axum::http::{HeaderValue, StatusCode};
use axum::response::Response;
use futures_core::Stream;
use phairdlna_core::http::headers::TRANSFER_MODE;
use tokio::sync::OwnedSemaphorePermit;

use super::http::ServerContext;
use super::resources::StreamToken;
use super::stream::{FileStream, PermittedStream};
use super::transfers::{TrackedStream, TransferHandle};
/// What the answer of a media request needs to deliver the file.
pub(super) struct Delivery {
    /// The path of the file, when the catalogue knows it.
    pub(super) path: Option<PathBuf>,
    /// The first byte of the answer.
    pub(super) offset: u64,
    /// The number of bytes of the answer.
    pub(super) length: u64,
    /// The identifier of the object that is played.
    pub(super) id: String,
    /// The place of the transfer, when the transfer may run.
    pub(super) permit: Option<OwnedSemaphorePermit>,
    /// The transfer that the answer carries.
    pub(super) transfer: TransferHandle,
    /// The place of the transfer in the resources of the daemon.
    pub(super) token: Option<StreamToken>,
}

/// Puts the bytes of a file into the answer.
///
/// The length of the catalogue may be older than the file on the disk: a file
/// may have grown, or shrunk, since the scan. The answer then carries the
/// length the file really has, and its `Content-Range` describes the bytes
/// that are really sent (`INT-081`, `INT-088`).
///
/// The path of the file is written to the log only as a pseudonym: the log
/// must not become a list of the files of the user (`SEC-094`).
pub(super) async fn with_file(
    mut response: Response,
    delivery: Delivery,
    context: &ServerContext,
) -> Response {
    let Delivery {
        path,
        offset,
        length,
        id,
        permit,
        transfer,
        token,
    } = delivery;
    let Some(path) = path else {
        return refused(response, context, &id);
    };
    let mut stream = match FileStream::open(path.clone(), offset).await {
        Ok(stream) => stream,
        Err(error) => {
            let path = path.display().to_string();
            context.logger.warn(
                "a file could not be opened",
                &[("id", &id), ("path", &path), ("reason", &error.to_string())],
            );
            return refused(response, context, &id);
        }
    };
    let size = stream.size();
    if offset >= size {
        // The client asks for bytes that the file does not have: the range
        // cannot be satisfied (`INT-082`).
        context.logger.warn(
            "a range is behind the end of the file",
            &[("id", &id), ("size", &size.to_string())],
        );
        return unsatisfiable(response, size);
    }
    let served = length.min(size - offset);
    stream.limit(served);
    set_header(
        &mut response,
        axum::http::header::CONTENT_LENGTH,
        &served.to_string(),
    );
    if response.status() == StatusCode::PARTIAL_CONTENT {
        set_header(
            &mut response,
            axum::http::header::CONTENT_RANGE,
            &format!("bytes {}-{}/{}", offset, offset + served - 1, size),
        );
    }
    // The place of the transfer is given back when the answer has been sent,
    // and the transfer ends with it (`SEC-012`, `UX-012`).
    if let Some(permit) = permit {
        let stream = PermittedStream::new(stream, permit);
        let tracked = TrackedStream::new(stream, transfer);
        // The token of the stream ends the place of the transfer when the
        // answer has been sent (`RES-004`).
        let counted = match token {
            Some(token) => CountedStream::new(tracked, token),
            None => return response,
        };
        *response.body_mut() = Body::from_stream(counted);
    }
    response
}

/// A stream that tells the resources of the daemon when it ends.
///
/// The place of the transfer in the resources is given back with the stream,
/// so that a client that goes away leaves nothing behind (`RES-004`).
struct CountedStream<S> {
    /// The bytes of the answer.
    inner: TrackedStream<S>,
    /// The place of the transfer.
    _token: StreamToken,
}

impl<S> CountedStream<S> {
    /// Builds a stream that carries the place of the transfer.
    fn new(inner: TrackedStream<S>, token: StreamToken) -> Self {
        Self {
            inner,
            _token: token,
        }
    }
}

impl<S: Stream + Unpin> Stream for CountedStream<S> {
    type Item = S::Item;

    /// Reads the next piece of the answer.
    fn poll_next(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Option<S::Item>> {
        Pin::new(&mut self.get_mut().inner).poll_next(context)
    }
}

/// The answer for a file that may not be read.
pub(super) fn refused(mut response: Response, context: &ServerContext, id: &str) -> Response {
    context.logger.warn("a file was refused", &[("id", id)]);
    *response.status_mut() = StatusCode::NOT_FOUND;
    // The answer of an error carries no promise of a stream (`INT-089`).
    for name in [
        axum::http::header::CONTENT_TYPE,
        axum::http::header::ACCEPT_RANGES,
    ] {
        response.headers_mut().remove(name);
    }
    response.headers_mut().remove(TRANSFER_MODE);
    response.headers_mut().remove("transfermode.dlna.org");
    response.headers_mut().remove("realtimeinfo.dlna.org");
    response
        .headers_mut()
        .remove(axum::http::header::CONTENT_LENGTH);
    *response.body_mut() = Body::empty();
    response
}

/// The answer for a range that the file cannot satisfy.
pub(super) fn unsatisfiable(mut response: Response, size: u64) -> Response {
    *response.status_mut() = StatusCode::RANGE_NOT_SATISFIABLE;
    set_header(
        &mut response,
        axum::http::header::CONTENT_RANGE,
        &format!("bytes */{size}"),
    );
    *response.body_mut() = Body::empty();
    response
}

/// Sets a header of an answer.
pub(super) fn set_header(response: &mut Response, name: axum::http::HeaderName, value: &str) {
    if let Ok(value) = HeaderValue::from_str(value) {
        response.headers_mut().insert(name, value);
    }
}
