//! End-to-end agreement between Browse metadata and delivered media headers.
//!
//! What: verifies remux and direct-play resource descriptions against HTTP.
//! Why: a renderer uses DIDL to choose the demuxer and seek behavior.
//! Example: Browse's `protocolInfo` is compared with the fetched resource.

mod support;

use support::soap::{browse_request, CONTENT_DIRECTORY};
use support::{Answer, Server};

const PROFILED_AGENT: &str = "SampleTV UPnP/1.0";
/// The User-Agent of a television of LG, as it writes it on the network.
const LG_AGENT: &str = "Mozilla/5.0 (WebOS TV; LGE) AppleWebKit/537.36";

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
    assert!(
        !resource_tag(&browse.text()).contains(" size=\""),
        "a remuxed file has no size"
    );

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

/// The television of LG plays a file with DTS without sound; the file is
/// therefore remuxed for it, and the document says so (FUN-012, INT-078).
#[test]
fn a_file_with_dts_is_remuxed_for_the_television_of_lg() {
    let server = Server::start_with_matroska(&matroska("A_DTS"));
    let identifier = server.media_id();
    let browse = server.send(
        "POST",
        "/ctl/CD",
        &[
            ("SOAPACTION", &format!("\"{CONTENT_DIRECTORY}#Browse\"")),
            ("User-Agent", LG_AGENT),
        ],
        Some(&browse_request(
            &server.library_id(),
            "BrowseDirectChildren",
        )),
    );
    let protocol_info = protocol_info(&browse.text());
    assert!(
        protocol_info.contains("DLNA.ORG_OP=00"),
        "a file with DTS is remuxed: {protocol_info}"
    );
    assert!(protocol_info.contains("DLNA.ORG_CI=1"));
    assert!(
        !resource_tag(&browse.text()).contains(" size=\""),
        "a remuxed file has no size"
    );

    let response = server.get_with(&format!("/media/{identifier}"), &[("User-Agent", LG_AGENT)]);
    assert_matches(&protocol_info, &response, false);
}

/// A client that the list of the trusted clients does not name is served the
/// file as it is, even when it writes the `User-Agent` of a television.
///
/// The transcoder is a child process, and a client on the network writes its
/// own `User-Agent`: only an address may open that door (`S-01`).
#[test]
fn a_client_that_is_not_trusted_never_starts_a_transcoder() {
    let server = Server::start_with_matroska_and_trusted(&matroska("A_DTS"), &["10.0.0.5/32"]);
    let identifier = server.media_id();
    let browse = server.send(
        "POST",
        "/ctl/CD",
        &[
            ("SOAPACTION", &format!("\"{CONTENT_DIRECTORY}#Browse\"")),
            ("User-Agent", LG_AGENT),
        ],
        Some(&browse_request(
            &server.library_id(),
            "BrowseDirectChildren",
        )),
    );
    let protocol_info = protocol_info(&browse.text());
    assert!(
        protocol_info.contains("DLNA.ORG_OP=01"),
        "an untrusted client is served by direct play: {protocol_info}"
    );
    assert!(
        resource_tag(&browse.text()).contains(" size=\""),
        "a file that is not remuxed keeps its size"
    );

    let response = server.get_with(&format!("/media/{identifier}"), &[("User-Agent", LG_AGENT)]);
    assert_matches(&protocol_info, &response, true);
}

/// A client that the list of the trusted clients names gets the transcoder.
///
/// The gate has to open as well: a gate that never opens is a gate that is
/// broken in the other direction (`S-01`).
#[test]
fn a_trusted_client_gets_the_transcoder() {
    let server = Server::start_with_matroska_and_trusted(&matroska("A_DTS"), &["127.0.0.1/32"]);
    let identifier = server.media_id();
    let browse = server.send(
        "POST",
        "/ctl/CD",
        &[
            ("SOAPACTION", &format!("\"{CONTENT_DIRECTORY}#Browse\"")),
            ("User-Agent", LG_AGENT),
        ],
        Some(&browse_request(
            &server.library_id(),
            "BrowseDirectChildren",
        )),
    );
    let protocol_info = protocol_info(&browse.text());
    assert!(
        protocol_info.contains("DLNA.ORG_OP=00"),
        "a trusted client is served by the transcoder: {protocol_info}"
    );

    let response = server.get_with(&format!("/media/{identifier}"), &[("User-Agent", LG_AGENT)]);
    assert_matches(&protocol_info, &response, false);
}

/// A file whose sound the television plays on its own keeps its byte ranges,
/// and therefore its seeking (FUN-012).
#[test]
fn a_file_with_aac_keeps_its_seeking_for_the_television_of_lg() {
    let server = Server::start_with_matroska(&matroska("A_AAC"));
    let identifier = server.media_id();
    let browse = server.send(
        "POST",
        "/ctl/CD",
        &[
            ("SOAPACTION", &format!("\"{CONTENT_DIRECTORY}#Browse\"")),
            ("User-Agent", LG_AGENT),
        ],
        Some(&browse_request(
            &server.library_id(),
            "BrowseDirectChildren",
        )),
    );
    let protocol_info = protocol_info(&browse.text());
    assert!(
        protocol_info.contains("DLNA.ORG_OP=01"),
        "a file with AAC stays on direct play: {protocol_info}"
    );
    assert!(protocol_info.contains("DLNA.ORG_CI=0"));
    assert!(
        resource_tag(&browse.text()).contains(" size=\""),
        "a direct play file keeps its size"
    );

    let response = server.get_with(&format!("/media/{identifier}"), &[("User-Agent", LG_AGENT)]);
    assert_matches(&protocol_info, &response, true);
    let range = server.send(
        "GET",
        &format!("/media/{identifier}"),
        &[("User-Agent", LG_AGENT), ("Range", "bytes=5-10")],
        None,
    );
    assert_eq!(range.status, 206, "a direct play file can be seeked in");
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

/// The attributes of the first resource of a document.
///
/// The document travels escaped inside the answer of the server, so the search
/// starts at the attributes and not at the bracket of the element.
fn resource_tag(xml: &str) -> &str {
    let start = xml
        .find("res protocolInfo=\"")
        .expect("the document has a resource");
    let end = xml[start..]
        .find('>')
        .map(|length| start + length)
        .expect("the resource is closed");
    &xml[start..end]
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

/// A Matroska file with a picture track and a sound track of the given codec.
///
/// The bytes are written by hand: a file of a real film is too big for a test,
/// and a file of a few hundred bytes shows the server exactly what it reads.
fn matroska(audio_codec: &str) -> Vec<u8> {
    let video = [
        element(0xD7, &[0x01]),
        element(0x83, &[0x01]),
        element(0x86, b"V_MPEG4/ISO/AVC"),
    ]
    .concat();
    let audio = [
        element(0xD7, &[0x02]),
        element(0x83, &[0x02]),
        element(0x86, audio_codec.as_bytes()),
    ]
    .concat();
    let tracks = element(
        0x1654_AE6B,
        &[element(0xAE, &video), element(0xAE, &audio)].concat(),
    );
    let info = element(
        0x1549_A966,
        &[
            element(0x002A_D7B1, &1_000_000u32.to_be_bytes()),
            element(0x4489, &6000.0f64.to_be_bytes()),
        ]
        .concat(),
    );
    let segment = element(0x1853_8067, &[info, tracks].concat());
    [element(0x1A45DFA3, &[0x42, 0x82, 0x84, 0x77]), segment].concat()
}

/// The bytes of an element: its identifier, its size and its content.
fn element(id: u32, payload: &[u8]) -> Vec<u8> {
    let mut bytes = identifier(id);
    bytes.extend(size(payload.len() as u64));
    bytes.extend_from_slice(payload);
    bytes
}

/// The bytes of the identifier of an element.
///
/// The identifier of Matroska carries its own length: the number of its
/// leading zero bits says how many bytes it uses.
fn identifier(id: u32) -> Vec<u8> {
    let bytes = id.to_be_bytes();
    let start = bytes.iter().position(|byte| *byte != 0).unwrap_or(3);
    bytes[start..].to_vec()
}

/// The bytes of the size of an element.
///
/// The size is a variable-length number: the first byte carries the marker of
/// its width, and the number follows it.
fn size(value: u64) -> Vec<u8> {
    for width in 1..=8u32 {
        let limit = (1u64 << (7 * width)) - 1;
        // The value that fills every bit of the width is reserved for the
        // sizes the writer does not know.
        if value < limit - 1 {
            let mut bytes = Vec::new();
            for index in (0..width).rev() {
                bytes.push(((value >> (8 * index)) & 0xff) as u8);
            }
            bytes[0] |= 0x80 >> (width - 1);
            return bytes;
        }
    }
    Vec::new()
}
