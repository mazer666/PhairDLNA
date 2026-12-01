use super::*;

fn sample_profile(id: &str, ua: &str, evidence: &str) -> ClientProfile {
    ClientProfile {
        id: id.to_owned(),
        client_family: "Test TV".to_owned(),
        user_agent_substrings: vec![ua.to_owned()],
        symptom: "Fails playback without 3-field header".to_owned(),
        adjustment: QuirkAdjustment::CompactProtocolInfo,
        evidence: evidence.to_owned(),
        touches: vec!["INT-050".to_owned()],
    }
}

#[test]
fn profile_without_evidence_is_refused() {
    let bad = sample_profile("bad-tv", "BadTV/1.0", "");
    let err = bad.validate().expect_err("must fail");
    assert!(err.contains("missing mandatory evidence"), "{err}");
}

#[test]
fn profile_matches_matching_user_agent() {
    let mut store = ProfileStore::new();
    store
        .register(sample_profile(
            "sample-tv",
            "SampleTV/2.0",
            "qa/device-matrix.toml#trial-002",
        ))
        .expect("register");

    let matched = store.match_client(Some("Mozilla/5.0 (SampleTV/2.0)"));
    assert!(matched.is_some());
    assert_eq!(matched.unwrap().id, "sample-tv");

    let non_matched = store.match_client(Some("VLC/3.0.0"));
    assert!(non_matched.is_none());
}

#[test]
fn disabled_profile_restores_plain_behaviour() {
    let mut store = ProfileStore::new();
    store
        .register(sample_profile(
            "sample-tv",
            "SampleTV/2.0",
            "qa/device-matrix.toml#trial-002",
        ))
        .expect("register");

    store.disable(&["sample-tv".to_owned()]);
    let matched = store.match_client(Some("Mozilla/5.0 (SampleTV/2.0)"));
    assert!(
        matched.is_none(),
        "disabled profile must be skipped (INT-104)"
    );
}

/// A client that writes its name in another case is the same client.
#[test]
fn the_user_agent_is_matched_without_its_case() {
    let store = ProfileStore::with_builtins();
    let matched = store.match_client(Some("Mozilla/5.0 (webos tv)"));
    assert_eq!(
        matched.map(|profile| profile.id.as_str()),
        Some("lg-webos"),
        "the name of the client is matched without its case"
    );
}

/// The television of LG writes `LGE` or `WebOS` in its User-Agent.
#[test]
fn the_lg_television_is_recognised() {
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
fn the_samsung_television_is_recognised() {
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

/// Every built-in profile names a trial of the interoperability matrix.
#[test]
fn every_built_in_profile_points_at_a_trial_of_the_matrix() {
    let store = ProfileStore::with_builtins();
    for profile in store.all() {
        assert!(
            profile.evidence.starts_with("qa/device-matrix.toml#trial-"),
            "{} points at {}",
            profile.id,
            profile.evidence
        );
    }
}
