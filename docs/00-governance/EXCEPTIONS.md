# Approved exceptions
Status: **Approved (v1.0 baseline, 2026-11-14)** · Owner role: Lead / Architect · Version/date: 1.0 / 2026-11-15

Two exceptions are approved and live. The `unsafe` gate (QG-03) fails without them, and
`scripts/check-no-unsafe.sh` requires each entry here.

| ID | Rule | Affected paths | Reason | Risk | Alternatives | Approver | Review date | Revisit condition |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `EXC-001` | No `unsafe` outside a documented ADR (`SUP-008`, QG-03) | `crates/phairdlna-mac/src/platform/bridge.rs`, `crates/phairdlna-mac/src/platform/bridge/menu_items.rs` | The AppKit bridge of the menu-bar application needs the Objective-C runtime; the safety argument is recorded in [ADR-0013](../02-architecture/adr/ADR-0013-appkit-bridge-of-the-menu-bar-application.md). Each `unsafe` block carries a local `// SAFETY:` note. | A defect in the bridge can corrupt memory in the application process. The bridge touches no media path, no network and no credential. | A pure-Rust AppKit binding does not exist; the alternative is a separate Objective-C helper target, which raises the boundary count. | Lead / Architect | 2026-11-30 | Revisit when ADR-0013 is superseded, when the bridge gains a new `unsafe` block, or at the M5 review. |

Record each exception with ID, rule, affected paths, reason, risk, alternatives, approver, review date and expiration/revisit condition.
