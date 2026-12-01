# Roadmap and milestone plan — PhairDLNA

Status: **Current plan (v1.5; approved v1.0 baseline retained)** · Owner role: Lead / Project Manager
Version/date: 1.5 / 2026-12-01
Requirements: `../01-product/REQUIREMENTS-INDEX.md` (milestone column)
Traceability: `TRACEABILITY-MATRIX.md` · Quality gates: `../05-quality/QUALITY-GATES.md`
Prepared Beta candidate: **`0.1.0-beta.1`** (not tagged, not published — see
[release blockers](RELEASE-BLOCKERS.md))

---

## 1. The shape of the plan

The plan is deliberately **boring**: each milestone is small, ends in something that can
be *observed*, and has an exit criterion that a reviewer can check.

Two rules govern the order:

1. **The server is the technical foundation; the native app is the primary graphical
   entry point.** A television still needs a working DLNA server, and M1 establishes
   that foundation. For people setting up or managing PhairDLNA on macOS, the native
   application is the product surface (DEC-075), not a web interface or a later add-on.
   The app and server therefore have separate acceptance evidence: usable setup and
   clear server status in F-15, plus discovery, browsing and playback in M1/M4.
2. **Nothing is "done" before it is measured.** A milestone ends with evidence, not
   with a merged branch.

```
M0 Foundation ──▶ M1 Headless DLNA ──▶ M2 Library & UX ──▶ M3 Linux/Windows
                                        │
                                        └─▶ M4 Interop & hardening ──▶ (stable)
                                                              │
                                                              └─▶ M5 Transcoding (optional)
```

---

## 2. M0 — Foundation

**Goal:** a repository that another engineer can pick up and trust.

| Deliverable | Requirement / gate |
| --- | --- |
| Approved requirements baseline with stable IDs | G0, `DOC-001` |
| Architecture, ADRs, threat model, dependency review | G1, `PLT-001`, `SUP-002` |
| Rust workspace with the four crates, boundary check | `PLT-001`, gate QG-28 |
| CI that can be triggered manually | `../07-project/CI-POLICY.md` |
| Full AGPL text, licence and advisory gates green | QG-08, QG-09, `SUP-001` |
| Documentation structure with no duplicate documents | `DOC-006`, `DOC-011` |

**Exit criteria:** every requirement has an ID, a priority, a feature, a milestone and
a verification method; no open contradiction in the baseline; the owner has approved
the baseline; `cargo fmt`, `clippy` and `test` are green on all three platforms; the
licence and advisory gates have been observed at least once.

**Current state (2026-11-15):** the requirements, architecture, security, quality and
traceability parts are complete. The four crates now exist with the dependency
direction enforced by gate QG-28, the licence, advisory and ban gates are green on
the real dependency set, the configuration module is implemented with its tests, and
the command line offers `version`, `config path`, `config validate` and
`config show`.

The manual CI runs on Linux are green — all 13 gate steps, recorded as
[run 43699136828](https://github.com/mazer666/PhairDLNA/actions/runs/43699136828)
and the two runs before it.

M1.1 (the configuration), M1.2 (the platform traits) and M1.3 (the discovery
protocol) are implemented: the typed, validated, versioned configuration; the eight
capability traits with the path model and the Unicode-correct identity computation;
and the portable half of SSDP — parsing a search, deciding which of the five
advertised targets answers it, and writing the exact bytes of a reply or an
advertisement. 58 tests, 0 failed.

The socket itself is not yet written; the pure half was done first, because it is the
half that decides whether the server answers at all, and it is the half that can be
tested.

**Still open in M0:** the manual CI run on macOS and Windows, and the Intel macOS
target of the build matrix.

The current manual matrix now routes each OS/architecture leg to a matching
self-hosted runner label. This corrects the prior workflow, where matrix OS values
were not used by `runs-on`; it does not establish that matching local runners are
registered or that those platform runs passed. M0.5 and M0.6 remain open.

---

## 3. M1 — A working headless DLNA server on macOS

**Goal:** a television finds the server, browses it and plays a file.

| Step | Content | Requirements |
| --- | --- | --- |
| M1.1 | Configuration and typed settings | `CFG-001` … `CFG-006` |
| M1.2 | Platform traits: interfaces, volumes, paths | `PLT-003`, `PLT-005`, `PLT-011` |
| M1.3 | SSDP discovery and advertisement | `INT-001` … `INT-019` |
| M1.4 | Device and service description, SCPD | `INT-020` … `INT-029`, `INT-044`, `INT-045` |
| M1.5 | SOAP dispatch and the ContentDirectory service | `INT-030` … `INT-043`, `INT-046` … `INT-049` |
| M1.6 | ConnectionManager with an honest protocolInfo | `INT-050` … `INT-056` |
| M1.7 | DIDL-Lite generation | `INT-060` … `INT-079` |
| M1.8 | HTTP media delivery, ranges and seeking | `INT-080` … `INT-099`, `FUN-040` … `FUN-046` |
| M1.9 | A minimal catalogue over one root | `FUN-001` … `FUN-007`, `FUN-011`, `FUN-012` |
| M1.10 | The security baseline | `SEC-001` … `SEC-018`, `SEC-060` … `SEC-065`, `SEC-090` … `SEC-096` |
| M1.11 | The CLI: run, status, scan, interfaces | `OPS-001` … `OPS-008`, `OPS-011` |

**Exit criteria**

- A real client discovers the server and browses a folder (device test recorded in the
  interoperability matrix — **not** a claim).
- A file plays from beginning to end, and a seek lands at the right position.
- Every required conformance check is green; current measured coverage and planned rows are listed in `../05-quality/INTEROPERABILITY-MATRIX.md` § 2. No blanket PC-01 … PC-26 pass is claimed.
- The threat-model negative tests exist for M1.10.
- Idle memory and warm start are measured against `PERF-001` and `PERF-002` on the
  reference hardware.
- The server runs for seven days without a leak (the soak test may start in M4; the
  memory and descriptor trend is already flat in M1).

**Explicitly not in M1:** the menu bar app, the administration surface, transcoding,
multiple roots, artwork, playlists.

**M1.9 catalogue probing (updated 2026-12-01):** `FUN-012` is delivered in pure Rust for the
Matroska family as well: the reader of the container reports the segment length and the audio
codec out of a bounded window of bytes, and the codec survives the round trip through the
catalogue index. The probe never starts a program and never reads past the first cluster
(`SEC-007`).

---

## 4. M2 — Library, configuration, diagnostics and the native app

**Goal:** the product becomes pleasant to live with.

| Step | Content | Requirements | State |
| --- | --- | --- | --- |
| M2.1 | Multiple roots, external volumes, network shares | `FUN-017` … `FUN-019`, `PLT-011` | **done (2026-11-16)** — the roots keep their own identifiers and boundaries, the catalogue remembers the volume of every root, and the daemon reads the catalogue again when a drive comes or goes (`F-08` D-15 … D-20) |
| M2.2 | Metadata extraction, artwork, thumbnails | `FUN-013`, `FUN-014` | **done (2026-11-16)** — the cover of an ID3v2 tag and of an MP4 container is read in pure Rust, the image that lies next to a file wins over the cover in the tag, the picture is served at `/art/<id>` and the document names it in `upnp:albumArtURI`; the picture pipeline parses in the server process until the sandbox child of ADR-0008 exists (ADR-0011, F-10 D-01 … D-08) |
| M2.3 | Playlists, subtitles, organisation | `FUN-015`, `FUN-016`, `FUN-020` … `FUN-022` | **done (2026-11-16)** — the M3U, M3U8 and PLS formats are parsed within bounds and their entries are resolved against the folder of the playlist and kept inside the root; a playlist is a container of the class `object.container.playlistContainer` whose children keep the order of the playlist; a subtitle that lies next to a film is paired with it while the root is read and is offered as an additional `res` of the object; the identity key is volume-scoped and the uniqueness of a file comes from the platform, so that two roots that reach one file list it once (DEC-048 … DEC-057) |
| M2.4 | Full configuration, access control, resource limits | `CFG-007` … `CFG-015` | **done (updated 2026-11-28)** — the access-control list is read at the start and checked against socket addresses (`CFG-009`); network exposure for the admin surface is strictly gated (`CFG-005`); configuration export/import is available with atomic disk application (`CFG-012`); per-root symbolic link policy is enforced (`CFG-007`), unknown keys are refused (`CFG-013`) and token files require 600 permissions (`CFG-014`); trusted-client list validates known device profiles (`CFG-010`); typed resource limits for streaming, picture cache, metadata extraction timeout and index workers are strictly validated (`CFG-008`); environment variables remain literal without unintended expansion (`CFG-015`) (DEC-061, DEC-062) |
| M2.5 | Local administration API and diagnostics | `OPS-020` … `OPS-027`, `OPS-016`, `OPS-017`, `UX-011`, `UX-012` | **in part (direction DEC-079, 2026-11-19)** — the authenticated API listens on loopback only and supports status, diagnostics, rescan and settings explanations; the native application is its user-facing client; the embedded browser UI was removed under DEC-075. DEC-079 selects authenticated, fully validated API updates with atomic persistence and a controlled restart, preceded by local app bootstrap of the initial config. Implementation waits for OD-15 service evidence. The source offer is not built (`OPS-016`), and the address of the client is not known to the routes yet (`UX-012`) (ADR-0012, DEC-058 … DEC-064, DEC-075, DEC-079) |
| M2.6 | The macOS native application | `UX-001` … `UX-010`, `UX-013` … `UX-023`, `MB-001` … `MB-009` | **in part (updated 2026-11-29)** — the regular macOS app has a wide two-column overview that reflows below 700 points, Dock presence and a menu-bar status item. It shows live server state, library count, shared folders, scan/playback activity, server name/address and discovery availability. A localized settings button reveals editable server-name and port controls; save success and failure are reported in the overview. A save validates and atomically writes the existing local config; runtime activation/restart is not established. Descriptive tooltips and accessibility names are present in all five locales. The browser UI is removed; the app is the primary graphical surface (DEC-075, DEC-076, DEC-082). App-owned 100% / 150% / 200% text sizing and vertical reflow cover the overview and General, Expert and About preferences. DEC-079 selects app-managed `SMAppService` registration and first-run bootstrap, but the service identity and protected-folder access remain gated by OD-15 evidence. The complete first-run folder flow and app-managed service lifecycle are not accepted. Local CI passed and the universal arm64/x86_64 package passed architecture and signature checks. The wide collapsed default view was visually inspected; settings interaction, resized rendering, keyboard, VoiceOver, contrast and reduced-motion acceptance remain `NOT RUN`. See `qa/macos-usability-protocol.md`. |
| M2.7 | Service installation and lifecycle | `LIFE-001` … `LIFE-011`, `PLT-013` | **in part (updated 2026-11-26)** — the serving daemon wires `LifecycleController` and the redacted timeline into startup and runtime root watching; `/api/status` exposes `lifecycle_state` and `lifecycle_reason`; `/api/diagnostics` exports the redacted operational timeline; root disappearance triggers runtime `Degraded` transition and recovery returns state to `Ready`; macOS service registration remains gated by OD-14/OD-15 |
| M2.8 | Adaptive resource management | `RES-001` … `RES-009` | **in part (updated 2026-11-26)** — one scheduler in the core arbitrates the work of the daemon in four classes (streaming, control plane, metadata, background); every class and queue has a documented bound; background reading yields under constrained resources; scheduler resource metrics (`ResourceReport::summary()`) and counter provenances are exposed via `/api/diagnostics` and plain-text diagnostics export (`RES-006`); hardware platform telemetry adapters remain open |
| M2.9 | The catalogue index on disk: the SQLite index, its rebuild, recovery and filesystem change events | `FUN-008`, `FUN-009`, `FUN-010`, `FUN-025` | **done (updated 2026-11-27)** — the catalogue of the library is written into a SQLite database that belongs to the user alone (permissions 600); whole catalogue is written in one transaction; server uses index on warm start; damaged index is moved aside (`.corrupt.<moment>`); live native filesystem change events (`FUN-025`) monitor media roots on macOS (FSEvents) and Linux (inotify) with 500ms debounce and trigger automatic background refreshes (F-09 D-01, D-05, D-12 … D-16) |

**Exit criteria**

- A novice completes the setup in the documented study protocol and the result is
  recorded (or the study is honestly reported as not run).
- The application is operable with the keyboard alone and passes a VoiceOver audit.
- The administration surface survives the DNS-rebinding and CSRF negative tests.
- The service survives sleep/wake and a network change in a recorded trial.

---

## 5. M3 — Linux and Windows

**Goal:** the same core, the same behaviour, on the other two platforms.

| Step | Content | Requirements | State |
| --- | --- | --- | --- |
| M3.1 | Platform traits for Linux and Windows | `PLT-002`, `PLT-003`, `PLT-015`, `PLT-016` | **done (2026-11-26)** — all OS-specific behavior is isolated behind documented traits with explicit unsupported fallbacks (`PLT-003`); the self-hosted build matrix covers macOS (arm64, x86_64), Linux (x86_64), Windows (x86_64) and MSRV without cloud runners (`PLT-002`); Windows executable manifest declares `longPathAware` and registry requirement `LongPathsEnabled` is documented (`PLT-015`); primary Linux distribution is specified as native packages rather than sandboxed formats (`PLT-016`) |
| M3.2 | Service integration: systemd, Windows service | `OPS-009` | **done (2026-11-26)** — service managers supported across macOS (`launchd`), Linux (`systemd` with `Type=notify`, `READY=1` socket notification and graceful `STOPPING=1` signaling), and Windows (`sc.exe` Service Control Manager command generation, specification files and status querying) (`OPS-009`) |
| M3.3 | Packaging and installation | `PLT-016`, `SUP-005` | **done (updated 2026-12-01)** — the release packaging script generates unconfined distribution tarballs, SHA-256 checksums and a dependency Software Bill of Materials (`SUP-005`); the release policy requires native unconfined packages rather than sandboxed formats (`PLT-016`). The bill of materials is now a **CycloneDX 1.5** document (`target/dist/phairdlna-sbom.cdx.json`, 136 components with purl, licence, the SHA-256 of `Cargo.lock` and the dependency graph), the build is `--locked`, and the tarballs are reproducible (`SOURCE_DATE_EPOCH`, fixed owner, fixed order, `gzip -n`) — `scripts/generate-release-artefacts.sh` |
| M3.4 | Cross-platform behaviour parity | `PLT-010` | **done (2026-11-26)** — protocol behaviour, device description, SCPD documents, SOAP envelopes, and DIDL-Lite ordering are byte-deterministic across platforms (`PLT-010`) |

**Exit criteria:** the build matrix is green on all three platforms; the same protocol
fixture suite passes unchanged; a recorded device test on at least one non-macOS
client.

---

## 6. M4 — Interoperability and hardening

**Goal:** the difference between "works" and "works everywhere".

| Step | Content | Requirements | State |
| --- | --- | --- | --- |
| M4.1 | Client compatibility profiles | `INT-100` … `INT-104` | **done (updated 2026-12-01)** — declarative client profile store with mandatory evidence gate, symptom documentation, request User-Agent matching, non-recompilation disable switch, and stored M-SEARCH diagnostics replay (`INT-100`, `INT-101`, `INT-103`, `INT-104`). The built-in families moved to `crates/phairdlna-core/src/profile/builtins.rs`: all six now point at a trial that resolves in `qa/device-matrix.toml` (`trial-001` … `trial-006`), and the two television families **`lg-webos`** and **`samsung-tizen`** were added for the observed "Matroska with DTS plays without sound" symptom, carrying the new `RemuxLosslessAudio` adjustment |
| M4.2 | The real-device matrix | `INT-102` | **partly evidenced (updated 2026-12-01)** — the matrix distinguishes automated fixtures and profile matches from physical trials. Samsung Neo QLED and LG OLED physical trials are recorded as working for discovery, browsing, playback and seek in `qa/device-matrix.toml`; other priority client families remain untested. Four of the six rows still carry a test date earlier than the commit they were run against, and the first-run setup path of the native application has not been accepted on a television (GitHub issue #3) |
| M4.3 | Fuzzing, property tests, resource-bound tests | `SEC-060` … `SEC-072` | **done (2026-11-26)** — robust parser fuzzing, property tests, strict input and memory allocation bounds, path containment, and DIDL-Lite page limits (`SEC-060`, `SEC-061`, `SEC-065`, `SEC-067`, `SEC-068`, `SEC-071`, `SEC-072`) |
| M4.4 | Soak test, crash and corruption recovery | `REL-001` … `REL-006` | **implementation and recovery tests present; duration evidence open (updated 2026-12-01)** — the soak harness (`scripts/soak.sh`), crash recovery, media-original immutability, offline-volume resilience, atomic configuration validation and headless lifecycle tests exist. A 60-second run on 2026-12-01 held the resident set between 15 568 kB and 15 664 kB, the descriptors at 22 and the threads at 16 across twelve samples — the harness works and the trends are flat, but a 60-second run is not a soak: the seven-day duration is still required for release |
| M4.5 | Security review of the whole surface | `../04-security/SECURITY-MODEL.md` | **review recorded (2026-11-26)** — the independent review evaluates all eight normative mitigations (`M-01` … `M-08`) in `docs/05-quality/reviews/M4-SECURITY-REVIEW-2026-11-26.md`. Re-review changes made after that evidence and OD-15 service/folder-access review remain release conditions. |

**Exit criteria:** the device matrix has at least one observed result per priority
client family; the fuzz targets are clean; the seven-day soak shows flat memory,
descriptor and thread counts; the independent security review has no open critical or
high finding.

---

## 7. M5 — Optional transcoding (DEC-086 slice in implementation)

**Goal:** format conversion for the files a client cannot play — explicitly, never by
surprise.

**Entry condition:** the user explicitly enables transcoding and requests the remux
through `X-PhairDLNA-Transcode: audio-remux`; audio defaults to `ac3`. No conversion
happens because the server "thought it would help".

**Exit criteria:** a bounded, cancellable, isolated transcoding path; a per-stream
resource budget; a documented licence position (no FFmpeg shipped; a user-supplied
external binary only); and evidence that direct play is unaffected when transcoding is
off.

**DEC-086 progress (updated 2026-12-01):** explicit live audio remuxing is implemented with a configured
wall-clock timeout and disconnect cancellation. The server now also knows *which* codec the
sound track of a file carries, without starting a program: a pure-Rust reader of the Matroska
container (`crates/phairdlna-core/src/media/probe/matroska.rs`, with its EBML element reader in
`media/probe/matroska/ebml.rs`) reads the segment length and the audio codec out of a bounded
window of bytes and stops at the first cluster (`SEC-007`). The codec survives the round trip
through the SQLite catalogue index. One rule decides whether a file is handed to the
transcoder (`crates/phairdlna-core/src/didl/remux.rs`): a Matroska video whose sound track is
DTS or TrueHD is remuxed for a client whose profile asks for it, while AAC, AC-3, Enhanced AC-3
and MPEG Layer III keep the file as it is so that the client keeps its seeking (`INT-078`,
`FUN-012`). The `lg-webos` and `samsung-tizen` profiles carry that adjustment
(`RemuxLosslessAudio`). CPU/memory limits, the transcode queue, protocol advertisement and
physical-device verification remain open; this slice does not close M5.

---

## 8. The prepared Beta candidate `0.1.0-beta.1`

`0.1.0-beta.1` is the name of the candidate that the current tree is prepared to become.
**It is not tagged, not published and not approved.** The workspace version is still
`0.1.0-alpha.64`; the beta channel of the [release policy](../08-releases/RELEASE-POLICY.md)
requires the owner's written approval, and the version bump, the notarized build and the tag
follow that approval. The complete checklist is in
[release blockers](RELEASE-BLOCKERS.md).

The evidence that was observed for the candidate on 2026-12-01:

| Area | What was observed |
| --- | --- |
| Apple Silicon benchmarks | A fresh benchmark run on the documented reference profile (Apple M5, arm64, release build, `qa/perf/PERFORMANCE-REPORT.md`, 2026-12-01T14:17:26Z) measured `PERF-001` idle RSS **12.23 MB** (budget < 50 MB), `PERF-002` warm startup **0.027 s** median / **0.030 s** p95 (budget < 2 s), `PERF-005` browse **0.19 ms** median / **0.34 ms** p95 (budget < 100 ms), `PERF-006` RSS under ten concurrent streams **13.05 MB** (budget < 70 MB), `PERF-007` memory per stream **~0.4 MB** and `PERF-015` discovery latency **0.1262 s** median / **0.2443 s** p95 (budget < 10 s). Every recorded budget is met |
| Soak | A 60-second run of `scripts/soak.sh` held the resident set between **15 568 kB and 15 664 kB**, the open descriptors at **22** and the threads at **16** across twelve samples: the harness works and the trends are flat. The seven-day duration of `REL-004` is still open |
| Supply chain | `scripts/generate-release-artefacts.sh` produces the AGPL §13 corresponding source (`phairdlna-source.tar.gz`, checked for `LICENSE`, `Cargo.lock`, `Cargo.toml` and `crates/`), a **CycloneDX 1.5** bill of materials with 136 components, a SHA-256 checksum per artefact and one `SHA256SUMS.txt`; the script verifies the document structure and the checksums before it succeeds |
| Matroska sound track | A pure-Rust reader of the Matroska container reports the segment length and the audio codec, so the server can tell that a file carries DTS or TrueHD without running a program (`FUN-012`, `SEC-007`); the codec survives the catalogue index round trip |
| Client profiles | The built-in profiles live in one place again, all six point at a trial that resolves in `qa/device-matrix.toml`, and the `lg-webos` and `samsung-tizen` families carry the `RemuxLosslessAudio` adjustment for the observed "Matroska with DTS plays without sound" symptom |

What is still open for the candidate: the **CONDITIONAL** verdict of the independent security
review of 2026-12-01 (1 HIGH finding S-01 — any LAN client can make the server start an
external process, because the documented `X-PhairDLNA-Transcode: audio-remux` opt-in does
not exist in the code and `security.trusted_clients` is never enforced; 5 MEDIUM findings
that need a fix or a recorded exception), the real television acceptance of the first-run
path (GitHub issue #3), the clean-install acceptance of the signed and notarized artefacts on
a second Mac (issue #10), the seven-day continuous soak, the GitHub cloud settings of issues
#17 and #44, and two record defects inside the repository that the audit issues #13 and #31
describe. The local gate set is green except for the format check, which reports differences
in seven in-flight Rust files.

---

## 9. Dependency order

```
M0 ──▶ M1.1 ──▶ M1.2 ──┬─▶ M1.3 ──▶ M1.4 ──▶ M1.5 ──▶ M1.6
                       └─▶ M1.8 ──▶ M1.9 ──▶ M1.10 ──▶ M1.11
M1 ──▶ M2.1 ──▶ M2.2 ──▶ M2.4 ──▶ M2.5 ──▶ M2.6 ──▶ M2.7 ──▶ M2.8
M1 ──▶ M3.1 ──▶ M3.2 ──▶ M3.3 ──▶ M3.4
M1 ──▶ M4.1 ──▶ M4.2 ──▶ M4.3 ──▶ M4.4 ──▶ M4.5
M4 ──▶ M5
```

The critical path to the first usable product is
**M0 → M1.1 → M1.2 → M1.3 → M1.4 → M1.5 → M1.7 → M1.8 → M1.9**.

---

## 10. What "done" means for a milestone

A milestone is complete when **all** of the following are true and recorded:

1. Every `MUST` requirement assigned to it is implemented **and** verified.
2. Every gate in `../05-quality/QUALITY-GATES.md` that applies is green, with the
   observed output archived.
3. The negative test of every applicable gate has been demonstrated.
4. The feature specifications, the requirement index, the traceability matrix and
   `WHERE_TO_CHANGE.md` are updated.
5. The device matrix contains the observed results the milestone promised.
6. The documentation a newcomer needs is present and correct.
7. The owner has approved the milestone.

**No release and no tag without explicit owner approval.**

## Revision history

| Version/date | Change |
| --- | --- |
| 1.5 / 2026-12-01 | Records the prepared Beta candidate `0.1.0-beta.1`, the Apple Silicon benchmark run of 2026-12-01, the 60-second flat soak run, the CycloneDX 1.5 bill of materials with the AGPL §13 source offer, the pure-Rust Matroska audio-codec probe and the `lg-webos` / `samsung-tizen` client profiles. |
| 1.4 / 2026-11-29 | Refreshes M2.6 for DEC-082 and separates physical-device observations, security review and soak harness from the remaining release evidence. |
| 1.3 / 2026-11-19 | Records DEC-079 app-managed registration and local bootstrap/API-update direction; conditions the service model and PLT-013 change on OD-15 evidence and independent review. |
| 1.2 / 2026-11-19 | Aligns the product-entry narrative with DEC-075: the native app is the primary graphical surface while the server remains the technical foundation; archives v1.1. |
| 1.1 / 2026-11-19 | Refreshes M2.6 with Preferences text scaling, resize-following scroll, the current arm64 package check and explicit open GUI acceptance. |
