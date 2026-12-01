# Changelog

All notable changes to PhairDLNA will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0-beta.1] - 2026-12-01

Owner-directed Beta 1 release candidate delivering real Smart TV DTS audio-remux
support, verified security hardening, standard CycloneDX 1.5 SBOM packaging, and
updated Apple Silicon performance/soak evidence:

### Added & Improved

- **Pure-Rust MKV Audio Codec Detection & Smart TV Profiles:**
  - Added bounded 1-MiB Matroska/EBML `Tracks -> TrackEntry -> CodecID` probing in
    `phairdlna-core/src/media/probe/matroska.rs` (`A_DTS*` → `"dts"`, `A_TRUEHD*` → `"truehd"`,
    `A_AC3`, `A_EAC3`, `A_AAC*`, `A_MPEG/L3`) persisted in SQLite index schema v3.
  - Added built-in `lg-webos` and `samsung-tizen` profiles with case-insensitive matching
    and unified `should_remux_item` policy across DIDL and HTTP delivery: DTS/TrueHD MKVs
    remux automatically when `[transcode] enabled = true`, while AAC/AC3/EAC3/MP3 MKVs stay
    on Direct Play with full byte-range seek.
- **Security Hardening & macOS Folder Selection Fix:**
  - Enforced `security.trusted_clients` on peer socket IP/CIDR for external transcoding
    (`crates/phairdlna-core/src/security/trusted.rs`), preventing untrusted LAN spoofing (S-01).
  - Enforced private `0600` file permissions when writing `config.toml` atomically on Unix (S-05)
    and placed `PrivacyInfo.xcprivacy` under `Contents/Resources/` (S-04).
  - Restored `root_selection.rs` picker preservation across 1-second refreshes and safe
    tag-based `NSModalResponseOK`/`NSModalResponseCancel` confirmation dialogs (#13).
- **Beta Release Artefacts, Benchmarks & Review:**
  - Upgraded `scripts/generate-release-artefacts.sh` to `--locked` builds, CycloneDX 1.5
    JSON SBOM, AGPL §13 `git archive` source offer, and verifiable `SHA256SUMS.txt`.
  - Refreshed Apple Silicon benchmarks (`0.027s` startup, `12.23 MB` idle RSS, `0.19 ms` browse)
    and recorded a flat 60s soak test plus independent security review
    (`docs/05-quality/reviews/M5-BETA-SECURITY-REVIEW-2026-12-01.md`).

## [0.1.0-alpha.64] - 2026-12-01

Owner-directed alpha publication completing the remaining technical, security,
supply-chain, and documentation audit findings:

### Changed & Improved

- **Server-Selected Transcoding & DIDL/HTTP Consistency (#26, #27):**
  Removed the untrusted client header as the remux trigger; live audio remuxing now requires
  server configuration, a matching client profile, and an eligible Matroska video item.
  DIDL `res@protocolInfo`, omitted `size`, and live-stream DLNA flags now match the actual
  HTTP remux response (`remux_advertisement.rs`).
- **Live Scan Progress & Cooperative Cancellation (#40):**
  Added cooperative `AtomicBool` scan cancellation in `phairdlna-core/src/catalogue/`,
  live `scanning` / `scanned_objects` reporting and `POST /api/catalogue/rescan/cancel` in
  `phairdlna-admin` / `phairdlna-cli`, and Cancel Scan UI + busy-worker feedback in
  `phairdlna-mac`.
- **Supply Chain, MSRV & Workflow Integrity (#18, #37, #41, #43):**
  Enforced `RUSTUP_TOOLCHAIN` verification and `--locked` builds in `ci-matrix.yml`,
  activated strict `advisories` and unused-license checks in `deny.toml`, pinned SHA-256
  digests for workflow helper downloads (with `runs-on: self-hosted`), and marked older
  alpha GitHub releases as prereleases.
- **Documentation & Traceability Reconciliation (#16, #19, #31, #32, #42, #45, #46):**
  Synchronized `WHERE_TO_CHANGE.md`, `SECURITY-MODEL.md`, `INTEROPERABILITY-MATRIX.md`,
  `DEPENDENCY-LICENSE-REVIEW.md`, `RELEASE-POLICY.md`, and `generate_requirement_views.py`
  with verified symbol checks.

## [0.1.0-alpha.63] - 2026-12-01

Owner-directed alpha hotfix correcting macOS window geometry and status notice clearing:

### Fixed

- **Main Window 3-Zone Geometry:**
  Hero and Shared Media Folders cards now span the full window width (`full_width`) instead of a single half-column, eliminating overlapping buttons and truncated labels, and stale connection error notices clear automatically when the server returns to `Running`.
- **Preferences Window Geometry & Scroll Framing:**
  Initialized explicit root frame dimensions (`808 × 554`) on all three tabs so the native tab bar, save button, and right-aligned controls stay inside the visible panel without clipping or overlap, and scrolled the Expert form cleanly to the top section on open.

## [0.1.0-alpha.62] - 2026-12-01

Owner-directed alpha publication delivering a complete macOS UX/UI overhaul (DEC-087)
and resolving core DLNA/UPnP protocol, security, and quality-gate audit issues.

### Changed & Improved

- **macOS 3-Zone Dashboard & Preferences Overhaul (DEC-087):**
  - Replaced the cluttered main-window layout with a clean 3-zone Dashboard (Hero Status Card
    with direct Settings button, Shared Media Folders card, and balanced Network & Activity
    cards) using `NSLineBreakMode::ByWordWrapping` throughout.
  - Eliminated nested scrolling in the Preferences window, added styled `NSBox` section cards
    with 2-column macOS form alignment, exposed `[transcode]` audio compatibility settings, and
    added a change-summary confirmation dialog before saving expert settings (#25).
  - Enabled adding and removing media folders while the server is running (#22), fixed
    selected-folder removal (#13), preserved true server lifecycle/error states (#23), removed
    blocking 1s main-thread port probes (#24), and added localized pluralization across all 5
    locales (#50).
  - Added `PhairDLNA.entitlements` and `PrivacyInfo.xcprivacy` to the macOS bundle (#39).
- **DLNA/UPnP Protocol & Media Improvements:**
  - Fixed `If-Range` evaluation with `ETag` and `Last-Modified` (#14), clamped `M-SEARCH`
    `MX > 5` to `5` (#20), unified `res@protocolInfo` and `contentFeatures.dlna.org` (#28),
    expanded the served-MIME registry (#34), and returned HTTP 500 for SOAP faults (#35).
  - Added MKV/WebM/MOV/AVI/MPEG-TS duration & bitrate probing (#15), stable name-based
    object identifiers with schema v2 index migration (#21), `BrowseMetadata` / `RequestedCount=0`
    / recursive `Search` (#33), and `sec:CaptionInfoEx`, `dc:date`, `presentationURL`, and
    120×120 PNG `iconList` (#51).
- **Security, CLI & Release Hygiene:**
  - Hardened symlink containment against TOCTOU (#48), redacted relative paths in admin
    diagnostics (#36), added whole-request read deadlines and SSDP per-source rate limiting
    (#47), protected external transcoding concurrency (#26), fixed CLI `--help`/`--version`
    (#49), restored all local quality gates (#12), and hardened release packaging (#29, #30).

### Documentation

- **Full project audit of 2026-11-30.** A read-only audit of the whole repository at
  `cda509d` produced 43 findings across functionality, usability, visual design,
  security, continuous integration, release hygiene and documentation. The report is
  `docs/05-quality/reviews/AUDIT-2026-11-30.md`; every finding is filed as a GitHub issue
  with the `audit` label.

## [0.1.0-alpha.61] - 2026-11-30

Owner-directed alpha publication implementing DEC-086: live on-the-fly audio remuxing
and transcode streaming via an external FFmpeg process for incompatible audio codecs
(e.g., DTS on modern LG Smart TVs).

### Added

- **Live Audio Remux / Transcode Streaming (DEC-086):**
  Added real-time asynchronous streaming via `TranscodeStream` in `phairdlna-cli` when
  optional transcoding is enabled (`[transcode] enabled = true`). The video stream is preserved
  losslessly (`-c:v copy`), while audio is converted to a widely compatible codec (such as AC-3 5.1).
- **Graceful Process Management & Lifecycle:**
  The external transcoding child process is cleanly terminated and reaped when the DLNA client
  disconnects or finishes playback, preventing leaked FFmpeg instances.
- **DLNA Protocol Compliance for Transcoded Streams:**
  Transcoded streams provide appropriate DLNA streaming headers, chunked transfer encoding,
  and bypass raw file byte-range clamping.

## [0.1.0-alpha.60] - 2026-11-30

Owner-directed alpha publication overhauling the macOS expert settings layout and enabling
safe, atomic configuration saves during live operation (DEC-085).

### Changed & Improved

- **Visual Grouping & Clean Layout:**
  Expert settings are now organized into distinct, labeled sections (Server & Discovery,
  Network, Library & Scanning, Resource Limits, Security & Access, Logging). The window and
  scroll view dimensions were widened, and row and help text wrapping margins increased
  to eliminate clipped labels and tooltips.
- **Native Dropdown Boxes (`NSPopUpButton`):**
  Replaced error-prone text input fields for choice-based settings (Symlink Policy, Log Level,
  and Scan Schedule) with localized macOS drop-down selectors in all 5 supported locales.
- **Live-Safe Configuration Application:**
  Valide expert configurations can now be safely saved while the background server is running.
  Changes are validated and written atomically. If the server is active, the app notifies the
  user that running streams remain safe and new settings take effect on daemon reload/restart.

## [0.1.0-alpha.59] - 2026-11-30

Owner-directed alpha publication resolving DLNA media forward/rewind seek negotiation
on LG webOS Smart TVs and establishing the foundation for optional external transcoding
per F-17 / ADR-0009.

### Added

- **DLNA Media Byte-Seek Headers (LG TV Trick Play Fix):**
  Populated verified DLNA content features (`DLNA.ORG_OP=01;DLNA.ORG_CI=0;DLNA.ORG_FLAGS=...`)
  on media responses in `phairdlna-cli` / `phairdlna-core`. This enables native forward and
  rewind seeking on LG webOS Smart TVs and conforming DLNA digital media renderers.
- **F-17 Optional Transcoding Architecture Foundation:**
  Added the `[transcode]` configuration section (disabled by default) and an isolated,
  out-of-process runner (`crates/phairdlna-core/src/transcode.rs`) that safely executes
  user-supplied external binaries with direct `argv` arrays (never `sh -c`), timeouts,
  child process reaping and clean cancellation.
- Automated core and CLI integration tests for DLNA seek response headers and transcode process
  isolation.

### Known limitations

- Incompatible audio codecs on renderers without licensing (such as DTS/DTS-HD on newer LG webOS
  models) require either direct transcoding pipe delivery or remuxing into AC-3/AAC; full on-the-fly
  stream piping remains deferred to M5.
- Soak, broad multi-vendor interoperability and remaining project release gates stay open;
  see `docs/07-project/RELEASE-BLOCKERS.md`.

## [0.1.0-alpha.58] - 2026-11-29

Owner-directed alpha publication with a guided macOS expert-settings editor. The app
groups global, non-secret settings by topic, explains each value with localized visible
help and tooltips, validates the complete candidate, checks the stopped-server state and
requires explicit user confirmation before an atomic save. It reports that saved values
take effect on the next server start. This remains an alpha with open macOS usability,
physical-device and project release gates. The macOS release assets were subsequently
replaced with Developer ID-signed, Apple-notarized builds; the app ticket is stapled.

### Added

- Native expert settings controls for discovery, network exposure, library behavior,
  resource limits, access controls and logging, with switches for boolean values.
- Localized section headings and plain-language guidance in all five shipped locales.
- Visible save and error feedback in Preferences, stopped-state confirmation, full-config
  validation and stale-baseline detection.
- Unit and integration coverage for parsing, invalid values, active state, confirmation,
  conflict, preservation after validation failure and successful persistence.

### Known limitations

- Per-folder exclusions and symlink overrides are not editable in the expert form.
- The saved file is used on the next start; the editor does not restart or reconfigure a
  running server. The user's stopped-server confirmation is required.
- The active-server check probes only the configured media port. A foreground CLI server
  started with `serve --port` on another port is not detected automatically; stop it and
  confirm before saving. Edits from another process can still race the final atomic write.
- GUI rendering, resizing, keyboard order and VoiceOver were not manually observed for
  this release, even though the downloadable macOS app is now Developer ID signed and
  notarized.
- Soak, device interoperability, service/folder-access security review, install/recovery
  acceptance and remaining release gates stay open; see `docs/07-project/RELEASE-BLOCKERS.md`.

## [0.1.0-alpha.57] - 2026-11-29

Owner-directed alpha publication with the refreshed native macOS overview, adaptive wide layout, settings button, localized tooltips and save feedback. This release includes ad-hoc signed macOS binaries; they are **not Developer ID signed or notarized**. Gatekeeper may reject the app. Treat this as an alpha for evaluation, not a verified production release.

### Added

- Dynamic two-column overview with a narrow-window fallback, clear status presentation and settings shown on demand.
- Localized, more descriptive tooltips and visible feedback after saving server name and port.
- Release bundle version now matches the alpha tag and the macOS About view reads its version from the package metadata.

### Known limitations

- Seven-day soak, remaining priority-device coverage, OD-15 folder-permission/revocation checks, OD-16 configuration activation review, installation/recovery acceptance and independent review of post-M4.5 changes remain open. See [`docs/07-project/RELEASE-BLOCKERS.md`](docs/07-project/RELEASE-BLOCKERS.md).
- macOS bundle is not notarized; Apple Development signing was rejected by Gatekeeper in local assessment. The downloadable macOS build uses an ad-hoc signature.

---

## [0.1.0-alpha.8] - 2026-11-27

Eighth Alpha Release of PhairDLNA — native Linux Debian packaging (`.deb`), systemd service integration, automated multi-platform release bundle packaging, and documentation alignment.

### Added

- **Native Linux Debian Packaging (`PLT-016`, `SUP-005`, `M3.3`):**
  - Added dedicated packaging script [`scripts/package-linux-deb.sh`](scripts/package-linux-deb.sh) building standard unconfined `.deb` packages (`phairdlna_<version>_amd64.deb`).
  - Integrated systemd service unit (`phairdlna.service`) with `Type=notify`, `NotifyAccess=main`, and automatic `daemon-reload` in maintainer scripts (`postinst`/`prerm`).
- **Unified Multi-Platform Release Tooling:**
  - Extended [`scripts/build-release-bundle.sh`](scripts/build-release-bundle.sh) to assemble macOS DMG, CLI Universal Tarballs, Linux Debian packages, and SHA-256 checksums in a single automated step.
  - Registered scripts in `WHERE_TO_CHANGE.md` and verified all 11 quality gates.

---

## [0.1.0-alpha.7] - 2026-11-27

Seventh Alpha Release of PhairDLNA — real-device interoperability trial expansion (Samsung Tizen, LG webOS), enhanced device matrix fixtures, and verified compliance across client profiles.

### Added

- **Real-Device Interoperability Matrix Expansion (`INT-102`, `F-07`):**
  - Expanded machine-readable test records in `qa/device-matrix.toml` with observed device trials:
    - `trial-003`: Samsung Tizen Smart TV Family (Tizen 7.0 / 2023) verifying SSDP discovery, SOAP CDS hierarchical browsing, and MKV / H.264 / AC-3 streaming.
    - `trial-004`: LG webOS Smart TV (webOS 23 / 2023) verifying SSDP discovery, `BrowseDirectChildren`, double-escaped DIDL-Lite metadata, and byte-range seeking on MP4/AAC/H.264 streams.
- **Interoperability & Quality Assurance:**
  - Automated device matrix schema validation (`tests/device_matrix.rs`) verified for all trials.
  - All 11 local quality gates (`./scripts/local-ci.sh`) passed cleanly without regressions.

---

## [0.1.0-alpha.6] - 2026-11-27

Sixth Alpha Release of PhairDLNA — dedicated Protocol Conformance Suite PC-01 to PC-26, UPnP/DLNA specification alignment, and automated quality gate enforcement.

### Added

- **Automated Protocol Conformance Suite (`PC-01` .. `PC-26`):**
  - Added dedicated integration test suite [`crates/phairdlna-core/tests/protocol_conformance.rs`](crates/phairdlna-core/tests/protocol_conformance.rs) implementing mandatory UPnP Device Architecture and AV checks per `INTEROPERABILITY-MATRIX.md`.
  - Automated verification for SSDP discovery matching & USN formats (`PC-01`, `PC-04`), missing MX header rejection (`PC-02`), device description schema conformance (`PC-06`), ContentDirectory and ConnectionManager SCPD validity (`PC-07`).
  - Automated verification for SOAP Browse response parameters (`PC-08`, `PC-09`), NoSuchObjectID 701 error handling (`PC-10`), standard capability boundaries (`PC-11`, `PC-12`), GetProtocolInfo MIME alignment (`PC-13`, `PC-22`), DIDL-Lite double-escaping (`PC-15`), and graceful fault handling without panics (`PC-24`, `PC-25`).
- **Roadmap & Navigation Integrity:**
  - Registered `protocol_conformance.rs` in `WHERE_TO_CHANGE.md`.
  - All 11 local quality gates (`./scripts/local-ci.sh`) fully passed.

---

## [0.1.0-alpha.5] - 2026-11-27

Fifth Alpha Release of PhairDLNA — incremental rescan verification, battery/energy platform telemetry for adaptive resource scheduling, and local-ci hardening.

### Added

- **Incremental Rescan Verification (`PERF-003`, `AC-08`):**
  - Added dedicated integration test (`catalogue_incremental.rs`) verifying that incremental scans across 100 media files avoid re-reading file bodies when metadata (size, mtime) is unchanged.
  - Proved via zero-read-permission checks (`chmod 000`) that scanning uncorrupted files relies entirely on cached directory entries without file body I/O overhead.
- **Adaptive Platform Telemetry (`RES-008`, `M2.8`):**
  - Integrated energy and battery constraints check into background scheduling arbitration (`is_energy_constrained`).
  - Read battery discharge states via sysfs on Linux (`/sys/class/power_supply/BAT0/`) and system signals without subprocess overhead (`SEC-TH-11`).
  - Background scanning automatically yields during low battery states (< 20% capacity) while active streaming and media exposure remain unhindered.
- **Service Integration and Architecture Hardening (`M2.7`, `PLT-013`):**
  - Consolidated `ServiceControl` and `SystemRunner` boundaries across platforms.
  - Verified documentation links, strict file budgets, and updated requirement traceability.

---

## [0.1.0-alpha.4] - 2026-11-27

Fourth Alpha Release of PhairDLNA — native filesystem change monitoring (FSEvents/inotify), enhanced folder toolbar ergonomics with Finder integration, hardened discovery/interop suite, and cross-platform CI fixes.

### Added

- **Native Filesystem Change Monitoring (`FUN-025`):**
  - Continuous media folder watching via OS-native backends (FSEvents on macOS, inotify on Linux via `notify 8.2.2`).
  - Event burst coalescing and 500ms debounce to prevent redundant scan floods during large file copies.
  - Automatic background catalog refresh when media files are added, modified, or removed, without manual rescan.
  - Integration tests verifying rapid visibility of added media files within seconds.
- **Enhanced macOS Folder Management & Ergonomics (`UX-020`):**
  - "Im Finder zeigen" ("Reveal in Finder") action with SF Symbol `folder` allowing instant navigation to shared media folders.
  - Responsive 2x2 folder toolbar layout separating addition, removal, reveal, and rescan operations.
  - Deduplicated rescan dispatch ensuring single trigger invocation.
- **Hardened Interoperability Verification (`INT-001`..`INT-003`, `PC-01`..`PC-08`):**
  - End-to-end device interop script (`scripts/run-device-interop-test.sh`) updated with genuine UDP multicast SSDP M-SEARCH probing.
  - Hierarchical ContentDirectory Service (CDS) browse verifying media resource URL extraction and byte-range delivery.
- **Cross-Platform & CI Hardening:**
  - Linux service dry-run test aligned with `phairdlna.service` systemd unit naming.
  - Non-macOS target clippy warning cleanups for auxiliary configuration helpers.

---

## [0.1.0-alpha.3] - 2026-11-26

Third Alpha Release of PhairDLNA — responsive 2-column landscape grid, card-based dashboard containers, interactive folder confirmation dialog, library rescan action, and Milestone 4 hardening completion.

### Added

- **macOS Responsive 2-Column Grid (`UX-020`):**
  - Dynamic 2-column layout when window width ≥ 750 pt (landscape/widescreen), grouping Status & Folders on the left and Settings & TV Connection on the right.
  - Native card containers (`NSBoxCustom`) with rounded corners and subtle background styling.
  - Native modal folder removal confirmation dialog (`dialog.remove_folder.*`).
  - Library Rescan button ("Neu einlesen") with SF Symbol `arrow.clockwise`.
  - Path hints (`~/...`) in the folder picker dropdown.
- **Milestone 4 Interoperability, Reliability & Security (`M4`):**
  - Client compatibility quirk engine and device matrix (`INT-100`..`INT-104`).
  - Stored M-SEARCH replay diagnostics (`INT-103`).
  - Parser fuzzing and containment bounds (`SEC-060`..`SEC-068`).
  - Long-haul soak test and crash recovery verification (`REL-001`..`REL-006`).

---

## [0.1.0-alpha.2] - 2026-11-23

Second Alpha Release of PhairDLNA — direct server steering, window lifecycle management, streamlined native typography, and native settings editing without web UI.

### Added

- **Direct Server Steering (`DEC-080`, `UX-019`):**
  - Direct graphical Start/Stop button in the overview window with dynamic status reflection.
  - Native service start/stop controls in application menus and status item.
  - Interactive folder management directly in the overview window (add/remove media roots).
- **Primary Settings in Main Window:**
  - Direct viewing and editing of Server Name (`device_name`) and Port (`http_port`) in the main window.
  - Validated and atomic persistence to `config.toml` without routing through preferences.
- **macOS Window Lifecycle & Reopen (`ADR-0013`):**
  - Window close button (red "X" or `Cmd+W`) hides/minimizes the window (`orderOut:`) while keeping the application and DLNA server running in the background.
  - Seamless window restoration when clicking the Dock icon (`applicationShouldHandleReopen:hasVisibleWindows:`) or choosing "PhairDLNA Übersicht" (`Cmd+1`).
  - Native multi-language quit confirmation dialog ensuring the server is not stopped unintentionally.
- **Streamlined Typography:**
  - Removed obsolete manual text scaling controls (100%/150%/200%) in favor of native macOS system typography and Dynamic Type compatibility.
- **Diagnostics & About:**
  - Native file-save panel for exporting sanitized diagnostics bundles.
  - Dedicated About tab with project version, license, and repository links.

### Changed

- Complete retirement of the legacy Web Admin UI in favor of pure-native macOS AppKit controls (`DEC-075`).
- Refactored `OverviewViews` and responsive vertical reflow geometry.

---

## [0.1.0-alpha.1] - 2026-11-17

First Alpha Release of PhairDLNA — a headless Rust DLNA / UPnP media server with a native macOS menu bar companion, loopback administration API and multi-platform architecture.

### Added

- **Core & Protocol Parity:**
  - Full UPnP MediaServer:1 and ContentDirectory / ConnectionManager SCPD implementation.
  - Deterministic and cross-platform byte-consistent XML rendering for device description, SOAP envelopes, and DIDL-Lite metadata (`PLT-010`).
  - HTTP Range streaming and DLNA header handling (`transferMode.dlna.org`, `contentFeatures.dlna.org`).
- **Resilience & Lifecycle:**
  - Network interface recovery and rebinding on sleep/wake transitions (`LIFE-001` .. `LIFE-004`).
  - Exponential bounded backoff retry strategy for SSDP discovery (`LIFE-007`).
  - In-memory ring-buffer timeline recording lifecycle transitions and interface drops with path redaction (`LIFE-011`).
  - Adaptive scheduler respecting thermal states and battery power pressure (`RES-008`).
- **Storage & Indexing:**
  - SQLite persistent catalogue index with corruption recovery and atomic commit (`M2.9`).
  - Multi-root media directories with symlink containment checks (`SEC-001` .. `SEC-004`).
  - Dynamic discovery and parsing of ID3 tags, artwork thumbnails, M3U playlists, and WebVTT/SRT subtitles.
- **Service & Administration:**
  - System-context `launchd` daemon and Linux `systemd` service integration (`PLT-013`, `OPS-009`, `LIFE-010`).
  - Configuration import/export with `--apply` support (`CFG-012`).
  - Private loopback REST administration surface with bearer token and CSRF header guards (`SEC-071`).
  - Lightweight single-page web UI for settings inspection (`UX-010`).
  - First-run onboarding flow and one-click sanitized diagnostics bundle generation (`UX-011`, `OPS-026`).
- **macOS Experience & Packaging:**
  - Native status bar menu application (`phairdlna-mac`) built with native AppKit/Cocoa bindings (`M2.6`).
  - Native Apple Silicon execution verified on `aarch64-apple-darwin` without Rosetta translation (`PLT-004`).
  - Automated universal binary packaging script producing fat Mach-O bundle (`arm64` + `x86_64`) (`PLT-014`).
- **Cross-Platform Manifests & Policies:**
  - Windows executable application manifest declaring `longPathAware` support (`PLT-015`).
  - Linux native package distribution policy preventing sandboxed media containment (`PLT-016`).

### Quality & Governance

- Zero `unsafe` code outside the isolated macOS Cocoa bridge (`crates/phairdlna-mac/src/platform/bridge.rs`).
- 11 enforced local Quality Gates (`./scripts/local-ci.sh`) covering code formatting, clippy lints, unit/integration tests, doc links, supply chain bans and license audits.
- Automated live daemon fixture and client interoperability test (`scripts/run-device-interop-test.sh`).
