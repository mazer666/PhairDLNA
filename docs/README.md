# Documentation map — PhairDLNA
Status: **Current documentation map** · Owner role: Documentation reviewer · Version/date: 1.1 / 2026-11-29

This is the map of the documentation tree. Every document has exactly one home, and
the structure follows [00-governance/DOCUMENTATION-POLICY.md](00-governance/DOCUMENTATION-POLICY.md).

```
docs/
├── 00-governance/   how the project works: standards, roles, decisions, exceptions, requirement method
├── 01-product/      what the product is and must do: vision, requirements, journeys, index
├── 02-architecture/ how it is built: components, data flows, decisions (adr/)
├── 03-features/     one specification per feature
├── 04-security/     the threat model, the privacy model, dependencies and licences
├── 05-quality/      gates, test strategy, interoperability evidence, performance budgets
├── 06-development/  setup, build, test, troubleshooting
├── 07-project/      plan, traceability, risks, status, decisions, CI, release blockers
├── 08-releases/     release policy, distribution, provenance
├── 09-research/     the research briefs the requirements cite (evidence, not normative)
└── 99-archive/      immutable snapshots of superseded baselines
```

## Where to start

| You are … | Start at |
| --- | --- |
| a newcomer who wants to understand the current state | [07-project/STATUS.md](07-project/STATUS.md) |
| a newcomer who wants to build it | [06-development/GETTING-STARTED.md](06-development/GETTING-STARTED.md) |
| a contributor | [../WHERE_TO_CHANGE.md](../WHERE_TO_CHANGE.md) |
| a reviewer | [01-product/REQUIREMENTS-INDEX.md](01-product/REQUIREMENTS-INDEX.md) and [07-project/TRACEABILITY-MATRIX.md](07-project/TRACEABILITY-MATRIX.md) |
| the owner | [07-project/STATUS.md](07-project/STATUS.md) and [07-project/OPEN-DECISIONS.md](07-project/OPEN-DECISIONS.md) |
| looking up a term | [01-product/GLOSSARY.md](01-product/GLOSSARY.md) |
| checking a claim against its source | [09-research/](09-research/) — the briefs the specifications cite |
| reviewing the project as a whole | [05-quality/reviews/AUDIT-2026-11-30.md](05-quality/reviews/AUDIT-2026-11-30.md) — the full project audit of 2026-11-30 and the issues it raised |

## The three documents that explain the most

1. **[01-product/TECHNICAL-REQUIREMENTS.md](01-product/TECHNICAL-REQUIREMENTS.md)** — the
   normative catalogue for the technical domains, and
   **[01-product/PRODUCT-REQUIREMENTS.md](01-product/PRODUCT-REQUIREMENTS.md)** for the
   product commitments. Every requirement is defined exactly once, in one of the two.
2. **[02-architecture/ARCHITECTURE.md](02-architecture/ARCHITECTURE.md)** — how the
   system is built and why.
3. **[05-quality/QUALITY-GATES.md](05-quality/QUALITY-GATES.md)** — what "done" means
   and how it is checked.

And whenever a word is unfamiliar: **[01-product/GLOSSARY.md](01-product/GLOSSARY.md)**.

## Generated documents

Two documents are generated and must never be edited by hand:

| Document | Generator |
| --- | --- |
| [01-product/REQUIREMENTS-INDEX.md](01-product/REQUIREMENTS-INDEX.md) | `python3 scripts/generate_requirement_views.py` |
| [07-project/TRACEABILITY-MATRIX.md](07-project/TRACEABILITY-MATRIX.md) | same command |

Both are checked by `python3 scripts/generate_requirement_views.py --check`.

## Current state

The repository contains an actively implemented Rust server and a native macOS app;
the project is not yet release-ready. The live implementation state and evidence are
summarized in [07-project/STATUS.md](07-project/STATUS.md), while historical dated
entries in that report preserve earlier observations. The generated requirements index
currently contains 351 requirements.

## Revision history

| Version/date | Change |
| --- | --- |
| 1.2 / 2026-11-30 | Adds the link to the project audit of 2026-11-30 and corrects the requirement count to 351. |
| 1.1 / 2026-11-29 | Replaces the stale “status does not exist” onboarding text with the current status-report path and current project state. |
