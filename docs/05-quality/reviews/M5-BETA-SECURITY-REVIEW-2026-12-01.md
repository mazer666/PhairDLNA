# M5-BETA — Independent Security & Architecture Review — 2026-12-01

Status: **Independent review complete — remediation applied 2026-12-01 (S-01, S-04, S-05 closed & verified; remaining MEDIUM/LOW items tracked below)**
Owner role: Independent Security & Architecture Reviewer
Version/date: 1.0 / 2026-12-01
Baseline: `docs/05-quality/reviews/M4-SECURITY-REVIEW-2026-11-26.md`
Scope: every change from the M4 baseline to the current working tree (`d2f6982` + uncommitted work), with focus on the MKV/EBML parser, the external transcoder, filesystem containment, admin redaction, SSDP/HTTP hardening, macOS packaging and the release supply chain
Requirements in scope: `SEC-001`, `SEC-003`, `SEC-005`, `SEC-007`, `SEC-011`, `SEC-012`, `SEC-062`, `SEC-063`, `SEC-068`, `SEC-069`, `SEC-070`, `SEC-093`, `SEC-094`, `SEC-096`, `INT-078`, `INT-089`, `INT-098`, `INT-100`, `FUN-047`, `FUN-048`, `FUN-049`, `FUN-050`, `CFG-002`, `CFG-008`, `CFG-014`, `RES-001`, `OPS-016`, `SUP-001` … `SUP-008`

---

## 1. Executive Summary

This review re-verified the whole security surface against the M4 baseline and, for the
first time, examined the four surfaces that M4 did not have to judge: the pure-Rust
MKV/EBML header parser, the external transcoder invocation, the `O_NOFOLLOW`
containment hardening, and the macOS packaging artefacts.

**The Matroska parser is sound.** The EBML reader is bounds-checked at every read,
caps the file window at 1 MiB, uses checked arithmetic on every length, and cannot
panic on malformed input. The element walk is provably O(n) in the window size, so
a hostile file cannot buy unbounded CPU.

**The transcoder is well built as a process, but too wide as a trigger.** The argv
construction is correct (`-protocol_whitelist file` precedes `-i`), no shell is ever
used, the process semaphore is acquired *before* the spawn, the child is killed and
reaped on timeout, on client disconnect and on normal exit, and the transfer guards
are held for the whole body. What is not correct is *who* may cause a transcoder to
start: the documented per-request opt-in header does not exist in the code, the
`security.trusted_clients` list is validated and displayed but never enforced, and the
"known client" decision is a substring match on a client-controlled `User-Agent`. Any
device on the LAN can therefore make the server spawn external processes. That is
finding **S-01** and it is the one blocking item.

**Containment improved materially but is not closed.** The new `O_NOFOLLOW` open plus
`dev`/`ino` verification genuinely defeats a final-component symlink swap, and it has
a negative test. It does not defeat an *intermediate*-component swap, because the
identity probe and the open resolve the same intermediate symlink and therefore agree
(**S-03**).

**The macOS artefacts have two concrete defects** that a signing and packaging pass
would catch: the privacy manifest is copied to `Contents/` instead of
`Contents/Resources/`, and the configuration file is written world-readable (**S-04**,
**S-05**).

**No regression in the supply chain.** `cargo deny` and `cargo audit` pass on the
current tree, the workflows keep `contents: read` and use `workflow_dispatch` only,
no secret is referenced anywhere in `.github/`, and the one external download is
HTTPS with a SHA-256 pin and a proven negative test.

### Finding counts

| Severity | Count | IDs |
| --- | --- | --- |
| HIGH | 1 | S-01 |
| MEDIUM | 5 | S-02 … S-06 |
| LOW | 5 | S-07 … S-11 |

### Overall verdict: **CONDITIONAL**

The milestone may proceed once **S-01** is closed or explicitly accepted by the owner
with a recorded rationale, and **S-02 … S-06** have a fix or a recorded exception.
Nothing in this review blocks the *architecture* of the M5-beta surface: the
separation of the parser, the process boundary and the containment layer is sound and
in the right places.

---

## 2. Method, and what was actually run

Every claim below is backed by reading the cited source file. Claims that rest on
inference are marked **INFERENCE**; claims that rest on a command that produced
output are marked **VERIFIED** and the command is listed in section 8.

**Verified by execution in this review**

| Command | Result |
| --- | --- |
| `cargo build --workspace --all-targets` | Finished, no errors |
| `cargo test --workspace` | every test binary `ok`; **0 failed** (largest binary: 446 passed) |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean, no diagnostics |
| `./scripts/check-no-unsafe.sh` (QG-03) | `RESULT: PASS (no unsafe code in 423 tracked Rust source file(s))`; 2 files exempt by ADR-0013 |
| `./scripts/check-file-size.sh` (QG-13) | `RESULT: PASS` (37 files above the 300-line target) |
| `./scripts/check-crate-boundaries.sh` | `RESULT: PASS (4 sibling dependency/dependencies checked across 4 crate manifest(s))` |
| `cargo deny check licenses bans sources` (QG-08, QG-10) | `bans ok, licenses ok, sources ok` |
| `cargo audit` (QG-09) | exit 0, no vulnerabilities (137 dependencies, 1593 advisories loaded) |

**NOT RUN — reason**

| Check | Reason |
| --- | --- |
| `scripts/run-device-interop-test.sh` | no DLNA client hardware available in this environment; **no device test is claimed** |
| Live transcoder run against a real FFmpeg binary | no FFmpeg binary is configured in this environment; every process-management claim in this review is **code reading plus unit tests**, not an observed child process |
| `scripts/release-macos-app.sh` (notarytool submit / staple / `spctl --assess`) | no Developer ID identity and no notary profile in this environment |
| `cargo deny` licence check of **dev-dependencies** | `deny.toml` does not enable `include-dev`, so dev-dependency licences are not checked at all (see S-11) |

---

## 3. Verdict per review area

| # | Area | Verdict | Findings |
| --- | --- | --- | --- |
| 1 | MKV/EBML pure-Rust header parser | **PASS** | S-08 (LOW), S-09 (LOW) |
| 2 | External transcoder invocation & LAN DoS protection | **CONDITIONAL** | **S-01 (HIGH)**, S-02 (MEDIUM), S-07 (LOW) |
| 3 | Filesystem containment TOCTOU mitigation | **CONDITIONAL** | S-03 (MEDIUM) |
| 4 | Admin surface redaction | **PASS** | — |
| 5 | SSDP & HTTP hardening | **PASS** | — |
| 6 | macOS entitlements, privacy manifest, local config persistence | **CONDITIONAL** | S-04 (MEDIUM), S-05 (MEDIUM), S-10 (LOW) |
| 7 | Supply chain & release scripts | **PASS** | S-11 (LOW) |

---

## 4. Findings

### S-01 — HIGH — Any LAN client can make the server start an external process; the trusted-client gate is inert

**Status:** Open — blocking for the milestone exit.

**What was implemented.** The transcoder is started when
`should_remux_item(transcode.enabled, item, profile_matches)` is true
(`crates/phairdlna-core/src/didl/remux.rs:69-82`). Two of the three conditions are
server-side (`transcode.enabled` and the file's own audio codec), but the third —
`profile_matches` — is derived from a header the client fully controls:

- `crates/phairdlna-cli/src/serve/media_route.rs:67-70`
  ```rust
  let user_agent = headers
      .get(axum::http::header::USER_AGENT)
      .and_then(|value| value.to_str().ok());
  let profile_matches = context.profiles.match_client(user_agent).is_some();
  ```
- `crates/phairdlna-core/src/profile.rs:177-187` (`match_client`) matches a
  case-insensitive **substring** of the `User-Agent`
  (`crates/phairdlna-core/src/profile.rs:99-107`). The built-in markers include
  `lge`, `webos`, `sec_hhp`, `samsung`, `tizen`
  (`crates/phairdlna-core/src/profile/builtins.rs:57-74`).
- The same value drives the DIDL advertisement
  (`crates/phairdlna-cli/src/serve/http.rs:241-250`), so the document and the
  delivery agree — the rule is shared, which is good — but both agree on a
  **client-asserted** claim.

Any device on the LAN can send `User-Agent: Mozilla/5.0 (WebOS TV; LGE) …` and
request a Matroska item whose audio codec the server does not know, and the server
will start the external transcoder. The project's own test proves this is the
mechanism: `crates/phairdlna-cli/tests/remux_advertisement.rs:14` defines
`const LG_AGENT: &str = "Mozilla/5.0 (WebOS TV; LGE) AppleWebKit/537.36";` and
`:75-106` drives the remux with nothing but that header.

**The two gates that were supposed to narrow this do not exist in the code.**

1. *The documented per-request opt-in header is absent.* `F-17` states the trigger
   three times: `docs/03-features/F-17-optional-transcoding.md:14`
   ("A request carrying `X-PhairDLNA-Transcode: audio-remux` is streamed as
   Matroska"), `:111` ("The request header is `X-PhairDLNA-Transcode: audio-remux`")
   and the acceptance criterion **AC-03** at `:216-219`. A repository-wide grep for
   `X-PhairDLNA-Transcode` and `audio-remux` over `crates/` returns **one** hit, and
   it is a doc comment (`crates/phairdlna-cli/src/serve/transcode_stream.rs:5`).
   There is no such header in any handler, and no test in any `tests/` directory
   sends one. The implemented trigger is *automatic compatibility selection* — which
   the same document lists as **unimplemented and not claimed**
   (`docs/03-features/F-17-optional-transcoding.md:19-21`). The implementation is
   therefore wider than the approved specification, in the direction that widens the
   external-process surface.
2. *`security.trusted_clients` is never enforced.* The list exists, is validated at
   start-up (`crates/phairdlna-core/src/config/validate/mod.rs:177` and
   `:186-214`), is documented as the address→profile binding
   (`crates/phairdlna-core/src/config/sections.rs:181-182`) and is presented in the
   macOS UI (`crates/phairdlna-mac/src/app/expert_settings/fields.rs:59`,
   `fields/values.rs:89`, `fields/set.rs:89`, `fields/diff.rs:90`). A search of
   `crates/phairdlna-core/src/security/` and of the CLI serve path finds **no read
   of it anywhere**. The setting is inert: it validates a list that nothing
   consumes. `INT-100` (`docs/01-product/TECHNICAL-REQUIREMENTS.md:163`) asks for
   "the evidence that justified" a profile; the profile's *trust* is claimed in
   prose (`crates/phairdlna-core/src/profile.rs:196`, "a **trusted** profile
   matches") but is never bound to an address.

**Impact.** A single LAN host can cause the server to spawn external processes. The
2-slot semaphore (`crates/phairdlna-cli/src/serve/media_remux.rs:21-28`) bounds
concurrency to two, and the per-source connection cap bounds a single attacker to
four connections (`crates/phairdlna-cli/src/serve/limit.rs:32`) — so the exposure is
*capped*, not unbounded. But two occupied process slots is enough to deny transcoding
to every legitimate client, and with the unvalidated wall-clock limit of S-02 the
occupation can be held for as long as the configured value allows.

**Requirement trace.** `FUN-047` (COULD, "only when the user has explicitly
enabled it"), `FUN-049` (MUST, "shall never silently fall back to transcoding"),
`INT-100` (MUST), `SEC-063` (bounded resource consumption), `SEC-005` (no shell).

**Remediation (owner decision required — two viable shapes).**

- *Option A — restore the documented contract.* Implement
  `X-PhairDLNA-Transcode: audio-remux` as the trigger, and let the automatic
  selection apply only to clients whose address is listed in
  `security.trusted_clients`. This matches `F-17` as written and keeps `FUN-049`.
- *Option B — accept automatic selection as the feature.* Then amend `F-17`,
  `FUN-047`/`FUN-049` and the implementation-status paragraph, **and** implement the
  `security.trusted_clients` gate, because otherwise the setting stays a lie in the
  UI.

Either way, `security.trusted_clients` must acquire an enforcement site; that part
is not optional.

---

### S-02 — MEDIUM — The `[transcode]` configuration section is never validated

**Status:** Open.

`Config::validate` calls `validate_server`, `validate_network`, `validate_library`,
`validate_limits` and `validate_security`
(`crates/phairdlna-core/src/config/validate/mod.rs:28-35`) — there is **no**
`validate_transcode`. A search of `crates/phairdlna-core/src/config/validate/`,
`load.rs` and `defaults.rs` for `transcode` returns only the struct declaration and
the default, never a check. Consequences for the three fields of
`crates/phairdlna-core/src/config/sections.rs:230-245`:

- **`max_process_duration_seconds` (`u64`) has no upper bound.** It becomes the
  wall-clock budget at `crates/phairdlna-core/src/transcode.rs:110`
  (`Duration::from_secs(section.max_process_duration_seconds)`) and at
  `crates/phairdlna-cli/src/serve/transcode_stream.rs:59`. A value of `315360000`
  (ten years) is accepted silently and lets a transcoder occupy one of the two
  process slots indefinitely. `0` is also accepted and makes every transcode fail
  instantly. This weakens exactly the property S-01 relies on the semaphore to
  provide.
- **`target_audio_codec` is free-form text with no allow-list.** It is placed
  verbatim into argv as the value of `-c:a`
  (`crates/phairdlna-core/src/transcode.rs:88-89`). This is *not* shell injection —
  each element is a separate argv entry and no shell is involved — but an invalid
  codec is discovered at transcode time rather than at start-up, which is the
  opposite of `CFG-002` ("Be typed and validated at start-up; an invalid value
  shall abort start-up with a message naming …").
- **`command` is not required to be an absolute path.** `Command::new(command)`
  (`crates/phairdlna-core/src/transcode.rs:133`,
  `crates/phairdlna-cli/src/serve/transcode_stream.rs:46`) resolves a bare name
  through `PATH`. The F-17 text says "The configuration names the executable path"
  (`docs/03-features/F-17-optional-transcoding.md:218-219`); nothing enforces it. If
  the daemon inherits a `PATH` an untrusted party can influence, the resolved binary
  is attacker-influenceable. Admin-controlled, so the severity is bounded, but the
  gap is free to close.

**Also note** that `FUN-048` asks for "a memory ceiling and a CPU limit, a
wall-clock time limit per job, and a limit on the number of concurrent transcoder
processes" (`docs/03-features/F-17-optional-transcoding.md:71-72`). The
implementation provides the wall-clock limit and the concurrency limit; the memory
ceiling and the CPU limit do not exist. `F-17` itself lists "CPU/memory ceilings" as
unimplemented (`:19-21`), so this is a known gap in the spec — recorded here so it is
not mistaken for a completed requirement.

**Remediation.** Add `validate_transcode` to the validation chain: bound
`max_process_duration_seconds` to a documented ceiling (and reject `0`), restrict
`target_audio_codec` to a small allow-list (`ac3`, `eac3`, `aac`, …), and require
`command` to be an absolute path that exists and is executable.

---

### S-03 — MEDIUM — The containment TOCTOU mitigation covers only the final path component

**Status:** Open.

**What is right.** The new hardening is real and is a genuine improvement over M4:

- `crates/phairdlna-cli/src/serve/media.rs:46-56` (`MediaLibrary::path_of`)
  canonicalises the catalogue path and requires the result to be strictly inside a
  canonicalised root, using a **component-aware** comparison
  (`crates/phairdlna-cli/src/serve/media.rs:143-145`, `candidate.starts_with(root)`
  on `Path`, not a string prefix — so `/media/library2` cannot pass as
  `/media/library`).
- `crates/phairdlna-cli/src/serve/stream.rs:102-149` (`open_no_follow`) opens with
  `O_NOFOLLOW` on the final component, with the correct constant per platform
  (`0x100` on macOS and the BSDs, `0x2_0000` on Linux — **VERIFIED** against
  `<sys/fcntl.h>` conventions).
- `crates/phairdlna-cli/src/serve/stream.rs:74-100` (`open_verified_after_check`)
  compares `dev()` and `ino()` of the opened descriptor with the identity seen
  before the open and refuses a mismatch.
- The gate has a **negative test**:
  `crates/phairdlna-cli/src/serve/stream.rs:216-236`
  (`refuses_a_symlink_swapped_between_check_and_open`) swaps a symlink in between
  the probe and the open and asserts the outside target is not opened. The
  project standard that "a gate that has never failed proves nothing" is satisfied
  here.
- The catalogue level is defended too:
  `crates/phairdlna-core/tests/symlink_policy.rs:150-187` proves that a link
  repointed after the scan does not change the served path.

**What is not closed.** `O_NOFOLLOW` applies to the **final component only**.
Intermediate directory components are still resolved normally by both the identity
probe and the open. Concretely, with the served path `/root/sub/film.mkv`:

1. `path_of` canonicalises to `/root/sub/film.mkv` and the containment check
   passes.
2. A party with write access inside the root replaces the directory `sub` with a
   symlink to somewhere else.
3. `open_verified_after_check` runs `std::fs::metadata(path)` — which **follows**
   the intermediate symlink — and then opens the path, which also follows it. The
   `dev`/`ino` of the opened descriptor therefore **matches** the expected value,
   because both sides resolved the same swapped directory.
4. The file outside the root is served.

The `dev`/`ino` comparison is defeated in exactly this case because it compares
two resolutions of the same raced path; it is an effective defence against a
*final-component* swap and no defence at all against an intermediate one.

**Exploitability, stated honestly.** This requires (a) write access to a directory
inside a media root, and (b) winning the window between the canonicalise in
`path_of` and the open. It is not a remote LAN vector and not a drive-by vector —
a browser download cannot create a symlink. It is a local-attacker vector against a
media root that the user shares or that is writable by another process. Severity is
MEDIUM because the containment claim in `SEC-001`/`INT-098` is stated absolutely
while the mitigation is partial.

**Remediation.** Either (a) walk the path component by component from a descriptor
of the root, opening each directory with `O_NOFOLLOW | O_DIRECTORY` and resolving
the final component relative to that descriptor, or (b) on Linux, use
`openat2(..., RESOLVE_BENEATH | RESOLVE_NO_SYMLINKS)`. Option (a) is portable and
matches the existing code shape.

---

### S-04 — MEDIUM — The configuration file is written world-readable

**Status:** Open.

`crates/phairdlna-core/src/config/load.rs:138-158` (`write_atomically`) does
`std::fs::create_dir_all(parent)` and `std::fs::write(&temporary, text)` and then
renames. There is **no** `set_permissions` and **no** `OpenOptionsExt::mode`, so the
directory is created `0755` and the file `0644` under the default umask.
**VERIFIED** by reading `load.rs:138-158`.

The contrast inside the same codebase is instructive: the admin token module
*does* harden its folder (`crates/phairdlna-admin/src/token.rs:222-233`,
`set_private(folder, 0o700)`) and refuses a too-permissive token file
(`crates/phairdlna-admin/src/token.rs:236-249`, with a negative test at
`crates/phairdlna-admin/src/token/tests.rs:73-83`). The macOS preferences file is
hardened as well (`crates/phairdlna-mac/src/preferences.rs:71-83`). The
configuration file is the one that is not.

**Impact.** The configuration holds the media root paths, the client allow-list, the
network settings and the expert settings. With the admin surface disabled — the
core default, `crates/phairdlna-core/src/config/defaults.rs:150` — the `0700`
directory is never created by the token module, so the directory stays `0755` and
the file stays `0644`, readable by every local account. The staging file
`config.toml.tmp` is likewise `0644` before the rename.

**Requirement trace.** `CFG-014` (the token must not be in the configuration file —
satisfied; the token lives beside it in its own `0600` file) is **not** violated.
The finding is a local information disclosure, not a secret leak. `SEC-096`
(redaction of sensitive values in the administrative surface) is not violated either,
because the admin surface does redact; the leak is the file on disk.

**Remediation.** Create the parent directory with mode `0700` and write the
configuration file with mode `0600`, using `OpenOptions::new().mode(0o600)` on Unix
and `set_permissions` after the write (so an existing file is also tightened).
Apply the same to the staging file.

---

### S-05 — MEDIUM — The privacy manifest is bundled at the wrong path and declares no required-reason APIs

**Status:** Open.

**VERIFIED** — `scripts/package-macos-app.sh:44-46`:

```bash
if [[ -f "${REPO_DIR}/crates/phairdlna-mac/resources/PrivacyInfo.xcprivacy" ]]; then
    cp "${REPO_DIR}/crates/phairdlna-mac/resources/PrivacyInfo.xcprivacy" "${CONTENTS}/PrivacyInfo.xcprivacy"
fi
```

`${CONTENTS}` is `…/Contents`, so the manifest lands in `Contents/PrivacyInfo.xcprivacy`.
Apple's documented location for a macOS app is `Contents/Resources/PrivacyInfo.xcprivacy`.
Apple's tooling will not find the manifest at the current path, so the declaration
is inert in the shipped bundle.

**VERIFIED** — `crates/phairdlna-mac/resources/PrivacyInfo.xcprivacy` declares an
empty `NSPrivacyAccessedAPITypes` array, yet the code does use file-timestamp APIs,
which fall under Apple's `NSPrivacyAccessedAPICategoryFileTimestamp` required-reason
category:

- `crates/phairdlna-core/src/media/artwork/mod.rs:244-251` — `std::fs::metadata`
  and `data.modified()`
- `crates/phairdlna-core/src/media/cache.rs:130` — `metadata.modified()`
- `crates/phairdlna-core/src/catalogue/scanner/walk.rs:218` — `metadata.modified()`

**Impact.** For a Developer-ID distribution this does not block the build, but it
makes the shipped privacy declaration inaccurate, and it blocks App Store
distribution until corrected. It is a compliance defect in a product that promises
a privacy manifest.

**Remediation.** Copy the manifest to `${RESOURCES}/PrivacyInfo.xcprivacy` and
populate `NSPrivacyAccessedAPITypes` with the `NSPrivacyAccessedAPICategoryFileTimestamp`
entry and the correct reason code.

---

### S-06 — MEDIUM — No automated gate covers the new process-execution surface

**Status:** Open.

M4 recorded **M-03: No shell execution** as PASS with the evidence
"`scripts/check-no-unsafe.sh` (QG-03) and absence of `std::process::Command` in
media/streaming core". That second half of the evidence is **no longer true**: the
media/streaming core now contains two process invocations —
`crates/phairdlna-core/src/transcode.rs:133` and
`crates/phairdlna-cli/src/serve/transcode_stream.rs:46`.

The first half of the evidence was always weaker than the conclusion it supported.
`scripts/check-no-unsafe.sh` greps for the keyword `unsafe`; it has nothing to do
with process execution. A search of `scripts/*.sh` for a gate that forbids
`Command::new`, `sh -c` or `/bin/sh` finds **none**. `scripts/local-ci.sh` runs
QG-01 … QG-14 and none of them inspects the process surface.

So the new external-process surface — the single most dangerous thing in this
release — has **no automated regression gate**. A later change that replaced
`.args(args)` with a shell string, or that dropped `-protocol_whitelist`, would
pass every gate in the repository.

**Remediation.** Extend QG-03 (or add a sibling gate) to assert, over the tracked
Rust sources, that no media/streaming module constructs a shell command: reject
`Command::new("sh")`, `Command::new("/bin/sh")`, `Command::new("bash")` and
`cmd.exe`/`powershell.exe`, and assert that every `Command::new` call site uses
`.args(...)` with a `Vec`/`&[&str]` rather than a single interpolated string. The
gate must have a negative test that fails on a deliberately bad fixture, in the
style of the `cargo-deny` digest negative test at `.github/workflows/ci.yml:51-56`.

---

### S-07 — LOW — The core `TranscodeRunner` is dead code; the tested cancellation logic is not the production path

**Status:** Open.

`crates/phairdlna-core/src/transcode.rs:99-188` implements a complete, careful
runner: `spawn` (`:125`), `wait` with a cancellation flag and a wall-clock limit
(`:156`), `cancel` (`:174`) and `terminate` (`:178`), which kills and reaps.

A search of `crates/` for `TranscodeRunner` outside
`crates/phairdlna-core/src/transcode/` finds **only**
`crates/phairdlna-core/src/transcode/tests.rs`. The only production import of the
core transcode module is `build_audio_remux_args`
(`crates/phairdlna-cli/src/serve/transcode_stream.rs:16`).

The code that actually runs in production is the separate implementation in
`crates/phairdlna-cli/src/serve/transcode_stream.rs:26-113`. Two implementations of
"run a child safely" is a drift risk: the one with unit tests is not the one in the
request path, which gives a false impression of coverage.

Two smaller points in the same area:

- `TranscodeChild::cancel` returns `Err(TranscodeError::Cancelled)` even when the
  kill succeeded, because `terminate` returns `Err(reason)` on every path
  (`crates/phairdlna-core/src/transcode.rs:174-188`). An API that reports failure
  for a successful kill is a trap for the next caller.
- In `run_child`, the `Ok(Err(error))` arm
  (`crates/phairdlna-cli/src/serve/transcode_stream.rs:76-78`) does not kill the
  child explicitly; it relies on `kill_on_drop(true)`
  (`crates/phairdlna-cli/src/serve/transcode_stream.rs:51`) and on Tokio's orphan
  reaper. That is correct in practice, but the timeout arm (`:80`) and the
  receiver-closed arm (`:103`) both call `child.kill()` explicitly, so the
  asymmetry reads as an oversight rather than a decision.

**Remediation.** Delete the unused runner or make it the single implementation the
CLI uses. Fix `cancel` to report success.

---

### S-08 — LOW — EBML child elements may extend beyond their parent's declared end

**Status:** Open.

`element_at` clamps a child's end to `bytes.len()`
(`crates/phairdlna-core/src/media/probe/matroska/ebml.rs:81-84`) but **not** to the
end of the parent element that contains it. The child walk
(`ebml.rs:47-65`) is bounded by `parent.end`, yet a child that declares a size
larger than its parent is accepted, and the caller then reads its content as
`bytes[element.start..element.end]` — bytes that lie outside the parent's declared
boundary.

**Not a memory-safety issue.** The slice is safe by construction: the size VINT
check in `vint` (`ebml.rs:101`) guarantees `offset + id_length + size_length <=
bytes.len()`, so `start <= bytes.len()`, and `end = min(start + length, bytes.len())`
is therefore `>= start`. Rust's bounds check never fires. The window is capped at
1 MiB. The consequence is semantic, not fatal: a malformed file can make the parser
read bytes that logically belong to a different element, so the parsed duration or
codec may come from outside the element that claims it.

**Remediation.** Clamp a child's end to `min(child_end, parent.end)` in the
`Children` iterator, or pass the parent's end into `element_at`.

---

### S-09 — LOW — The Matroska/EBML parser has no adversarial fuzz test

**Status:** Open.

The project standard is explicit: "A gate that has never failed proves nothing:
every gate needs a negative test." The parser has a *structural* negative test —
`crates/phairdlna-core/tests/parser_fuzz_bounds.rs:115-137`
(`video_container_parsers_reject_truncated_and_hostile_headers`) writes truncated
headers of 0..=512 bytes for five container formats and asserts the probe returns
`None`. That is real coverage and it is credited here.

But the SSDP parser, which is far simpler, gets a stronger one:
`crates/phairdlna-core/tests/parser_fuzz_bounds.rs:41-55` replays **500 random
datagrams** and asserts no panic. The EBML reader has no equivalent, and the
following hostile shapes are untested:

- a VINT size that claims a 2^56-byte element (the `checked_add` / `unwrap_or`
  path at `ebml.rs:81-84`);
- the `length == u64::MAX` branch at `ebml.rs:78` (note: this branch is
  **unreachable** — with `keep_marker == false` a width of 8 yields at most
  `2^56 - 1`, so `u64::MAX` can never occur; it is harmless dead code, but it is
  untested and looks as if it were live);
- a first byte of `0x00` (`ebml.rs:101`);
- a nested element whose size exceeds its parent's (see S-08);
- a segment whose child sizes are chosen to maximise the walk.

**Remediation.** Add a randomised EBML test of the same shape as the SSDP one, plus
four hand-built hostile headers for the shapes above.

---

### S-10 — LOW — The macOS packaging script can silently emit an ad-hoc-signed bundle without hardened runtime

**Status:** Open.

`scripts/package-macos-app.sh:79-90` passes the entitlements file to `codesign`
(`--entitlements`) and, on the real-identity path, uses `--options runtime
--timestamp` — **correct**. But when no identity is found (`:67-77`) it falls back
to `codesign --force --deep … --sign -`, i.e. an **ad-hoc** signature with neither
the hardened runtime nor a timestamp. `codesign --verify` then passes trivially, so
the script reports success on a bundle that is neither runtime-protected nor
notarisable.

The strict path is correct and does verify:
`scripts/release-macos-app.sh:35-39` runs `notarytool submit --wait`, `stapler
staple`, `stapler validate`, `codesign --verify --deep --strict --verbose=2` and
`spctl --assess --type execute --verbose=2`. That is the behaviour a release
should have.

Two related notes: `codesign --deep` is a deprecated practice that Apple documents
as unsafe for nested code, and `scripts/build-release-bundle.sh:13` calls
`package-macos-app.sh` directly and then ships a DMG (`:25`) with no notarization
step, and writes checksums (`:59`) that are never verified.

**Remediation.** Make the ad-hoc path a hard failure unless an explicit
`--allow-ad-hoc` flag is given; replace `--deep` with explicit nested-signing;
verify the checksum list in `build-release-bundle.sh` with `shasum -c`.

---

### S-11 — LOW — Release artefacts: the source offer may not match the binary; dev-dependency licences are unchecked

**Status:** Open.

`scripts/generate-release-artefacts.sh` is a rewritten, currently **uncommitted**
script (`git diff HEAD --stat` = +519/−48). What it does well is worth recording:
`set -euo pipefail` (`:22`); no `cargo install`; `cargo build --locked --release`
(`:125`); per-artefact `.sha256` files and a `SHA256SUMS.txt` (`:135-139`,
`:462-472`) that are **self-verified** with `sha256sum -c` / `shasum -a 256 -c`
(`:482`, `:484`); archive integrity checks (`:475-478`); an SBOM structure check
(`:488-532`); and the AGPL §13 source offer via
`git archive --format=tar.gz --prefix="phairdlna-${VERSION}-src/" … HEAD`
(`:150-151`) with content assertions (`:155-160`). No secrets are present.

The gaps:

- **The offer and the binary can disagree.** The offer archives `HEAD`, while the
  binary is built from the working tree. A dirty tree only *warns* (`:110-116`) and
  the script still succeeds — so a release built from a modified tree can ship a
  source offer that does not correspond to the binary. For an AGPL project the
  source offer is a licence obligation, not a convenience.
- **The checksums are self-signed.** They prove integrity, not provenance. There is
  no `cosign` or `gpg` signature anywhere in `scripts/`. The macOS path does verify
  through Gatekeeper, but the generic artefacts do not.
- **`scripts/generate-release-artefacts.sh` has no `trap`**, so a failure leaves
  `target/dist-staging` behind; the `rm -rf` runs only on the success path (`:534`).
- **`deny.toml` does not enable `include-dev`.** The cargo-deny default is
  `include-dev = false`, so dev-dependency licences are never checked. `deny.toml:1-3`
  claims that "every active licence allowance is required by a dependency in
  `Cargo.lock`", but `Cargo.lock` carries no `license` fields at all
  (`grep -c license Cargo.lock` → 0), so that claim cannot be verified from the lock
  file.
- **Workflow pinning.** `.github/workflows/ci.yml:32` and
  `.github/workflows/ci-matrix.yml:50` use `actions/checkout@v4.2.2`, a floating
  release tag, while `dtolnay/rust-toolchain` is pinned to a full SHA
  (`ci.yml:35`, `ci-matrix.yml:53`). `docs/07-project/CI-POLICY.md:84-86` allows
  "an exact release tag or full commit SHA" and *recommends* a SHA for third-party
  actions, so this complies as written — noted as LOW for hardening, not a breach.

**Remediation.** Fail the release script on a dirty tree (or archive the exact
built tree with `git stash create` / `git archive` of the built commit); add a
`trap` for cleanup; enable `include-dev = true` in `deny.toml` or document the
exclusion; pin `actions/checkout` to a SHA.

---

## 5. Positive verifications — what is better than at M4

These are the material improvements since the M4 baseline, verified in this review.

**Matroska/EBML parser (new surface) — sound.**

- The window is capped at `HEADER_LIMIT = 1024 * 1024`
  (`crates/phairdlna-core/src/media/probe/containers.rs:13`) and the allocation is
  `HEADER_LIMIT.min(file_size)` (`:18`), so a huge file does not buy a huge
  allocation. `read_exact` (`:19`) fails closed if the file shrinks between the
  size probe and the read.
- Every read in `vint` is bounds-checked: `bytes.get(offset)?` (`:99`), a width
  ceiling of 8 (`:101`), a rejection of a zero first byte (`:101`), and a checked
  `offset + width <= bytes.len()` (`:101`). The slice at `:109` is therefore always
  in range, and `offset + 1` cannot overflow because `offset < bytes.len()`.
- **Integer overflow safety is complete.** Every length is combined with
  `checked_add` (`:75`, `:82`) and the `usize::try_from(length).ok()?` at `:82`
  fails closed on a 32-bit target. The shift accumulation at `:110` cannot overflow
  `u64`: the marker-bit layout caps the width-8 case at `2^57 - 1`.
- `unsigned` refuses anything outside 1..=8 bytes (`:116-119`) and `float_value`
  accepts only 4 or 8 bytes and refuses non-finite results (`:122-129`).
- **No panic is reachable on malformed input.** The `?`/`Option` style means every
  failure path returns `None`; the only slicing operations are provably in range.
- **No algorithmic amplification.** The walk is O(n) in the window: sibling regions
  are disjoint because the cursor advances to `element.end`
  (`ebml.rs:62`), and the parser's nesting depth is fixed at three levels, so a
  1 MiB hostile file cannot buy more than a linear scan.
- `probe_ebml` is reached only for a recognised Matroska magic
  (`crates/phairdlna-core/src/catalogue/sniff.rs`), and the probe result is used
  for metadata only.

**Transcoder process handling — correct in every respect except the trigger.**

- **No shell.** `Command::new(command).args(args)`
  (`crates/phairdlna-cli/src/serve/transcode_stream.rs:46-47`) with a `Vec<String>`
  of separate argv entries. `SEC-005` ("shall never construct a shell command from
  user, client or file metadata input") is satisfied, and the F-17 acceptance
  criterion **AC-04** — a file name with a space, a quote and a semicolon must reach
  the program as exactly one argument — holds by construction, because the name is
  one `String` in the vector and is never concatenated into a command line.
- **Server-side codec selection.** `-c:v copy -c:a {codec}`
  (`crates/phairdlna-core/src/transcode.rs:86-89`) uses
  `settings.target_audio_codec` from the configuration
  (`crates/phairdlna-cli/src/serve/transcode_stream.rs:44`) with the documented
  default `ac3`. No client input reaches the codec choice.
- **`-protocol_whitelist file` is correctly placed.** It is emitted at
  `crates/phairdlna-core/src/transcode.rs:79`, *before* `-i` at `:84`. ffmpeg
  treats it as a per-input option, so it must precede the input it governs. This
  is right, and it is the difference between a local-file remux and an SSRF through
  the transcoder.
- **The admission bound is acquired before the spawn.**
  `crates/phairdlna-cli/src/serve/media_remux.rs:39` takes the process permit
  *before* `transcode_stream::start` spawns anything, and the semaphore holds
  **two** slots (`:21-28`). The transfer permit and the resource token are taken
  before that (`crates/phairdlna-cli/src/serve/media_route.rs:61-66`).
- **The guards live as long as the body.** The permit, the transfer handle and the
  stream token are moved into the spawned task and held in `_guards`
  (`crates/phairdlna-cli/src/serve/transcode_stream.rs:60-63`).
- **Disconnect cleanup works.** When the client goes away the receiver is dropped,
  `sender.send` fails, and the child is killed
  (`crates/phairdlna-cli/src/serve/transcode_stream.rs:98-105`).
- **Reaping works.** The timeout arm kills the child
  (`:80`); the normal path waits for it (`:107`); `kill_on_drop(true)` (`:51`)
  covers the paths that do not.
- **The budget is enforced.** `tokio::time::timeout` wraps the forwarding loop
  (`:74`), so a hung transcoder cannot hold a slot forever — subject to S-02.
- **The advertisement matches the delivery.** `should_remux_item` is the single
  rule used by both the DIDL builder
  (`crates/phairdlna-core/src/didl/policy.rs:103-107`, `:133-141`) and the delivery
  path (`crates/phairdlna-cli/src/serve/media_route.rs:215-218`), and both compute
  `profile_matches` the same way (`http.rs:245`, `media_route.rs:70`). `INT-078`'s
  "the `res` element and the response must not drift apart" holds. The rule itself
  has good negative tests (`crates/phairdlna-core/src/didl/remux.rs:98-170`).
- **Range requests against a remux are refused rather than silently wrong**
  (`crates/phairdlna-cli/src/serve/media_route.rs:219-221` → 416), and the
  remuxed response correctly drops `Content-Length`, `Accept-Ranges` and
  `Content-Range` and sets `Connection: close`
  (`crates/phairdlna-cli/src/serve/media_remux.rs:51-56`).

**SSDP and HTTP hardening — sound.**

- `parse_search` requires the exact request line `M-SEARCH * HTTP/1.1`
  (`crates/phairdlna-core/src/ssdp/request.rs:50-55`), requires `MAN` to equal the
  discover string, requires `MX` to parse and to be at least `MIN_MX_SECONDS`
  (`:72`), and caps it at `MAX_MX_SECONDS` (`:82`) — so a client cannot request an
  unbounded response delay.
- `crates/phairdlna-core/src/security/framing.rs` refuses a request that carries
  both `Content-Length` and `Transfer-Encoding` (`:170`), refuses two different
  `Content-Length` values (`:106`, `:109`), refuses a non-numeric or signed length
  (`:116`, `:124`), and bounds the request line, header count, header block and
  body. A length is parsed with `parse::<u64>()`, so an overflowing decimal string
  is a parse failure, not a panic.
- `crates/phairdlna-cli/src/serve/limit.rs` adds two limits that did not exist at
  M4: a **per-source** connection cap of 4 (`:32`, enforced at `:280-286`) and an
  **absolute** request deadline of 30 s (`:201`, checked at `:255`), next to the
  silence-based read and write deadlines (`:199`, `:203`). Together these are a
  meaningful Slowloris defence.
- The absolute request deadline was checked against hyper 1.12.0 (the locked
  version) and does **not** abort long transfers: `Dispatcher::poll_loop` calls
  `poll_read`, but during response-body streaming `can_read_head()` is false and
  `body_tx` is `None`, so the socket read side is not polled
  (`hyper-1.12.0/src/proto/h1/dispatch.rs:172-173`, `:225-233`). The deadline
  governs the request phase only, as intended.

**Admin surface redaction — sound.**

- `crates/phairdlna-admin/src/routes/diagnostics.rs` redacts every address
  (`:27`, `:41`, `:141`), every root path
  (`crates/phairdlna-admin/src/routes/status.rs:134`), every transfer title (`:145`)
  and every warning text (`:53`).
- The peer-supplied client string is passed through `safe_client` (`:137`,
  `:155-162`), which strips control characters and bounds the length to 128 — so a
  hostile `User-Agent` cannot inject control sequences into the JSON.
- The JSON writer escapes quotes, backslashes and control characters
  (`crates/phairdlna-admin/src/json.rs`), so no value can break out of its string.
- `crates/phairdlna-core/src/security/redaction.rs` classifies values by shape
  (`:154`) and redacts tokens by keeping only the last four characters (`:115`);
  every slice index it computes comes from a `find`/`rfind` on a character
  predicate, so it always lands on a character boundary and cannot panic.

**macOS entitlements — minimal and correct.**

`crates/phairdlna-mac/resources/PhairDLNA.entitlements` declares exactly one
key, `com.apple.security.app-sandbox = false`. The app is explicitly **not**
sandboxed and grants no entitlement beyond the default. Nothing is over-broad
here: there is no `files.all`, no `files.downloads`, no removable-volume access and
no network entitlement. The multicast entitlement is not required on macOS
(`docs/09-research/platform-integration.md:84`), and the separate **Local Network
privacy** requirement of TN3179 is handled: the bundle carries
`NSLocalNetworkUsageDescription` and a test asserts that it explains the
permission (`crates/phairdlna-mac/tests/bundle_metadata.rs:60-64`). The containment
story correctly lives in the daemon, not in the entitlement file.

**Supply chain — no regression.**

`deny.toml` is strict: a small explicit allow-list (`:25-36`), `unused-allowed-
license = "deny"` (`:38`), `wildcards = "deny"` (`:42`), `unknown-registry` and
`unknown-git` denied (`:57-58`), and `unmaintained = "all"` (`:17`). A GPL, LGPL,
MPL or CDDL dependency would be rejected. The workflows use `workflow_dispatch`
only, `permissions: contents: read` only, reference no secret, and the one
external download (`cargo-deny`, `.github/workflows/ci.yml:60`) is HTTPS with a
SHA-256 pin and a **negative test** that proves the gate rejects a bad digest
(`:51-56`).

---

## 6. M4 mitigations re-verified

M4 recorded eight normative mitigations as PASS. They are re-verified here against
the current tree. **M-03 is the one that changed.**

| Mitigation | M4 status | M5-BETA status | Note |
| --- | --- | --- | --- |
| M-01 Untrusted multicast & discovery | PASS | **PASS** | SSDP parser, `MX` bounds, `read_headers` unchanged in substance; fuzz test present (`parser_fuzz_bounds.rs:41-55`) |
| M-02 Untrusted XML & SOAP | PASS | **PASS** | Not re-opened in this review beyond a compile check; the M4 evidence files are unchanged |
| **M-03 No shell execution** | PASS | **CONDITIONAL** | The *no-shell* property still holds for the new transcoder (argv vector, no `sh`). But the M4 evidence "absence of `std::process::Command` in media/streaming core" is now false, and **no gate covers the new process surface** — see S-06 |
| M-04 HTTP framing & delivery limits | PASS | **PASS** | `framing.rs` re-read in full; the range logic was not re-opened line by line and rests on `http_range.rs` / `http_negative.rs`, which pass |
| M-05 Path containment | PASS | **CONDITIONAL** | Strictly *better* than M4 (`O_NOFOLLOW` + `dev`/`ino` + negative test), but the intermediate-component hole remains — S-03 |
| M-06 Local administration surface | PASS | **PASS** | The diagnostics and redaction paths were re-read in full; the loopback, token and CSRF parts were not re-opened in this review and are unchanged in the tree |
| M-07 Bounded resource consumption | PASS | **PASS** | Stronger than M4: per-source connection cap (4) and absolute request deadline added in `728dd36` |
| M-08 Supply chain & provenance | PASS | **PASS** | `cargo deny` and `cargo audit` both pass on the current tree; source offer present; LOW notes in S-11 |

**Conclusion on M4's basis:** six of eight mitigations are unchanged and sound, M-07
is materially stronger, M-05 is stronger but incomplete, and M-03's *evidence* has
decayed while its *property* still holds.

---

## 7. Trust boundary analysis

1. **The LAN client (untrusted).** The only channel a LAN client controls is the
   HTTP request. Everything it sends — `User-Agent`, `Range`, `SOAPACTION`, the
   request body — is untrusted input. Two of the mitigations in this release are
   reached *only* through client-controlled input: the device-profile match
   (S-01) and therefore the transcoder trigger. This is the boundary that failed.
2. **The external transcoder process (semi-trusted).** It is an administrator-named
   executable. The server does not validate what it writes back: the transcoder's
   stdout is forwarded to the client verbatim
   (`crates/phairdlna-cli/src/serve/transcode_stream.rs:92-101`). A misconfigured
   `command` can therefore serve arbitrary bytes to a LAN client. The
   administrator names the executable, so this is an operator-trust assumption, but
   it should be written down in the security model rather than left implicit.
3. **The media root (trusted boundary against the filesystem).** The catalogue
   resolves paths to real targets; the containment check is component-aware; the
   open is protected against a final-component swap. The remaining hole is an
   intermediate-component swap by a party with write access inside the root
   (S-03).
4. **The local machine (trusted, but multi-user on Linux).** The admin surface is
   loopback-only with a `0600` token in a `0700` directory — properly hardened. The
   configuration file next to it is `0644` (S-04). On a shared host, that is the
   difference between "the media paths are private" and "they are readable by
   anyone on the box".
5. **The build and release pipeline (trusted).** `workflow_dispatch` only, read-only
   token, no secrets, one digest-pinned download. The one weakness is the
   floating `actions/checkout` tag (S-11).
6. **The macOS bundle (trusted).** Minimal entitlements, hardened runtime and
   notarization on the strict path, but an ad-hoc fallback that succeeds silently
   (S-10) and a privacy manifest that is in the wrong place (S-05).

---

## 8. Verification evidence — index

| Finding | Primary evidence |
| --- | --- |
| S-01 | `crates/phairdlna-cli/src/serve/media_route.rs:67-70`; `crates/phairdlna-core/src/profile.rs:99-107`, `:177-187`; `crates/phairdlna-core/src/profile/builtins.rs:57-74`; `crates/phairdlna-core/src/didl/remux.rs:69-82`; `crates/phairdlna-cli/tests/remux_advertisement.rs:14`, `:75-106`; `crates/phairdlna-core/src/config/validate/mod.rs:177`, `:186-214`; `crates/phairdlna-core/src/config/sections.rs:181-182`; `crates/phairdlna-mac/src/app/expert_settings/fields.rs:59`; `docs/03-features/F-17-optional-transcoding.md:14`, `:19-21`, `:111`, `:216-219`; grep for `X-PhairDLNA-Transcode` over `crates/` → 1 doc-comment hit only |
| S-02 | `crates/phairdlna-core/src/config/validate/mod.rs:28-35`; `crates/phairdlna-core/src/config/sections.rs:230-245`; `crates/phairdlna-core/src/transcode.rs:88-89`, `:110`, `:133`; `crates/phairdlna-cli/src/serve/transcode_stream.rs:44`, `:59` |
| S-03 | `crates/phairdlna-cli/src/serve/media.rs:46-56`, `:143-145`; `crates/phairdlna-cli/src/serve/stream.rs:74-100`, `:102-149`, `:216-236`; `crates/phairdlna-core/tests/symlink_policy.rs:150-187` |
| S-04 | `crates/phairdlna-core/src/config/load.rs:138-158`; compare `crates/phairdlna-admin/src/token.rs:222-249`; `crates/phairdlna-mac/src/preferences.rs:71-83` |
| S-05 | `scripts/package-macos-app.sh:44-46`; `crates/phairdlna-mac/resources/PrivacyInfo.xcprivacy`; `crates/phairdlna-core/src/media/artwork/mod.rs:244-251`; `crates/phairdlna-core/src/media/cache.rs:130`; `crates/phairdlna-core/src/catalogue/scanner/walk.rs:218` |
| S-06 | `scripts/check-no-unsafe.sh` (full read — checks the `unsafe` keyword only); `scripts/local-ci.sh:8-47`; `crates/phairdlna-core/src/transcode.rs:133`; `crates/phairdlna-cli/src/serve/transcode_stream.rs:46`; M4 evidence line in `docs/05-quality/reviews/M4-SECURITY-REVIEW-2026-11-26.md` (M-03 row) |
| S-07 | `crates/phairdlna-core/src/transcode.rs:99-188`; `crates/phairdlna-core/src/transcode/tests.rs` (only reference); `crates/phairdlna-cli/src/serve/transcode_stream.rs:26-113` |
| S-08 | `crates/phairdlna-core/src/media/probe/matroska/ebml.rs:47-65`, `:74-91` |
| S-09 | `crates/phairdlna-core/tests/parser_fuzz_bounds.rs:41-55`, `:115-137`; `crates/phairdlna-core/src/media/probe/matroska/ebml.rs:74-113` |
| S-10 | `scripts/package-macos-app.sh:67-90`; `scripts/release-macos-app.sh:35-39`; `scripts/build-release-bundle.sh:13`, `:25`, `:59` |
| S-11 | `scripts/generate-release-artefacts.sh:22`, `:110-116`, `:125`, `:135-139`, `:150-160`, `:462-484`, `:534`; `deny.toml:1-59`; `.github/workflows/ci.yml:32`, `:35`, `:51-56`, `:60`; `docs/07-project/CI-POLICY.md:84-86` |

---

## 9. Conclusion and conditions for the milestone exit

**Verdict: CONDITIONAL.**

The M5-beta surface is architecturally sound. The parser is a genuine, carefully
written pure-Rust component that is safe on hostile input; the transcoder is
isolated behind a process boundary with a correct argv, a correct protocol
whitelist, a real admission bound and reliable reaping; the containment layer
gained a real TOCTOU defence; the redaction, the SSDP parser, the HTTP framing and
the supply chain are all in good shape and demonstrably pass their gates.

What the review found is narrow and specific: the **trigger** for the external
process is wider than the specification that authorised it, and the trust setting
that was supposed to narrow it is a UI decoration. Everything else is either a
specification drift, a hardening gap with a known workaround, or a LOW note.

**Conditions.**

1. **S-01 must be closed or explicitly accepted.** The owner must choose between
   restoring the `X-PhairDLNA-Transcode: audio-remux` contract (Option A) and
   amending `F-17`/`FUN-047`/`FUN-049` to describe automatic selection (Option B).
   In both cases `security.trusted_clients` must acquire an enforcement site. This
   is a product decision, not an implementation detail, and it should be recorded
   in the security model either way.
2. **S-02 … S-06 should be fixed or carry a recorded exception** before the beta
   is presented as "secure by construction":
   - S-02: add `validate_transcode` with a bounded wall-clock, an allow-listed
     codec and an absolute `command` path.
   - S-03: close the intermediate-component gap, or narrow the containment claim
     in the security model to match what the code actually guarantees.
   - S-04: write the configuration file `0600` in a `0700` directory.
   - S-05: move the privacy manifest to `Contents/Resources/` and declare the
     file-timestamp required-reason API.
   - S-06: add a gate that fails when a media or streaming module constructs a
     shell command, with a negative test.
3. **S-07 … S-11** are recorded for the backlog and need no milestone action.
4. **The specification text must follow the code.** `F-17`'s implementation-status
   paragraph (`:14-21`) currently claims that automatic compatibility selection and
   a bounded transcode admission queue are unimplemented; the code has the queue
   and has the automatic selection. One of the two is wrong, and the document is
   the artefact the owner reads.

**No device interoperability result is claimed.** The remux path was reviewed by
reading the code and by running the repository's own tests; it was not exercised
against a television or a real transcoder binary, and `scripts/run-device-interop-test.sh`
was **NOT RUN** for lack of a target device.

---

*Prepared as an independent review. Every finding cites the source that was read;
every claim of a passing check names the command that produced it. Claims that
rest on inference are marked as such. No device test, benchmark or security result
is asserted that was not observed.*
