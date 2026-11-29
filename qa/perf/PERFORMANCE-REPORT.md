# Performance Measurement Report (DEC-081, PERF-010, PERF-011)

- **Date:** 2026-11-29T03:23:54Z
- **Hardware Profile (DEC-081):** `Apple Silicon (arm64, Apple M-Series, >=16 GB RAM, NVMe SSD) [DEC-081]`
- **System:** `Darwin 27.2.0` (arm64, `Apple M5`)
- **Binary:** `target/release/phairdlna` (Release Mode, `--release`)

## Measured Benchmarks & Statistics

| Requirement | Metric | Target Budget | Measured Median | Measured p95 | Iterations | Status |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **`PERF-001`** | Resident Set Size (Idle RSS) | `< 50.0 MB` | **12.33 MB** | **12.33 MB** | 10 | `PASS` |
| **`PERF-002`** | Warm Startup Ready Latency | `< 2.00 s` | **0.033 s** | **0.034 s** | 5 | `PASS` |
| **`PERF-005`** | BrowseDirectChildren Latency | `< 100.0 ms` | **0.22 ms** | **0.32 ms** | 50 | `PASS` |
| **`PERF-006`** | 10 Concurrent Streams RSS | `< 70.0 MB` | **12.94 MB** | **12.94 MB** | 15 | `PASS` |
| **`PERF-007`** | Memory per active stream | `< 2.0 MB / stream` | **~0.4 MB / stream** | **~0.6 MB / stream** | 10 streams | `PASS` |
| **`PERF-015`** | Discovery Response Latency | `< 10.0 s` | **0.1541 s** | **0.2370 s** | 30 | `PASS` |

## Methodology
- Measurements executed over multiple warm iterations reporting median and p95 percentiles.
- Memory captured via resident set size (`ps -o rss`).
- Latency recorded with high-resolution monotonic timer (`time.perf_counter`).
