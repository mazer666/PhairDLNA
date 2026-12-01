//! The diagnostics answer and its private fields.
//!
//! What: serializes diagnostics while redacting sensitive values.
//! Why: scanner paths and peer supplied strings must not escape the admin surface.
//! Example: `json_of_diagnostics` keeps warning meaning while hiding filenames.

use phairdlna_core::security::Redactor;

use super::status;
use crate::backend::Diagnostics;
use crate::json::Json;

/// The network and recovery fields of the diagnostics (LIFE-009).
fn diagnostics_network_fields(d: &Diagnostics, redactor: &Redactor) -> Vec<(String, Json)> {
    vec![
        (
            "effective_interface".to_owned(),
            d.effective_interface
                .as_ref()
                .map(|i| Json::text(i.clone()))
                .unwrap_or(Json::Null),
        ),
        (
            "effective_address".to_owned(),
            d.effective_address
                .as_ref()
                .map(|a| Json::text(redactor.value(a)))
                .unwrap_or(Json::Null),
        ),
        (
            "listener_state".to_owned(),
            d.listener_state
                .as_ref()
                .map(|s| Json::text(s.clone()))
                .unwrap_or(Json::Null),
        ),
        (
            "last_recovery_event".to_owned(),
            d.last_recovery_event
                .as_ref()
                .map(|e| Json::text(redactor.value(e)))
                .unwrap_or(Json::Null),
        ),
    ]
}

/// The diagnostics of the server, as JSON.
pub(super) fn json_of_diagnostics(diagnostics: &Diagnostics, redactor: &Redactor) -> Json {
    let mut fields = core_diagnostics_fields(diagnostics, redactor);
    let warnings = diagnostics
        .warnings
        .iter()
        .map(|warning| Json::text(redactor.value(warning)))
        .collect();
    fields.push(("warnings".to_owned(), Json::list(warnings)));
    fields.push((
        "resources".to_owned(),
        diagnostics
            .resources
            .as_ref()
            .map(|res| Json::text(res.clone()))
            .unwrap_or(Json::Null),
    ));
    fields.push((
        "timeline".to_owned(),
        diagnostics
            .timeline
            .as_ref()
            .map(|tl| Json::text(tl.clone()))
            .unwrap_or(Json::Null),
    ));
    fields.push((
        "last_scan".to_owned(),
        diagnostics
            .last_scan
            .as_ref()
            .map(|s| Json::text(s.clone()))
            .unwrap_or(Json::Null),
    ));
    fields.extend(diagnostics_network_fields(diagnostics, redactor));
    Json::map(fields)
}

/// The core status fields of the diagnostics.
fn core_diagnostics_fields(d: &Diagnostics, redactor: &Redactor) -> Vec<(String, Json)> {
    vec![
        ("version".to_owned(), Json::text(d.version.clone())),
        (
            "source_revision".to_owned(),
            Json::text(d.source_revision.clone()),
        ),
        ("uptime_seconds".to_owned(), Json::uint(d.uptime_seconds)),
        (
            "catalogue_objects".to_owned(),
            Json::uint(d.catalogue_objects as u64),
        ),
        (
            "resident_bytes".to_owned(),
            Json::maybe_uint(d.resident_bytes),
        ),
        (
            "system_update_id".to_owned(),
            Json::uint(u64::from(d.system_update_id)),
        ),
        (
            "roots".to_owned(),
            status::json_of_roots(&d.roots, redactor),
        ),
        (
            "transfers".to_owned(),
            Json::list(
                d.transfers
                    .iter()
                    .map(|transfer| json_of_transfer(transfer, redactor))
                    .collect(),
            ),
        ),
        ("records".to_owned(), json_of_records(&d.records, redactor)),
    ]
}

/// The records of the log, as JSON.
fn json_of_records(records: &[crate::backend::LogRecord], redactor: &Redactor) -> Json {
    Json::list(
        records
            .iter()
            .map(|record| json_of_record(record, redactor))
            .collect(),
    )
}

/// One stream that is running, as JSON.
fn json_of_transfer(transfer: &crate::backend::TransferInfo, redactor: &Redactor) -> Json {
    Json::map(vec![
        (
            "client".to_owned(),
            Json::text(safe_client(&transfer.client)),
        ),
        (
            "address".to_owned(),
            Json::text(redactor.value(&transfer.address)),
        ),
        (
            "title".to_owned(),
            Json::text(redactor.value(&transfer.title)),
        ),
        (
            "running_seconds".to_owned(),
            Json::uint(transfer.running_seconds),
        ),
    ])
}

/// Bounds and strips control characters from the client supplied by a peer.
fn safe_client(client: &str) -> String {
    client
        .chars()
        .filter(|character| !character.is_control())
        .take(128)
        .collect()
}

/// One record of the log, as JSON.
fn json_of_record(record: &crate::backend::LogRecord, redactor: &Redactor) -> Json {
    Json::map(vec![
        ("time".to_owned(), Json::text(record.time.clone())),
        ("level".to_owned(), Json::text(record.level.clone())),
        ("component".to_owned(), Json::text(record.component.clone())),
        (
            "message".to_owned(),
            Json::text(redactor.value(&record.message)),
        ),
        (
            "fields".to_owned(),
            Json::map(
                record
                    .fields
                    .iter()
                    .map(|(name, value)| (name.clone(), Json::text(redactor.value(value))))
                    .collect(),
            ),
        ),
    ])
}
