# Continuous integration policy — PhairDLNA

Status: **Advisory current policy (owner rule applied, 2026-12-01); approved v1.0 snapshot remains binding** · Owner role: Lead / QA
Version/date: 1.2 / 2026-12-01
Purpose: Set the permitted triggers, runners and gate coverage for repository CI.
Supersedes the approved v1.0 snapshot in `../99-archive/2026-11-19-ci-policy-v1.0/`.

---

## 1. The rule

GitHub Actions are **manual only**. Every workflow uses `workflow_dispatch` and
nothing else. There is no automatic push trigger, no automatic pull-request trigger
and no automatic schedule.

**Why:** an automated pipeline that runs on every push turns every unfinished
experiment into a red run, and a red run that nobody looks at is worse than no
pipeline. The project prefers a small number of *trusted* manual runs whose output
is read and recorded.

**Changing this rule requires an owner decision** and is recorded in
`../00-governance/DECISION-LOG.md`.

---

## 2. What exists

| Workflow | Trigger | Purpose |
| --- | --- | --- |
| `ci.yml` | `workflow_dispatch` | The full gate set on a self-hosted Linux x64 runner |
| `ci-matrix.yml` | `workflow_dispatch` | The build and test set on macOS, Linux and Windows |

Both workflows are **manual and self-hosted**: `ci.yml` routes to Linux x64 and runs the gate set — formatting,
lints, no unsafe, build, tests, doctests, licences, advisories, bans and sources,
the link check, the file-size check, the crate-boundary check and the requirement
views. `ci-matrix.yml` routes each build to a self-hosted runner matching its OS and
architecture labels (macOS arm64/x64, Linux x64 and Windows x64), then tests the
minimum supported Rust version on Linux x64. A matrix leg only runs when that local
runner is registered and online; no GitHub-hosted fallback exists.

The auxiliary tools are installed as **prebuilt binaries**, not compiled from source:
building `cargo-deny` and `cargo-audit` from source takes longer than the rest of
the workflow put together. The versions are the ones recorded in
`../04-security/DEPENDENCY-LICENSE-REVIEW.md`. What they cover today is limited by what exists: the gates
that depend on the implementation cannot run, and the workflows that call them say
so explicitly rather than pretending.

**Owner constraint — local compute only.** Every GitHub Actions job must use a `self-hosted` runner; GitHub-hosted runner labels such as `ubuntu-latest`, `macos-latest` and `windows-latest` are prohibited. The preferred validation path is `./scripts/local-ci.sh`, with the repository's pre-push hook; no push is permitted to trigger hosted CI. This reflects the repository-wide owner rule and applies to every workflow, including matrix jobs.

The scripts the workflows call are `scripts/check-file-size.sh` (QG-13),
`scripts/check-doc-links.sh` (QG-11), `scripts/check-no-unsafe.sh` (QG-03) and
`scripts/generate_requirement_views.py`.

---

## 3. The run history

The rule below is a decision; this table is the **evidence**, and it is the part that must
be read before any claim that "CI is green".

| Date | Workflow | Trigger | Commit | Result |
| --- | --- | --- | --- | --- |
| 2026-11-15 | CI | `workflow_dispatch` | `3cdcd0d9` | cancelled |
| 2026-11-15 | CI | `workflow_dispatch` | `847be8e2` | **failure** |
| 2026-11-15 | CI | `workflow_dispatch` | `b558cb51` | success |
| 2026-11-15 | CI | `workflow_dispatch` | `d6a47e88` | success |
| 2026-11-15 | CI | `workflow_dispatch` | `8ae216a5` | success |
| — | Build matrix | — | — | **never run** |

**Since 2026-11-15 no workflow has been triggered.** The project has landed 212 of its
245 commits in that time, including every release from `v0.1.0-alpha.58` to
`v0.1.0-alpha.61`. The self-hosted runners the workflows require are evidently not
registered or not online, because the build matrix has never produced a run at all.

The current CI state is therefore **`NOT RUN — no runner available`**, in the vocabulary
of § 5. The audit of 2026-11-30 measured that the current HEAD does not pass the gate
set this policy describes — see
[the audit](../05-quality/reviews/AUDIT-2026-11-30.md). The owner decision is recorded in
[the decision log](../00-governance/DECISION-LOG.md).

## 4. Rules for a workflow

1. **`workflow_dispatch` only.** No `push`, no `pull_request`, no `schedule`.
2. **Pinned actions.** Actions are pinned to an exact release tag or full commit SHA.
   Third-party actions should use a full commit SHA; the Rust toolchain installer is
   pinned to `683b588c487a69d01f6c6ddf40f036ff682cc2c8`.
3. **Pinned toolchain.** The `stable` channel is selected in `rust-toolchain.toml`,
   and the build matrix additionally tests the minimum supported version from
   `Cargo.toml` (`rust-version`).
4. **No secrets.** The gates need none. A workflow that needs a secret needs an
   owner decision and an explanation.
5. **Failures are informative.** A failing step prints the command, the exit code
   and the relevant output.
6. **The output is the evidence.** The result of a manual run is what may be cited
   as evidence; nothing else is.

---

## 5. The gate set a run must execute

The full list is in `../05-quality/QUALITY-GATES.md`. A `ci.yml` run covers:

`QG-01` formatting · `QG-02` lints · `QG-03` no unsafe · `QG-04` build ·
`QG-05` unit tests · `QG-06` integration tests · `QG-07` doctests ·
`QG-08` licences · `QG-09` advisories ·
`QG-10` bans and sources · `QG-11` documentation-reference check · `QG-13` file size ·
`QG-14` complexity · `QG-28` crate boundaries · the requirement views are current.

The remaining gates — `QG-12` spelling, `QG-15` binary size, `QG-16` snapshots,
`QG-17` DIDL-Lite conformance,
`QG-18` property tests, `QG-19` fuzz smoke, `QG-20` Miri, `QG-21` benchmarks,
`QG-22` soak, `QG-23` device matrix, `QG-24` semver, `QG-25` outdated,
`QG-26` coverage and `QG-27` mutation testing — arrive
with the code they guard. **A gate that is not in the workflow is not run, and a
gate that is not run is never reported as a pass.** The canonical list with the
state of each is in `../05-quality/QUALITY-GATES.md`.

---

## 6. Reporting a CI result

This document is advisory pending approval of a replacement CI policy; the archived v1.0 policy remains the approved baseline. The owner-mandated local/self-hosted runner restriction above is binding for current workflow edits.

| Label | Meaning |
| --- | --- |
| `PASS` | The workflow ran and every step succeeded |
| `FAIL` | A step failed; the output names the failing gate |
| `NOT RUN — <reason>` | The workflow was not triggered, or a step was skipped |
| `BLOCKED — <reason>` | Waiting for something external |

**A workflow that was never triggered is not a green workflow.** Before any claim
that "CI is green", the run list and the runner list must both be checked.

---

## 7. Before a workflow may become automatic

1. Its gates have been run manually at least **three** times, green.
2. The **negative test** of every gate in it has been demonstrated at least once.
3. Its failure output has been read by a human and found useful.
4. The owner has approved the change.

Until then, manual only — without exception.

## Revision history

| 1.2 / 2026-12-01 | Records the owner-mandated local/self-hosted-only runner rule and labels this proposed policy advisory pending approval. |

| Version/date | Change |
| --- | --- |
| 1.2 / 2026-11-30 | Adds the actual run history. No workflow has been triggered since 2026-11-15 and the build matrix has never run; the current CI state is `NOT RUN`. |
| 1.1 / 2026-11-19 | Records self-hosted workflow routing, current gate coverage and QG-11's documentation-reference check; independent review remains pending. |
