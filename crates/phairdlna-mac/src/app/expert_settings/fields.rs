//! Field descriptors and typed access for expert configuration.
//!
//! What: lists supported settings and delegates their value conversion.
//! Why: bounded submodules keep the complete field map readable.
//! Example: `field_value` renders a configuration value for a form row.

use super::ExpertFieldKind;
use phairdlna_core::config::Config;

mod diff;
mod set;
mod values;

pub(super) struct FieldSpec {
    pub(super) key: &'static str,
    pub(super) kind: ExpertFieldKind,
    pub(super) label_key: &'static str,
    pub(super) help_key: &'static str,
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

pub(super) const FIELD_SPECS: &[FieldSpec] = &[
    field!("server_ssdp_port", Number),
    field!("server_discovery_enabled", Boolean),
    field!("server_symlink_policy", Choice),
    field!("transcode_enabled", Boolean),
    field!("transcode_target_audio_codec", Choice),
    field!("transcode_command", Text),
    field!("transcode_max_process_duration_seconds", Number),
    field!("transcode_remux_lg_webos", Boolean),
    field!("transcode_remux_samsung_tizen", Boolean),
    field!("transcode_remux_sony_bravia", Boolean),
    field!("transcode_remux_panasonic_viera", Boolean),
    field!("transcode_remux_philips_tv", Boolean),
    field!("transcode_remux_console_player", Boolean),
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

pub(super) fn field_value(config: &Config, key: &str) -> String {
    values::field_value(config, key)
}

pub(super) fn field_changed(original: &Config, candidate: &Config, key: &str) -> bool {
    diff::field_changed(original, candidate, key)
}

pub(super) fn set_field(config: &mut Config, key: &str, value: &str) -> Result<(), ()> {
    set::set_field(config, key, value)
}
