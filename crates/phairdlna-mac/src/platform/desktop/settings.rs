//! Save actions from the overview and expert Preferences editor.
//!
//! What: validates and persists user-edited server configuration.
//! Why: the desktop event handler stays small while save feedback stays visible.
//! Example: a valid expert draft is atomically saved and reports restart status.

use super::Desktop;
use crate::model::ServerState;

impl Desktop {
    /// Saves the settings entered in the overview window.
    pub(super) fn save_window_settings(&mut self) {
        let Some(ref window) = self.main_window else {
            return;
        };
        let (device_name, http_port) = window.input_values();
        let notice_key = match self.app.save_settings(&device_name, &http_port) {
            Ok(()) => "notice.settings_saved",
            Err(error) => error.notice_key(),
        };
        self.app.set_notice(self.app.localized_text(notice_key));
        self.write();
    }

    /// Validates and saves the complete expert configuration draft.
    pub(super) fn save_expert_settings(&mut self) {
        let Some(ref window) = self.prefs_window else {
            return;
        };
        let draft = match window.expert_values() {
            Ok(value) => value,
            Err(error) => {
                self.report_expert_error(error.notice_key());
                return;
            }
        };
        let candidate = match draft.validated_candidate() {
            Ok(config) => config.clone(),
            Err(error) => {
                self.report_expert_error(error.notice_key());
                return;
            }
        };
        match self.app.save_expert_config(draft.original(), &candidate) {
            Ok(()) => self.report_expert_saved(candidate),
            Err(error) => self.report_expert_error(error.notice_key()),
        }
        self.write();
    }

    fn report_expert_error(&mut self, key: &str) {
        let message = self.app.localized_text(key);
        if let Some(window) = &self.prefs_window {
            window.set_expert_status(&message);
        }
        self.app.set_notice(message);
        self.write();
    }

    fn report_expert_saved(&mut self, config: phairdlna_core::config::Config) {
        if let Some(window) = self.prefs_window.as_mut() {
            window.expert_saved(config);
        }
        let notice_key = if self.app.snapshot().state == ServerState::Stopped {
            "prefs.expert_saved_stopped"
        } else {
            "prefs.expert_restart_notice"
        };
        let message = self.app.localized_text(notice_key);
        if let Some(window) = &self.prefs_window {
            window.set_expert_status(&message);
        }
        self.app.set_notice(message);
    }
}
