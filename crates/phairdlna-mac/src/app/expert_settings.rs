//! Typed values for editing the non-secret expert configuration.
//!
//! What: maps visible expert controls to the canonical server configuration.
//! Why: the GUI must validate the complete typed document rather than edit TOML
//!      fragments or silently drop settings it does not understand.
//! Example: `ExpertConfigDraft::new(config).set("limits.index_workers", "4")`.

use phairdlna_core::config::{validate, Config};

mod fields;
use fields::{field_changed, field_value, set_field, FIELD_SPECS};

use super::SettingsError;

/// The input control required by an expert setting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExpertFieldKind {
    /// A text path or name.
    Text,
    /// A positive integer.
    Number,
    /// A true/false toggle.
    Boolean,
    /// A comma-separated list of values.
    List,
    /// A value selected from the documented options.
    Choice,
}

/// An expert setting and its localized help-resource keys.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExpertField {
    /// Stable configuration key, such as `limits.index_workers`.
    pub key: &'static str,
    /// Resource key for the field label.
    pub label_key: &'static str,
    /// Resource key for the field explanation and tooltip.
    pub help_key: &'static str,
    /// Type of the native input control.
    pub kind: ExpertFieldKind,
    /// Current value rendered for editing.
    pub value: String,
}

/// A complete configuration candidate and the version it was based on.
#[derive(Clone, Debug, PartialEq)]
pub struct ExpertConfigDraft {
    original: Config,
    candidate: Config,
}

impl ExpertConfigDraft {
    /// Creates an editable draft from a validated configuration.
    pub fn new(config: Config) -> Self {
        Self {
            original: config.clone(),
            candidate: config,
        }
    }

    /// Returns the canonical fields with their current values and help keys.
    pub fn fields(&self) -> Vec<ExpertField> {
        FIELD_SPECS
            .iter()
            .map(|spec| ExpertField {
                key: spec.key,
                label_key: spec.label_key,
                help_key: spec.help_key,
                kind: spec.kind,
                value: field_value(&self.candidate, spec.key),
            })
            .collect()
    }

    /// Changes one setting, parsing it into its canonical type immediately.
    pub fn set(&mut self, key: &str, value: &str) -> Result<(), SettingsError> {
        set_field(&mut self.candidate, key, value).map_err(|_| SettingsError::InvalidField)
    }

    /// Returns only settings whose canonical values differ from the saved baseline.
    pub fn changed_fields(&self) -> Vec<ExpertField> {
        self.fields()
            .into_iter()
            .filter(|field| field_changed(&self.original, &self.candidate, field.key))
            .collect()
    }

    /// The configuration on disk when this editor was opened.
    pub fn original(&self) -> &Config {
        &self.original
    }

    /// The unvalidated candidate for a transactional save after field parsing.
    pub fn candidate(&self) -> &Config {
        &self.candidate
    }

    /// Validates the complete candidate before returning it for persistence.
    pub fn validated_candidate(&self) -> Result<&Config, SettingsError> {
        validate(&self.candidate).map_err(|_| SettingsError::Invalid)?;
        Ok(&self.candidate)
    }
}
