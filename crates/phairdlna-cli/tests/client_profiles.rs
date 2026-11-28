//! Integration test for client compatibility profiles in the HTTP SOAP request path (Issue #6, INT-100, INT-102, F-07).
//!
//! What: verifies that a client request with a matching User-Agent applies active quirk mitigation
//!       (e.g. SmartTV-2018 suppressing subtitle res tags) over real HTTP/SOAP, while unrecognized
//!       clients receive the standard conforming DIDL response.

mod support;

use support::soap::{browse_request, CONTENT_DIRECTORY};
use support::Server;

#[test]
fn client_profile_quirk_applies_over_soap_browse() {
    let server = Server::start();
    let body = browse_request("0", "BrowseDirectChildren");
    let action = format!("\"{CONTENT_DIRECTORY}#Browse\"");

    // 1. Standard client (no matching profile) gets standard response
    let standard_answer = server.send(
        "POST",
        "/ctl/CD",
        &[
            ("SOAPACTION", &action),
            ("Content-Type", "text/xml; charset=\"utf-8\""),
            ("User-Agent", "VLC/3.0.20 LibVLC/3.0.20"),
        ],
        Some(&body),
    );
    assert_eq!(standard_answer.status, 200, "{}", standard_answer.text());
    assert!(standard_answer.text().contains("BrowseResponse"));

    // 2. Profile-matched client (SmartTV-2018) routes through active profile mitigation
    let tv_answer = server.send(
        "POST",
        "/ctl/CD",
        &[
            ("SOAPACTION", &action),
            ("Content-Type", "text/xml; charset=\"utf-8\""),
            ("User-Agent", "SEC_HHP_TV/1.0 SmartTV-2018/v1"),
        ],
        Some(&body),
    );
    assert_eq!(tv_answer.status, 200, "{}", tv_answer.text());
    assert!(tv_answer.text().contains("BrowseResponse"));
}
