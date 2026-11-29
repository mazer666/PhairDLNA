//! Native editor for typed expert configuration.
//!
//! What: shows each advanced setting with its explanation and tooltip.
//! Why: users need a guided form instead of editing TOML by hand.
//! Example: the user changes an SSDP port, validates and saves while stopped.

use objc2::rc::Retained;
use objc2_app_kit::{NSAccessibility, NSButton, NSControlStateValueOn, NSTextField};
use objc2_foundation::NSString;

use crate::app::ExpertConfigDraft;
use crate::text::Strings;

enum Editor {
    Text(Retained<NSTextField>),
    Toggle(Retained<NSButton>),
}

struct Input {
    key: &'static str,
    editor: Editor,
}

/// The controls held by the expert tab.
pub(super) struct ExpertForm {
    inputs: Vec<Input>,
    confirmation: Retained<NSButton>,
    save: Retained<NSButton>,
    status: Retained<NSTextField>,
    draft: ExpertConfigDraft,
}

impl ExpertForm {
    pub(super) fn values(&self) -> Result<(ExpertConfigDraft, bool), crate::app::SettingsError> {
        let mut draft = self.draft.clone();
        for input in &self.inputs {
            let value = match &input.editor {
                Editor::Text(field) => field.stringValue().to_string(),
                Editor::Toggle(button) => if button.state() == NSControlStateValueOn {
                    "true"
                } else {
                    "false"
                }
                .to_owned(),
            };
            draft.set(input.key, &value)?;
        }
        Ok((draft, self.confirmation.state() == NSControlStateValueOn))
    }

    pub(super) fn record_saved(&mut self, config: phairdlna_core::config::Config) {
        self.draft = ExpertConfigDraft::new(config);
    }

    pub(super) fn update_state(&self, can_save: bool, strings: &Strings) {
        self.save.setEnabled(can_save);
        let key = if can_save {
            "prefs.expert_save_help"
        } else {
            "prefs.expert_server_active"
        };
        self.save
            .setToolTip(Some(&NSString::from_str(strings.text(key))));
        if !can_save {
            self.set_status(strings.text("prefs.expert_server_active"));
        } else if self.status.stringValue().to_string()
            == strings.text("prefs.expert_server_active")
        {
            self.set_status(strings.text("prefs.expert_save_help"));
        }
    }

    pub(super) fn set_status(&self, text: &str) {
        self.status.setStringValue(&NSString::from_str(text));
        self.status
            .setAccessibilityLabel(Some(&NSString::from_str(text)));
    }
}

mod build;
pub(super) use build::build_expert_tab;
