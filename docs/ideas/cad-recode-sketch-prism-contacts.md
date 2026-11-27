# Idea: CAD-Recode sketch prism contacts

- Status: Accepted (A). The [left-edge cut replay](../ROADMAP.md#left-edge-cut-replay)
  resolves all eleven rows as builds or named same-lump refusals.
  The edge and vertex contact replay remains open under ADR-0094.
- Raised: 2026-11-21 in arris-gym's `lift-sketches` step 7 (ARRIS-GYM ADR-0023).
- Pin: arris 0.11.1, CAD-Recode validation revision
  `17d554bbc50a23de6cf6a742a3e0ed867f000153` (CC-BY-NC-4.0).

## Problem

The 0.11.1 baseline grouped 15 CAD-Recode programs by the edge or vertex
contact message. Open CASCADE builds all fifteen. Stem `14` first refuses
at its second union. The `cq-sketch-corner-contact` reduction now builds
two touching lumps and agrees with its oracle. The original slice needs
a current-wheel replay to identify which results build and which first
contacts stay within one lump.

The baseline report and reduction are under `tests/fixtures/c2/cadrecode/`
and `tests/fixtures/regression/cq-sketch-corner-contact/` in arris-gym
`90051d8c7f3f08ebb36f6a6a1c92ac60a042d84e`. The reduction's oracle is
CadQuery 2.3.0 and Open CASCADE 7.9.3.0.

## Constraints

Keep the full checker and the manifold solid rule. A genuine shell
contact may be a refusal. The examples give the geometry and measures
to check when triaging each operation.

## Options

### A — Start with the reduced cases

Replay the edge and vertex contact slice on the candidate wheel and
trace each remaining refusal to its first failing prefix. Use the
reduction as a control and classify the prefixes by their actual incidence.

### B — Defer the cases

The fifteen rows stay unclassified on the current candidate wheel and
continue to count in the all-program figures.

## Recommendation

A. Use the full checker, the expected measures and the original corpus
rows to verify each remaining reduction and fix.

## Decision for the human

Select the remaining edge and vertex contact replay when supported by
the current C13 evidence, or defer it.

## Decision

C13 accepted option A for the reductions. The
[roadmap](../ROADMAP.md#c13--the-harnesss-sketch-contacts) records the
completed replays and the [left-edge selection](../ROADMAP.md#left-edge-cut-selection-2026-11-27).
ADR-0088 through ADR-0090 define which contacts a solid of distinct
touching lumps can carry.
