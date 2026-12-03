# ADR-0121 — Prepare the first pilot release at retirement

- Status: accepted (2026-12-03)
- Extends ADR-0094, ADR-0106 and ADR-0117, including the temporary
  amendments to ADR-0020 and ADR-0027 Decision 3.

## Context

C15's first candidate surfaced at the dovetail retirement. No batch
cleared the release gates before the shared checkpoint. The maintainer
closed the cycle before preparing the release. All three pilot batches
published after their checkpoints.
[C15 publication](../ROADMAP.md#c15--benchcads-remaining-pinned-boolean-faults)

Two signed turns of the same tangent-bore construction and the second
tangent-boss fuse produce dangling section edges on kernel-built
operands. Local replays reproduce them, and their closed forms give the
next checkpoint independent measure references.
[Selection evidence](../BACKLOG.md#face-arrangement-is-not-a-subdivision-in-split-and-multi-tool-properties)

## Decision

1. Extend continuous flow through one further shared checkpoint and its
   release decision. The maintainer separately opens
   [C16](../ROADMAP.md#c16--tangent-contact-face-arrangements) for the
   three tangent-contact draws, their oracle-backed reductions and the
   shared continuity criteria specified there.
2. Keep the two-plan cap and ADR-0117's evidence-led selection,
   contiguous Nightly review and roadmap record of measured deferrals.
   Reconcile Nightly and review the living design docs and glossary at
   the shared checkpoint. The maintainer reviews the recorded results
   and decides whether to continue the pilot. Opening the next cycle
   takes a separate decision.
3. At the first retirement yielding a consumer-visible batch, pin the
   source commit, record the preparation start and begin the existing
   release checks. Record the eligibility time or outstanding gate and
   bring the eligible batch to the maintainer for a publication
   decision with its reason. If a gate is pending at the checkpoint,
   record that gate and continue the preparation. If the maintainer
   defers an eligible batch, record the deferral and its reason and
   keep the batch in `Unreleased`. For a published batch record the
   tag time, each successful registry job's completion time and the
   two intervals measured from the earliest local verification of any
   included pilot fix per [ADR-0106](0106-extend-continuous-flow-through-c14.md#publication-timing-clarification).
4. Continue ADR-0094's changelog-based version rule through C16's
   release decision. Empty `Unreleased` stops preparation. Ordinary
   consumer-visible bullets yield a patch and a `Breaking` bullet yields
   a minor bump. Keep the full gate or eligible reuse, green CI, semver,
   packaging and candidate public-docs checks. The maintainer chooses
   whether and when to publish and controls tags.

## Consequences

The roadmap records whether starting at retirement yields an eligible
candidate while checkpoint work remains, including which gate delayed
it or why the maintainer deferred it. Shared corpus acceptance and
publication retain their existing gates.
