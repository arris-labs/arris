# Plan — focused design references

- Started 2026-12-12 from c989fc61, beside C16.
- Idea: docs/ideas/refactor-agent-docs.md (remaining milestone absorbed).
  The maintainer chose B and four stable entry points.

## Goal

A worker can locate the relevant operation, invariant and representation
from a short index, and /map and checkpoint review still cover every page.

## Non-goals

No kernel, API, fixture, ADR, cycle, acceptance or release changes.
The pending split-side selection remains separate from these commits.

## Design deltas

Keep shared contracts and existing anchors at the roots. Put current
algorithms in docs/architecture/ and data definitions, parametrisations
and provenance cases in docs/data-model/. Give each section a searchable
heading. Preserve implementation constraints, relative links and code
paths. Keep rationale and measurements with their existing owners.

## Steps

[1] routine, [2] careful, [3] unproven.

- [x] Step 1 **[2]** — Extend /map discovery to both nested trees,
  exercise it and update drift review, /plan and /work reading guidance.
  Trial the split with blends, then extract the other algorithm families
  from ARCHITECTURE, including exchange and checker. Keep shared contracts,
  layers, levels and a compact symbol index. Compare the 187 baseline
  paths, links, headings and moved text.
- [ ] Step 2 **[2]** — Decompose DATA-MODEL by topic, give operation
  provenance its own routes and link the two ADR-0132 accounts. Separate
  checker implementation from S5 while preserving its exact semantics.
  Keep ordered codes between Invariants and Provenance. Check doc_drift,
  path coverage, links, headings and the reading budget below.

## Acceptance

Run the prose hooks and `python3 .agents/skills/map/scripts/archmap.py`.
Verify all baseline code spans still resolve and no new failures appear.
Compare headings and local links including fragments to the pre-move
inventory. Verify `git diff --exit-code 599e91bb -- crates tools tests`.

Using the working tree including pending work, count UTF-8 bytes for the
split-side residuals selection, complete split-side finding, walked stripe
construction, E8/L5/S5 rows and the index entries needed to find them.
Read from the relevant heading to the next heading, or by keyed table
row or bullet. Stay within 16 KiB against 156,068 bytes before.
Report components and retain a reproducible check or warning in the
reading guidance. Also check the marker and active work via /next.

## Docs to update on completion

docs/README.md, lifecycle, /map, /close-cycle, /work and /plan describe
page ownership and scoped reads. Record outcome beside C16. Preserve
the pending kernel work.

## Open questions

None.
