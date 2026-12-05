//! Native windows and chooser flows for the macOS application.
//!
//! What: show the overview, preferences and native save or alert panels.
//! Why: AppKit presentation stays in the main-thread desktop adapter.
//! Example: unreadable settings appear as recovery guidance in the overview.

use objc2_app_kit::{NSAlertStyle, NSApplication};

use crate::onboarding::OnboardingDecision;
use crate::platform::desktop::Desktop;

impl Desktop {
    /// Opens several folders in the program of the user.
    pub(super) fn open_paths(&mut self, paths: &[std::path::PathBuf]) {
        for path in paths {
            if !crate::platform::workspace::open_path(path) {
                self.app.set_notice(self.app.cannot_open_text());
            }
        }
    }

    /// Saves a diagnostics report through the native save panel.
    pub(super) fn save_diagnostics(&mut self, json_content: &str) {
        let title = self.app.localized_text("panel.save_diagnostics");
        if let Some(target_path) = crate::platform::panels::pick_save_file(
            self.marker,
            &title,
            "phairdlna-diagnostics.json",
        ) {
            match std::fs::write(&target_path, json_content) {
                Ok(()) => {
                    self.app
                        .set_notice(self.app.localized_text("panel.diagnostics_saved"));
                    self.write();
                }
                Err(_) => {
                    let message = self.app.localized_text("error.diagnostics_save_failed");
                    let error_title = self.app.localized_text("panel.diagnostics_error");
                    crate::platform::panels::show_alert(
                        self.marker,
                        &error_title,
                        &message,
                        NSAlertStyle::Warning,
                    );
                }
            }
        }
    }

    /// Shows the integrated preferences tab inside the main window.
    pub(super) fn show_preferences(&mut self) {
        self.show_main_window();
        if let Some(ref window) = self.main_window {
            window.refresh_expert_save_controls(self.app.strings());
            window.select_preferences_tab();
        }
    }

    /// Opens the overview and refreshes it from the current server snapshot.
    pub(super) fn show_main_window(&mut self) {
        let settings = self.app.settings();
        if let Some(ref window) = self.main_window {
            window.update(
                self.app.strings(),
                self.app.snapshot(),
                self.app.notice(),
                true,
                &settings,
            );
            window.show(self.marker);
            return;
        }
        let window = crate::platform::main_window::MainWindow::new(
            self.marker,
            self.app.config_path(),
            self.app.strings(),
            self.app.snapshot(),
            self.item.menu_target(),
            self.app.notice(),
            true,
            &settings,
        );
        window.show(self.marker);
        self.main_window = Some(window);
    }

    /// Opens the folder picker dialog and adds chosen folders to configuration.
    pub(super) fn pick_media_folders(&mut self) {
        let title = self.app.localized_text("panel.select_folders");
        let picked = crate::platform::panels::pick_media_folders(self.marker, &title);
        if picked.is_empty() {
            return;
        }
        match self.app.add_media_roots(&picked) {
            Ok(count) if count > 0 => {
                if self.app.snapshot().state == crate::model::ServerState::Stopped {
                    self.app
                        .set_notice(self.app.localized_text("notice.folders_updated"));
                } else {
                    self.app
                        .set_notice(self.app.localized_text("notice.folders_restart_required"));
                }
                self.write();
            }
            Ok(_) => {}
            Err(_) => {
                let error_title = self.app.localized_text("panel.folders_error");
                let message = self.app.localized_text("error.configuration_unreadable");
                crate::platform::panels::show_alert(
                    self.marker,
                    &error_title,
                    &message,
                    NSAlertStyle::Warning,
                );
            }
        }
    }

    /// Starts the background server service.
    pub(super) fn start_server(&mut self) {
        if let Err(e) = crate::platform::service_control::ServiceControl::system().start() {
            let error_title = self.app.localized_text("panel.server_error");
            crate::platform::panels::show_alert(
                self.marker,
                &error_title,
                &e.to_string(),
                NSAlertStyle::Warning,
            );
        } else {
            self.app.note_service_starting();
            let _ = self.worker.ask(crate::worker::Command::Refresh);
            self.write();
        }
    }

    /// Stops the background server service.
    pub(super) fn stop_server(&mut self) {
        if let Err(e) = crate::platform::service_control::ServiceControl::system().stop() {
            let error_title = self.app.localized_text("panel.server_error");
            crate::platform::panels::show_alert(
                self.marker,
                &error_title,
                &e.to_string(),
                NSAlertStyle::Warning,
            );
        } else {
            self.app.note_service_stopped();
            let _ = self.worker.ask(crate::worker::Command::Refresh);
            self.write();
        }
    }

    /// Restarts the background server service.
    pub(super) fn restart_server(&mut self) {
        if let Err(e) = crate::platform::service_control::ServiceControl::system().restart() {
            let error_title = self.app.localized_text("panel.server_error");
            crate::platform::panels::show_alert(
                self.marker,
                &error_title,
                &e.to_string(),
                NSAlertStyle::Warning,
            );
        } else {
            self.app.note_service_starting();
            self.app
                .set_notice(self.app.localized_text("notice.server_restarted"));
            let _ = self.worker.ask(crate::worker::Command::Refresh);
            self.write();
        }
    }

    /// Leaves the application after asking the user for confirmation.
    pub(super) fn quit(&self) {
        let title = self.app.localized_text("dialog.quit.title");
        let message = self.app.localized_text("dialog.quit.message");
        let confirm = self.app.localized_text("dialog.quit.confirm");
        let cancel = self.app.localized_text("dialog.quit.cancel");

        if crate::platform::panels::ask_confirmation(
            self.marker,
            &title,
            &message,
            &confirm,
            &cancel,
        ) {
            NSApplication::sharedApplication(self.marker).terminate(None);
        }
    }

    /// Explains the current configuration state before opening the overview.
    pub(super) fn show_initial_configuration_guidance(&mut self) {
        let decision = OnboardingDecision::from_media_roots(self.app.media_roots());
        if let Some(key) = decision.notice_key() {
            self.app.set_notice(self.app.localized_text(key));
        }
    }

    /// Removes a media folder from configuration after user confirmation.
    ///
    /// The dialog names the folder that is about to be removed, so that the
    /// user can tell which folder disappears before the answer (`UX-004`).
    /// The safe button is the default button of the dialog, so that a blind
    /// Return never removes a folder (`UX-019`).
    pub(super) fn confirm_and_remove_folder(&mut self, path: &str) {
        let name = crate::root_selection::folder_name(&self.app.settings().roots, path);
        let title = self
            .app
            .strings()
            .format("dialog.remove_folder.title", &[("name", &name)]);
        let message = self.app.localized_text("dialog.remove_folder.message");
        let confirm = self.app.localized_text("dialog.remove_folder.confirm");
        let cancel = self.app.localized_text("dialog.remove_folder.cancel");

        if !crate::platform::panels::ask_destructive_confirmation(
            self.marker,
            &title,
            &message,
            &confirm,
            &cancel,
        ) {
            return;
        }

        match self.app.remove_media_root(path) {
            Ok(true) => {
                let key = if self.app.snapshot().state == crate::model::ServerState::Stopped {
                    "notice.folders_updated"
                } else {
                    "notice.folders_restart_required"
                };
                let notice = self.app.localized_text(key);
                self.app.set_notice(notice);
            }
            Ok(false) => {}
            Err(e) => {
                let notice = self.app.localized_text(e.notice_key());
                self.app.set_notice(notice);
            }
        }
        self.write();
    }
}
