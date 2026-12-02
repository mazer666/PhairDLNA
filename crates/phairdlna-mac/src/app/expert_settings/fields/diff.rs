//! Typed comparison of individual expert configuration fields.
//!
//! What: compares actual field values between the editor baseline and candidate.
//! Why: displayed defaults must not hide a change between `None` and `Some`.
//! Example: an unset codec differs from an explicitly selected `ac3` codec.

use phairdlna_core::config::Config;

pub(super) fn field_changed(original: &Config, candidate: &Config, key: &str) -> bool {
    match key.split('_').next().unwrap_or_default() {
        "server" => server_changed(original, candidate, key),
        "transcode" => transcode_changed(original, candidate, key),
        "network" => network_changed(original, candidate, key),
        "library" => library_changed(original, candidate, key),
        "limit" => limits_changed(original, candidate, key),
        "security" => security_changed(original, candidate, key),
        "logging" => logging_changed(original, candidate, key),
        _ => false,
    }
}

fn server_changed(a: &Config, b: &Config, key: &str) -> bool {
    match key {
        "server_ssdp_port" => a.server.ssdp_port != b.server.ssdp_port,
        "server_discovery_enabled" => a.server.discovery_enabled != b.server.discovery_enabled,
        "server_symlink_policy" => a.server.symlink_policy != b.server.symlink_policy,
        _ => false,
    }
}

fn transcode_changed(a: &Config, b: &Config, key: &str) -> bool {
    match key {
        "transcode_enabled" => a.transcode.enabled != b.transcode.enabled,
        "transcode_target_audio_codec" => {
            a.transcode.target_audio_codec != b.transcode.target_audio_codec
        }
        "transcode_command" => a.transcode.command != b.transcode.command,
        "transcode_max_process_duration_seconds" => {
            a.transcode.max_process_duration_seconds != b.transcode.max_process_duration_seconds
        }
        "transcode_remux_lg_webos" => a.transcode.remux_lg_webos != b.transcode.remux_lg_webos,
        "transcode_remux_samsung_tizen" => {
            a.transcode.remux_samsung_tizen != b.transcode.remux_samsung_tizen
        }
        "transcode_remux_sony_bravia" => {
            a.transcode.remux_sony_bravia != b.transcode.remux_sony_bravia
        }
        "transcode_remux_panasonic_viera" => {
            a.transcode.remux_panasonic_viera != b.transcode.remux_panasonic_viera
        }
        "transcode_remux_philips_tv" => {
            a.transcode.remux_philips_tv != b.transcode.remux_philips_tv
        }
        "transcode_remux_console_player" => {
            a.transcode.remux_console_player != b.transcode.remux_console_player
        }
        _ => false,
    }
}

fn network_changed(a: &Config, b: &Config, key: &str) -> bool {
    match key {
        "network_interfaces" => a.network.interfaces != b.network.interfaces,
        "network_allow_non_local" => {
            a.network.allow_non_local_addresses != b.network.allow_non_local_addresses
        }
        _ => false,
    }
}

fn library_changed(a: &Config, b: &Config, key: &str) -> bool {
    match key {
        "library_extract_artwork" => a.library.extract_artwork != b.library.extract_artwork,
        "library_cache_directory" => a.library.cache_directory != b.library.cache_directory,
        "library_database_path" => a.library.database_path != b.library.database_path,
        "library_scan_schedule" => a.library.scan_schedule != b.library.scan_schedule,
        _ => false,
    }
}

fn limits_changed(a: &Config, b: &Config, key: &str) -> bool {
    match key {
        "limit_streams" => a.limits.max_concurrent_streams != b.limits.max_concurrent_streams,
        "limit_cache_bytes" => a.limits.max_cache_bytes != b.limits.max_cache_bytes,
        "limit_metadata_timeout" => {
            a.limits.metadata_timeout_seconds != b.limits.metadata_timeout_seconds
        }
        "limit_index_workers" => a.limits.index_workers != b.limits.index_workers,
        "limit_request_line" => a.limits.max_request_line_bytes != b.limits.max_request_line_bytes,
        "limit_header_block" => a.limits.max_header_block_bytes != b.limits.max_header_block_bytes,
        "limit_header_count" => a.limits.max_header_count != b.limits.max_header_count,
        "limit_body_bytes" => a.limits.max_body_bytes != b.limits.max_body_bytes,
        "limit_connections" => {
            a.limits.max_concurrent_connections != b.limits.max_concurrent_connections
        }
        "limit_didl_bytes" => a.limits.max_didl_bytes != b.limits.max_didl_bytes,
        "limit_read_timeout" => a.limits.read_timeout_seconds != b.limits.read_timeout_seconds,
        "limit_write_timeout" => a.limits.write_timeout_seconds != b.limits.write_timeout_seconds,
        _ => false,
    }
}

fn security_changed(a: &Config, b: &Config, key: &str) -> bool {
    match key {
        "security_allowed_clients" => a.security.allowed_clients != b.security.allowed_clients,
        "security_trusted_clients" => a.security.trusted_clients != b.security.trusted_clients,
        "security_admin_enabled" => a.security.admin_enabled != b.security.admin_enabled,
        "security_admin_token_file" => a.security.admin_token_file != b.security.admin_token_file,
        "security_admin_port" => a.security.admin_port != b.security.admin_port,
        "security_admin_bind_addresses" => {
            a.security.admin_bind_addresses != b.security.admin_bind_addresses
        }
        "security_admin_non_loopback" => {
            a.security.admin_allow_non_loopback != b.security.admin_allow_non_loopback
        }
        "security_allowed_hosts" => a.security.allowed_host_names != b.security.allowed_host_names,
        _ => false,
    }
}

fn logging_changed(a: &Config, b: &Config, key: &str) -> bool {
    match key {
        "logging_level" => a.logging.level != b.logging.level,
        "logging_redact" => a.logging.redact != b.logging.redact,
        _ => false,
    }
}
