# Release policy — PhairDLNA

Status: **Approved v1.0 baseline; current release notes v1.5 (2026-12-01)** · Owner role: Lead / Release Manager
Version/date: 1.5 / 2026-12-01
Blockers: `../07-project/RELEASE-BLOCKERS.md` · Gates: `../05-quality/QUALITY-GATES.md`
Prepared Beta candidate: **`0.1.0-beta.1`** (not tagged, not published — see
[release blockers](../07-project/RELEASE-BLOCKERS.md))

---

## 1. The rule

> **No public release and no Git tag without explicit owner approval.**

This applies to every channel: a GitHub release, a Homebrew tap entry, a Debian or
Red Hat package, a Windows installer, a container image, a nightly build artefact.

A *pre-release* artefact built from a commit and uploaded for internal testing is not
a release, but it must be named unambiguously (`phairdlna-<version>-<commit>-preview`)
and must never carry a version tag.

---

## 2. Release channels

| Channel | Audience | Stability | Approval |
| --- | --- | --- | --- |
| **Preview** | Contributors and testers | May break at any time | Lead |
| **Alpha** | Enthusiasts who file issues | Interfaces may still change | Owner |
| **Beta** | Early users | Features frozen; bugs expected | Owner |
| **Stable** | Everyone | The compatibility promise applies | Owner |

**Historical release state (updated 2026-11-29):** GitHub has a public release entry for
the owner-published prerelease
[v0.1.0-alpha.1](https://github.com/mazer666/PhairDLNA/releases/tag/v0.1.0-alpha.1),
which was created from commit `66e94c9`. Its notes describe the earlier Web Admin workflow.
The old Git tag ref was removed on 2026-11-29. **Current local tag inventory (observed with `git tag -l`, 2026-12-01):**
`v0.1.0-alpha.54`, `.55`, `.56`, `.57`, `.58`, `.59`, `.60`, `.61`, `.62`, `.63` and `.64`
(11 tags).
This inventory describes local Git refs observed on that date; it is not a claim that every
tag has a corresponding published release or complete changelog. The owner directed
publication of `v0.1.0-beta.1` on 2026-11-30, accepting the overhauled expert settings
layout with AppKit dropdowns and atomic configuration saves during active operation. The
initial alpha.63 build was non-notarized despite the open evidence checklist. After
credentials became available, the GitHub app assets were replaced with notarized builds.
The open technical acceptance checklist remains; notarization does not close those other
release criteria.

**The prepared Beta candidate `0.1.0-beta.1` (2026-12-01).** The current tree is prepared to
become `0.1.0-beta.1`. The candidate is **not tagged, not published and not approved**: the
workspace version is still `0.1.0-beta.1`, and the beta channel requires the owner's
written approval (section 4, item 10). The evidence measured for the candidate is listed in
[release blockers](../07-project/RELEASE-BLOCKERS.md) and in
[project status](../07-project/STATUS.md); the remaining gates are the real television
acceptance of the first-run path (GitHub issue #3), the clean-install acceptance of the
signed and notarized artefacts on a second Mac (issue #10), the seven-day continuous soak and
the GitHub cloud settings of issues #17 and #44. Nothing in the beta channel changes the rule
in section 1: **no public release and no Git tag without explicit owner approval.**

Under **DEC-083**, macOS releases use Developer ID signing and notarization. As of
2026-11-29, the Mac has a valid Developer ID Application identity and the `PhairDLNA`
notarytool profile. Submission `f23fc06b-a798-4580-8915-e95ca328d743` was accepted;
the stapled app passed Gatekeeper assessment. The guarded
`scripts/release-macos-app.sh` performs the Developer ID build, notarization submission,
stapling, validation and checksum steps.

If those credentials need to be provisioned again, an **Account Holder** creates a **Developer ID Application**
certificate for team `55R92LU54X` in Apple Developer → Certificates, Identifiers &
Profiles. Create the CSR in Keychain Access (Certificate Assistant → Request a
Certificate from a Certificate Authority, then choose “Saved to disk”), upload it when
creating the Developer ID certificate, download Apple’s `.cer` and open it to install
it in the login Keychain. Apple’s [certificate instructions](https://developer.apple.com/help/account/certificates/create-developer-id-certificates/)
cover this flow. Confirm the identity appears in
`security find-identity -v -p codesigning`. Store notarization credentials locally in
Keychain with `xcrun notarytool store-credentials PhairDLNA --apple-id <Apple-ID> --team-id 55R92LU54X`;
`notarytool` prompts securely for the app-specific password. An App Store Connect API
key may be used instead. Do not put passwords or private keys in the repository or chat.
Then run `./scripts/release-macos-app.sh`. Apple documents [notarytool credential
storage](https://developer.apple.com/documentation/technotes/tn3147-migrating-to-the-latest-notarization-tool). See the current
[release checklist](../07-project/RELEASE-BLOCKERS.md).

---

## 3. What a release contains

| Artefact | Requirement |
| --- | --- |
| The complete corresponding source, including the dependency tree and the build recipe — built by `scripts/generate-release-artefacts.sh`, which fails unless the archive carries `LICENSE`, `Cargo.lock`, `Cargo.toml` and `crates/` | `SUP-005`, `SEC-070`, `OPS-016` |
| The full AGPL-3.0 licence text | `SUP-001` |
| A software bill of materials in **CycloneDX 1.5** format, with a purl, a licence, a checksum and the dependency graph per component | `SUP-005` |
| A SHA-256 checksum per artefact, plus one `SHA256SUMS.txt` over all of them | `SUP-005` |
| A changelog listing what changed, what was fixed and what was **broken** | — |
| The evidence bundle of the milestone | `../07-project/STATUS.md` |
| Installation, upgrade, recovery and uninstall instructions | `RELEASE-BLOCKERS.md` |
| Native Linux distribution packages (e.g. `.deb`, `.rpm`, or unconfined tarball; sandboxed packaging formats like Snap/Flatpak are forbidden as primary channel to ensure unrestricted media root access) | `PLT-016`, `F-22` |

---

## 4. The release checklist

1. Every `MUST` requirement of the milestone is **verified**, not merely implemented.
2. Every applicable gate is green with observed output.
3. The negative test of every applicable gate has been demonstrated.
4. The seven-day soak is complete, with flat memory, descriptor and thread trends.
5. The device matrix contains the observed results the milestone promised.
6. The independent security review has no open critical or high finding.
7. Every documented exception is current, with an approver and a review date.
8. The licence, advisory and ban gates are green, and `Cargo.lock` is committed.
9. The artefacts are built reproducibly and their checksums are published.
10. The owner has approved the release **in writing**.

**What the beta channel adds.** A beta freezes the features and expects bugs, so the
checklist above applies unchanged and the following items are named explicitly for
`0.1.0-beta.1` because they are the gates that are still open:

- a real television must complete the first-run path of the native application and play a
  file (GitHub issue #3);
- the signed and notarized artefacts must install cleanly on a Mac that did not build them
  (issue #10);
- the seven-day soak must be observed and recorded — a shorter run is not a soak;
- the GitHub repository settings of issues #17 and #44 must be answered by the owner;
- the independent security review of 2026-12-01
  ([M5-BETA-SECURITY-REVIEW-2026-12-01.md](../05-quality/reviews/M5-BETA-SECURITY-REVIEW-2026-12-01.md))
  ends with the verdict **CONDITIONAL**: its HIGH finding S-01 must be closed or explicitly
  accepted by the owner, and its MEDIUM findings S-02 … S-06 must be fixed or carry a
  recorded exception. Checklist item 6 above is therefore not satisfied yet.

The version in the binary, in the `SERVER` header, in the device description and in the
source offer must match the tag exactly (`OPS-017`). The version bump from `0.1.0-beta.1`
to `0.1.0-beta.1` is part of the release work and follows the owner's approval, not the
preparation of the candidate.

---

## 5. Versioning

Semantic versioning, `MAJOR.MINOR.PATCH`.

- **MAJOR** — a change that breaks a documented interface or the compatibility promise.
- **MINOR** — a new feature within the existing promise.
- **PATCH** — a fix that changes no interface.

The version appears in the binary, in the `SERVER` header, in the device description
and in the source offer, and it must match the Git tag exactly (`OPS-017`).

---

## 6. Disclosure and security fixes

A security fix is released like any other patch. A vulnerability is disclosed
privately first, following `../../SECURITY.md`, and the public release happens after a
fix exists — never before.

The project makes **no certification claim** and no compatibility claim that is not
backed by a row in the interoperability matrix.

---

## 7. Rollback

A release is not withdrawn. A broken release is followed by a patch release that
reverts the defect, and the defect is described in the changelog. The index format is
stable, so a client that cannot handle a newer feature still works — that is a
requirement, not a hope.

## Revision history

| Version/date | Change |
| --- | --- |
| 1.1 / 2026-11-29 | Records the removed historical tag ref, publication authorization, DEC-083 signing direction and current credential limitation. |
| 1.2 / 2026-11-29 | Records alpha.58 publication and the five-tag retention window. |
| 1.3 / 2026-11-29 | Records the accepted notarization and replacement of alpha.58 macOS release assets. |
| 1.4 / 2026-12-01 | Replaces conflicting retained-tag windows with the observed local `git tag -l` inventory dated 2026-12-01 and repairs the alpha.63 release-history sentence. |
| 1.5 / 2026-12-01 | Records the prepared Beta candidate `0.1.0-beta.1` (not tagged, not published), the observed tag inventory of 11 tags through `v0.1.0-beta.1`, the CycloneDX 1.5 bill of materials and the AGPL §13 source offer as release artefacts, and the gates that the beta channel still leaves open. |
