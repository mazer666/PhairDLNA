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

/// Direct-Play software players running on Smart TVs never match a TV remux profile.
#[test]
fn direct_play_allowlist_skips_tv_profiles() {
    let store = ProfileStore::with_builtins();
    for agent in [
        "Kodi/20.2 (Linux; Android 11; BRAVIA 4K VH2)",
        "Kodi/21.0 (WebOS TV; LGE)",
        "XBMC/13.2 (Sony Bravia)",
        "VLC/3.0.20 (LG webOS)",
        "Infuse/7.6 (AppleTV; Samsung)",
        "mpv/0.36.0 (Philips TV)",
        "Nova Video Player/6.2 (BRAVIA)",
        "Jellyfin-AndroidTV/0.16 (Sony)",
        "Plex/9.30 (LG webOS)",
    ] {
        assert!(
            store.match_client(Some(agent)).is_none(),
            "allowlisted player must not match any profile: {agent}"
        );
    }
}

/// New out-of-the-box TV and console profiles match their expected User-Agents.
#[test]
fn new_builtin_profiles_match_expected_user_agents() {
    let store = ProfileStore::with_builtins();
    for (agent, expected_id) in [
        ("BRAVIA 4K VH2", "sony-bravia"),
        ("Sony/DLNA-1.0", "sony-bravia"),
        ("Panasonic-Viera/1.0", "panasonic-viera"),
        ("Viera/2022", "panasonic-viera"),
        ("Philips-TV/1.0", "philips-tv"),
        ("TPVision/MT5889", "philips-tv"),
        ("PlayStation 5/1.0", "console-player"),
        ("PS4/10.50", "console-player"),
        ("Xbox-Series-X/1.0", "console-player"),
    ] {
        assert!(is_known_profile(expected_id), "{expected_id} must be known");
        let matched = store.match_client(Some(agent));
        assert_eq!(
            matched.map(|profile| profile.id.as_str()),
            Some(expected_id),
            "{agent}"
        );
    }
}

/// `with_transcode_clients` filters out only the disabled `RemuxLosslessAudio` profiles.
#[test]
fn with_transcode_clients_filters_disabled_remux_profiles() {
    let base = ProfileStore::with_builtins();
    let mut transcode = crate::config::TranscodeSection::default();
    transcode.remux_lg_webos = false;
    transcode.remux_sony_bravia = false;

    let filtered = base.with_transcode_clients(&transcode);
    assert!(filtered.match_client(Some("WebOS TV; LGE")).is_none());
    assert!(filtered.match_client(Some("BRAVIA 4K VH2")).is_none());
    assert_eq!(
        filtered
            .match_client(Some("SEC_HHP_TV-2023"))
            .map(|p| p.id.as_str()),
        Some("samsung-tizen")
    );
    assert_eq!(
        filtered
            .match_client(Some("Panasonic-Viera/1.0"))
            .map(|p| p.id.as_str()),
        Some("panasonic-viera")
    );
    assert_eq!(
        filtered
            .match_client(Some("Philips-TV/1.0"))
            .map(|p| p.id.as_str()),
        Some("philips-tv")
    );
    assert_eq!(
        filtered
            .match_client(Some("PlayStation 5/1.0"))
            .map(|p| p.id.as_str()),
        Some("console-player")
    );
    assert_eq!(
        filtered
            .match_client(Some("SmartTV-2018"))
            .map(|p| p.id.as_str()),
        Some("smart-tv-2018")
    );
}
