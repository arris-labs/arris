# ADR-0117 — Extend continuous flow through C15

- Status: accepted (2026-12-02)
- Extends ADR-0094 and ADR-0106, including the temporary amendments to
  ADR-0020 and ADR-0027 Decision 3.

## Context

C14 retired 15 pinned BenchCAD arrangement faults and three tangent-boss
regressions while preserving its retainer controls and CAD-Recode builds.
Nightly draws and reductions found during I-beam acceptance changed the
selection of the final plan. The first batches for C13 and C14 both reached
the tag stage after their respective checkpoints, so delivery before a
checkpoint remains unmeasured.
[C14 results](../ROADMAP.md#c14--benchcads-boolean-arrangements)

A replay on the C14 wheel found two of the three remaining pinned
BenchCAD internal faults still reproducible. The cable-routing panel now
builds and agrees with the oracle, and tight bounds agree on all 198
historical cross-hole rows. The remaining faults directly affect programs
the training harness runs today.
[Replay evidence](../BACKLOG.md#benchcad-internal-faults-outside-the-c14-slice)

## Decision

1. The maintainer approved extending the pilot through one further shared
   checkpoint and its release decision. A separate approval opens
   [C15](../ROADMAP.md#c15--benchcads-remaining-pinned-boolean-faults) for
   the two remaining BenchCAD faults, with the shared corpus specified
   there. Any next cycle requires separate approval before it takes its
   number under ADR-0020.
   [Q4 and Q5](../ideas/continue-continuous-flow.md#decision-after-c14)
2. Keep the two-plan cap and use closure before breadth and ADR-0020's
   ranking to select bounded plans as slots open. Review current consumer
   reports, the refusal histogram, the script corpus and Nightly.
   Record the selection evidence, intended result and measured consumer
   deferrals in the open cycle's roadmap. Reconcile Nightly from the
   contiguous marker in Findings. Record new signatures with replay
   evidence even with both slots full. Leave the marker before any gap.
3. Track the first completed batch with release bullets from the
   retirement that makes it a candidate. Once it passes the existing
   release gates, bring it to the maintainer for a publication decision
   before the shared checkpoint. Record the eligibility time, candidate
   commit, decision and reason in the open cycle's roadmap. If the
   checkpoint arrives before any batch qualifies, record that outcome.
   For a published batch, record the tag time and the completion time of
   each successful registry job.
   Measure from the earliest local verification of any included pilot fix
   to each successful completion, following
   [ADR-0106's timing clarification](0106-extend-continuous-flow-through-c14.md#publication-timing-clarification).
4. Continue ADR-0094's amendment to ADR-0027 Decision 3 through C15's
   release decision. Empty `Unreleased` stops preparation. Ordinary
   consumer-visible bullets give a patch, and a `Breaking` bullet gives a
   minor bump. Keep the full gate or eligible reuse, green CI, semver,
   packaging and candidate public-docs checks. The maintainer chooses
   whether and when to publish and controls tags.
5. The shared checkpoint runs C15's approved corpus, reconciles Nightly
   and reviews the whole project's design docs and glossary. Record
   corpus results, Nightly coverage, which evidence changed selections,
   recurring deferrals and the release decision and timing. Accounted-for
   findings may remain open subject to the shared acceptance criteria.
   The maintainer decides whether to continue the pilot.

## Consequences

The checkpoint retains its shared acceptance and verification review.
A batch made eligible ahead of it yields an explicit delivery decision,
including the reason for a deferral. C14's publication follow-up stays in
its roadmap section with each registry's status and any successful
completion interval.
