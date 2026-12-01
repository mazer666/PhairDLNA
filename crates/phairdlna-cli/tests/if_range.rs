//! Socket-level coverage of conditional byte-range media requests.
//!
//! What: verifies that the daemon preserves a seek when the current ETag
//! matches and sends the whole representation for a stale validator.
//! Why: core-only tests cannot prove the HTTP headers survive routing.
//! Example: a current `If-Range` produces `206` with a four-byte body.

mod support;

use support::Server;

/// A current entity tag preserves the requested seek over the daemon socket.
#[test]
fn a_current_if_range_preserves_the_requested_seek() {
    let server = Server::start();
    let identifier = server.media_id();
    let whole = server.get(&format!("/media/{identifier}"));
    let etag = whole.header("etag").expect("media response has an ETag");
    let answer = server.get_with(
        &format!("/media/{identifier}"),
        &[("Range", "bytes=2-5"), ("If-Range", etag)],
    );
    assert_eq!(answer.status, 206, "{}", answer.text());
    assert_eq!(answer.header("content-range"), Some("bytes 2-5/22"));
    assert_eq!(answer.body, b"film");
}

/// A stale entity tag makes the daemon send the complete representation.
#[test]
fn a_stale_if_range_restarts_with_the_complete_representation() {
    let server = Server::start();
    let identifier = server.media_id();
    let answer = server.get_with(
        &format!("/media/{identifier}"),
        &[("Range", "bytes=2-5"), ("If-Range", "\"stale\"")],
    );
    assert_eq!(answer.status, 200, "{}", answer.text());
    assert_eq!(answer.body, b"a film of eleven bytes");
}
