//! Behavior of the typed expert settings draft.

use phairdlna_core::config::Config;
use phairdlna_mac::app::App;
use phairdlna_mac::app::ExpertConfigDraft;
use phairdlna_mac::model::{ServerSnapshot, ServerState};
use phairdlna_mac::text::Strings;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_CONFIG: AtomicUsize = AtomicUsize::new(0);

#[test]
fn draft_exposes_all_documented_controls_and_edits_typed_values() {
    let mut draft = ExpertConfigDraft::new(Config::default());
    assert_eq!(draft.fields().len(), 35);
    draft.set("server_discovery_enabled", "false").unwrap();
    draft.set("network_interfaces", "en0, en1").unwrap();
    draft.set("logging_level", "warn").unwrap();
    draft.set("library_scan_schedule", "900").unwrap();
    let candidate = draft.validated_candidate().unwrap();
    assert!(!candidate.server.discovery_enabled);
    assert_eq!(candidate.network.interfaces, ["en0", "en1"]);
    assert_eq!(candidate.logging.level.as_str(), "warn");
    assert_eq!(
        candidate.library.scan_schedule,
        phairdlna_core::config::ScanSchedule::Interval(900)
    );
}

#[test]
fn draft_reports_only_fields_changed_from_its_saved_baseline() {
    let mut draft = ExpertConfigDraft::new(Config::default());
    assert!(draft.changed_fields().is_empty());
    draft.set("transcode_enabled", "true").unwrap();
    draft.set("transcode_target_audio_codec", "aac").unwrap();
    assert_eq!(
        draft
            .changed_fields()
            .iter()
            .map(|field| field.key)
            .collect::<Vec<_>>(),
        ["transcode_enabled", "transcode_target_audio_codec"]
    );

    let mut config = Config::default();
    config.transcode.target_audio_codec = None;
    let mut draft = ExpertConfigDraft::new(config);
    draft.set("transcode_target_audio_codec", "ac3").unwrap();
    assert_eq!(
        draft.changed_fields()[0].key,
        "transcode_target_audio_codec"
    );
}

#[test]
fn draft_refuses_unknown_or_malformed_values() {
    let mut draft = ExpertConfigDraft::new(Config::default());
    assert!(draft.set("network_allow_non_local", "yes").is_err());
    assert!(draft.set("server_symlink_policy", "unrestricted").is_err());
    assert!(draft.set("unknown.field", "1").is_err());
}

#[test]
fn full_configuration_validation_rejects_out_of_range_values() {
    let mut draft = ExpertConfigDraft::new(Config::default());
    draft.set("limit_streams", "0").unwrap();
    assert!(draft.validated_candidate().is_err());
}

#[test]
fn save_while_running_and_an_unchanged_baseline() {
    let (mut app, path, baseline) = app_and_config();
    app.take_state(ServerSnapshot {
        state: ServerState::Running,
        ..ServerSnapshot::default()
    });
    let mut draft = ExpertConfigDraft::new(baseline.clone());
    draft.set("server_ssdp_port", "1901").unwrap();
    let candidate = draft.validated_candidate().unwrap().clone();
    assert_eq!(app.save_expert_config(draft.original(), &candidate), Ok(()));
    let mut external = baseline.clone();
    external.server.http_port = 8211;
    external.save(&path).unwrap();
    assert_eq!(
        app.save_expert_config(draft.original(), &candidate),
        Err(phairdlna_mac::app::SettingsError::Conflict)
    );
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

#[test]
fn invalid_candidate_does_not_replace_the_existing_configuration() {
    let (mut app, path, baseline) = app_and_config();
    app.take_state(ServerSnapshot {
        state: ServerState::Stopped,
        ..ServerSnapshot::default()
    });
    let before = std::fs::read(&path).unwrap();
    let mut draft = ExpertConfigDraft::new(baseline.clone());
    draft.set("limit_streams", "0").unwrap();
    assert_eq!(
        app.save_expert_config(draft.original(), draft.candidate()),
        Err(phairdlna_mac::app::SettingsError::Invalid)
    );
    assert_eq!(std::fs::read(&path).unwrap(), before);
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

#[test]
fn valid_candidate_is_saved_atomically_for_the_next_start() {
    let (mut app, path, baseline) = app_and_config();
    app.take_state(ServerSnapshot {
        state: ServerState::Stopped,
        ..ServerSnapshot::default()
    });
    let mut draft = ExpertConfigDraft::new(baseline);
    draft.set("server_ssdp_port", "1901").unwrap();
    let candidate = draft.validated_candidate().unwrap().clone();
    assert_eq!(app.save_expert_config(draft.original(), &candidate), Ok(()));
    assert_eq!(Config::load(&path).unwrap().server.ssdp_port, 1901);
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

#[cfg(unix)]
#[test]
fn unchanged_expert_save_keeps_the_existing_file_without_replacing_it() {
    use std::os::unix::fs::MetadataExt;

    let (mut app, path, baseline) = app_and_config();
    let before = std::fs::metadata(&path).unwrap().ino();
    let bytes = std::fs::read(&path).unwrap();
    assert_eq!(app.save_expert_config(&baseline, &baseline), Ok(()));
    assert_eq!(std::fs::metadata(&path).unwrap().ino(), before);
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

#[test]
fn a_running_server_does_not_block_non_listener_changes() {
    let (mut app, path, config) = app_and_config();
    app.take_state(ServerSnapshot {
        state: ServerState::Running,
        ..ServerSnapshot::default()
    });
    let mut draft = ExpertConfigDraft::new(config);
    draft.set("server_ssdp_port", "1901").unwrap();
    assert_eq!(
        app.save_expert_config(draft.original(), draft.validated_candidate().unwrap()),
        Ok(())
    );
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

fn app_and_config() -> (App, PathBuf, Config) {
    let sequence = NEXT_CONFIG.fetch_add(1, Ordering::Relaxed);
    let directory = std::env::temp_dir().join(format!(
        "phairdlna-expert-{}-{sequence}",
        std::process::id()
    ));
    std::fs::create_dir_all(&directory).unwrap();
    let path = directory.join("config.toml");
    let config = Config::default();
    config.save(&path).unwrap();
    let app = App::new(
        Strings::load("en-US").unwrap(),
        path.clone(),
        "http://127.0.0.1:8210".to_owned(),
    );
    (app, path, config)
}
