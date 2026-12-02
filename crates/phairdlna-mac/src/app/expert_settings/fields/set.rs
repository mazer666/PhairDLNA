//! Typed writes and input parsers for expert configuration fields.
//!
//! What: parses and applies values from expert controls.
//! Why: invalid choices never enter the candidate configuration.
//! Example: `set_field(config, "transcode_enabled", "true")` validates a boolean.

use phairdlna_core::config::{Config, LogLevel, ScanSchedule, SymlinkPolicy};

pub(super) fn set_field(config: &mut Config, key: &str, value: &str) -> Result<(), ()> {
    match key.split('_').next().unwrap_or_default() {
        "server" => set_server_field(config, key, value),
        "transcode" => set_transcode_field(config, key, value),
        "network" => set_network_field(config, key, value),
        "library" => set_library_field(config, key, value),
        "limit" => set_limit_field(config, key, value),
        "security" => set_security_field(config, key, value),
        "logging" => set_logging_field(config, key, value),
        _ => Err(()),
    }
}

fn set_server_field(config: &mut Config, key: &str, value: &str) -> Result<(), ()> {
    match key {
        "server_ssdp_port" => config.server.ssdp_port = parse_number(value)?,
        "server_discovery_enabled" => config.server.discovery_enabled = parse_bool(value)?,
        "server_symlink_policy" => config.server.symlink_policy = parse_symlink(value)?,
        _ => return Err(()),
    }
    Ok(())
}

fn set_transcode_field(config: &mut Config, key: &str, value: &str) -> Result<(), ()> {
    match key {
        "transcode_enabled" => config.transcode.enabled = parse_bool(value)?,
        "transcode_target_audio_codec" => {
            config.transcode.target_audio_codec = Some(parse_codec(value)?)
        }
        "transcode_command" => config.transcode.command = optional_text(value),
        "transcode_max_process_duration_seconds" => {
            config.transcode.max_process_duration_seconds = parse_number(value)?
        }
        "transcode_remux_lg_webos" => config.transcode.remux_lg_webos = parse_bool(value)?,
        "transcode_remux_samsung_tizen" => {
            config.transcode.remux_samsung_tizen = parse_bool(value)?
        }
        "transcode_remux_sony_bravia" => config.transcode.remux_sony_bravia = parse_bool(value)?,
        "transcode_remux_panasonic_viera" => {
            config.transcode.remux_panasonic_viera = parse_bool(value)?
        }
        "transcode_remux_philips_tv" => config.transcode.remux_philips_tv = parse_bool(value)?,
        "transcode_remux_console_player" => {
            config.transcode.remux_console_player = parse_bool(value)?
        }
        _ => return Err(()),
    }
    Ok(())
}

fn set_network_field(config: &mut Config, key: &str, value: &str) -> Result<(), ()> {
    match key {
        "network_interfaces" => config.network.interfaces = parse_list(value),
        "network_allow_non_local" => config.network.allow_non_local_addresses = parse_bool(value)?,
        _ => return Err(()),
    }
    Ok(())
}

fn set_library_field(config: &mut Config, key: &str, value: &str) -> Result<(), ()> {
    match key {
        "library_extract_artwork" => config.library.extract_artwork = parse_bool(value)?,
        "library_cache_directory" => config.library.cache_directory = optional_text(value),
        "library_database_path" => config.library.database_path = optional_text(value),
        "library_scan_schedule" => config.library.scan_schedule = parse_schedule(value)?,
        _ => return Err(()),
    }
    Ok(())
}

fn set_limit_field(config: &mut Config, key: &str, value: &str) -> Result<(), ()> {
    match key {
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
        _ => return Err(()),
    }
    Ok(())
}

fn set_security_field(config: &mut Config, key: &str, value: &str) -> Result<(), ()> {
    match key {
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
        _ => return Err(()),
    }
    Ok(())
}

fn set_logging_field(config: &mut Config, key: &str, value: &str) -> Result<(), ()> {
    match key {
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

fn parse_codec(value: &str) -> Result<String, ()> {
    match value.trim() {
        "ac3" | "aac" | "mp3" => Ok(value.trim().to_owned()),
        _ => Err(()),
    }
}
