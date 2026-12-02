//! Canonical string rendering for expert configuration fields.
//!
//! What: renders supported values for controls and baseline comparison.
//! Why: draft diffs compare exactly the values users see.
//! Example: a manual scan schedule renders as `manual_only`.

use phairdlna_core::config::{Config, LogLevel, ScanSchedule, SymlinkPolicy};

pub(super) fn field_value(config: &Config, key: &str) -> String {
    match key.split('_').next().unwrap_or_default() {
        "server" => server_value(config, key),
        "transcode" => transcode_value(config, key),
        "network" => network_value(config, key),
        "library" => library_value(config, key),
        "limit" => limit_value(config, key),
        "security" => security_value(config, key),
        "logging" => logging_value(config, key),
        _ => String::new(),
    }
}

fn server_value(config: &Config, key: &str) -> String {
    match key {
        "server_ssdp_port" => config.server.ssdp_port.to_string(),
        "server_discovery_enabled" => config.server.discovery_enabled.to_string(),
        "server_symlink_policy" => symlink_name(config.server.symlink_policy),
        _ => String::new(),
    }
}

fn transcode_value(config: &Config, key: &str) -> String {
    match key {
        "transcode_enabled" => config.transcode.enabled.to_string(),
        "transcode_target_audio_codec" => config
            .transcode
            .target_audio_codec
            .clone()
            .unwrap_or_else(|| "ac3".to_owned()),
        "transcode_command" => config.transcode.command.clone().unwrap_or_default(),
        "transcode_max_process_duration_seconds" => {
            config.transcode.max_process_duration_seconds.to_string()
        }
        "transcode_remux_lg_webos" => config.transcode.remux_lg_webos.to_string(),
        "transcode_remux_samsung_tizen" => config.transcode.remux_samsung_tizen.to_string(),
        "transcode_remux_sony_bravia" => config.transcode.remux_sony_bravia.to_string(),
        "transcode_remux_panasonic_viera" => config.transcode.remux_panasonic_viera.to_string(),
        "transcode_remux_philips_tv" => config.transcode.remux_philips_tv.to_string(),
        "transcode_remux_console_player" => config.transcode.remux_console_player.to_string(),
        _ => String::new(),
    }
}

fn network_value(config: &Config, key: &str) -> String {
    match key {
        "network_interfaces" => config.network.interfaces.join(", "),
        "network_allow_non_local" => config.network.allow_non_local_addresses.to_string(),
        _ => String::new(),
    }
}

fn library_value(config: &Config, key: &str) -> String {
    match key {
        "library_extract_artwork" => config.library.extract_artwork.to_string(),
        "library_cache_directory" => config.library.cache_directory.clone().unwrap_or_default(),
        "library_database_path" => config.library.database_path.clone().unwrap_or_default(),
        "library_scan_schedule" => match config.library.scan_schedule {
            ScanSchedule::Interval(seconds) => seconds.to_string(),
            ScanSchedule::ManualOnly => "manual_only".to_owned(),
        },
        _ => String::new(),
    }
}

fn limit_value(config: &Config, key: &str) -> String {
    match key {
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
        _ => String::new(),
    }
}

fn security_value(config: &Config, key: &str) -> String {
    match key {
        "security_allowed_clients" => config.security.allowed_clients.join(", "),
        "security_trusted_clients" => config.security.trusted_clients.join(", "),
        "security_admin_enabled" => config.security.admin_enabled.to_string(),
        "security_admin_token_file" => config.security.admin_token_file.clone(),
        "security_admin_port" => config.security.admin_port.to_string(),
        "security_admin_bind_addresses" => config.security.admin_bind_addresses.join(", "),
        "security_admin_non_loopback" => config.security.admin_allow_non_loopback.to_string(),
        "security_allowed_hosts" => config.security.allowed_host_names.join(", "),
        _ => String::new(),
    }
}

fn logging_value(config: &Config, key: &str) -> String {
    match key {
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
