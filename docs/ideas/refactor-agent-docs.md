# Idea — smaller reads for kernel work

- Status: Accepted (B). [Selection and retirement](../ROADMAP.md#agent-reading-paths) are complete.
- Raised: 2026-12-12
- Prompt (verbatim from the human): "ARCHITECTURE.md, BACKLOG.md, DATA-MODEL.md and ROADMAP.md became too bloated. Your task is to figure out why and how to shrink/trim/decompose them so that they were usable by agents like you without spoiling context"

## Problem

AGENTS.md asks agents to select sections by heading. That fails when a
heading covers dozens of operations, or when yesterday's conclusion and
today's evidence have equal prominence. Each fresh worker has to separate
them again. Even a perfect summary goes stale if selection and retirement
keep appending the same material.

## Findings

**Measured.** UTF-8 bytes from git at the previous refactor's last
retirement and C16 close, then the working tree at `347f779e` including
the pending split-side selection. These measure input size, not tokens.

| Document | `4798d23f` | `46d60c4f` | Working tree | Largest second-level section |
|---|---:|---:|---:|---|
| ARCHITECTURE | 175,379 | 213,782 | 226,240 | Operations 132,863 |
| DATA-MODEL | 168,819 | 188,408 | 194,880 | Geometry 107,943 |
| BACKLOG | 95,934 | 225,964 | 276,750 | Findings 169,839 |
| ROADMAP | 57,714 | 93,274 | 156,647 | Beside the cycles 69,915 |

### Milestone B — give each design question one home

**Read and measured.** Errors is the only third-level heading under
Operations. Curves alone takes 51,297 bytes. The S5 table row describes
both the invariant and how several intersection algorithms decide it.

- Keep layers, handles, operation contract, errors, checker levels and
  dispatch in ARCHITECTURE. Link from operation names to focused pages
  under `docs/architecture/` for booleans, blends, sweeps and exchange.
  Give closed-form trims, walked stripes and refusal conditions distinct
  headings. Move algorithm details from S5 to the checker page. Preserve
  the testable criterion and distinction between violation and unchecked.
- Keep conventions, entity relationships, tolerance ordering, numbered
  invariants and common provenance rules in DATA-MODEL. Link to
  `docs/data-model/` for parametrisations, pcurves and operation-specific
  provenance. For example, link the ADR-0132 cap construction to its
  generated and modified entities. Keep rationale in the ADR and pinned
  observations in the fixture. Split further by question when needed.
- Give each root a short task index with symbol, invariant or slug,
  destination and scope. Preserve cited anchors with useful summaries.
  Plans cite exact sections. /work passes only the relevant links per
  step. Extend /map's `archmap.py` DOCS discovery and checkpoint drift
  review to cover every new page before moving text.

### Leave these alone

**Read.** Preserve `## Findings` and its literal `###` slugs for
`known_signature_problems` in `crates/arris/tests/docs_refs.rs` and
ADR-0086. Keep the committed histogram block in ROADMAP for the same
test binary. Keep the invariant rows in order between `## Invariants`
and `## Provenance` for `arris-check/tests/doc_drift.rs`. Review
`tools/ci-reuse.sh` if tests start consuming additional paths. Preserve
append-only ADRs, fixture oracles and full replay data.

## Constraints it runs into

ADR-0020, ADR-0094 and ADR-0121 still require bounded selection, measured
deferrals, shared acceptance and release decisions. Keep both milestones
within the two-plan cap, each under ten steps. No API or kernel changes.

**Acceptance for each milestone.** Run the docs tests, check local links
and anchors against the pre-move inventory, and compare /map coverage.
Preserve fixture files, blessed dumps, cancel counts, tolerance bands,
ids and refusal strings byte-for-byte. Compare finding slugs, replay
fields, roadmap decisions and acceptance values before and after.

Replay this first lookup from the pending split-side work. Find the
selection, latest witnesses, walked stripe construction and E8/L5/S5
rules. Reading from each heading to the next heading of any level
costs 9,724 + 9,961 + 120,614 + 15,769 = 156,068 bytes. The selection
through its evidence links, residuals bullet, walked stripe through
the paragraph before `ops::offset_faces`, and three complete invariant
rows take 1,954 + 558 + 4,812 + 4,886 = 12,210 bytes. That is a manual
extraction, not the full implementation context. Target **16 KiB**
for this lookup including routing after both milestones. Report the
bytes per source after each. Also test /next for the current marker,
open gaps and plan without reading past runs. Warn on growth of these
reads so a directory split alone cannot pass for improvement.

After milestone A the pending selection still takes 1,954 bytes and
the residuals bullet 558 (2,512 together). Reading the whole split-side
finding takes 1,723 bytes instead of 9,961, or 3,677 with the selection.
The Dec 11 Nightly summary separately takes 738 bytes. Include routing
in the milestone B measurement.

## Decision

The maintainer accepted option B and linked pages on 2026-12-12.
Decompose the design documents next, starting with blends. Preserve
the four entry points.
