# PhairDLNA

**Privacy-first, cross-platform DLNA/UPnP AV media server built in Rust.**

Status: **active implementation; not release-ready** (status reconciled 2026-11-29).
The approved requirements baseline is implemented in part: the Rust
server, persistent media catalogue, local administration API, CLI and native macOS
application are present. Automated tests cover many server and application components;
they do not prove complete macOS usability or compatibility with physical TVs. See
[the current status report](docs/07-project/STATUS.md) and
[release blockers](docs/07-project/RELEASE-BLOCKERS.md).

## What PhairDLNA aims to be

A local media server for your own files: your television finds it on the network,
browses it and plays from it. It is free, advertising-free, tracking-free, needs no
account or cloud service, and does not need internet access during normal operation.

- macOS first; Linux and Windows are included in the Rust platform design.
- Direct play first; optional transcoding is deferred and off by default.
- Secure local-network defaults; the service is not exposed to the internet by default.
- Real-device compatibility is recorded separately from automated protocol tests.
- Documentation, security and reproducible verification are part of the product.

## Project documents

| I want to … | Read |
| --- | --- |
| understand the product | [Vision](docs/01-product/PRODUCT-VISION.md) · [Product requirements](docs/01-product/PRODUCT-REQUIREMENTS.md) · [Technical requirements](docs/01-product/TECHNICAL-REQUIREMENTS.md) |
| see every requirement | [Generated requirements index](docs/01-product/REQUIREMENTS-INDEX.md) (351 requirements) |
| understand the architecture | [Architecture](docs/02-architecture/ARCHITECTURE.md) · [Decision log](docs/00-governance/DECISION-LOG.md) · [ADRs](docs/02-architecture/adr/) |
| work on a feature | [Feature catalog](docs/01-product/FEATURE-CATALOG.md) · [Feature specifications](docs/03-features/) |
| check security and privacy | [Security model](docs/04-security/SECURITY-MODEL.md) · [Privacy model](docs/04-security/PRIVACY.md) |
| check quality and compatibility evidence | [Quality gates](docs/05-quality/QUALITY-GATES.md) · [Test strategy](docs/05-quality/TEST-STRATEGY.md) · [Interoperability matrix](docs/05-quality/INTEROPERABILITY-MATRIX.md) |
| read the full project audit | [Audit of 2026-11-30](docs/05-quality/reviews/AUDIT-2026-11-30.md) — 43 findings across functionality, usability, security, CI and documentation, each filed as an issue |
| see the plan and current state | [Roadmap](docs/07-project/ROADMAP.md) · [Status](docs/07-project/STATUS.md) · [Open decisions](docs/07-project/OPEN-DECISIONS.md) |
| build and verify the project | [Getting started](docs/06-development/GETTING-STARTED.md) · [Build and test](docs/06-development/BUILD-AND-TEST.md) |
| find where to change code | [WHERE_TO_CHANGE.md](WHERE_TO_CHANGE.md) |

## macOS application preview

The native macOS application is the graphical setup and administration surface; the
embedded browser interface has been removed. Its overview opens in a wide, two-column
layout and reflows to one column when narrowed. A settings button reveals the editable
server name and port on demand. Tooltips, accessibility names and save-result messages
are localized in the five included locales.

The app also displays server state, library and folder information, activity and
connection guidance. Preferences now include guided controls for global, non-secret
expert settings, grouped by topic with localized help and tooltips. A complete candidate
is validated and saved atomically only after the app sees the server stopped and the user
confirms it; the app explains that a restart is required for the values to take effect.
Per-folder exclusions and symlink overrides remain outside this form. The complete
first-run folder setup and app-managed service lifecycle remain unaccepted. The
current-source bundle is a developer build, not a release-verified installer. The latest
alpha is [`v0.1.0-alpha.64`](CHANGELOG.md); it is an owner-directed prerelease with open
acceptance gates. Its downloadable macOS app is now Developer ID signed and notarized;
see the release notes and
[current release checklist](docs/07-project/RELEASE-BLOCKERS.md).

To build a local Apple Silicon app bundle with an explicit ad-hoc signature (this local
build is not notarized and Gatekeeper may reject it):

```bash
SIGN_IDENTITY=- BUILD_UNIVERSAL=0 ./scripts/package-macos-app.sh
open target/bundle/PhairDLNA.app
```

The packaging script also supports a universal arm64/x86_64 bundle. See
[Getting Started](docs/06-development/GETTING-STARTED.md) for CLI setup and run
instructions. This alpha was published at the owner’s direction while release evidence
remains open. It is not production-ready or Apple-certified; consult the
[release checklist](docs/07-project/RELEASE-BLOCKERS.md) before using it with a media library.

## Build, test and run the CLI

```bash
git clone https://github.com/mazer666/PhairDLNA.git
cd PhairDLNA
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo test --workspace --doc
cargo run -p phairdlna-cli -- --help
cargo run -p phairdlna-cli -- setup
cargo run -p phairdlna-cli -- config validate
cargo run -p phairdlna-cli -- serve
```

For the full local gate set, use `./scripts/local-ci.sh`; commands and gate meanings
are documented in [Build and Test](docs/06-development/BUILD-AND-TEST.md).

## Evidence and limits

- Automated socket tests exercise SSDP, UPnP descriptions, SOAP browsing and HTTP media
  delivery. They do not substitute for a physical TV or receiver trial.
- Multiple roots, a persistent SQLite catalogue, artwork, playlists and sidecar
  subtitles have implementation and automated test coverage.
- The local gate set passed on the 2026-11-29 UI revision (`966aef0`). **The current
  HEAD does not pass it**: the lint gate, the complexity gate and three tests fail at
  `cda509d`, because no CI run has happened since 2026-11-15. See
  [the audit of 2026-11-30](docs/05-quality/reviews/AUDIT-2026-11-30.md) and the issues it
  raised.
- The universal app bundle passed its architecture and signature checks. The collapsed
  wide overview was visually inspected; settings-panel interaction, resized rendering,
  keyboard-only use and VoiceOver remain `NOT RUN`.
- Physical-device interoperability, the complete seven-day soak, final install and
  upgrade validation, source/provenance completion and release acceptance remain open.

## Licence

[AGPL-3.0-or-later](LICENSE) — the complete licence text is in `LICENSE`.
