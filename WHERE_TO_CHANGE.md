# WHERE_TO_CHANGE — beginner navigation

**Start here:** [README.md](README.md) → [docs/06-development/GETTING-STARTED.md](docs/06-development/GETTING-STARTED.md) → this file → the feature specification → the source and test paths.

**The project audit of 2026-11-30** is recorded in
[docs/05-quality/reviews/AUDIT-2026-11-30.md](docs/05-quality/reviews/AUDIT-2026-11-30.md); its
findings are filed as GitHub issues with the `audit` label.

## The rules

| Rule | Where it is written down |
| --- | --- |
| Code size, complexity, error handling, `unsafe` | [docs/00-governance/PROJECT-STANDARDS.md](docs/00-governance/PROJECT-STANDARDS.md) |
| Document structure, naming, migration | [docs/00-governance/DOCUMENTATION-POLICY.md](docs/00-governance/DOCUMENTATION-POLICY.md) |
| Requirement IDs, priorities, traceability | [docs/00-governance/REQUIREMENTS-METHOD.md](docs/00-governance/REQUIREMENTS-METHOD.md) |
| Agent responsibilities | [docs/00-governance/AGENT-ROLES.md](docs/00-governance/AGENT-ROLES.md) |
| Approved exceptions | [docs/00-governance/EXCEPTIONS.md](docs/00-governance/EXCEPTIONS.md) |
| Decisions and ADRs | [docs/00-governance/DECISION-LOG.md](docs/00-governance/DECISION-LOG.md) · [docs/02-architecture/adr/](docs/02-architecture/adr/) |
| What the product must do | [docs/01-product/TECHNICAL-REQUIREMENTS.md](docs/01-product/TECHNICAL-REQUIREMENTS.md) |
| Requirement index (generated) | [docs/01-product/REQUIREMENTS-INDEX.md](docs/01-product/REQUIREMENTS-INDEX.md) |
| User journeys | [docs/01-product/USER-JOURNEYS.md](docs/01-product/USER-JOURNEYS.md) |
| Feature index and specifications | [docs/01-product/FEATURE-CATALOG.md](docs/01-product/FEATURE-CATALOG.md) · [docs/03-features/](docs/03-features/) |
| Architecture and module boundaries | [docs/02-architecture/ARCHITECTURE.md](docs/02-architecture/ARCHITECTURE.md) |
| Security and privacy | [docs/04-security/SECURITY-MODEL.md](docs/04-security/SECURITY-MODEL.md) · [docs/04-security/PRIVACY.md](docs/04-security/PRIVACY.md) |
| Dependencies and licences | [docs/04-security/DEPENDENCY-LICENSE-REVIEW.md](docs/04-security/DEPENDENCY-LICENSE-REVIEW.md) |
| Quality gates and tests | [docs/05-quality/QUALITY-GATES.md](docs/05-quality/QUALITY-GATES.md) · [docs/05-quality/TEST-STRATEGY.md](docs/05-quality/TEST-STRATEGY.md) |
| Interoperability and device evidence | [docs/05-quality/INTEROPERABILITY-MATRIX.md](docs/05-quality/INTEROPERABILITY-MATRIX.md) |
| Performance budgets | [docs/05-quality/PERFORMANCE-BUDGETS.md](docs/05-quality/PERFORMANCE-BUDGETS.md) |
| The research the requirements cite | [docs/09-research/](docs/09-research/) |
| Build and test commands | [docs/06-development/BUILD-AND-TEST.md](docs/06-development/BUILD-AND-TEST.md) |
| Roadmap, traceability, risks, decisions | [docs/07-project/](docs/07-project/) |
| Release policy | [docs/08-releases/RELEASE-POLICY.md](docs/08-releases/RELEASE-POLICY.md) |

## The source tree

### Exists today

| Path | Responsibility | Feature |
| --- | --- | --- |
| `Cargo.toml` | Workspace definition, shared package metadata | — |
| `rust-toolchain.toml` | Pinned toolchain and components | — |
| `deny.toml` | Licence, advisory, ban and source policy | F-19 |
| `crates/phairdlna-core/src/lib.rs` | The portable domain core — the crate root and the error type | — |
| `crates/phairdlna-core/src/error.rs` | The core error type | F-12 |
| `crates/phairdlna-core/src/lifecycle/` | Server states, sleep/wake and network recovery — the module exists today and is listed here, not in the planned layout | F-13 |
| `crates/phairdlna-core/src/xml/` | The one XML writer of the project — the escaping, the length rules and the writer | F-02, F-05 |
| `crates/phairdlna-core/src/platform/` | The capability traits, the path model, the portable filesystem adapter, the native filesystem change watcher (`fs_watcher.rs`, `change.rs`), the memory of the process (`memory.rs`) and the default implementation | F-08, F-09, F-13, F-14, F-15 |
| `crates/phairdlna-core/tests/catalogue_incremental.rs` | Acceptance test for incremental rescan verifying unchanged files are not re-read (PERF-003) | F-09, F-21 |
| `crates/phairdlna-core/tests/protocol_conformance.rs` | Acceptance test suite for protocol conformance checks (PC-01 .. PC-28) | F-01, F-02, F-03, F-05, F-07 |
| `crates/phairdlna-core/tests/protocol_conformance_security.rs` | Acceptance tests for IGD action refusal, GENA restrictions, and update contracts (`INT-057`..`INT-059`) | F-04, F-16 |
| `crates/phairdlna-core/tests/platform_matrix.rs` | Acceptance tests for build matrix coverage and platform targets | F-22 |
| `crates/phairdlna-core/tests/parser_fuzz_bounds.rs` | Parser robustness, SSDP datagram fuzzing, boundary limits and path containment tests | F-16 |
| `crates/phairdlna-core/tests/offline_volume.rs` | Offline media root non-destructive handling, availability reporting, and volume restoration (`LIFE-005`, `REL-002`) | F-13, F-18 |
| `crates/phairdlna-core/tests/quarantined_subtree.rs` | Acceptance test for quarantined subtree on permission errors and diagnostics reporting (`PLT-012`, `PLT-017`) | F-08, F-22 |
| `crates/phairdlna-cli/tests/life_006_transfer_interruption.rs` | Abrupt network interruption, slot release, and truthful byte-range resumption (`LIFE-006`, `INT-089`) | F-13 |
| `crates/phairdlna-cli/tests/crash_recovery.rs` | Crash and corruption recovery tests verifying immutability of media originals | F-18 |
| `crates/phairdlna-cli/tests/invalid_configuration.rs` | Atomic validation and rejection tests for invalid configurations | F-18 |
| `crates/phairdlna-core/src/ssdp/` | The discovery protocol: parsing a search, matching targets, building bytes, and replaying stored M-SEARCH diagnostics requests (`replay.rs`) | F-01, F-07 |
| `crates/phairdlna-core/src/ssdp/interfaces.rs` | The selection of the sending interface, per-interface LOCATION URLs and discovery rate limiting (`INT-006`, `INT-009`, `INT-011`) | F-01 |
| `crates/phairdlna-core/src/identity.rs` | The persistent device identity | F-01, F-02 |
| `crates/phairdlna-core/src/catalogue/` | The catalogue — the model of the items and containers (`container.rs`), the metadata definitions (`metadata.rs`), the scanner of a root, the opaque identifiers, the identity key of a file, the playlists (`playlist.rs`), the subtitle sidecars (`subtitle.rs`), the memory of the volumes of the roots, the assembly of the tree, the sniffer of a file, the registry of the formats the server serves and the index of the catalogue on disk (`index/`) | F-05, F-08, F-09, F-11 |
| `crates/phairdlna-core/tests/browse_pagination_scale.rs` | Acceptance tests for sublinear browse pagination scaling and bounded page materialization (`PERF-009`) | F-05, F-08 |
| `crates/phairdlna-core/tests/scheduler_shutdown_timeout.rs` | Acceptance tests for bounded scheduler shutdown timeout under blocked worker mount operations (`RES-009`, `OPS-008`) | F-13, F-18 |
| `crates/phairdlna-core/src/media/` | The pictures and container probing of the library — the discovery of the artwork of a media file (`artwork/`), the pictures that are embedded in it (`id3/`, `mp4/`), container duration/resolution/bitrate probing (`probe.rs`), the reader of the Matroska header (`probe/matroska.rs`), the images that lie next to it (`sidecar.rs`), the thumbnail of a photo (`thumbnail.rs`) and the disposable cache of the pictures that were produced (`cache.rs`) | F-09, F-10 |
| `crates/phairdlna-core/src/media/probe/matroska.rs` | The reader of the Matroska container — the length of the segment and the codec of the audio track, read from a bounded window of bytes without starting a program (`FUN-012`, `SEC-007`) | F-07, F-09 |
| `crates/phairdlna-core/src/media/probe/matroska/ebml.rs` | The elements of EBML, the format a Matroska file is built on — the identifier, the size and the content of an element, with every length checked against the bytes it holds (`SEC-007`) | F-07, F-09 |
| `crates/phairdlna-core/src/transcode.rs`, `crates/phairdlna-core/src/transcode/` | The opt-in external transcoder process runner, direct argv invocation, audio-remux argument builder, wall-clock timeout, cancellation and focused tests | F-17, FUN-047 … FUN-049 |
| `crates/phairdlna-cli/src/serve/media_remux.rs`, `crates/phairdlna-cli/src/serve/transcode_stream.rs` | Explicit live remux response assembly, bounded stdout delivery, timeout and child cancellation on client disconnect | F-17, DEC-086 |
| `crates/phairdlna-core/tests/catalogue_metadata.rs` | Acceptance tests for pure-Rust container metadata probing without external tools (`FUN-012`) | F-09 |
| `crates/phairdlna-core/src/profile.rs` | Client compatibility profiles, declarative quirk mitigation and evidence gate | F-07 |
| `crates/phairdlna-core/src/profile/builtins.rs` | The six built-in client families — the symptom of each, the adjustment that answers it and the trial of `qa/device-matrix.toml` that documents it | F-07 |
| `crates/phairdlna-core/src/profile/tests.rs` | The unit tests of the profile store — the evidence gate, the User-Agent match and the disable switch | F-07 |
| `crates/phairdlna-core/tests/matroska_probe.rs` | Acceptance tests for the pure-Rust Matroska probe — the codec of the sound track and the length of the segment (`FUN-012`) | F-07, F-09 |
| `crates/phairdlna-core/tests/index_audio_codec.rs` | Acceptance test for the codec of the sound track surviving the round trip through the catalogue index (`FUN-009`, `FUN-012`) | F-09 |
| `crates/phairdlna-core/tests/client_profiles.rs` | Acceptance tests for client compatibility profiles, evidence gate, and disable switch | F-07 |
| `crates/phairdlna-core/tests/device_matrix.rs` | Acceptance tests for machine-readable device trial matrix | F-07 |
| `qa/device-matrix.toml` | Machine-readable record of observed client device trials, media formats, and outcomes | F-07 |
| `crates/phairdlna-core/src/didl/` | The DIDL-Lite document — the object model, the `protocolInfo`, the value rules, the policy of the document and the writer | F-05, F-11 |
| `crates/phairdlna-core/src/didl/remux.rs` | The single rule that decides whether a file is handed to the transcoder — the codec of the sound track and the kind of the item decide it, so that the document and the delivery agree (`INT-078`, `FUN-012`) | F-05, F-07 |
| `crates/phairdlna-core/src/http/` | The delivery of media over HTTP — the `Range` header, the headers of a media answer, the containment of a media URL, transfer state reporting (`transfer.rs`) and the evaluator of a request | F-06, F-11 |
| `crates/phairdlna-core/tests/http_bandwidth_limit.rs` | Acceptance tests for bandwidth limit pacing (`FUN-044`, `AC-12`) | F-06 |
| `crates/phairdlna-core/tests/http_transfer_state.rs` | Acceptance tests for active transfer position and duration reporting (`FUN-045`, `AC-13`) | F-06 |
| `crates/phairdlna-core/src/upnp/` | The device description, the service descriptions (SCPD), the SOAP dispatcher and the ContentDirectory and ConnectionManager actions | F-02, F-03, F-04 |
| `crates/phairdlna-core/tests/performance_reference.rs` | Acceptance tests for performance reference hardware profile and reporting statistics contract (`PERF-010`, `PERF-011`, `OD-11`, `DEC-081`) | F-18 |
| `crates/phairdlna-core/src/config/` | The typed, validated, versioned configuration | F-12 |
| `crates/phairdlna-core/tests/config_resolution.rs` | Acceptance tests for configuration path resolution precedence (`CFG-001`, `AC-01`) | F-12 |
| `crates/phairdlna-core/src/scheduler/` | The one scheduler of the server — the priority classes, the bounds of the workers and of the queues, the hysteresis of the pressure and the report of the resources | F-18 |
| `crates/phairdlna-cli/src/lib.rs` | The commands, as pure functions over their arguments | F-13 |
| `crates/phairdlna-cli/src/describe.rs` | Device description and SSDP header inspection command offline (`OPS-005`, `INT-015`) | F-01, F-02, F-13 |
| `crates/phairdlna-cli/src/interfaces.rs` | Interfaces listing and exposure evaluation command (`OPS-004`) | F-12, F-13 |
| `crates/phairdlna-cli/src/status.rs` | Daemon status command over local administration surface (`OPS-002`, `OPS-014`) | F-13, F-14 |
| `crates/phairdlna-cli/src/scan.rs` | On-demand library scan command via surface or in-process (`OPS-003`) | F-09, F-13 |
| `crates/phairdlna-cli/tests/cli_commands.rs` | Acceptance tests for status and scan CLI commands (`OPS-002`, `OPS-003`, `OPS-014`) | F-13, F-14 |
| `crates/phairdlna-cli/tests/cli_interfaces.rs` | Acceptance tests for network interfaces inspection command | F-12, F-13 |
| `crates/phairdlna-cli/tests/cli_logging.rs` | Acceptance tests for structured logging and pseudonym redaction (`OPS-006`, `OPS-007`) | F-13, F-16 |
| `crates/phairdlna-cli/tests/cli_config.rs` | Acceptance tests for network interface selection and role splitting (`CFG-006`, `AC-08`) | F-12 |
| `crates/phairdlna-core/tests/config_schema.rs` | Acceptance tests for configuration schema, literal environment variables (`CFG-015`, `AC-17`) | F-12 |
| `crates/phairdlna-cli/tests/cli_lifecycle.rs` | Acceptance tests for CLI lifecycle, help, version and exit code scheme (`OPS-011`, `OPS-014`) | F-13 |
| `crates/phairdlna-cli/tests/cli_status.rs` | Acceptance tests for CLI status reporting of effective interface, address and recovery (`LIFE-009`, `OPS-002`) | F-13 |
| `crates/phairdlna-cli/tests/cli_scan.rs` | Acceptance tests for scan schedule configuration and background watching semantics (`FUN-024`) | F-08 |
| `crates/phairdlna-core/tests/life_009_admin_reporting.rs` | Diagnostics and administration reporting contract tests for LIFE-009 | F-13 |
| `crates/phairdlna-cli/tests/cli_diagnostics.rs` | Acceptance tests for offline device description and SSDP header blocks | F-01, F-13 |
| `crates/phairdlna-cli/src/ssdp_cmd.rs` | SSDP CLI command handlers: headers inspection and stored M-SEARCH replay diagnostics | F-01, F-07 |
| `crates/phairdlna-cli/src/setup.rs`, `crates/phairdlna-cli/src/setup/` | First-run orchestration, prompts, configuration validation and writing, plus user-facing setup guidance | F-13 |
| `crates/phairdlna-core/src/catalogue/index/` | The index of the catalogue on disk — the schema of the database, the writing of a catalogue, the reading of it back and the recovery from a damaged file | F-09 |
| `crates/phairdlna-core/tests/catalogue_rebuild.rs` | The index on disk — the round trip, the catalogue during a rescan, the restart and the file that belongs to the user alone | F-09 |
| `crates/phairdlna-core/tests/catalogue_recovery.rs` | The recovery of the index — the damaged file, the file of another schema and the rebuild | F-09 |
| `crates/phairdlna-cli/tests/catalogue_index.rs` | The index of the running daemon — the write, the restart and the damaged index | F-09 |
| `crates/phairdlna-cli/src/catalogue.rs` | The catalogue commands — the tree of the library and the document a client receives | F-08, F-09, F-13 |
| `crates/phairdlna-cli/src/serve/` | The daemon — the start of the server, the HTTP routes, the discovery socket, the library and the watch of the drives, the media of the library (including truthful byte-seek DLNA response features), the body of a media answer, the cache of the pictures, the log, the signals and the transfers that run (`transfers.rs`) | F-01, F-02, F-03, F-04, F-06, F-08, F-10, F-13 |
| `crates/phairdlna-cli/src/serve/limit.rs`, `crates/phairdlna-cli/src/serve/limit/tests.rs` | Shared connection-cap enforcement and per-read/per-write socket deadlines, with focused connection-budget tests | F-13, F-16 |
| `crates/phairdlna-cli/src/serve/guard.rs`, `crates/phairdlna-cli/src/serve/guard/tests.rs` | Request admission rules and their private-helper tests: client access, host, framing and bounded transfers | F-13, F-16 |
| `crates/phairdlna-cli/src/serve/source_offer.rs` | Unauthenticated AGPL Corresponding Source Offer endpoint handler (`OPS-016`, `SEC-070`) | F-14, F-16 |
| `crates/phairdlna-cli/tests/source_offer.rs` | Acceptance tests for unauthenticated AGPL source offer and provenance route (`OPS-016`, `SEC-070`) | F-14, F-16 |
| `crates/phairdlna-cli/src/serve/setup.rs`, `crates/phairdlna-cli/src/serve/setup/` | The daemon startup facade and its configuration, socket, HTTP, discovery and ordered-startup modules | F-13, F-14 |
| `crates/phairdlna-cli/src/serve/admin.rs` | The wiring of the administration surface — the view of the daemon that the surface asks | F-14 |
| `crates/phairdlna-cli/src/serve/lifecycle.rs` | The daemon lifecycle controller and local timeline event recorder | F-13 |
| `crates/phairdlna-cli/src/serve/resources.rs` | The scheduler of the daemon — the classes of the work, the hints about the machine and the place of a transfer | F-18 |
| `crates/phairdlna-cli/src/serve/media_route.rs` | Media request selection and response orchestration, including explicit live audio-remux selection | F-06, F-17 |
| `crates/phairdlna-cli/src/serve/media_file.rs` | Direct file streaming, byte-range response and stream lifetime guards | F-06 |
| `crates/phairdlna-cli/src/serve/artwork_route.rs` | Artwork response, disposable cache lookup and thumbnail production | F-10 |
| `crates/phairdlna-cli/src/serve/index.rs` | The index of the catalogue in the daemon — the opening of the file, the catalogue that is read out of it and the warnings that belong to the server | F-09 |
| `crates/phairdlna-cli/src/service/` | The background service commands (install, uninstall, start, stop, status), layout, managers, and systemd readiness notification | F-13 |
| `crates/phairdlna-cli/src/main.rs` | The argument parsing and the exit code | F-13 |
| `crates/phairdlna-core/tests/media_roots.rs` | The acceptance criteria of F-08 for one root | F-08 |
| `crates/phairdlna-core/tests/media_roots_multiple.rs` | The acceptance criteria of F-08 for more than one root | F-08 |
| `crates/phairdlna-core/tests/support/` | The fixtures of the tests of the core — the scripted platform of the volumes, the checker of a document and the catalogue of the protocol tests | F-08 |
| `crates/phairdlna-core/tests/support/matroska.rs` | The builder of the Matroska files that the probe tests use — a file with a named audio codec and a file without a sound track | F-07, F-09 |
| `crates/phairdlna-core/tests/playlists.rs` | The acceptance criteria of F-11 for the playlists — the formats, the order, the containment and the broken playlist | F-11 |
| `crates/phairdlna-core/tests/subtitles.rs` | The acceptance criteria of F-11 for the subtitle sidecars — the pairing, the additional resource and the reachability of the file | F-11 |
| `crates/phairdlna-core/src/upnp/xml_reader.rs`, `crates/phairdlna-core/src/upnp/xml_syntax.rs` | The bounded `quick-xml` SOAP parser adapter, entity and namespace policy | F-02, F-16 |
| `crates/phairdlna-core/tests/xml_reader.rs`, `crates/phairdlna-core/tests/xml_reader/truncation.rs` | Accepted XML semantics, resource limits, hostile references and watchdog-bounded truncation recovery | F-16 |
| `crates/phairdlna-core/tests/catalogue_identity.rs` | The acceptance criteria of F-11 for the organisation — the identity key, the de-duplication of two roots and the exclusion of a folder | F-11 |
| `crates/phairdlna-core/tests/volume_events.rs` | The acceptance criteria of F-08 for the volumes of a root — a drive that goes, comes back and comes back under another identity | F-08 |
| `crates/phairdlna-core/tests/volume_platform_events.rs` | The acceptance criteria of F-08 for the events the platform reports — a volume that was unmounted and one that was mounted again | F-08 |
| `crates/phairdlna-cli/tests/serve.rs` | The daemon that answers a client — the description, the service descriptions, the SOAP control, the media and the artwork | F-02, F-03, F-04, F-06 |
| `crates/phairdlna-cli/tests/subtitles.rs` | The daemon that serves a subtitle — the document that names it and the answer that carries it | F-11 |
| `crates/phairdlna-core/tests/artwork.rs` | The acceptance criteria of F-10 — the embedded cover, the sidecar, the thumbnail and the files that are broken | F-10 |
| `crates/phairdlna-cli/tests/artwork.rs` | The artwork of the daemon — the route that answers a request for a picture | F-10 |
| `crates/phairdlna-cli/tests/discovery.rs` | The discovery of the daemon — the advertisements, the answer of a search and the withdrawal | F-01 |
| `crates/phairdlna-cli/tests/serve_command.rs` | The `serve` command of the command line and the graceful shutdown | F-13 |
| `crates/phairdlna-cli/tests/service_notify.rs` | Acceptance checks for systemd notify readiness and shutdown reporting | F-13 |
| `crates/phairdlna-cli/tests/support/` | The fixtures of the tests of the daemon — the daemon in a thread and the small HTTP client | F-13 |
| `crates/phairdlna-core/tests/scheduler_priority.rs` | The acceptance criteria of F-18 — the order of the classes and the isolation of a slow client | F-18 |
| `crates/phairdlna-core/tests/scheduler_hysteresis.rs` | The acceptance criteria of F-18 — the hysteresis of the background work, with a synthetic clock | F-18 |
| `crates/phairdlna-core/tests/resource_exhaustion.rs` | The acceptance criteria of F-18 — the bounds of the queues and the refusal with a clear error | F-18 |
| `crates/phairdlna-cli/tests/resources.rs` | The resources of the daemon — the order of the work, the report and the place of a transfer | F-18 |
| `crates/phairdlna-admin/src/lib.rs` | The optional administration surface — the crate root and the public API | F-14 |
| `crates/phairdlna-admin/src/token.rs`, `crates/phairdlna-admin/src/token/` | Token generation, constant-time comparison, private token-file handling, typed errors and focused tests | F-14 |
| `crates/phairdlna-admin/src/guard.rs` | The rules every request of the surface must pass — host, framing, origin, token, custom header | F-14 |
| `crates/phairdlna-admin/src/guard/host.rs` | Host-header parsing and loopback-only validation for the administration surface | F-14 |
| `crates/phairdlna-admin/src/guard/request_checks.rs` | Request framing, browser-origin, fetch metadata, token, custom-header and CSRF checks | F-14 |
| `crates/phairdlna-admin/src/routes.rs` | The authenticated local API routes and their JSON answers; no browser UI | F-14 |
| `crates/phairdlna-admin/src/routes/timeout.rs` | The tower-http handler-future timeout and its delayed-handler regression | F-14, F-16 |
| `crates/phairdlna-admin/src/routes/status.rs` | The JSON status and shared-folder representation, including advertised device identity | F-14 |
| `crates/phairdlna-admin/tests/admin_api.rs` | The local API settings explanation and the refusal of browser document routes | F-14 |
| `crates/phairdlna-admin/src/backend.rs` | What the surface asks the server, and the answers it understands | F-14 |
| `crates/phairdlna-admin/src/json.rs` | The JSON writer of the surface | F-14 |
| `crates/phairdlna-admin/src/server.rs`, `crates/phairdlna-admin/src/listener.rs` | The local API listeners, shared connection cap, per-read/per-write silence deadlines and shutdown | F-14, F-16 |
| `crates/phairdlna-admin/tests/admin_surface.rs` | The acceptance criteria of F-14 — the answers and the refusals | F-14 |
| `crates/phairdlna-admin/tests/admin_surface/security.rs`, `crates/phairdlna-admin/tests/admin_surface/api.rs`, `crates/phairdlna-admin/tests/admin_surface/privacy.rs` | Security refusals, API behavior, diagnostics privacy and token-file permissions for F-14 | F-14 |
| `crates/phairdlna-admin/tests/admin_surface/timeout.rs` | Loopback proof that an incomplete HTTP header is closed at its configured read deadline | F-14, F-16 |
| `crates/phairdlna-cli/tests/admin.rs` | The administration surface of a running daemon | F-14 |
| `crates/phairdlna-mac/src/main.rs` | The primary graphical macOS app entry point — command-line options, localized startup and the event loop | F-15 |
| `crates/phairdlna-mac/src/lib.rs` | The native GUI client crate root and its portable app logic; the server remains independently usable headlessly | F-15 |
| `crates/phairdlna-mac/src/root_selection.rs` | Pure folder-picker selection preservation and removal-target resolution (`#13`) | F-15 |
| `crates/phairdlna-mac/src/model.rs` | The state of the server as the application understands it, and the mode of the view | F-15 |
| `crates/phairdlna-mac/src/onboarding.rs` | Pure first-run configuration decisions and recovery-notice selection | F-15 |
| `crates/phairdlna-mac/src/overview.rs` | Localized state-dependent content for the native server overview | F-15 |
| `crates/phairdlna-mac/src/menu.rs`, `crates/phairdlna-mac/src/menu/sections.rs` | Menu state and the folder, playback and action groups | F-15 |
| `crates/phairdlna-mac/src/app.rs`, `crates/phairdlna-mac/src/app/state.rs`, `crates/phairdlna-mac/src/app/actions.rs`, `crates/phairdlna-mac/src/app/folders.rs` | App state and wiring, server-state transitions, menu-action handling, and stopped-state-guarded shared-folder actions | F-15 |
| `crates/phairdlna-mac/src/actions.rs` | What the entries of the menu do | F-15 |
| `crates/phairdlna-mac/src/worker.rs` | The thread that talks to the administration surface | F-15 |
| `crates/phairdlna-mac/src/preferences.rs` | App-owned preferences: presentation mode and text size, stored separately from server configuration | F-15 |
| `crates/phairdlna-mac/src/ipc/mod.rs` | The client of the administration surface — the crate root of the module | F-15 |
| `crates/phairdlna-mac/src/ipc/client.rs`, `crates/phairdlna-mac/src/ipc/client/` | The local API client, error and token handling, and its test cases | F-15 |
| `crates/phairdlna-mac/src/ipc/http.rs`, `crates/phairdlna-mac/src/ipc/http/transport.rs` | HTTP message parsing and the bounded loopback socket transport | F-15 |
| `crates/phairdlna-mac/src/ipc/json.rs` | The shared JSON value and error types used to interpret API replies | F-15 |
| `crates/phairdlna-mac/src/ipc/snapshots.rs` | What the answers of the surface become | F-15 |
| `crates/phairdlna-mac/src/text/strings.rs` | The texts of the user interface, one resource file per language | F-15 |
| `crates/phairdlna-mac/src/text/strings/resource.rs` | Embedded translation resources, locale matching and resource parsing | F-15 |
| `crates/phairdlna-mac/src/text/strings/format.rs` | Named placeholder replacement for translated sentences | F-15 |
| `crates/phairdlna-mac/src/platform/` | The AppKit adapter: status menu, native overview and preferences windows (`desktop/windows.rs`), runtime bridge and workspace; server lifecycle controls are not integrated while OD-14/OD-15 remain open | F-15 |
| `crates/phairdlna-mac/src/platform/service_control.rs` | The mechanism that starts and stops the job `org.phairdlna.server` with `launchctl`; the mechanism is built, but no user-facing control calls it while OD-14/OD-15 remain open | F-15 |
| `crates/phairdlna-mac/tests/service_control.rs` | Acceptance checks for the commands of `launchctl`, the refusal of the service manager and the absence of any privilege in the control | F-15 |
| `crates/phairdlna-mac/src/platform/desktop/windows.rs`, `crates/phairdlna-mac/src/platform/desktop/settings.rs` | Main and preferences window lifecycle, inline initial-configuration guidance, diagnostics save-panel flow, and overview/expert settings saves | F-15 |
| `crates/phairdlna-mac/src/platform/main_window.rs` | The native overview window lifecycle and controls | F-15 |
| `crates/phairdlna-mac/src/platform/main_window/layout/` | Responsive card-based dashboard layout, wide default, editable settings toggle, grid calculation (`grid.rs`), card placement (`placement.rs`) and dynamic text reflow (`reflow.rs`) | F-15, UX-020 … UX-023 |
| `crates/phairdlna-mac/src/app/settings.rs` | Direct server settings management (device name, HTTP port) and atomic persistence | F-12, F-15 |
| `crates/phairdlna-mac/src/app/expert_settings.rs` | Typed expert configuration draft, field parsing and complete-candidate validation | F-12, F-15 |
| `crates/phairdlna-mac/src/platform/main_menu.rs` | The native application main menu bar at top-left (App, File, Window menus) | F-15 |
| `crates/phairdlna-mac/src/platform/main_window/layout.rs`, `crates/phairdlna-mac/src/platform/main_window/layout/reflow.rs`, `crates/phairdlna-mac/src/platform/main_window/layout/controls.rs` | Overview controls, interactive server steering, localized accessibility names and responsive vertical reflow | F-15 |
| `crates/phairdlna-mac/src/platform/main_window/layout/geometry.rs` | Pure document-height calculation that centers short content and preserves scroll height for long content | F-15 |
| `crates/phairdlna-mac/src/overview.rs` | Localized state-dependent content for the native server overview | F-15 |
| `crates/phairdlna-mac/tests/overview.rs` | Acceptance checks for checking, scanning, running, stopped and refused overview content | F-15 |
| `crates/phairdlna-mac/tests/accessibility_labels.rs` | Source contract for localized accessible names on dynamic overview values; VoiceOver output remains a manual check | F-15 |
| `crates/phairdlna-mac/tests/folder_actions.rs` | Negative checks that app folder actions remain disabled and cannot alter server configuration | F-15 |
| `crates/phairdlna-mac/tests/onboarding.rs` | Missing, malformed, empty and already-configured first-run decision coverage | F-15 |
| `crates/phairdlna-mac/src/platform/preferences_window/general.rs` | General preferences tab with read-only server values and shared folders | F-15 |
| `crates/phairdlna-mac/src/platform/preferences_window/roots.rs` | Read-only media-root presentation in preferences | F-15 |
| `crates/phairdlna-mac/src/platform/preferences_window/controls.rs` | Preference controls and standard text placement in preferences | F-15 |
| `crates/phairdlna-mac/src/platform/preferences_window/expert.rs` | Localized native expert settings form, help tooltips, stopped-server confirmation and save action | F-15 |
| `crates/phairdlna-mac/src/platform/preferences_window/expert/build.rs`, `crates/phairdlna-mac/src/platform/preferences_window/expert/build/choices.rs`, `crates/phairdlna-mac/src/platform/preferences_window/expert/build/fields.rs` | Responsive, grouped expert editor layout, localized dropdown options, translated help and inline save status | F-15 |
| `crates/phairdlna-mac/src/platform/preferences_window/tabs.rs` | Resizable outer viewport and tab construction for general, expert and About preferences | F-15 |
| `crates/phairdlna-mac/src/platform/preferences_window.rs`, `crates/phairdlna-mac/src/platform/about_tab.rs` | Preferences window lifecycle and About tab | F-15 |
| `crates/phairdlna-mac/tests/expert_settings.rs` | Typed-field, validation, stopped-state, confirmation, conflict and persistence checks for the expert editor | F-12, F-15 |
| `crates/phairdlna-mac/src/platform/bridge/selectors.rs` | Mapping from application actions to the AppKit selectors implemented by the bridge | F-15 |
| `crates/phairdlna-mac/src/platform/bridge/menu_items.rs` | Disabled status rows for non-action menu information | F-15 |
| `crates/phairdlna-mac/resources/` | Localized UI text, bundle metadata, the app-icon source artwork (`AppIcon-v2.png`) and its multi-resolution ICNS resource | F-15 |
| `crates/phairdlna-mac/tests/` | The acceptance criteria of F-15 — the client, the menu, the application, the worker, the views, the bundle and the network | F-15 |
| `crates/phairdlna-mac/tests/support/mod.rs`, `crates/phairdlna-mac/tests/support/locale_contract.rs`, `crates/phairdlna-mac/tests/support/locale_contract/expert.rs` | The reader of application source strings and the canonical locale-key/literal allowlists used by the F-15 locale checks | F-15 |
| `crates/phairdlna-mac/tests/strings/recovery_copy.rs` | Checks translated first-run and stopped-server recovery text against unavailable installer and app-control claims | F-15 |
| `qa/macos-usability-protocol.md` | Manual setup, keyboard, VoiceOver, text-size and read-only configuration acceptance protocol | F-15 |
| `qa/evidence/macos-state-matrix.md` | Recorded macOS state matrix, visual hierarchy, keyboard focus order and VoiceOver labels | F-15 |
| `qa/evidence/macos-27.2.1-overview-offline-before-fix.png` | Isolated preview screenshot documenting the offline overview issues observed before their source correction | F-15 |
| `qa/macos-service-access-protocol.md` | Real-Mac experiment for service identity, selected-folder scope, revocation and Local Network behavior | OD-15, F-22 AC-14 |
| `scripts/` | Repository gates and the requirement-view generator | F-19 |
| `scripts/build-lgpl-ffmpeg.sh` | Builds the slim universal LGPL-2.1+ FFmpeg binary for bundled live audio remuxing | F-07, F-19 |
| `scripts/package-macos-app.sh` | Builds the macOS app bundle, validates its PkgInfo marker and architecture slices, applies the selected code signature and verifies the bundle | F-15, F-19 |
| `scripts/release-macos-app.sh` | Requires Developer ID and a stored notarytool profile, then signs, notarizes, staples and checksums the macOS app | F-19 |
| `scripts/package-linux-deb.sh` | Packages standard unconfined Debian archive (`.deb`) with systemd service unit (PLT-016, M3.3) | F-13, F-20 |
| `scripts/soak.sh` | Automated soak and stability testing harness monitoring RSS, open descriptors, and thread counts | F-18 |
| `scripts/generate-release-artefacts.sh` | Builds the distribution tarball, AGPL §13 source offer, SHA-256 checksums and CycloneDX 1.5 SBOM | F-19, F-22 |
| `.github/workflows/` | Manual-only continuous integration | F-19 |
| `docs/` | The documentation tree | F-19 |
| `docs/99-archive/2026-11-19-dependency-license-review/` | Immutable copy and manifest of the prior approved dependency/licence review | F-19 |
| `docs/99-archive/2026-11-19-roadmap-v1.1/` | Immutable v1.1 roadmap snapshot, superseded by the DEC-075-aligned current plan | Project tracking |
| `docs/99-archive/2026-11-19-quality-gates-v1.0/` | Immutable approved v1.0 quality-gates baseline, preserved while QG-11 is expanded | F-19 |
| `docs/99-archive/2026-11-19-ci-policy-v1.0/` | Immutable approved v1.0 CI policy, preserved while current self-hosted runner coverage is recorded | F-19 |
| `docs/07-project/OPEN-DECISIONS.md` | Material owner decisions, including OD-18 for the ADR-0002 implementation discrepancy | F-19 |

> **A path moves into this table the day it exists.** Until then it belongs in the
> planned table below.

| `crates/phairdlna-admin/Cargo.toml` | Current repository file; add a focused ownership description when its module changes | F-14 |
| `crates/phairdlna-admin/src/.DS_Store` | Current repository file; add a focused ownership description when its module changes | F-14 |
| `crates/phairdlna-admin/src/routes/diagnostics.rs` | Current repository file; add a focused ownership description when its module changes | F-14 |
| `crates/phairdlna-admin/src/token/error.rs` | Current repository file; add a focused ownership description when its module changes | F-14 |
| `crates/phairdlna-admin/src/token/tests.rs` | Current repository file; add a focused ownership description when its module changes | F-14 |
| `crates/phairdlna-cli/Cargo.toml` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/resources/phairdlna.manifest` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/src/diagnostics/mod.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/src/diagnostics/surface.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/src/explain.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/src/main_parse.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/src/main_parse/option_error.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/src/serve/.DS_Store` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/src/serve/address.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/src/serve/http.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/src/serve/library.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/src/serve/log.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/src/serve/media.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/src/serve/mod.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/src/serve/pictures.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/src/serve/setup/configuration.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/src/serve/setup/discovery.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/src/serve/setup/http_server.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/src/serve/setup/socket.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/src/serve/setup/startup.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/src/serve/signal.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/src/serve/ssdp.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/src/serve/stream.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/src/serve/transfers.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/src/serve/watch.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/src/service/commands.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/src/service/layout.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/src/service/layout/tests.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/src/service/manager.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/src/service/manager/commands_builder.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/src/service/manager/status_reader.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/src/service/manager/tests.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/src/service/manager/windows.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/src/service/mod.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/src/service/notify.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/src/service/paths.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/src/service/plist.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/src/service/plist_parse.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/src/service/runner.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/src/service/tests.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/src/service/unit.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/src/setup/config_file.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/src/setup/conversation.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/src/setup/tests.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/tests/.DS_Store` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/tests/cli.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/tests/client_profiles.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/tests/if_range.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/tests/recovery_timeline.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/tests/release_artefacts.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/tests/remux_advertisement.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/tests/serve_recovery.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/tests/service.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/tests/ssdp_replay.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/tests/support/admin.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/tests/support/artwork.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/tests/support/mod.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/tests/support/soap.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-cli/tests/windows_manifest.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/.DS_Store` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/Cargo.toml` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/build.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/.DS_Store` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/catalogue/.DS_Store` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/catalogue/builder.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/catalogue/builder/scan.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/catalogue/builder/tests.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/catalogue/container.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/catalogue/identifier.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/catalogue/identity.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/catalogue/index/connection.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/catalogue/index/load.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/catalogue/index/mod.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/catalogue/index/permissions.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/catalogue/index/recovery.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/catalogue/index/rows.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/catalogue/index/schema.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/catalogue/index/store.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/catalogue/library.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/catalogue/library/cancellation.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/catalogue/library/helpers.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/catalogue/media.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/catalogue/metadata.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/catalogue/mime.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/catalogue/mod.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/catalogue/playlist.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/catalogue/roots.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/catalogue/scanner/encoding.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/catalogue/scanner/folder.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/catalogue/scanner/mod.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/catalogue/scanner/playlist.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/catalogue/scanner/walk.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/catalogue/sniff.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/catalogue/subtitle.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/catalogue/subtitle/tests.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/catalogue/tree.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/catalogue/update_id.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/catalogue/volumes.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/catalogue/volumes/tests.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/config/defaults.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/config/error.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/config/load.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/config/mod.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/config/paths.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/config/schedule.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/config/schema.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/config/sections.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/config/validate/admin.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/config/validate/library.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/config/validate/mod.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/diagnostics/mod.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/diagnostics/text.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/didl/mapping.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/didl/mapping/tests.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/didl/mod.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/didl/model.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/didl/policy.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/didl/protocol_info.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/didl/serializer.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/didl/uri.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/didl/value.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/didl/vocabulary.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/http/delivery.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/http/headers.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/http/mod.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/http/path.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/http/range.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/http/request.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/http/resolver.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/http/response.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/http/source.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/http/transfer.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/json.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/json/reader.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/lifecycle/mod.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/lifecycle/state.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/lifecycle/timeline.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/media/artwork/mod.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/media/artwork/types.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/media/cache.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/media/id3/mod.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/media/id3/picture.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/media/id3/tests.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/media/mod.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/media/mp4/atom.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/media/mp4/mod.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/media/mp4/tests.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/media/probe.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/media/probe/containers.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/media/sidecar.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/media/thumbnail.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/platform/change.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/platform/fs_watcher.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/platform/local.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/platform/memory.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/platform/mod.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/platform/network.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/platform/path.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/platform/path/tests.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/platform/traits.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/platform/unsupported.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/scheduler/clock.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/scheduler/inner.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/scheduler/limits.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/scheduler/mod.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/scheduler/pool.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/scheduler/pressure.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/scheduler/priority.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/scheduler/report.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/security/.DS_Store` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/security/access.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/security/containment.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/security/framing.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/security/host.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/security/limits.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/security/mod.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/security/redaction.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/security/redaction/tests.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/security/trusted.rs` | The clients that may make the server start a transcoder; the rule that reads an entry of `security.trusted_clients` and the matcher that decides whether a peer address is trusted (`S-01`) | F-01 … F-19 |
| `crates/phairdlna-core/src/ssdp/constants.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/ssdp/mod.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/ssdp/replay.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/ssdp/request.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/ssdp/request/tests.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/ssdp/targets.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/time.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/transcode/tests.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/upnp/.DS_Store` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/upnp/browse.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/upnp/connection_manager.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/upnp/content_directory.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/upnp/device.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/upnp/device_model.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/upnp/dispatcher.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/upnp/error.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/upnp/icon-120.png` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/upnp/metadata.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/upnp/mime.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/upnp/mod.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/upnp/page.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/upnp/scpd.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/upnp/scpd_connection_manager.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/upnp/scpd_content_directory.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/upnp/services.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/upnp/soap.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/xml/chars.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/src/xml/mod.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/tests/.DS_Store` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/tests/catalogue_identifiers.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/tests/catalogue_index.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/tests/config.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/tests/connection_manager.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/tests/content_directory.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/tests/content_directory_search.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/tests/device_description.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/tests/didl_escaping.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/tests/didl_lite.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/tests/didl_resource.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/tests/http_dlna_headers.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/tests/http_framing.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/tests/http_media.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/tests/http_negative.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/tests/http_path_containment.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/tests/http_range.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/tests/media_diagnostics.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/tests/network_recovery.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/tests/path_containment.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/tests/protocol_parity.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/tests/resource_bounds.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/tests/retry_backoff.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/tests/scpd.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/tests/soap_envelope.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/tests/soap_negative.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/tests/ssdp_hardening.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/tests/support/artwork.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/tests/support/catalogue.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/tests/support/didl.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/tests/support/index.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/tests/support/media.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/tests/support/mod.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/tests/support/volumes.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/tests/symlink_policy.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-core/tests/xml_hardening.rs` | Current repository file; add a focused ownership description when its module changes | F-01 … F-19 |
| `crates/phairdlna-mac/Cargo.toml` | Current repository file; add a focused ownership description when its module changes | F-15 |
| `crates/phairdlna-mac/resources/AppIcon-v2.icns` | Current repository file; add a focused ownership description when its module changes | F-15 |
| `crates/phairdlna-mac/resources/AppIcon-v2.png` | Current repository file; add a focused ownership description when its module changes | F-15 |
| `crates/phairdlna-mac/resources/AppIcon.icns` | Current repository file; add a focused ownership description when its module changes | F-15 |
| `crates/phairdlna-mac/resources/Info.plist` | Current repository file; add a focused ownership description when its module changes | F-15 |
| `crates/phairdlna-mac/resources/PhairDLNA.entitlements` | Current repository file; add a focused ownership description when its module changes | F-15 |
| `crates/phairdlna-mac/resources/PrivacyInfo.xcprivacy` | Current repository file; add a focused ownership description when its module changes | F-15 |
| `crates/phairdlna-mac/resources/de-DE.strings` | Current repository file; add a focused ownership description when its module changes | F-15 |
| `crates/phairdlna-mac/resources/en-GB.strings` | Current repository file; add a focused ownership description when its module changes | F-15 |
| `crates/phairdlna-mac/resources/en-US.strings` | Current repository file; add a focused ownership description when its module changes | F-15 |
| `crates/phairdlna-mac/resources/es-ES.strings` | Current repository file; add a focused ownership description when its module changes | F-15 |
| `crates/phairdlna-mac/resources/fr-FR.strings` | Current repository file; add a focused ownership description when its module changes | F-15 |
| `crates/phairdlna-mac/src/.DS_Store` | Current repository file; add a focused ownership description when its module changes | F-15 |
| `crates/phairdlna-mac/src/app/expert_settings/fields.rs` | Current repository file; add a focused ownership description when its module changes | F-15 |
| `crates/phairdlna-mac/src/app/expert_settings/fields/diff.rs` | Current repository file; add a focused ownership description when its module changes | F-15 |
| `crates/phairdlna-mac/src/app/expert_settings/fields/set.rs` | Current repository file; add a focused ownership description when its module changes | F-15 |
| `crates/phairdlna-mac/src/app/expert_settings/fields/values.rs` | Current repository file; add a focused ownership description when its module changes | F-15 |
| `crates/phairdlna-mac/src/ipc/client/errors.rs` | Current repository file; add a focused ownership description when its module changes | F-15 |
| `crates/phairdlna-mac/src/ipc/client/tests.rs` | Current repository file; add a focused ownership description when its module changes | F-15 |
| `crates/phairdlna-mac/src/ipc/client/token.rs` | Current repository file; add a focused ownership description when its module changes | F-15 |
| `crates/phairdlna-mac/src/platform/.DS_Store` | Current repository file; add a focused ownership description when its module changes | F-15 |
| `crates/phairdlna-mac/src/platform/bridge.rs` | Current repository file; add a focused ownership description when its module changes | F-15 |
| `crates/phairdlna-mac/src/platform/desktop.rs` | Current repository file; add a focused ownership description when its module changes | F-15 |
| `crates/phairdlna-mac/src/platform/desktop/scan_actions.rs` | Current repository file; add a focused ownership description when its module changes | F-15 |
| `crates/phairdlna-mac/src/platform/icon.rs` | Current repository file; add a focused ownership description when its module changes | F-15 |
| `crates/phairdlna-mac/src/platform/main_window/layout/grid.rs` | Current repository file; add a focused ownership description when its module changes | F-15 |
| `crates/phairdlna-mac/src/platform/main_window/layout/placement.rs` | Current repository file; add a focused ownership description when its module changes | F-15 |
| `crates/phairdlna-mac/src/platform/mod.rs` | Current repository file; add a focused ownership description when its module changes | F-15 |
| `crates/phairdlna-mac/src/platform/panels.rs` | Current repository file; add a focused ownership description when its module changes | F-15 |
| `crates/phairdlna-mac/src/platform/preferences_window/.DS_Store` | Current repository file; add a focused ownership description when its module changes | F-15 |
| `crates/phairdlna-mac/src/platform/preferences_window/general/cards.rs` | Current repository file; add a focused ownership description when its module changes | F-15 |
| `crates/phairdlna-mac/src/platform/preferences_window/general/folders.rs` | Current repository file; add a focused ownership description when its module changes | F-15 |
| `crates/phairdlna-mac/src/platform/status_item.rs` | Current repository file; add a focused ownership description when its module changes | F-15 |
| `crates/phairdlna-mac/src/platform/workspace.rs` | Current repository file; add a focused ownership description when its module changes | F-15 |
| `crates/phairdlna-mac/src/text/mod.rs` | Current repository file; add a focused ownership description when its module changes | F-15 |
| `crates/phairdlna-mac/tests/apple_silicon_native.rs` | Current repository file; add a focused ownership description when its module changes | F-15 |
| `crates/phairdlna-mac/tests/application.rs` | Current repository file; add a focused ownership description when its module changes | F-15 |
| `crates/phairdlna-mac/tests/bundle_metadata.rs` | Current repository file; add a focused ownership description when its module changes | F-15 |
| `crates/phairdlna-mac/tests/ipc_client.rs` | Current repository file; add a focused ownership description when its module changes | F-15 |
| `crates/phairdlna-mac/tests/menu.rs` | Current repository file; add a focused ownership description when its module changes | F-15 |
| `crates/phairdlna-mac/tests/no_egress.rs` | Current repository file; add a focused ownership description when its module changes | F-15 |
| `crates/phairdlna-mac/tests/presentation_modes.rs` | Current repository file; add a focused ownership description when its module changes | F-15 |
| `crates/phairdlna-mac/tests/strings.rs` | Current repository file; add a focused ownership description when its module changes | F-15 |
| `crates/phairdlna-mac/tests/universal_binary.rs` | Current repository file; add a focused ownership description when its module changes | F-15 |
| `crates/phairdlna-mac/tests/worker.rs` | Current repository file; add a focused ownership description when its module changes | F-15 |
### Planned layout

The remaining paths below are planned and do not yet exist. They show where future work
belongs.

| Planned path | Responsibility | Feature |
| --- | --- | --- |
| `crates/phairdlna-core/src/logging/` | Structured logging and redaction | F-13, F-16 |
| `crates/phairdlna-mac/src/platform/verify.rs` | The verification step that asks whether a client has found the server | F-15 |

### The scripts

| Script | Gate | State | What it does |
| --- | --- | --- | --- |
| `scripts/local-ci.sh` | the whole local set | **exists and runs** | Runs every local quality gate in order: format, clippy with the complexity lints, the workspace tests, the build without the administration surface, the no-`unsafe` gate, the file-size gate, the crate-boundary gate, the documentation-link gate, `cargo deny`, `cargo audit` and the requirement-view check |
| `scripts/check-file-size.sh` | QG-13 | **exists and runs** | Enforces the file-length budget |
| `scripts/check-doc-links.sh` | QG-11 | **exists and runs** | Resolves relative documentation links and current source paths in this index |
| `scripts/check-no-unsafe.sh` | QG-03 | **exists and runs** | Finds `unsafe` outside of comments; a file that carries the marker `gate: unsafe-exempt ADR-0013` is exempt, and only when the record exists |
| `scripts/generate_requirement_views.py` | CI step "Requirement views are current" | **exists and runs** | Generates the requirement index and the traceability matrix; `--check` fails when either view is out of date |
| `scripts/check-crate-boundaries.sh` | QG-28 | **exists and runs** | Fails when a crate depends "downwards" (ADR-0001, amended by ADR-0012) |
| `scripts/generate-release-artefacts.sh` | SUP-005, OPS-016 | **exists and runs** | Builds the release artefacts: the binary tarball with the licence and the readme, the AGPL §13 corresponding source of the build, the CycloneDX 1.5 bill of materials, a SHA-256 checksum per artefact and one `SHA256SUMS.txt` |
| `scripts/run-performance-benchmarks.py` | PERF-010, PERF-011 | **exists and runs** | Measures the budgets of the performance reference profile and writes `qa/perf/latest-benchmark-results.json` and `qa/perf/PERFORMANCE-REPORT.md` |
| `scripts/soak.sh` | QG-22 | **exists and runs** | Runs the soak and samples the resident memory, the open descriptors and the thread count into a CSV; the seven-day duration is still open |
| `scripts/run-device-interop-test.sh` | INT-001 … INT-003, INT-080 | **exists and runs** | Runs an end-to-end interoperability test against a running daemon: SSDP discovery, the HTTP endpoints, the SOAP ContentDirectory, a hierarchical browse, a full media delivery and HTTP range requests |
| `scripts/package-macos-app.sh` | PLT-014 | **exists and runs** | Builds the universal macOS application bundle with the arm64 and x86_64 slices |
| `scripts/release-macos-app.sh` | DEC-083 | **exists and runs** | Signs, notarizes, staples and verifies the macOS application and writes the checksums |
| `scripts/build-release-bundle.sh` | SUP-005 | **exists and runs** | Assembles the release bundle of the artefacts from the packaged app and the release assets |
| `scripts/package-linux-deb.sh` | PLT-016, SUP-005 | **exists and runs** | Builds the native, unconfined Debian package layout and archive |
| `scripts/device-matrix.sh` | QG-23 | planned | Records a device test in the interoperability matrix — the runner exists today as `scripts/run-device-interop-test.sh` |
