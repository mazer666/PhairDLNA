//! Native editor for typed expert configuration.
//!
//! What: shows each advanced setting with its explanation and tooltip.
//! Why: users need a guided form instead of editing TOML by hand.
//! Example: the user changes an SSDP port, validates and saves while stopped.

use objc2::rc::Retained;
use objc2_app_kit::{NSAccessibility, NSButton, NSControlStateValueOn, NSPopUpButton, NSTextField};
use objc2_foundation::NSString;

use crate::app::ExpertConfigDraft;
use crate::text::Strings;

enum Editor {
    Text(Retained<NSTextField>),
    Toggle(Retained<NSButton>),
    Choice(Retained<NSPopUpButton>),
}

struct Input {
    key: &'static str,
    editor: Editor,
    choice_values: Vec<String>,
}

/// The controls held by the expert tab.
pub(crate) struct ExpertForm {
    inputs: Vec<Input>,
    save: Retained<NSButton>,
    status: Retained<NSTextField>,
    draft: ExpertConfigDraft,
}

impl ExpertForm {
    pub(crate) fn values(&self) -> Result<ExpertConfigDraft, crate::app::SettingsError> {
        let baseline = self.draft.fields();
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
                Editor::Choice(popup) => self.choice_value(input, popup.indexOfSelectedItem())?,
            };
            if draft_value_changed(&baseline, input.key, &value) {
                draft.set(input.key, &value)?;
            }
        }
        Ok(draft)
    }

    fn choice_value(
        &self,
        input: &Input,
        index: isize,
    ) -> Result<String, crate::app::SettingsError> {
        let value_index =
            usize::try_from(index).map_err(|_| crate::app::SettingsError::InvalidField)?;
        input
            .choice_values
            .get(value_index)
            .cloned()
            .ok_or(crate::app::SettingsError::InvalidField)
    }

    pub(crate) fn record_saved(&mut self, config: phairdlna_core::config::Config) {
        self.draft = ExpertConfigDraft::new(config);
    }

    pub(crate) fn update_state(&self, strings: &Strings) {
        self.save.setEnabled(true);
        self.save.setToolTip(Some(&NSString::from_str(
            strings.text("prefs.expert_save_help"),
        )));
    }

    pub(crate) fn set_status(&self, text: &str) {
        self.status.setStringValue(&NSString::from_str(text));
        self.status
            .setAccessibilityLabel(Some(&NSString::from_str(text)));
    }
}

fn draft_value_changed(fields: &[crate::app::ExpertField], key: &str, value: &str) -> bool {
    fields
        .iter()
        .find(|field| field.key == key)
        .is_some_and(|field| field.value != value)
}

mod build;
pub(crate) use build::build_expert_tab;
