//! Client compatibility profiles acceptance tests (INT-100 .. INT-104, F-07 AC-01..AC-06).
//!
//! What: verifies that client quirk profiles are declarative, enforce mandatory evidence,
//!       can match incoming client User-Agent substrings, and can be disabled via configuration
//!       to restore plain conforming behavior without recompilation.
//! Why: INT-100 requires declarative profiles; INT-101 protects specification conformance;
//!      INT-104 mandates non-code global disable switches.

use phairdlna_core::profile::{ClientProfile, ProfileStore, QuirkAdjustment};

#[test]
fn profile_without_evidence_pointer_is_rejected_by_evidence_gate() {
    let profile = ClientProfile {
        id: "legacy-renderer".to_owned(),
        client_family: "Legacy Renderer".to_owned(),
        user_agent_substrings: vec!["LegacyPlayer".to_owned()],
        symptom: "Disconnects on unknown 4th protocolInfo parameter".to_owned(),
        adjustment: QuirkAdjustment::CompactProtocolInfo,
        evidence: String::new(), // Missing evidence
        touches: vec!["INT-050".to_owned()],
    };

    let err = profile
        .validate()
        .expect_err("evidence gate must reject empty evidence (INT-100)");
    assert!(err.contains("missing mandatory evidence"), "{err}");
}

#[test]
fn profile_matching_ignores_the_case_and_matches_a_substring() {
    let mut store = ProfileStore::new();
    let profile = ClientProfile {
        id: "smart-tv-2018".to_owned(),
        client_family: "SmartTV 2018".to_owned(),
        user_agent_substrings: vec!["SmartTV-2018".to_owned()],
        symptom: "Rejects subtitle sidecars in res tags".to_owned(),
        adjustment: QuirkAdjustment::SuppressSubtitleRes,
        evidence: "qa/device-matrix.toml#trial-004".to_owned(),
        touches: vec!["INT-060".to_owned()],
    };
    store.register(profile).expect("register");

    assert!(store
        .match_client(Some("SEC_HHP_TV/1.0 SmartTV-2018/v1"))
        .is_some());
    assert!(store
        .match_client(Some("SEC_HHP_TV/1.0 OtherTV-2020"))
        .is_none());
    assert!(store.match_client(None).is_none());
}

/// A client that writes its name in another case is the same client (INT-100).
#[test]
fn the_user_agent_of_a_client_is_matched_without_its_case() {
    let mut store = ProfileStore::new();
    let profile = ClientProfile {
        id: "smart-tv-2018".to_owned(),
        client_family: "SmartTV 2018".to_owned(),
        user_agent_substrings: vec!["SmartTV-2018".to_owned()],
        symptom: "Rejects subtitle sidecars in res tags".to_owned(),
        adjustment: QuirkAdjustment::SuppressSubtitleRes,
        evidence: "qa/device-matrix.toml#trial-004".to_owned(),
        touches: vec!["INT-060".to_owned()],
    };
    store.register(profile).expect("register");

    assert!(store
        .match_client(Some("SEC_HHP_TV/1.0 smarttv-2018/v1"))
        .is_some());
}

#[test]
fn disabled_profiles_restore_plain_behavior_without_recompilation() {
    let mut store = ProfileStore::new();
    let profile = ClientProfile {
        id: "quirky-client".to_owned(),
        client_family: "Quirky Client".to_owned(),
        user_agent_substrings: vec!["QuirkyClient/1".to_owned()],
        symptom: "Expects compact headers".to_owned(),
        adjustment: QuirkAdjustment::CompactProtocolInfo,
        evidence: "qa/device-matrix.toml#trial-003".to_owned(),
        touches: vec!["INT-050".to_owned()],
    };
    store.register(profile).expect("register");

    // Initially active
    assert!(store.match_client(Some("QuirkyClient/1.2")).is_some());

    // Disabled via config (INT-104)
    store.disable(&["quirky-client".to_owned()]);
    assert!(
        store.match_client(Some("QuirkyClient/1.2")).is_none(),
        "disabling profile must restore plain behavior (INT-104)"
    );
}

/// The television of LG writes `LGE` or `WebOS` in its User-Agent.
#[test]
fn the_lg_television_of_the_matrix_is_recognised() {
    let store = ProfileStore::with_builtins();
    for agent in [
        "Mozilla/5.0 (WebOS TV; LGE) AppleWebKit/537.36",
        "Mozilla/5.0 (Linux; U; WEBOS 6.0) AppleWebKit/537.36",
    ] {
        let matched = store.match_client(Some(agent));
        assert_eq!(
            matched.map(|profile| profile.id.as_str()),
            Some("lg-webos"),
            "{agent}"
        );
    }
}

/// The television of Samsung writes `SEC_HHP` in its User-Agent.
#[test]
fn the_samsung_television_of_the_matrix_is_recognised() {
    let store = ProfileStore::with_builtins();
    for agent in [
        "SEC_HHP_TV-2023",
        "Mozilla/5.0 (SMART-TV; Tizen 7.0) SamsungBrowser/3.0",
    ] {
        let matched = store.match_client(Some(agent));
        assert_eq!(
            matched.map(|profile| profile.id.as_str()),
            Some("samsung-tizen"),
            "{agent}"
        );
    }
}

/// Every built-in profile is known to the configuration of the server.
#[test]
fn the_built_in_profiles_are_known_to_the_configuration() {
    for id in ["lg-webos", "samsung-tizen"] {
        assert!(
            phairdlna_core::profile::is_known_profile(id),
            "{id} must be a known profile"
        );
        assert!(
            phairdlna_core::profile::KNOWN_PROFILE_IDS.contains(&id),
            "{id} must be listed"
        );
    }
}
