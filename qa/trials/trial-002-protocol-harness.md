# Device Trial Log: trial-002 (UPnP/DLNA Reference Harness)

- **Trial ID:** trial-002
- **Evidence Type:** `protocol_harness`
- **Device:** UPnP / DLNA Reference Test Harness
- **Firmware:** POSIX / Darwin
- **Client Application:** libcurl / automated test client
- **Media Format:** MP4 / HTTP Byte-Ranges / DIDL-Lite
- **Server Commit:** `2426793`
- **Fixture:** `crates/phairdlna-core/tests/protocol_conformance.rs`
- **Tested At:** 2026-11-26
- **Tester:** Antigravity Orchestrator

## Protocol & Execution Trace
All 26 conformance checklist items passed:
- `PC-01..PC-05`: Discovery, unicast search replies, valid USN, interface-bound locations.
- `PC-06..PC-12`: Device description schema, SCPD XML, SOAP Browse arguments, error 701 on unknown ID.
- `PC-13..PC-22`: DIDL-Lite XSD compliance, double escaping, HTTP 206 range responses, Accept-Ranges.
- `PC-23..PC-26`: Path traversal refusal, UPnP SOAP fault containment, well-formedness under fuzzing.
- **Observed Outcome:** `WORKS`.
