# Idea: Continue the continuous flow pilot

- Status: Accepted (A). [ADR-0106](../adr/0106-extend-continuous-flow-through-c14.md) establishes the pilot extension. [C14](../ROADMAP.md#c14--benchcads-boolean-arrangements) is open.
- Raised: 2026-11-29
- Prompt (verbatim from the human): “whether to continue the C13 continuous-flow pilot”

## Problem

The training harness needs fixes for programs it runs today. Setting scope
at cycle opening can spend a slot on a case that already passes. Choosing
one plan at a time costs repeated triage and can keep deferring a measured
consumer problem. C13 tried the latter with a shared corpus target.
[ADR-0094](../adr/0094-pick-the-next-plan-from-current-evidence.md)

## What C13 measured

- **Plan selection.** The first selection reran six consumer reductions on
  the current wheel. Two already built and two named tangent contacts. The
  profile-vertex fuse still returned an internal error, so it became the
  first geometry plan. Nightly had reported dangling edges in related
  cases, whose common cause still needed proof. C13 repeatedly deferred
  BenchCAD bounds, loft and blend reports. A separate plan addressed the
  gear loft's 30 s worker deadline after C13.
  [First selection](https://github.com/arris-labs/arris/commit/c3652c59) ·
  [C13 roadmap](../ROADMAP.md#c13--the-harnesss-sketch-contacts) ·
  [ADR-0105](../adr/0105-s5-reuses-bounds-of-spline-trim-cells.md)
- **Shared acceptance and Nightly.** The checkpoint built 938 of 968
  CAD-Recode programs with 30 typed refusals and zero checker failures or
  internal errors. All 24 BenchCAD retainer programs agreed with Open
  CASCADE. The Nightly review accounted for 21 failed jobs through Nov 27,
  including a lost runner whose test results are unavailable. Selectors
  could use later reports while the contiguous marker waited. The Nov 28
  run finished red and is past the reviewed marker.
  [C13 roadmap](../ROADMAP.md#c13--the-harnesss-sketch-contacts) ·
  [Findings](../BACKLOG.md#findings) ·
  [Nov 28 Nightly](https://github.com/arris-labs/arris/actions/runs/46135104871)
- **Delivery.** The first selected fix, `1daff130`, has a local `pass`
  record dated Nov 26 at 05:47 UTC. It is an ancestor of the release tag.
  The successful PyPI and crates.io publication jobs finished on Nov 28
  at 21:52 and 21:53 UTC, roughly 64 hours after verification. The first
  publication came after the checkpoint and bundled its fixes. C13 gives
  one release batch and no observation of delivery before a checkpoint.
  Both the tag and the subsequent main CI run failed the oracle self-test.
  [Fix](https://github.com/arris-labs/arris/commit/1daff130) ·
  [Publication](https://github.com/arris-labs/arris/actions/runs/46152689828) ·
  [Tag CI](https://github.com/arris-labs/arris/actions/runs/46152689871) ·
  [Main CI](https://github.com/arris-labs/arris/actions/runs/46152683438)

## Constraints it runs into

- Closure before breadth and the ranking for blocked consumers and
  measured refusals still determine priority. A shared checkpoint retains
  its checker, oracle and corpus criteria. The maintainer decides whether
  to open the next cycle, and an unopened cycle carries a name. These
  choices stay within the verification-first charter.
  [SEED.md §6](../../SEED.md#6-core-features) ·
  [ADR-0020](../adr/0020-the-direction-after-c3-closure-then-measurement.md) ·
  [ADR-0094](../adr/0094-pick-the-next-plan-from-current-evidence.md)
- Extending the release clause extends ADR-0094's temporary amendment to
  ADR-0027 Decision 3. Full-gate reuse, green CI, semver and packaging
  checks, and maintainer-controlled tags remain requirements. All options
  are process changes within the existing crate and public API boundaries.
  [ADR-0027](../adr/0027-the-changelog-is-written-when-the-change-lands.md) ·
  [ADR-0085](../adr/0085-a-local-verification-runs-what-its-commit-can-change.md) ·
  [ADR-0094](../adr/0094-pick-the-next-plan-from-current-evidence.md)
- **Continuous flow** already means bounded selection from current evidence
  when a slot opens. **Verified** refers to the commit's test half passing.
  [Glossary](../../GLOSSARY.md)

## Options

### A — Extend the pilot through one more shared checkpoint

Keep the two-plan cap, select bounded plans from current evidence, and
reconcile Nightly runs since the marker. Give the separately approved
checkpoint a shared acceptance target. Keep changelog-based bumps and
maintainer-chosen release timing. At each selection record which evidence
changed the choice and which measured consumer problems were deferred.
At the checkpoint review the corpus, Nightly coverage, recurring
deferrals and any new verification-to-publication intervals. If publication
still occurs in a single batch at the checkpoint, the release-speed question
stays open. Allow 1–2 process plan steps, plus triage at each selection and
review at the checkpoint.

### B — Set cycle scope at opening and use between-cycle patches

Choose scope using ADR-0020 when opening a cycle, with Nightly
reconciliation at close. Use ADR-0027's cycle-close minor when release
bullets exist and its between-cycle patch rule for compatible fixes.
This gives contributors a stable scope and fewer selection reviews.
New evidence has fewer chances to change a planned slot, while the
maintainer can still ship a verified consumer fix between checkpoints.
Allow 1–2 process plan steps to restore the workflow guidance.

### C — Leave the decision open

Keep the completed checkpoint on record and defer the choice until a
fresh consumer report or corpus result gives a reason to open work.
This costs 0 plan steps now. Unreviewed Nightly evidence can accumulate
while the decision is pending.

## Recommendation

Choose A for one further shared checkpoint. The six-case replay gives a
concrete reason to keep selecting from current evidence, and C13 shows
that bounded plans can reach a shared corpus target. One publication
after the checkpoint gives too little evidence for a permanent cadence
change. Reconsider B if repeated triage rarely changes selections, if
measured consumer problems are repeatedly deferred, or if the shared
corpus regresses.

## Decision

Q1 (2026-11-29), as given: “A”. Extend continuous flow, Nightly
reconciliation at selection, and changelog-led releases through one more
shared checkpoint. Review the evidence then.
[ADR-0106](../adr/0106-extend-continuous-flow-through-c14.md#decision)
records the extension. Opening a cycle is a separate decision.

Q2, as given: “i agree”. The evidence review proposes
[BenchCAD's boolean arrangements](../ROADMAP.md#c14--benchcads-boolean-arrangements) as
the next cycle.

### Q3 — Open BenchCAD's boolean arrangements

Q3, as given: “a”. Open [C14](../ROADMAP.md#c14--benchcads-boolean-arrangements)
with the 15 pinned BenchCAD arrangement failures and the acceptance gate
in the approved scope. C14 is the pilot extension's shared checkpoint.
