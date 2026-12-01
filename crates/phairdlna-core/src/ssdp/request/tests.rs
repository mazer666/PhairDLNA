use super::{
    build_advertisement, build_response, format_http_date, location_url, parse_search,
    reply_delay_millis, Ignored, ServerIdentity,
};
use crate::ssdp::targets::{advertised_targets, matching_targets, DeviceIdentity};

/// A search that a real client would send.
const SEARCH: &str = "M-SEARCH * HTTP/1.1\r\n\
         HOST: 239.255.255.250:1900\r\n\
         MAN: \"ssdp:discover\"\r\n\
         MX: 3\r\n\
         ST: ssdp:all\r\n\
         USER-AGENT: macOS/14.0 UPnP/1.0\r\n\r\n";

/// The identity used by the tests.
fn identity() -> DeviceIdentity {
    DeviceIdentity::new("11111111-2222-3333-4444-555555555555", "Living room")
}

/// The server identity used by the tests.
fn server() -> ServerIdentity {
    ServerIdentity {
        friendly_name: "Living room".to_owned(),
        product: "PhairDLNA".to_owned(),
        version: "0.0.0".to_owned(),
    }
}

/// A well-formed search is understood.
#[test]
fn a_valid_search_is_parsed() {
    let search = parse_search(SEARCH).expect("the search should parse");
    assert_eq!(search.search_target, "ssdp:all");
    assert_eq!(search.mx, 3);
}

/// The negative case: a datagram that is not a search is ignored.
#[test]
fn another_method_is_ignored() {
    assert_eq!(
        parse_search("NOTIFY * HTTP/1.1\r\n\r\n"),
        Err(Ignored::NotASearch)
    );
}

#[test]
fn search_method_and_discovery_header_must_match_exactly() {
    let bad_method = SEARCH.replacen("M-SEARCH", "M-SEARCHX", 1);
    let bad_header = SEARCH.replace("\"ssdp:discover\"", "x:\"ssdp:discover\"y");
    assert_eq!(parse_search(&bad_method), Err(Ignored::NotASearch));
    assert_eq!(parse_search(&bad_header), Err(Ignored::WrongMan));
}

/// The negative case: a search without the discovery token is ignored.
#[test]
fn a_wrong_man_is_ignored() {
    let datagram = SEARCH.replace("\"ssdp:discover\"", "\"something:else\"");
    assert_eq!(parse_search(&datagram), Err(Ignored::WrongMan));
}

/// The negative case: a search without `MX` is ignored, as the
/// specification demands.
#[test]
fn a_search_without_mx_is_ignored() {
    let datagram: String = SEARCH
        .lines()
        .filter(|line| !line.starts_with("MX:"))
        .collect::<Vec<_>>()
        .join("\r\n");
    assert_eq!(parse_search(&datagram), Err(Ignored::NoMx));
}

/// A large `MX` is capped at the protocol maximum; zero remains invalid.
#[test]
fn a_large_mx_is_clamped_and_zero_is_ignored() {
    let too_small = SEARCH.replace("MX: 3", "MX: 0");
    let too_large = SEARCH.replace("MX: 3", "MX: 30");
    assert_eq!(parse_search(&too_small), Err(Ignored::BadMx));
    assert_eq!(parse_search(&too_large).map(|search| search.mx), Ok(5));
}

/// The reply carries every header the device architecture requires.
#[test]
fn the_reply_carries_the_required_headers() {
    let target = &matching_targets(&identity(), "ssdp:all")[0];
    let reply = build_response(target, &server(), &location_url("192.168.1.20", 8200));
    assert!(reply.starts_with("HTTP/1.1 200 OK\r\n"));
    for header in [
        "CACHE-CONTROL",
        "DATE",
        "EXT",
        "LOCATION",
        "SERVER",
        "ST",
        "USN",
    ] {
        assert!(reply.contains(&format!("{header}:")), "{header} is missing");
    }
    assert!(reply.contains("CACHE-CONTROL: max-age=1800"));
    assert!(reply.contains("LOCATION: http://192.168.1.20:8200/description.xml"));
}

/// The advertisement says whether it is alive or a goodbye.
#[test]
fn the_advertisement_carries_its_nts() {
    let target = &advertised_targets(&identity())[0];
    let alive = build_advertisement(
        target,
        &server(),
        "http://192.168.1.20:8200/description.xml",
        true,
    );
    let bye = build_advertisement(
        target,
        &server(),
        "http://192.168.1.20:8200/description.xml",
        false,
    );
    assert!(alive.contains("NTS: ssdp:alive"));
    assert!(bye.contains("NTS: ssdp:byebye"));
    assert!(alive.starts_with("NOTIFY * HTTP/1.1"));
}

/// The reply delay stays inside the window the client asked for.
#[test]
fn the_reply_delay_stays_inside_the_window() {
    assert_eq!(reply_delay_millis(3, 0), 0);
    assert_eq!(reply_delay_millis(3, 2_999), 2_999);
    assert_eq!(reply_delay_millis(3, 3_000), 0);
    assert_eq!(reply_delay_millis(5, 4_999), 4_999);
}

/// The `SERVER` header names the platform the core was built for.
#[test]
fn the_server_header_names_the_platform() {
    let header = server().server_header();
    assert!(header.contains(std::env::consts::OS));
    assert!(header.contains("UPnP/1.1"));
    assert!(header.contains("PhairDLNA"));
}

/// The HTTP date is the format the specification fixes.
#[test]
fn the_http_date_is_the_specified_format() {
    assert_eq!(
        format_http_date(784_111_777),
        "Sun, 06 Nov 1994 08:49:37 GMT"
    );
}
