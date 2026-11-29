# ADR-0106 — Extend continuous flow through C14

- Status: accepted (2026-11-29)
- Extends ADR-0094, including its temporary amendments to ADR-0020
  and ADR-0027.

## Context

C13's first selection replayed six consumer reductions. The replay
showed that two already built and two returned named contact refusals.
The profile-vertex fuse still returned an internal error and became
the first geometry plan. C13 passed shared acceptance and repeatedly
deferred BenchCAD bounds, loft and blend work. Its first release batch
shipped after the checkpoint, about 64 hours after local verification
of the first selected fix. This gives one observation of delivery time.
[C13 results](../ROADMAP.md#c13--the-harnesss-sketch-contacts)

## Decision

1. Extend [ADR-0094](0094-pick-the-next-plan-from-current-evidence.md)
   through one more shared acceptance checkpoint and its release
   decision. The maintainer separately approved
   [C14](../ROADMAP.md#c14--benchcads-boolean-arrangements) for that
   checkpoint. Any later cycle takes its number when separately approved
   and opened under ADR-0020.
2. Select bounded plans as slots open, within the two-plan cap. Apply
   closure before breadth and ADR-0020's ranking to current consumer
   reports, the refusal histogram, the script corpus and Nightly findings.
   Record in the open cycle's roadmap which evidence determined the
   choice, what the plan aims to prove and which measured consumer
   problems were deferred. Reconcile Nightly from the existing contiguous
   marker in Findings. Record new signatures and replay evidence even
   when both slots are occupied, and leave the marker before any gap.
3. At C14 close, run C14's approved acceptance criteria, reconcile
   Nightly and review the whole project's design docs and glossary.
   Accounted-for findings may remain open subject to those criteria.
   Record how evidence changed selections, recurring deferrals, corpus
   results, Nightly coverage and any verification-to-publication intervals.
   Measure these intervals from the local verification of the first
   selected fix in each release batch to successful publication jobs.
   The maintainer reviews the evidence and decides whether to continue
   the pilot. If the only release again ships at or after the checkpoint,
   the effect on delivery before a checkpoint remains open.
4. Keep ADR-0094's amendment to ADR-0027 Decision 3 through the C14
   release decision. Empty `Unreleased` stops release preparation,
   ordinary consumer-visible bullets give a patch, and a `Breaking`
   bullet gives a minor bump. The maintainer chooses what publishes and
   when and controls tags. Retain the full gate or eligible reuse,
   green CI, semver and packaging checks, and the review of public docs
   against the release candidate.

## Consequences

Plan selection and checkpoint review expose repeated deferrals while
keeping a shared corpus test. C13's recorded checkpoint and replay recipe
remain the record of C13. The pilot's next decision uses C14's results.

## Publication timing clarification

For each release batch in Decision 3, measure from the earliest local
verification of any included pilot fix to the completion of each
successful publication job. Use verification order when the two active
plans finish out of selection order.
