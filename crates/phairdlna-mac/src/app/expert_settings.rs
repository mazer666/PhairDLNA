//! Typed values for editing the non-secret expert configuration.
//!
//! What: maps visible expert controls to the canonical server configuration.
//! Why: the GUI must validate the complete typed document rather than edit TOML
//!      fragments or silently drop settings it does not understand.
//! Example: `ExpertConfigDraft::new(config).set("limits.index_workers", "4")`.

use phairdlna_core::config::{validate, Config, LogLevel, ScanSchedule, SymlinkPolicy};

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

struct FieldSpec {
    key: &'static str,
    kind: ExpertFieldKind,
    label_key: &'static str,
    help_key: &'static str,
}

macro_rules! field {
    ($key:literal, $kind:ident) => {
        FieldSpec {
            key: $key,
            kind: ExpertFieldKind::$kind,
            label_key: concat!("prefs.expert.", $key, ".label"),
            help_key: concat!("prefs.expert.", $key, ".help"),
        }
    };
}

const FIELD_SPECS: &[FieldSpec] = &[
    field!("server_ssdp_port", Number),
    field!("server_discovery_enabled", Boolean),
    field!("server_symlink_policy", Choice),
    field!("network_interfaces", List),
    field!("network_allow_non_local", Boolean),
    field!("library_extract_artwork", Boolean),
    field!("library_cache_directory", Text),
    field!("library_database_path", Text),
    field!("library_scan_schedule", Choice),
    field!("limit_streams", Number),
    field!("limit_cache_bytes", Number),
    field!("limit_metadata_timeout", Number),
    field!("limit_index_workers", Number),
    field!("limit_request_line", Number),
    field!("limit_header_block", Number),
    field!("limit_header_count", Number),
    field!("limit_body_bytes", Number),
    field!("limit_connections", Number),
    field!("limit_didl_bytes", Number),
    field!("limit_read_timeout", Number),
    field!("limit_write_timeout", Number),
    field!("security_allowed_clients", List),
    field!("security_trusted_clients", List),
    field!("security_admin_enabled", Boolean),
    field!("security_admin_token_file", Text),
    field!("security_admin_port", Number),
    field!("security_admin_bind_addresses", List),
    field!("security_admin_non_loopback", Boolean),
    field!("security_allowed_hosts", List),
    field!("logging_level", Choice),
    field!("logging_redact", Boolean),
];

fn field_value(config: &Config, key: &str) -> String {
    match key {
        "server_ssdp_port" => config.server.ssdp_port.to_string(),
        "server_discovery_enabled" => config.server.discovery_enabled.to_string(),
        "server_symlink_policy" => symlink_name(config.server.symlink_policy),
        "network_interfaces" => config.network.interfaces.join(", "),
        "network_allow_non_local" => config.network.allow_non_local_addresses.to_string(),
        "library_extract_artwork" => config.library.extract_artwork.to_string(),
        "library_cache_directory" => config.library.cache_directory.clone().unwrap_or_default(),
        "library_database_path" => config.library.database_path.clone().unwrap_or_default(),
        "library_scan_schedule" => match config.library.scan_schedule {
            ScanSchedule::Interval(seconds) => seconds.to_string(),
            ScanSchedule::ManualOnly => "manual_only".to_owned(),
        },
        "limit_streams" => config.limits.max_concurrent_streams.to_string(),
        "limit_cache_bytes" => config.limits.max_cache_bytes.to_string(),
        "limit_metadata_timeout" => config.limits.metadata_timeout_seconds.to_string(),
        "limit_index_workers" => config.limits.index_workers.to_string(),
        "limit_request_line" => config.limits.max_request_line_bytes.to_string(),
        "limit_header_block" => config.limits.max_header_block_bytes.to_string(),
        "limit_header_count" => config.limits.max_header_count.to_string(),
        "limit_body_bytes" => config.limits.max_body_bytes.to_string(),
        "limit_connections" => config.limits.max_concurrent_connections.to_string(),
        "limit_didl_bytes" => config.limits.max_didl_bytes.to_string(),
        "limit_read_timeout" => config.limits.read_timeout_seconds.to_string(),
        "limit_write_timeout" => config.limits.write_timeout_seconds.to_string(),
        "security_allowed_clients" => config.security.allowed_clients.join(", "),
        "security_trusted_clients" => config.security.trusted_clients.join(", "),
        "security_admin_enabled" => config.security.admin_enabled.to_string(),
        "security_admin_token_file" => config.security.admin_token_file.clone(),
        "security_admin_port" => config.security.admin_port.to_string(),
        "security_admin_bind_addresses" => config.security.admin_bind_addresses.join(", "),
        "security_admin_non_loopback" => config.security.admin_allow_non_loopback.to_string(),
        "security_allowed_hosts" => config.security.allowed_host_names.join(", "),
        "logging_level" => log_level_name(config.logging.level),
        "logging_redact" => config.logging.redact.to_string(),
        _ => String::new(),
    }
}

fn symlink_name(value: SymlinkPolicy) -> String {
    match value {
        SymlinkPolicy::Skip => "skip",
        SymlinkPolicy::Follow => "follow",
        SymlinkPolicy::IndexAsLink => "index_as_link",
    }
    .to_owned()
}

fn log_level_name(value: LogLevel) -> String {
    match value {
        LogLevel::Debug => "debug",
        LogLevel::Info => "info",
        LogLevel::Warn => "warn",
        LogLevel::Error => "error",
    }
    .to_owned()
}

fn set_field(config: &mut Config, key: &str, value: &str) -> Result<(), ()> {
    match key {
        "server_ssdp_port" => config.server.ssdp_port = parse_number(value)?,
        "server_discovery_enabled" => config.server.discovery_enabled = parse_bool(value)?,
        "server_symlink_policy" => config.server.symlink_policy = parse_symlink(value)?,
        "network_interfaces" => config.network.interfaces = parse_list(value),
        "network_allow_non_local" => config.network.allow_non_local_addresses = parse_bool(value)?,
        "library_extract_artwork" => config.library.extract_artwork = parse_bool(value)?,
        "library_cache_directory" => config.library.cache_directory = optional_text(value),
        "library_database_path" => config.library.database_path = optional_text(value),
        "library_scan_schedule" => config.library.scan_schedule = parse_schedule(value)?,
        "limit_streams" => config.limits.max_concurrent_streams = parse_number(value)?,
        "limit_cache_bytes" => config.limits.max_cache_bytes = parse_number(value)?,
        "limit_metadata_timeout" => config.limits.metadata_timeout_seconds = parse_number(value)?,
        "limit_index_workers" => config.limits.index_workers = parse_number(value)?,
        "limit_request_line" => config.limits.max_request_line_bytes = parse_number(value)?,
        "limit_header_block" => config.limits.max_header_block_bytes = parse_number(value)?,
        "limit_header_count" => config.limits.max_header_count = parse_number(value)?,
        "limit_body_bytes" => config.limits.max_body_bytes = parse_number(value)?,
        "limit_connections" => config.limits.max_concurrent_connections = parse_number(value)?,
        "limit_didl_bytes" => config.limits.max_didl_bytes = parse_number(value)?,
        "limit_read_timeout" => config.limits.read_timeout_seconds = parse_number(value)?,
        "limit_write_timeout" => config.limits.write_timeout_seconds = parse_number(value)?,
        "security_allowed_clients" => config.security.allowed_clients = parse_list(value),
        "security_trusted_clients" => config.security.trusted_clients = parse_list(value),
        "security_admin_enabled" => config.security.admin_enabled = parse_bool(value)?,
        "security_admin_token_file" => config.security.admin_token_file = value.trim().to_owned(),
        "security_admin_port" => config.security.admin_port = parse_number(value)?,
        "security_admin_bind_addresses" => config.security.admin_bind_addresses = parse_list(value),
        "security_admin_non_loopback" => {
            config.security.admin_allow_non_loopback = parse_bool(value)?
        }
        "security_allowed_hosts" => config.security.allowed_host_names = parse_list(value),
        "logging_level" => config.logging.level = parse_log_level(value)?,
        "logging_redact" => config.logging.redact = parse_bool(value)?,
        _ => return Err(()),
    }
    Ok(())
}

fn parse_number<T: std::str::FromStr>(value: &str) -> Result<T, ()> {
    value.trim().parse().map_err(|_| ())
}

fn parse_bool(value: &str) -> Result<bool, ()> {
    match value.trim() {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => Err(()),
    }
}

fn parse_list(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(str::to_owned)
        .collect()
}

fn optional_text(value: &str) -> Option<String> {
    let trimmed = value.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}

fn parse_symlink(value: &str) -> Result<SymlinkPolicy, ()> {
    match value.trim() {
        "skip" => Ok(SymlinkPolicy::Skip),
        "follow" => Ok(SymlinkPolicy::Follow),
        "index_as_link" => Ok(SymlinkPolicy::IndexAsLink),
        _ => Err(()),
    }
}

fn parse_schedule(value: &str) -> Result<ScanSchedule, ()> {
    if value.trim() == "manual_only" {
        return Ok(ScanSchedule::ManualOnly);
    }
    parse_number(value).map(ScanSchedule::Interval)
}

fn parse_log_level(value: &str) -> Result<LogLevel, ()> {
    match value.trim() {
        "debug" => Ok(LogLevel::Debug),
        "info" => Ok(LogLevel::Info),
        "warn" => Ok(LogLevel::Warn),
        "error" => Ok(LogLevel::Error),
        _ => Err(()),
    }
}
