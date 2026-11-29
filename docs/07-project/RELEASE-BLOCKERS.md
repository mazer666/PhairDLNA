# Release blockers — current evidence checklist

Status: **NOT RELEASE-READY** · Reconciled 2026-11-29 · Original approved baseline retained in Git history.

**Historical publication:** the owner-published prerelease entry `v0.1.0-alpha.1` was
created from `66e94c9`; its notes describe the earlier Web Admin workflow. Its Git tag
ref was removed on 2026-11-29. The owner directed publication of `v0.1.0-alpha.58` on
2026-11-29 with an ad-hoc signed, non-notarized macOS bundle despite the open technical
acceptance items below. After Developer ID credentials became available, the GitHub app
assets were replaced with notarized builds; the alpha's other technical acceptance gates
remain open. This is not evidence that all release gates passed.

This document distinguishes completed groundwork from remaining release acceptance.
A checked task means the named evidence exists; it does **not** imply that all
release gates are cleared. See [project status](STATUS.md) and
[quality gates](../05-quality/QUALITY-GATES.md).

## Groundwork established

- [x] Full official GNU AGPLv3 text is present as `LICENSE`.
- [x] Functional headless Rust DLNA daemon, SQLite catalogue and socket-based
      integration tests exist (M1.11 / M2.9).
- [x] Dependency/license policy tooling (`cargo deny`) and advisory tooling
      (`cargo audit`) have a documented successful local M2.9 run.
- [x] Requirements, architecture, security threat model and test plans exist.
- [x] Earlier manually triggered CI runs completed successfully (not on latest HEAD).
- [x] Native macOS app with main window, Dock presence and menu-bar status item,
      optional authenticated loopback API, CLI setup and diagnostics exist at code
      level. The browser UI was removed by DEC-075; full native app flows and
      real-Mac UX acceptance remain open (DEC-076).
- [x] Native Apple Silicon support verified on host (`PLT-004`) without Rosetta translation.
- [x] Universal binary packaging script (`PLT-014`) created, combining arm64 and x86_64 into macOS application bundle.
- [x] Interoperability evidence includes the automated VLC fixture and physical Samsung
      Neo QLED and LG OLED trials (discovery, browse, playback and seek); see
      `qa/device-matrix.toml`. Coverage of the remaining priority client families remains
      open.
- [x] Selected performance measurements recorded on documented Apple Silicon hardware;
      see `qa/perf/PERFORMANCE-REPORT.md`. These do not substitute for the seven-day soak.

## Open release blockers

- [x] Re-run the **complete local quality/security gate set** against the latest app-first
      source and requirement baseline with `scripts/local-ci.sh` (2026-11-29); result:
      **PASS**. This closes the rerun item only. Physical-device, fuzz, soak, service-boundary,
      installation and manual macOS acceptance remain separate open blockers below.
- [ ] Complete the source-distribution offer and review notices/provenance,
      third-party license obligations and final dependency set.
- [x] Make a **Developer ID Application** identity and notarization credentials available
      to the release environment, then build, sign, notarize and verify the macOS app
      under DEC-083 (2026-11-29). `security find-identity` reports
      `Developer ID Application: Volker Kowarsch (55R92LU54X)`. The `PhairDLNA` notary
      profile accepted submission `f23fc06b-a798-4580-8915-e95ca328d743`; Apple returned
      `Accepted`. The stapled universal app passed `xcrun stapler validate`, strict
      `codesign --verify`, and `spctl --assess` (`accepted`, `Notarized Developer ID`).
      Notarized DMG/ZIP and updated checksums are published on the alpha.58 release.
      This closes the signing/notarization setup and packaging item, not the other open
      macOS acceptance requirements.
- [ ] Expand physical-device coverage to the remaining priority client families; the
      Samsung and LG trials do not establish broad compatibility.
- [ ] Reconcile the four built-in client profile records in `crates/phairdlna-core/src/profile.rs`
      with the current `trial-*` evidence IDs, or remove unsupported records. Their
      present `row-*` pointers do not resolve in `qa/device-matrix.toml`.
- [ ] Review and verify the macOS configuration write and activation boundary against
      DEC-079/OD-16. The overview writes server name/port and the expert Preferences form
      atomically update the local config while the server is stopped; saved values take
      effect on the next start. The expert editor additionally compares its baseline,
      validates the full config and reserves the configured media port. The approved
      authenticated API/restart design and remaining security evidence still require
      reconciliation before claiming the full OD-16 lifecycle is accepted.
- [ ] Re-review code changed after the 2026-11-26 M4.5 security review, complete the
      OD-15 selected-folder/sibling-denial/revocation experiment, and resolve any remaining
      parser isolation and network/resource risks. The existing review and automated
      negative/fuzz coverage are evidence, not a review of later changes or the service
      access model.
- [ ] Prove that the macOS server can read user-selected protected folders without
      reading unselected folders, and that revocation removes access (OD-15, research Q3).
- [x] Record selected performance measurements on documented reference hardware
      (`qa/perf/PERFORMANCE-REPORT.md`).
- [ ] Run and record the required seven-day soak/recovery test; the harness alone does not
      satisfy this item.
- [ ] Complete native macOS onboarding, accessibility/VoiceOver, service integration
      and usability acceptance on actual Mac hardware.
- [ ] Validate the cross-project PhairDLNA ↔ PhairPlay/PhairPlayRust integration
      with real endpoints; specifications alone do not establish interoperability.
- [ ] Verify macOS and other supported platform builds, install/upgrade/uninstall,
      recovery paths and final packaging; record version/commit/checksums.
- [x] Obtain explicit owner authorization for the requested next publication (2026-11-29).
- [x] Align package and app bundle versions to `0.1.0-alpha.58` for the owner-directed tag.
      This does not close any of the remaining technical acceptance items.

No item in the open list is closed by the existence of implementation code alone.
No public release or tag without explicit authorization.
