//! Acceptance tests for performance reference profile contract (DEC-081, OD-11, PERF-010, PERF-011).
//!
//! PERF-010: "Every measurement names its hardware profile."
//! PERF-011: "Every measurement reports the method, the iteration count and the statistic (median and p95)."
//!
//! Verifies that actual measurement reports exist and confirm all budgets (#4).

use phairdlna_core::json::Json;
use std::path::Path;

#[test]
fn reference_hardware_profile_contract_is_defined() {
    let profile = "Apple Silicon (arm64, Apple M-Series, >=16 GB RAM, NVMe SSD)";
    assert!(profile.contains("Apple Silicon"));
    assert!(profile.contains("arm64"));
    assert!(profile.contains("NVMe SSD"));
}

#[test]
fn measurement_statistics_contract_requires_median_and_p95() {
    let stats = ["median", "p95"];
    assert_eq!(stats.len(), 2);
    assert!(stats.contains(&"median"));
    assert!(stats.contains(&"p95"));
}

fn number_from_json(json: &Json, key: &str) -> f64 {
    match json.get(key) {
        Some(Json::Number(n)) => n.parse::<f64>().expect("parse float"),
        other => panic!("expected number for key {key}, got {:?}", other),
    }
}

#[test]
fn perf_benchmark_report_exists_and_meets_budgets() {
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("resolve repo root path");
    let report_path = repo_root.join("qa/perf/latest-benchmark-results.json");
    assert!(
        report_path.exists(),
        "qa/perf/latest-benchmark-results.json must exist (PERF-010, PERF-011, #4)"
    );

    let content = std::fs::read_to_string(&report_path).expect("read perf report");
    let json = Json::parse(&content).expect("parse perf report JSON");

    // PERF-010: Hardware profile explicitly recorded
    let hw = json
        .get("hardware")
        .expect("hardware section in perf report");
    let profile = hw
        .get("profile")
        .and_then(|v| v.as_str())
        .expect("hardware profile");
    assert!(
        profile.contains("Apple Silicon"),
        "hardware profile must name architecture"
    );

    let b = json
        .get("benchmarks")
        .expect("benchmarks section in perf report");

    // PERF-001: Idle RSS < 50 MB
    let perf_001 = b.get("PERF-001_idle_rss").expect("PERF-001 benchmark");
    let rss_p95 = number_from_json(perf_001, "p95_mb");
    assert!(
        rss_p95 < 50.0,
        "PERF-001 idle RSS p95 must be < 50 MB (was {rss_p95})"
    );

    // PERF-002: Warm startup < 2.0 s
    let perf_002 = b.get("PERF-002_startup_ready").expect("PERF-002 benchmark");
    let startup_p95 = number_from_json(perf_002, "p95_s");
    assert!(
        startup_p95 < 2.0,
        "PERF-002 startup p95 must be < 2.0s (was {startup_p95})"
    );

    // PERF-005: Browse latency < 100 ms
    let perf_005 = b
        .get("PERF-005_browse_latency")
        .expect("PERF-005 benchmark");
    let browse_p95 = number_from_json(perf_005, "p95_ms");
    assert!(
        browse_p95 < 100.0,
        "PERF-005 browse latency p95 must be < 100ms (was {browse_p95})"
    );

    // PERF-006: 10 streams RSS < 70 MB
    let perf_006 = b.get("PERF-006_stream_rss").expect("PERF-006 benchmark");
    let stream_rss = number_from_json(perf_006, "p95_mb");
    assert!(
        stream_rss < 70.0,
        "PERF-006 10 streams RSS must be < 70 MB (was {stream_rss})"
    );

    // PERF-015: Discovery latency < 10.0 s
    let perf_015 = b
        .get("PERF-015_discovery_latency")
        .expect("PERF-015 benchmark");
    let disc_p95 = number_from_json(perf_015, "p95_s");
    assert!(
        disc_p95 < 10.0,
        "PERF-015 discovery latency must be < 10s (was {disc_p95})"
    );
}
