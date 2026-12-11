# Idea — smaller reads for kernel work

- Status: Open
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

### Milestone A — make selection and retirement replace stale text

**Read and measured.** BACKLOG and ROADMAP account for 114,159 of
133,089 bytes added since C16 close. Closing numbered cycles compresses
them. Work beside a cycle has no equivalent trigger.

- [Findings](../BACKLOG.md#findings) has 30,778 bytes before the example
  heading. An old missing November artifact gets repeated updates ahead
  of the replay instructions. A single split-side block mixes October
  runs, fixed cases, independent open failures and current witnesses.
  Keep the contiguous marker, unresolved gaps and a short format guide
  first. Give each existing slug a current state, wrong result, next
  action and replay link. Put full Seen, Reproduce and Evidence records
  in `docs/findings/<slug>.md` where no fixture owns them. Keep one
  shared Nightly run record per run, linked by ID. Preserve commit,
  seed, cases, shard, chunk and artifact provenance. Record recurring
  signatures compactly and promote changed outcomes to the summary.
- The raw list has 226 bullets. One line can hold 2,061 characters.
  Group by area, keep one actionable sentence and a link per item,
  and preserve unique measurements with their evidence. Keep rejection
  reasons. A new idea file still requires actual deliberation.
- [Beside the cycles](../ROADMAP.md#beside-the-cycles) repeats corpus
  baselines and deferred work across selections. Keep **one roadmap**.
  Lead with active work, the current evidence and release decision.
  Give each selection a stable heading, reason, dated baseline reference,
  measured changes and deferrals. Share unchanged values through immutable
  dated entries. At retirement replace the narrative with outcome, limits
  and evidence links. Keep goal, status, in/out and acceptance per closed
  cycle. Separate the older tooling milestones with a real heading.
- Change the writing instructions in docs/README.md, the lifecycle rule,
  /plan, /retire and /close-cycle together. Have /next read the current
  marker and finding summaries. Check that the prior selection's rationale
  and numbers remain recoverable after the next retirement.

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

## Options

- **A** — Do both before more kernel work. Two plans delay current work.
- **B** — Interleave A then B in the side slot, about five and six steps.
  Selection gets smaller first. Coordinate edits with active plan owners.
- **C** — Add headings only as touched. Cheap, but old evidence still
  obscures current state and every worker pays until its topic is edited.
- **Do nothing** — Keep relying on searches and manual extraction.

## Recommendation

Choose B. Start with the two fastest-growing files. Trial the new
reading path on blends before splitting other families. If headings
alone meet the budget and keep ownership clear, stop splitting there.

## Decision for the human

1. Choose B and start with selection and retirement?
2. Keep the four existing entry points and allow linked evidence and
   design pages under the ownership rules above?

No new ADR proposed while the existing evidence and checkpoint obligations
hold. Record the layout and writing rules in the docs lifecycle.

## Decision
