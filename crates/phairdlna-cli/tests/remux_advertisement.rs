//! End-to-end agreement between Browse metadata and delivered media headers.
//!
//! What: verifies remux and direct-play resource descriptions against HTTP.
//! Why: a renderer uses DIDL to choose the demuxer and seek behavior.
//! Example: Browse's `protocolInfo` is compared with the fetched resource.

mod support;

use support::soap::{browse_request, CONTENT_DIRECTORY};
use support::{Answer, Server};

const PROFILED_AGENT: &str = "SampleTV UPnP/1.0";

#[test]
fn remux_browse_matches_live_http_response_and_rejects_ranges() {
    let server = Server::start_with_remux();
    let identifier = server.media_id();
    let browse = server.send(
        "POST",
        "/ctl/CD",
        &[
            ("SOAPACTION", &format!("\"{CONTENT_DIRECTORY}#Browse\"")),
            ("User-Agent", PROFILED_AGENT),
        ],
        Some(&browse_request(
            &server.library_id(),
            "BrowseDirectChildren",
        )),
    );
    let protocol_info = protocol_info(&browse.text());
    assert_eq!(protocol_info.split(':').nth(2), Some("video/x-matroska"));
    assert!(protocol_info.contains("DLNA.ORG_OP=00"));
    assert!(protocol_info.contains("DLNA.ORG_CI=1"));
    assert!(!browse.text().contains("<res size="));

    let response = server.get_with(
        &format!("/media/{identifier}"),
        &[("User-Agent", PROFILED_AGENT)],
    );
    assert_matches(&protocol_info, &response, false);
    let range = server.send(
        "GET",
        &format!("/media/{identifier}"),
        &[("User-Agent", PROFILED_AGENT), ("Range", "bytes=5-10")],
        None,
    );
    assert_eq!(range.status, 416);
}

#[test]
fn direct_play_browse_matches_seekable_http_response() {
    let server = Server::start();
    let identifier = server.media_id();
    let browse = server.post(
        "/ctl/CD",
        &browse_request(&server.library_id(), "BrowseDirectChildren"),
        &format!("\"{CONTENT_DIRECTORY}#Browse\""),
    );
    let protocol_info = protocol_info(&browse.text());
    assert_eq!(protocol_info.split(':').nth(2), Some("video/x-matroska"));
    assert!(protocol_info.contains("DLNA.ORG_OP=01"));
    assert!(protocol_info.contains("DLNA.ORG_CI=0"));
    let response = server.get(&format!("/media/{identifier}"));
    assert_matches(&protocol_info, &response, true);
}

fn protocol_info(xml: &str) -> String {
    let (_, value) = xml
        .split_once("protocolInfo=\"")
        .expect("Browse includes a resource protocolInfo");
    value
        .split_once('"')
        .expect("protocolInfo is quoted")
        .0
        .to_owned()
}

fn assert_matches(protocol_info: &str, response: &Answer, seekable: bool) {
    let advertised_type = protocol_info
        .split(':')
        .nth(2)
        .expect("protocolInfo has a content format");
    assert_eq!(response.status, 200);
    assert_eq!(response.header("content-type"), Some(advertised_type));
    assert_eq!(response.header("accept-ranges").is_some(), seekable);
    if seekable {
        assert!(protocol_info.contains("DLNA.ORG_OP=01"));
        assert!(response.header("content-length").is_some());
    } else {
        assert!(response.header("content-length").is_none());
        assert_eq!(response.header("connection"), Some("close"));
        assert!(response
            .header("contentfeatures.dlna.org")
            .is_some_and(|value| value.contains("DLNA.ORG_OP=00;DLNA.ORG_CI=1")));
    }
}
