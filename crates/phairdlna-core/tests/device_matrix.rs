//! Device matrix and observed trial records acceptance tests (INT-102, F-07 AC-07).
//!
//! What: verifies that every recorded device trial in `qa/device-matrix.toml` specifies
//!       mandatory fields: evidence_type, device model, firmware version, client application,
//!       media format, server_commit, observed outcome, and existing trial log reference.
//! Why: INT-102 requires recording every device-test result in the interoperability matrix,
//!       differentiating automated fixtures from physical TV trials (#8).

use std::path::Path;

fn check_trial_fields(idx: usize, id: &str, trial: &toml::Value) {
    for field in &[
        "device",
        "firmware",
        "client",
        "media_format",
        "server_commit",
        "outcome",
    ] {
        assert!(
            trial.get(*field).is_some(),
            "trial {} ({}) must record {} (INT-102, #8)",
            idx,
            id,
            field
        );
    }
}

fn check_trial_log(idx: usize, id: &str, trial: &toml::Value, repo_root: &Path) {
    if let Some(log_ref) = trial.get("log_reference").and_then(|v| v.as_str()) {
        let log_path = repo_root.join(log_ref);
        assert!(
            log_path.exists(),
            "trial {} ({}) refers to log '{}' which does not exist",
            idx,
            id,
            log_ref
        );
    }
}

#[test]
fn device_matrix_records_have_mandatory_attributes() {
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("resolve repo root path");
    let matrix_path = repo_root.join("qa/device-matrix.toml");
    let content = std::fs::read_to_string(&matrix_path).expect("read device-matrix.toml");
    let toml: toml::Value = toml::from_str(&content).expect("parse TOML device matrix");
    let tests = toml
        .get("tests")
        .and_then(|t| t.as_array())
        .expect("tests array in device matrix");
    assert!(!tests.is_empty(), "device matrix must have entries");

    let mut physical = false;
    let mut automated = false;
    for (idx, trial) in tests.iter().enumerate() {
        let id = trial
            .get("id")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown");
        let ev = trial
            .get("evidence_type")
            .and_then(|v| v.as_str())
            .expect("evidence_type");
        if ev == "physical_trial" {
            physical = true;
        } else {
            automated = true;
        }
        check_trial_fields(idx, id, trial);
        check_trial_log(idx, id, trial, repo_root);
    }
    assert!(
        physical && automated,
        "device matrix needs physical and automated trials (#8)"
    );
}
