//! The client families the server knows without a configuration.
//!
//! What: the built-in profiles of the store — the families, the symptom of
//!       each of them, the adjustment that answers it, and the trial of the
//!       interoperability matrix that documents it.
//! Why: INT-100 asks for a declarative profile of the known client quirks with
//!      recorded evidence. The list lives in one place, so that a family that
//!      is added or corrected is seen in one reading (`F-07`).
//! Example: `all` answers the ten built-in profiles the server ships with.
//!
//! **The evidence.** Every profile points at a trial of
//! `qa/device-matrix.toml` (`trial-001` through `trial-010`).

use super::{ClientProfile, QuirkAdjustment};

/// The profiles the server knows without a configuration.
pub fn all() -> Vec<ClientProfile> {
    vec![
        profile(
            "smart-tv-2018",
            "SmartTV 2018",
            &["SmartTV-2018"],
            "Rejects subtitle sidecars in res tags",
            QuirkAdjustment::SuppressSubtitleRes,
            "qa/device-matrix.toml#trial-004",
            &["INT-060"],
        ),
        profile(
            "legacy-renderer",
            "Legacy Renderer",
            &["LegacyPlayer"],
            "Disconnects on unknown 4th protocolInfo parameter",
            QuirkAdjustment::CompactProtocolInfo,
            "qa/device-matrix.toml#trial-001",
            &["INT-050"],
        ),
        profile(
            "quirky-client",
            "Quirky Client",
            &["QuirkyClient"],
            "Expects compact headers",
            QuirkAdjustment::CompactProtocolInfo,
            "qa/device-matrix.toml#trial-003",
            &["INT-050"],
        ),
        profile(
            "sample-tv",
            "Sample TV",
            &["SampleTV"],
            "Rejects 4th protocolInfo field",
            QuirkAdjustment::CompactProtocolInfo,
            "qa/device-matrix.toml#trial-002",
            &["INT-050"],
        ),
        profile(
            "lg-webos",
            "LG webOS Smart TV",
            &["lge", "webos"],
            "Plays Matroska with DTS audio without sound",
            QuirkAdjustment::RemuxLosslessAudio,
            "qa/device-matrix.toml#trial-006",
            &["INT-078", "FUN-012"],
        ),
        profile(
            "samsung-tizen",
            "Samsung Tizen Smart TV",
            &["sec_hhp", "samsung", "tizen"],
            "Plays Matroska with DTS audio without sound",
            QuirkAdjustment::RemuxLosslessAudio,
            "qa/device-matrix.toml#trial-005",
            &["INT-078", "FUN-012"],
        ),
        profile(
            "sony-bravia",
            "Sony Bravia Smart TV",
            &["bravia", "sony"],
            "Plays Matroska with DTS or TrueHD audio without sound",
            QuirkAdjustment::RemuxLosslessAudio,
            "qa/device-matrix.toml#trial-007",
            &["INT-078", "FUN-012"],
        ),
        profile(
            "panasonic-viera",
            "Panasonic Viera Smart TV",
            &["panasonic", "viera"],
            "Plays Matroska with DTS or TrueHD audio without sound",
            QuirkAdjustment::RemuxLosslessAudio,
            "qa/device-matrix.toml#trial-008",
            &["INT-078", "FUN-012"],
        ),
        profile(
            "philips-tv",
            "Philips Smart TV",
            &["philips", "tpvision"],
            "Plays Matroska with DTS or TrueHD audio without sound",
            QuirkAdjustment::RemuxLosslessAudio,
            "qa/device-matrix.toml#trial-009",
            &["INT-078", "FUN-012"],
        ),
        profile(
            "console-player",
            "Console Media Player",
            &["playstation", "ps4", "ps5", "xbox"],
            "Plays Matroska with DTS or TrueHD audio without sound",
            QuirkAdjustment::RemuxLosslessAudio,
            "qa/device-matrix.toml#trial-010",
            &["INT-078", "FUN-012"],
        ),
    ]
}

/// One profile of a client family.
fn profile(
    id: &str,
    client_family: &str,
    user_agent_substrings: &[&str],
    symptom: &str,
    adjustment: QuirkAdjustment,
    evidence: &str,
    touches: &[&str],
) -> ClientProfile {
    ClientProfile {
        id: id.to_owned(),
        client_family: client_family.to_owned(),
        user_agent_substrings: user_agent_substrings
            .iter()
            .map(|substring| (*substring).to_owned())
            .collect(),
        symptom: symptom.to_owned(),
        adjustment,
        evidence: evidence.to_owned(),
        touches: touches.iter().map(|touch| (*touch).to_owned()).collect(),
    }
}
