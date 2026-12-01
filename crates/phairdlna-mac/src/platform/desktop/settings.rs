//! Save actions from the overview and expert Preferences editor.
//!
//! What: validates and persists user-edited server configuration.
//! Why: the desktop event handler stays small while save feedback stays visible.
//! Example: a valid expert draft is atomically saved and reports restart status.

use super::Desktop;
use crate::model::ServerState;

impl Desktop {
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
        if draft.changed_fields().is_empty() {
            let message = self.app.localized_text("prefs.expert_no_changes");
            if let Some(window) = &self.prefs_window {
                window.set_expert_status(&message);
            }
            return;
        }
        let candidate = match draft.validated_candidate() {
            Ok(config) => config.clone(),
            Err(error) => {
                self.report_expert_error(error.notice_key());
                return;
            }
        };
        if !confirm_expert_changes(self.marker, self.app.strings(), &draft) {
            return;
        }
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

fn confirm_expert_changes(
    marker: objc2::MainThreadMarker,
    strings: &crate::text::Strings,
    draft: &crate::app::ExpertConfigDraft,
) -> bool {
    let changed = draft.changed_fields();
    let names = changed
        .iter()
        .map(|field| strings.text(field.label_key))
        .collect::<Vec<_>>()
        .join(", ");
    let count = changed.len().to_string();
    let message = strings.format(
        "prefs.expert_confirm_message",
        &[("count", &count), ("settings", &names)],
    );
    crate::platform::panels::confirm_expert_save(
        marker,
        strings.text("prefs.expert_confirm_title"),
        &message,
        strings.text("prefs.expert_confirm_cancel"),
        strings.text("prefs.expert_confirm_save"),
    )
}
