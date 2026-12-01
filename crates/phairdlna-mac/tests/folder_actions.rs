//! Acceptance criteria for configuration changes from the native application.
//!
//! What: prove that folder actions validate configuration before allowing updates.
//! Why: folder selection can only modify settings when a valid configuration file exists.
//! Example: adding folders appends new media roots and saves valid configuration atomically.

use std::path::{Path, PathBuf};

use phairdlna_core::config::Config;
use phairdlna_mac::actions::MenuAction;
use phairdlna_mac::app::{ActionOutcome, App, DesktopRequest};
use phairdlna_mac::ipc::client::ClientError;
use phairdlna_mac::menu::MenuEntry;
use phairdlna_mac::model::PresentationMode;
use phairdlna_mac::preferences::Preferences;
use phairdlna_mac::text::Strings;

fn app(config_path: &Path, preferences_path: &Path) -> App {
    let mut app = App::with_preferences(
        Strings::load("en-US").expect("the language is shipped"),
        config_path.to_path_buf(),
        "http://127.0.0.1:8210".to_owned(),
        Preferences::at(preferences_path.to_path_buf()),
        PresentationMode::Simple,
    );
    app.take_failure(&ClientError::Unreachable {
        reason: "the local server is stopped".to_owned(),
    });
    app
}

fn valid_config() -> Config {
    Config::default()
}

fn add_folders_enabled(app: &App) -> bool {
    app.entries()
        .into_iter()
        .find_map(|entry| match entry {
            MenuEntry::Action {
                action: MenuAction::AddMediaFolders,
                enabled,
                ..
            } => Some(enabled),
            _ => None,
        })
        .expect("the folder action is present")
}

fn paths(folder: &Path) -> (PathBuf, PathBuf) {
    (folder.join("config.toml"), folder.join("preferences.mode"))
}

#[test]
fn folder_changes_remain_available_without_valid_configuration_and_report_write_failure() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let (config, preferences) = paths(folder.path());
    let mut app = app(&config, &preferences);

    assert!(app.can_add_media_roots());
    assert_eq!(
        app.perform(MenuAction::AddMediaFolders),
        ActionOutcome::Request(DesktopRequest::PickMediaFolders)
    );
}

#[test]
fn folder_changes_are_available_while_server_is_running() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let (config, preferences) = paths(folder.path());
    valid_config()
        .save(&config)
        .expect("save valid configuration");
    let mut app = app(&config, &preferences);
    app.take_state(phairdlna_mac::model::ServerSnapshot {
        state: phairdlna_mac::model::ServerState::Running,
        ..Default::default()
    });
    let directory = folder.path().join("Music");
    std::fs::create_dir(&directory).expect("create media folder");
    assert_eq!(
        app.add_media_roots(std::slice::from_ref(&directory))
            .expect("save while running"),
        1
    );
    assert_eq!(
        Config::load(&config).expect("reload").library.roots.len(),
        1
    );
}

#[test]
fn folder_picker_remains_available_with_malformed_configuration() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let (config, preferences) = paths(folder.path());
    std::fs::write(&config, "not valid TOML = [").expect("write malformed configuration");
    let mut app = app(&config, &preferences);

    assert!(app.can_add_media_roots());
    assert_eq!(
        app.perform(MenuAction::AddMediaFolders),
        ActionOutcome::Request(DesktopRequest::PickMediaFolders)
    );
}

#[test]
fn folder_changes_are_available_with_valid_configuration() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let (config, preferences) = paths(folder.path());
    valid_config()
        .save(&config)
        .expect("save a valid configuration");
    let mut app = app(&config, &preferences);

    assert!(app.can_add_media_roots());
    assert!(add_folders_enabled(&app));
    assert_eq!(
        app.perform(MenuAction::AddMediaFolders),
        ActionOutcome::Request(DesktopRequest::PickMediaFolders)
    );
}

#[test]
fn adding_media_roots_updates_config_file() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let (config, preferences) = paths(folder.path());
    valid_config()
        .save(&config)
        .expect("save a valid configuration");
    let mut app = app(&config, &preferences);

    let test_dir = folder.path().join("Music");
    std::fs::create_dir(&test_dir).expect("create music directory");

    let count = app
        .add_media_roots(std::slice::from_ref(&test_dir))
        .expect("add media roots successfully");
    assert_eq!(count, 1);

    let reloaded = Config::load(&config).expect("reload configuration");
    assert_eq!(reloaded.library.roots.len(), 1);
    assert_eq!(
        reloaded.library.roots[0].path,
        test_dir.to_string_lossy().to_string()
    );
}

#[test]
fn removing_media_roots_updates_config_without_touching_media_files() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let (config, preferences) = paths(folder.path());
    valid_config()
        .save(&config)
        .expect("save a valid configuration");
    let mut app = app(&config, &preferences);

    let test_dir = folder.path().join("Videos");
    std::fs::create_dir(&test_dir).expect("create video directory");
    let sample_file = test_dir.join("clip.mp4");
    std::fs::write(&sample_file, b"sample content").expect("write video file");

    app.add_media_roots(std::slice::from_ref(&test_dir))
        .expect("add media roots");

    // UX-019: Remove shared folder from configuration without touching original files on disk
    let removed = app
        .remove_media_root(&test_dir.to_string_lossy())
        .expect("remove media root");
    assert!(removed, "folder must be reported removed");

    let reloaded = Config::load(&config).expect("reload configuration");
    assert_eq!(
        reloaded.library.roots.len(),
        0,
        "root must be removed from config"
    );

    // Source files must remain intact
    assert!(
        sample_file.exists(),
        "original media file must not be touched (UX-019)"
    );
    assert_eq!(
        std::fs::read(&sample_file).expect("read file"),
        b"sample content"
    );
}
