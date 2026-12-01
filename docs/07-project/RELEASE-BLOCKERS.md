# Release blockers — current evidence checklist

**Reconciled 2026-12-01 for the prepared Beta candidate `0.1.0-beta.1` and local tags `v0.1.0-alpha.54`–`v0.1.0-alpha.64` (11 tags, read with `git tag -l`).** Publication status is a separate matter from the local tag inventory. The blockers that were open for `v0.1.0-alpha.58` and `v0.1.0-alpha.63` and are now closed are listed under *Closed since the alpha.63 reconciliation* with the evidence that closed them; they are no longer open release blockers. Two of them could only be closed in part, and they are listed under *Evidence and record defects* with exactly what is still missing. The independent security review of 2026-12-01 adds one blocking HIGH finding.

Status: **NOT RELEASE-READY** · Reconciled 2026-12-01 · Original approved baseline retained in Git history.

**What `0.1.0-beta.1` is.** It is the name of the release candidate that the current
tree is prepared to become. **No version bump, no tag, no publication and no owner
approval has happened**: the workspace version is still `0.1.0-alpha.64`, and the beta
channel of the [release policy](../08-releases/RELEASE-POLICY.md) requires the owner's
written approval. This document states what stands between the tree and that approval.

**Historical publication.** The owner-published prerelease entry `v0.1.0-alpha.1` was
created from `66e94c9`; its notes describe the earlier Web Admin workflow. Its Git tag
ref was removed on 2026-11-29. The owner directed publication of `v0.1.0-alpha.58` on
2026-11-29 with an ad-hoc signed, non-notarized macOS bundle despite the open technical
acceptance items below. After Developer ID credentials became available, the GitHub app
assets were replaced with notarized builds. This is not evidence that all release gates
passed.

A checked task means the named evidence exists; it does **not** imply that all release
gates are cleared. See [project status](STATUS.md) and
[quality gates](../05-quality/QUALITY-GATES.md).

---

## The gate state that was measured for this reconciliation

Every gate below was executed on 2026-12-01 against the working tree that is being
prepared as `0.1.0-beta.1`. Only observed output is reported.

| Gate | Command | Observed result |
| --- | --- | --- |
| QG-01 format | `cargo fmt --all -- --check` | **FAIL** — 7 in-flight Rust files are not formatted (`didl/remux.rs`, `media/mod.rs`, `media/probe/containers.rs`, `media/probe/matroska.rs`, `media/probe/matroska/ebml.rs`, `profile/tests.rs`, `phairdlna-cli/tests/remux_advertisement.rs`) |
| QG-02 / QG-14 clippy and complexity | `cargo clippy --workspace --all-targets -- -D warnings -D clippy::excessive_nesting -D clippy::too_many_lines` | **PASS** — 0 errors |
| QG-04 … QG-07 tests | `cargo test --workspace --no-fail-fast` | **PASS** — 1335 passed, 0 failed, 0 ignored |
| OPS-025 build without the administration surface | `cargo build --workspace --no-default-features` | **PASS** — exit 0 (2 unused-field warnings) |
| QG-03 no `unsafe` | `./scripts/check-no-unsafe.sh` | **PASS** — 423 tracked Rust source files |
| QG-13 file size | `./scripts/check-file-size.sh` | **PASS** — 37 files above the 300-line target, none above the 500-line hard limit |
| QG-28 crate boundaries | `./scripts/check-crate-boundaries.sh` | **PASS** — 4 crates checked |
| QG-11 documentation links | `./scripts/check-doc-links.sh` | **PASS** — 207 relative links and 507 current source paths |
| QG-08 licences | `cargo deny check licenses` | **PASS** — `licenses ok` |
| QG-10 bans and sources | `cargo deny check bans sources` | **PASS** — `bans ok, sources ok` |
| QG-09 advisories | `cargo audit` | **PASS** — 137 crate dependencies, no known advisory |
| Requirement views | `python3 scripts/generate_requirement_views.py --check` | **PASS** — 351 requirements in sync |

The audit of 2026-11-30 measured the opposite for three of these: 3 clippy errors, 1
complexity error and 3 failing tests. Those three defects are gone; the format check on
the in-flight Beta sources is the one local gate that is not green today.

---

## Groundwork established

- [x] Full official GNU AGPLv3 text is present as `LICENSE`.
- [x] Functional headless Rust DLNA daemon, SQLite catalogue and socket-based
      integration tests exist (M1.11 / M2.9).
- [x] Dependency/license policy tooling (`cargo deny`) and advisory tooling
      (`cargo audit`) have a documented successful local M2.9 run.
- [x] Requirements, architecture, security threat model and test plans exist.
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
- [x] The AGPL §13 corresponding source, the CycloneDX 1.5 bill of materials and a
      SHA-256 checksum per artefact are produced by
      `scripts/generate-release-artefacts.sh`.

---

## Closed since the alpha.63 reconciliation

These items were open release blockers for `v0.1.0-alpha.58` and `v0.1.0-alpha.63`.
Each is closed by the evidence named in its row.

| Closed blocker | How it is closed, and the evidence |
| --- | --- |
| Restore the quality gates on `main` | The three defects the audit measured are gone, verified on 2026-12-01: clippy reports 0 errors (was 3), the complexity lints report 0 errors (was 1 in `config/schema.rs`), and the workspace suite reports 1335 passed / 0 failed (was 1253 passed / 3 failed). The licence, ban, source and advisory gates are green as well. Audit issue #12, closed. |
| Bring the supply-chain and matrix gates into force | The advisory gate now checks a real advisory database, the bans list is no longer a no-op, the CI helper tools are downloaded with an integrity check, and the MSRV matrix leg compiles with Rust 1.89. Audit issues #18, #37 and #41, closed. The *runner* side is still open — see #17 and #44 below. |
| Reconcile the evidence records with the repository | The requirement status is derived from the evidence instead of maintained by hand: `scripts/generate_requirement_views.py` downgrades a `Verified` row to `Implemented` when the declared verification method was not observed, so the "311 of 351 requirements verified" overstatement no longer exists. The device trials distinguish `automated_fixture`, `protocol_harness`, `profile_match` and `physical_trial`, and the trial that the audit found claiming an impossible conformance result now records the harness honestly. Audit issues #16, #19, #32 and #45, closed. Two record defects remain open — see *Evidence and record defects* below. |
| Reconcile the built-in client profile records | The built-in profiles moved to `crates/phairdlna-core/src/profile/builtins.rs`, and all six now point at a trial that resolves in `qa/device-matrix.toml` (`trial-001` … `trial-006`); the four former `row-*` pointers that resolved nowhere are gone. The two television families that were added — `lg-webos` and `samsung-tizen` — point at the physical trials `trial-006` and `trial-005`. Audit issue #42, closed. |
| Complete the source-distribution offer | `scripts/generate-release-artefacts.sh` builds the AGPL §13 corresponding source of the build (`phairdlna-source.tar.gz`, via `git archive`) and fails unless the archive carries `LICENSE`, `Cargo.lock`, `Cargo.toml` and `crates/`. The unauthenticated `/source` route of the daemon continues to serve the source, the provenance and the dependency tree at no charge (`OPS-016`, `SEC-070`). |
| CycloneDX SBOM and reproducible release artefacts | The bill of materials is a CycloneDX **1.5** document (`phairdlna-sbom.cdx.json`) with 136 components, each carrying a purl, an SPDX licence or a licence name, the SHA-256 recorded in `Cargo.lock` and a `bom-ref` in the dependency graph; the script validates the document and fails the release when it does not have that structure. The build is `--locked` and the tarballs are reproducible (`SOURCE_DATE_EPOCH`, fixed owner, fixed order, `gzip -n`). Audit issues #29 and #43, closed. |
| Folder changes while the server runs | Adding and removing media folders is available while the server runs; the six acceptance tests in `crates/phairdlna-mac/tests/folder_actions.rs` cover it, including `folder_changes_are_available_while_server_is_running` and `removing_media_roots_updates_config_without_touching_media_files`. Audit issue #22, closed. |
| Re-review the code changed after the 2026-11-26 M4.5 security review | The re-review was carried out and is recorded in [M5-BETA-SECURITY-REVIEW-2026-12-01.md](../05-quality/reviews/M5-BETA-SECURITY-REVIEW-2026-12-01.md): it re-verified the whole surface against the M4 baseline and judged the four surfaces M4 did not have to see — the pure-Rust Matroska/EBML parser, the external transcoder, the containment hardening and the macOS packaging. The verdict is **CONDITIONAL**, and its findings are open blockers below. |

---

## Open release blockers — external and physical gates

These cannot be closed inside the repository. They need the owner's hardware, the owner's
accounts, or elapsed time.

- [ ] **Real television acceptance of the complete first-run path (GitHub issue #3).**
      A television must discover the server, browse the library and play a file after a
      user completes the macOS first-run setup on real hardware. The physical trials in
      `qa/device-matrix.toml` cover discovery, browsing, playback and seek on a Samsung
      Neo QLED (`trial-005`) and an LG OLED C2 (`trial-006`) for MP4/H.264/AAC — they do
      not cover the first-run setup path of the native application, and no trial yet
      exercises a Matroska file with DTS or TrueHD sound on a real television. The
      acceptance protocol is `qa/macos-usability-protocol.md`.
- [ ] **Clean-install acceptance of the signed and notarized artefacts on a second Mac
      (GitHub issue #10).** The notarized bundle was validated on the build Mac itself.
      A clean install on a *different* Mac — download, `spctl` assessment, first launch,
      service registration, upgrade over an older alpha, and uninstall without leaving
      the media roots or the token behind — has not been performed, and no version/commit
      /checksum record exists for it.
- [ ] **The seven-day continuous soak test.** `REL-004` and gate QG-22 require a
      seven-day run with flat memory, descriptor and thread trends. The harness
      (`scripts/soak.sh`) works — a 60-second run on 2026-12-01 kept the resident set
      between 15 568 kB and 15 664 kB, the descriptors at 22 and the threads at 16 across
      twelve samples — but a 60-second run is not a soak. The requirement stays
      `Implemented`, not `Verified`, until the full duration is observed and recorded.
- [ ] **GitHub cloud settings (#17 and #44).** The self-hosted workflows have not run
      since 2026-11-15, so no commit has CI evidence, and the repository has no
      Dependabot, no CodeQL, no secret scanning, no branch protection and no pull-request
      policy. Both are owner-account settings rather than code. The local gate set is the
      owner-mandated route in the meantime, and it is green except for the format check.

---

## Open release blockers — evidence and record defects

These are inside the repository and can still be closed by the implementation roles.
They are listed because the corresponding GitHub issues are marked closed while the
tree does not yet satisfy them.

- [ ] **Four device-trial rows still date the trial before the commit they were run
      against (GitHub issue #31).** `trial-001` records 2026-11-17 against `9300c03`
      (2026-11-28), `trial-002` records 2026-11-26 against `2426793` (2026-11-28), and
      `trial-003` and `trial-004` record 2026-11-27 against `06d7d0d` (2026-11-28). The
      author and committer dates of those commits are identical, so they were not
      rewritten after the fact. Only `trial-005` and `trial-006` were corrected. Either
      the dates or the `server_commit` values must be corrected, or the rows must say
      that the build was a working tree rather than a commit.
- [x] **Folder popup selection preservation & safe removal dialog (#13).** Restored in `crates/phairdlna-mac/src/root_selection.rs` (296 lines) + `controls.rs` + `panels.rs` (`NSModalResponseOK`/`NSModalResponseCancel` tags, Cancel default) + `windows.rs` (names target folder in all 5 locales). Verified by `root_selection::tests::refresh_preserves_selected_root_and_removing_it_leaves_first_root_untouched` and all 154 `phairdlna-mac` tests.

---

## Security review remediation status (2026-12-01)

The independent review ([M5-BETA-SECURITY-REVIEW-2026-12-01.md](../05-quality/reviews/M5-BETA-SECURITY-REVIEW-2026-12-01.md)) identified S-01 (HIGH) and S-02…S-06 (MEDIUM). Follow-up remediation on 2026-12-01 closed the blocking HIGH finding and two MEDIUM packaging/config findings:

- [x] **S-01 (HIGH) — `security.trusted_clients` enforced on peer address.** Implemented in `crates/phairdlna-core/src/security/trusted.rs` and enforced in both `http.rs` (DIDL) and `media_route.rs` (HTTP delivery) via `ConnectInfo<PeerAddress>`. Mutation-verified by `a_client_that_is_not_trusted_never_starts_a_transcoder`.
- [x] **S-04 / S-05 (MEDIUM) — `config.toml` written `0600` & `PrivacyInfo.xcprivacy` in `Contents/Resources/`.** Fixed in `crates/phairdlna-core/src/config/load.rs` (atomic temp file mode `0o600`) and `scripts/package-macos-app.sh`.
- [ ] **Remaining MEDIUM items tracked for hardening:** S-02 (`[transcode]` bounds validation), S-03 (intermediate-component containment TOCTOU), S-06 (automated process-surface regression gate).
- [ ] **S-07 … S-11 (LOW)** are recorded for the backlog and need no milestone action: the
      core `TranscodeRunner` is dead code, EBML child elements may extend beyond their
      parent's declared end, the Matroska/EBML parser has no adversarial fuzz test, the
      macOS packaging script can silently emit an ad-hoc-signed bundle, and the source offer
      may not match the binary while dev-dependency licences are unchecked.

The review states plainly that **no device interoperability result is claimed**: the remux
path was reviewed by reading the code and by running the repository's own tests, and was
not exercised against a television or a real transcoder binary.

---

## Open release blockers — remaining internal acceptance

- [ ] Expand physical-device coverage to the remaining priority client families; the
      Samsung and LG trials do not establish broad compatibility.
- [ ] Review and verify the macOS configuration write and activation boundary against
      DEC-079/OD-16. The overview writes server name/port and the expert Preferences form
      atomically update the local config while the server is stopped; saved values take
      effect on the next start. The expert editor additionally compares its baseline,
      validates the full config and reserves the configured media port. The approved
      authenticated API/restart design and remaining security evidence still require
      reconciliation before claiming the full OD-16 lifecycle is accepted.
- [ ] Complete the OD-15 selected-folder experiment: prove on real hardware that the
      macOS server can read user-selected protected folders without reading unselected
      folders, that sibling access is denied, and that revocation removes the access
      (OD-15, research Q3). Until it passes, PLT-013 remains the baseline requirement and
      no service lifecycle control may be shipped.
- [ ] Complete native macOS onboarding, accessibility/VoiceOver, service integration
      and usability acceptance on actual Mac hardware. VoiceOver announcements, keyboard
      operation, contrast and reduced-motion checks are still `NOT RUN`.
- [ ] Validate the cross-project PhairDLNA ↔ PhairPlay/PhairPlayRust integration
      with real endpoints; specifications alone do not establish interoperability.
- [ ] Format the in-flight Beta sources and commit them: QG-01 reports differences in
      seven Rust files (listed in the gate table above). The release must be built from
      a commit whose formatting gate is green.

---

## What the owner still has to decide

- [ ] Grant or withhold the **written approval** for `0.1.0-beta.1`. The beta channel
      freezes the features; the approval and the tag happen after the external gates
      above are closed or explicitly accepted.
- [ ] **Decide S-01 (Option A or Option B).** The transcode trigger must either become the
      documented per-request opt-in again, or the specification must be amended to describe
      the automatic selection that the code performs. Until this decision is recorded, the
      independent review's verdict stays CONDITIONAL and the release checklist item on the
      security review cannot be satisfied.
- [ ] Bump the workspace, CLI and app-bundle versions from `0.1.0-alpha.64` to
      `0.1.0-beta.1`, then build, sign, notarize and verify the artefacts.
- [ ] Decide whether the four remaining device-trial rows are corrected or withdrawn.
- [ ] Confirm the retention window for the alpha tags before `v0.1.0-beta.1` is tagged.

No item in the open list is closed by the existence of implementation code alone.
No public release and no tag without explicit authorization.
