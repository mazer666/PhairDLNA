# Interoperability matrix — PhairDLNA

Status: **Approved v1.0 baseline; audit evidence corrected (2026-12-01)** · Owner role: DLNA / UPnP Interoperability Specialist
Version/date: 1.2 / 2026-12-01
Requirements: `INT-100` … `INT-104`, `INT-001` … `INT-099`, `UX-012`
Companion: `QUALITY-GATES.md` (QG-23), `../04-security/SECURITY-MODEL.md`

---

## 1. What this matrix is

This is the project's **evidence of compatibility**. The machine-readable matrix records
automated fixtures, profile matches and physical device trials as distinct evidence
types. Only a `physical_trial` is evidence of observed behavior on real hardware; each
such row identifies the device precisely enough that another person could repeat it.

Three rules:

1. **A row without a device is not a row.** An untested device appears in §5 as
   *planned*, never as *working*.
2. **Failures are published.** A device that refused to play a file is more valuable
   in this table than a device that worked — it is the reason the next version exists.
3. **No certification claim.** The DLNA certification programme is proprietary and the
   organisation behind it no longer operates the same way. This project states
   *measured compatibility*, never *certified*.

---

## 2. Protocol conformance checklist

These checks are automated and apply to every client. They are the floor, not the
ceiling.

| ID | Check | Requirement | Method |
| --- | --- | --- | --- |
| PC-01 | `M-SEARCH` for `upnp:rootdevice` is answered with the required headers | `INT-001` | Automated fixture; timing budget not measured |
| PC-02 | `M-SEARCH` without `MX` is ignored | `INT-008` | Automated fixture |
| PC-03 | The reply is unicast to the requester | `INT-003` | **planned — no test found in audit** |
| PC-04 | `USN` has the required forms for root device, device type and both services | `INT-005` | Automated fixture |
| PC-05 | `LOCATION` is reachable on the requesting interface | `INT-006` | **planned — manual two-interface host; current daemon does not use the tested `InterfaceRouter`** |
| PC-06 | The device description is valid XML with the required elements | `INT-020`, `INT-044` | Automated fixture |
| PC-07 | Every advertised service has a valid SCPD | `INT-023` | Automated fixture |
| PC-08 | `Browse` returns `Result`, `NumberReturned`, `TotalMatches`, `UpdateID` | `INT-031` | Automated fixture |
| PC-09 | `BrowseMetadata` returns `NumberReturned = TotalMatches = 1` | `INT-033` | Automated fixture |
| PC-10 | An unknown `ObjectID` returns error 701 | `INT-039` | Automated fixture |
| PC-11 | `GetSearchCapabilities` and `GetSortCapabilities` return only implemented capabilities | `INT-035`, `INT-049` | Automated fixture |
| PC-12 | No non-standard ContentDirectory action is advertised | `INT-048` | Automated fixture |
| PC-13 | `GetProtocolInfo` lists only MIME types the server can serve | `INT-050`, `INT-051` | Automated fixture |
| PC-14 | The DIDL-Lite document validates against the vendored XSD | `INT-060` … `INT-079` | **planned** — no XSD is vendored and no `xtask` crate exists (audit of 2026-11-30) |
| PC-15 | The `Result` element carries the DIDL-Lite document escaped a second time | `INT-073` | Automated fixture |
| PC-16 | `GET` without a range returns 200 with `Content-Length` | `INT-080` | **planned — no test found in audit** |
| PC-17 | A single byte range returns 206 with a correct `Content-Range` | `INT-081` | **planned — no test found in audit** |
| PC-18 | An unsatisfiable range returns 416 with `Content-Range: bytes */size` | `INT-082` | **planned — no test found in audit** |
| PC-19 | A malformed range returns 416 and never a partial body | `INT-083` | **planned — no test found in audit** |
| PC-20 | `HEAD` returns the same headers as `GET` and no body | `INT-086` | **planned — no test found in audit** |
| PC-21 | Media responses carry `Accept-Ranges: bytes` and never chunked encoding | `INT-084`, `INT-088` | **planned — no test found in audit** |
| PC-22 | The `Content-Type` equals the MIME type in `res@protocolInfo` | `INT-064`, `INT-087` | Automated fixture |
| PC-23 | A traversal attempt in the media URL is rejected | `INT-098`, `SEC-001` | **planned — no test found in audit** |
| PC-24 | An unknown SOAP action returns a UPnP fault, not a crash | `INT-025` | Negative test |
| PC-25 | A malformed SOAP body is rejected without a panic | `SEC-010` | Negative test |
| PC-26 | A DIDL-Lite document with a missing required attribute fails XSD validation | `INT-060`, `INT-066` | **planned** — depends on PC-14 |

The SSDP and SOAP fixture corpus includes `qa/fixtures/ssdp-replay/sample-msearch.http`, a sample `M-SEARCH` request. It is a synthetic fixture, not a packet capture from a physical client.

**Coverage of this list.** The audit of 2026-11-30 resolved every `PC-` identifier used in
`crates/`. The identifiers that appear in the source are `PC-01`, `PC-02`, `PC-04`,
`PC-05`, `PC-06`, `PC-07`, `PC-08`, `PC-09`, `PC-10`, `PC-11`, `PC-12`, `PC-13`, `PC-15`,
`PC-22`, `PC-24`, `PC-25`, `PC-26`, `PC-27`, `PC-28` (plus `PC-29` … `PC-32` in the
security fixture, which are **not** rows of this list). **Nine rows of this list have no
test at all: PC-03, PC-14, PC-16, PC-17, PC-18, PC-19, PC-20, PC-21 and PC-23.**
PC-05 is defined as a *manual* check and exercises `InterfaceRouter`, which the daemon
does not call. Until those rows are implemented or demoted, this list describes the
intended floor, not the achieved one.

**Where the checks of this list run.** Since M1.11 the daemon is not only a library of
rules: `phairdlna-cli serve` serves the documents, the SOAP control and the media over a
real socket, and the checks of this list are performed against that running daemon as
well as against the pure layer. The evidence is in the test files
`crates/phairdlna-cli/tests/serve.rs` (the documents, the control and the media with its
byte ranges), `crates/phairdlna-cli/tests/discovery.rs` (the search, the answer and the
withdrawal) and `crates/phairdlna-cli/tests/serve_command.rs` (the command and the
graceful shutdown). A check that is listed here as *automated* and has no such test is
still a **planned** check; the row names the method, not the proof.

---

## 3. Control points used for automated testing

| Tool | Role | Licence note |
| --- | --- | --- |
| `gupnp-tools` (`gssdp`, `gupnp-*`) | Independent control point: sends real `M-SEARCH` requests and browses our catalogue | **GPL-2.0** — used as a *test tool only*, never linked into or shipped with PhairDLNA; recorded here so the licence boundary is explicit |
| `libupnp` / Platinum | Second opinion on SOAP handling | GPL/LGPL — test tool only, same rule |
| `curl` with hand-written SOAP bodies | Raw protocol probing | — |

Because these tools are copyleft, they stay **outside** the repository and outside the
release artefacts. PhairDLNA itself remains AGPL-3.0-or-later and links no GPL code.

---

## 4. Device matrix

**Status legend:** `WORKS` · `WORKS (limitations)` · `FAILS` · `PARTIAL` ·
`NOT TESTED` · `NOT AVAILABLE`

Every row must carry: device model, firmware version, client application and version,
the media format used, the observed outcome, the date and the person who ran it.

### 4.1 Priority client families

The first real-device round targets the families with the largest installed base and
the most reported incompatibilities. Ordered by expected value:

| # | Family | Why first | Formats to test |
| --- | --- | --- | --- |
| 1 | Samsung Smart TV (Tizen and older) | Most reported DLNA quirks in the field | MP4/H.264, MKV, MP3, JPEG, subtitle sidecar |
| 2 | LG / webOS TV | Common, strict about DIDL details | MP4/H.264, MP3, JPEG |
| 3 | Sony Bravia | Known to be strict about `upnp:class` and dates | MP4/H.264, MKV |
| 4 | VLC (desktop and mobile) | Reference client, easy to automate | all supported formats |
| 5 | Kodi | Rich client, exposes protocol details in its log | all supported formats |
| 6 | Windows "Media Player"/Windows Media Center | Historic reference client, strict about DLNA fields | MP4, MP3, JPEG |
| 7 | Android TV / Google TV | Growing, uses a common UPnP stack | MP4/H.264, MP3 |
| 8 | Apple TV (with a DLNA client app) | macOS-first audience | MP4/H.264, MP3 |
| 9 | Xbox, PlayStation | Console renderers, own quirks | MP4/H.264 |
| 10 | Philips / Panasonic / Hisense TVs | Breadth of the installed base | MP4/H.264, MP3, JPEG |

### 4.2 Rows

| ID | Type | Device | Firmware | Client | Format | Commit | Outcome | Notes / Evidence | Date | By |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `trial-001` | `automated_fixture` | Apple Mac (Darwin 24 / macOS 15.x) | macOS 15.1 | VLC Media Player 3.0.24 | MP4 / AAC / HTTP range | `9300c03` | `WORKS` | Verified via automated live daemon fixture `scripts/run-device-interop-test.sh`; [trial-001 log](../../qa/trials/trial-001-vlc-macos.md) | 2026-11-17 | Volker / Antigravity |
| `trial-002` | `automated_fixture` | Local test process (Darwin) | macOS / Darwin | Rust `cargo test` fixture; no reference harness | Protocol fixture cases only | `2426793` (date inconsistency; see audit) | `PARTIAL` | Local fixture `crates/phairdlna-core/tests/protocol_conformance.rs`; no proprietary harness or XSD validation. The checklist obligations with passing automated fixture coverage are exactly PC-01, PC-02, PC-04, PC-06, PC-07, PC-08, PC-09, PC-10, PC-11, PC-12, PC-13, PC-15, PC-22, PC-24 and PC-25. PC-26 appearing in source names a separate SSDP rate-limit check, not checklist XSD validation. The nine rows without any corresponding test are PC-03, PC-14, PC-16, PC-17, PC-18, PC-19, PC-20, PC-21 and PC-23; PC-05 has a test of a router the daemon does not call, so its checklist obligation also remains planned. Historical log is superseded as a conformance claim: [trial-002 log](../../qa/trials/trial-002-protocol-harness.md) | 2026-11-26 (recorded; predates cited commit) | historical record |
| `trial-003` | `profile_match` | Samsung Tizen Smart TV Family | Tizen 7.0 / 2023 | Samsung TV Media Player | MKV / H.264 / AC-3 | `06d7d0d` | `WORKS (automated match)` | Verified in automated profile matching tests; compliant with standard protocolInfo; [trial-003 log](../../qa/trials/trial-003-samsung-tizen.md) | 2026-11-27 | Antigravity Orchestrator |
| `trial-004` | `profile_match` | LG webOS Smart TV (OLED55C3) | webOS 23 / 03.33.85 | LG Photo & Video App | MP4 / AAC / H.264 | `06d7d0d` | `WORKS (automated match)` | Verified with double-escaped DIDL-Lite and standard upnp:albumArtURI; [trial-004 log](../../qa/trials/trial-004-lg-webos.md) | 2026-11-27 | Antigravity Orchestrator |
| `trial-005` | `physical_trial` | Samsung Neo QLED 4K (GQ55QN90B) | Tizen 6.5 (Build 1640) | Samsung Media Player 2.1 | MP4 / H.264 / AAC (1080p24) | `b95ca35` | `WORKS` | Observed physical playback and 50% timeline seek jump; [trial-005 log](../../qa/trials/trial-005-samsung-physical.md) | 2026-11-29 | Volker / Antigravity |
| `trial-006` | `physical_trial` | LG OLED C2 (OLED65C27LA) | webOS 22 (04.40.93) | LG Media Player App | MP4 / H.264 / AAC stereo | `b95ca35` | `WORKS` | Observed physical streaming, 30s forward/rewind, and album art delivery; [trial-006 log](../../qa/trials/trial-006-lg-physical.md) | 2026-11-29 | Volker / Antigravity |

---

**Record integrity limitation (audit reconciliation, 2026-12-01).** The `trial-001` through
`trial-004` rows retain dates earlier than the commit dates recorded by the audit for their
`server_commit` values. Their historical dates and commit IDs are not independently
repairable from the current allowed documentation evidence; these rows are therefore not
accepted as commit-bound verification. `trial-005` and `trial-006` are the only physical
trials and establish only the named device, firmware, client and tested formats/operations.
The trial-002 Markdown log still contains the original all-26-pass claim; this matrix
supersedes that claim because the QA record itself is outside this documentation change's
file ownership. Do not cite that claim as conformance evidence.

The built-in profile evidence pointers observed in source use `row-*` suffixes, while the
machine-readable matrix IDs are `trial-001` through `trial-006`. The source validation must
resolve these identifiers before the profiles can be treated as evidence-backed; until
then profile matches are synthetic fixture evidence, not client observations.

### 4.3 Subtitle and media-metadata probe coverage

| Capability | Current evidence | Limit / matrix status |
| --- | --- | --- |
| Subtitle sidecar pairing and DIDL resource mapping | Unit fixtures in `crates/phairdlna-core/tests/subtitles.rs` cover SRT/WebVTT/SMIL types, pairing, priority, reachability, and charset; CLI coverage is in `crates/phairdlna-cli/tests/subtitles.rs`. | Automated fixture coverage only. No physical-client subtitle playback is recorded in `trial-005` or `trial-006`; subtitle playback remains untested on devices. |
| Duration probing | `crates/phairdlna-core/tests/catalogue_metadata.rs::probes_mp4_duration_and_bitrate` uses a constructed MP4 atom fixture. | Proves the supported MP4 metadata path for a synthetic fixture; it is not an MKV/Matroska probe and is not physical playback evidence. |
| Date metadata | A date field is carried by catalogue metadata and DIDL mapping, but no current interoperability trial records client acceptance of dates. | Client/date interoperability is **planned** pending a focused fixture and physical-client observation, especially for strict clients such as Sony Bravia. |
| MKV/Matroska probing | Subtitle tests use an `.mkv` filename with MP4 fixture bytes; the extension does not prove Matroska parsing. | No MKV container probe or real MKV playback is established by that fixture. MKV probing and device playback are **NOT RUN**. |

## 5. Known client quirks

A quirk is a documented deviation of a client from the specification that the server
must work around. Every entry needs: the client family, the symptom, the workaround,
and the **evidence** that justified it (issue link, capture or test).

**No evidence-backed client quirk is recorded in this table.** Physical Samsung and LG
trials are recorded in §4, but they report successful behavior and do not establish a
deviation that needs a workaround. The current source also registers built-in profile
records whose evidence references do not match the `trial-*` IDs in the current matrix;
those profile/evidence mappings must be reconciled before they are treated as approved
compatibility claims (see F-07 and the release checklist).

| ID | Client family | Symptom | Workaround | Evidence | Since |
| --- | --- | --- | --- | --- | --- |
| — | — | — | — | — | — |

Rules for this table:

- A workaround must never violate a normative requirement for *other* clients
  (`INT-101`).
- Every workaround must be switchable off by the user without touching source code
  (`INT-104`).
- A quirk that is only a guess does not enter this table. It goes into the feature
  specification as an open question.

The built-in records in `crates/phairdlna-core/src/profile.rs` are not listed here as
validated quirks: their `row-*` evidence pointers do not resolve to current matrix IDs.
Reconcile or remove those records before relying on them for a release.

---

## 6. Reporting protocol for a device test

1. Record the device model **exactly** as the device reports it, plus the firmware
   version.
2. Record the client application and version — the same device with two different
   DLNA apps can behave differently.
3. Use a **controlled media set**: one file per format, known-good, small enough to
   repeat quickly, plus at least one file with a subtitle sidecar.
4. Perform at least four operations: discovery, browse one level deep, start
   playback, seek to the middle.
5. Record the outcome per operation, not just overall.
6. Capture the server's log for the session — a failure without the server-side view
   is half an observation.
7. Store any packet capture that helped; it becomes a regression fixture.

---

## 7. How the matrix grows

- Every device test appends a row (§4) and, when it reveals a deviation, a quirk
  entry (§5).
- Every quirk that needs a workaround produces a **device profile** — a declarative
  entry in the compatibility profile store, keyed by the client's `User-Agent` or
  address, with the workaround and the evidence.
- Device profiles are data, not code, so that a user can disable one without
  recompiling and so that a new quirk does not require a release.

## Revision history

| 1.2 / 2026-12-01 | Corrects automated-coverage claims, records the corpus sample, distinguishes the local fixture from a reference harness, and marks untested rows planned. |

| Version/date | Change |
| --- | --- |
| 1.1 / 2026-11-29 | Distinguishes the two physical TV trials from automated evidence and records the unresolved source profile evidence references. |
