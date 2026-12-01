# Idea: Continue the continuous flow pilot

- Status: Accepted (Q4: A, Q5: A). [ADR-0117](../adr/0117-extend-continuous-flow-through-c15.md) records the pilot extension and C15 opening. [C14 publication timing](../ROADMAP.md#c14--benchcads-boolean-arrangements) remains open.
- Raised: 2026-11-29
- Prompt (verbatim from the human): “whether to continue the C13 continuous-flow pilot”
- Follow-up (2026-12-01), as given: “whether to continue continuous flow after C14”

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

## After C14

### Problem

C14 gives a second observation of plan selection and shared acceptance.
The maintainer must decide whether to keep selecting plans from current
evidence. The separate release question is whether a consumer can get a
verified fix before the shared checkpoint. Both cycles queued their first
release batch after the checkpoint.
[C13 publication follow-up](../ROADMAP.md#c13--the-harnesss-sketch-contacts) ·
[C14 checkpoint](../ROADMAP.md#c14--benchcads-boolean-arrangements)

### What C14 measured

- **Selection.** The pinned BenchCAD counts put seven shaft collars first,
  then six buckets and two I-beams. The pinned replays established which
  faults remained after each fix. Three reductions found during I-beam
  acceptance and recurring Nightly draws justified adding the tangent-boss
  plan. That is the clearest C14 example of new evidence changing the work.
  Selection still deferred 198 historical cross-hole bounds verdicts
  pending a current `tight_bounds` replay, two gear-loft volume deltas,
  and the remaining CAD-Recode contacts. Three BenchCAD internal errors
  outside the selected slice still need a current replay.
  [C14 checkpoint](../ROADMAP.md#c14--benchcads-boolean-arrangements) ·
  [BenchCAD findings](../BACKLOG.md#benchcad-internal-faults-outside-the-c14-slice)
- **Shared acceptance and Nightly.** All 15 selected BenchCAD programs
  and 24 retainer controls built and passed Full after native read-back.
  The checkpoint checked their measures against the pinned oracle or
  independent references and passed all three tangent-boss fixtures and
  ten recorded draws. The 938 CAD-Recode builds and 30 typed refusals
  held. The real-part histogram and script replay held as well. The C14
  review accounted for 39 JUnit reports and three real-part reports
  through Nov 30, including two body-read fuzz cancellations at the
  four-hour limit. The Dec 1 run was still in progress at review.
  [C14 checkpoint](../ROADMAP.md#c14--benchcads-boolean-arrangements) ·
  [Findings](../BACKLOG.md#findings) ·
  [Dec 1 Nightly](https://github.com/arris-labs/arris/actions/runs/46724009680)
- **Delivery.** C13 published about 64 hours after its first selected
  fix passed local verification. C14 closed before the `v0.12.2`
  publication workflow started on Dec 1 at 20:10 UTC. At that point,
  at least 68 h 16 min had elapsed since the corrected gear-loft fix
  `122c46a9` passed verification (Nov 28, 23:54 UTC) and 55 h 20 min
  since the first C14-selected fix, `91fead58` (Nov 29, 12:50 UTC).
  These are lower bounds for the corresponding completion intervals.
  The tag contains both fixes. At review, crates.io was awaiting approval
  and the PyPI builds were underway. ADR-0106 measures to the completion
  of each successful publication job. The tag timing already establishes
  that this batch could only reach consumers after the checkpoint.
  [C14 verification timestamps](../ROADMAP.md#c14--benchcads-boolean-arrangements) ·
  [ADR-0106](../adr/0106-extend-continuous-flow-through-c14.md#publication-timing-clarification) ·
  [Publication run](https://github.com/arris-labs/arris/actions/runs/46734764434)

### Decision after C14

Q4 (2026-12-02), as given: “yes”. Extend continuous flow for one further
shared checkpoint. Keep the two-plan cap, evidence-led selection,
Nightly reconciliation at selection and changelog-based bumps. Bring the
first eligible batch before the checkpoint to the maintainer for a
publication decision and record the result. The next cycle's scope
and acceptance corpus require a separate decision.

Q5 (2026-12-02), as given: “yes”. Open BenchCAD's remaining pinned
boolean faults for the double-simplex sprocket and dovetail slide.
Require Full after native read-back, agreement on oracle measures and
one oracle-backed reduction per fault. Keep the 39 C14 programs and
the cable-routing panel as BenchCAD controls and preserve the 938
CAD-Recode builds in a replay of all 968 pinned programs. Uniform
scale and the consumer cross-hole rescore stay outside this scope.

### Next cycle evidence (2026-12-02)

- **Two BenchCAD faults persist.** The replay of the three out-of-slice
  internal-error programs used the C14 wheel at `263156f1`, the locked
  arris-gym runner at `fe5a8446` and the pinned oracle rows. The runner
  matched all three program hashes. The cable-routing panel now builds
  and agrees with the oracle. The double-simplex sprocket still reports
  a missing single-point shared-face contact, and the dovetail slide
  still reports a curve entered twice on a face. Both are
  `OpInternalError`. The replay fidelity table has digest
  `be0f996be4e324528289c86e22e0ba268849e24cd0e725b89562bb4d9b35220f`.
  [Pinned programs and replay](../BACKLOG.md#benchcad-internal-faults-outside-the-c14-slice)
- **Cross-hole tight bounds agree.** On the same wheel and runner, all
  198 historical cross-hole rows build, with hashes matching the
  baseline and oracle. The replay read each native body back and compared
  `Model.tight_bounds` to the pinned oracle's bounds. All 126 clevis
  pins and 72 collars meet the `1e-6` absolute bounds limit. The largest
  delta is `1.24e-7`. The historical verdicts used ordinary bounds. A
  consumer rescore using tight bounds can update those verdicts.
  [Cross-hole baseline](../BACKLOG.md#benchcad-cross-hole-bounds-on-the-pinned-baseline)
- **Uniform scale is a separate consumer blocker.** Gym has accepted
  its native-scale design and is waiting for a wheel. Fourteen frozen
  Vision2Code records need positive uniform scale, with Gym-side
  placement calls still to be admitted. Fourteen is the maximum gain
  in paired scores from those records. The two known kernel faults
  above remain the closest continuation of C14's closure work.
  The accepted Gym design is in its local commit `5cd081cd`.
  [Published Vision2Code replay context](https://github.com/arris-labs/arris-gym/blob/9f5274c216560e87b73c753d73e35c84f4c00874/docs/reports/benchcad-vision2code-workplane-clean.md#vision2code)
- **Nightly and publication.** The Dec 1 Nightly remains in progress
  with a failed real-parts job. The contiguous review still ends
  Nov 30. The `v0.12.2` crates.io job is still waiting for approval.
  The PyPI publication job was skipped after two macOS jobs were
  cancelled. The publication run has no completed publish interval
  for either registry.
  [Nightly](https://github.com/arris-labs/arris/actions/runs/46724009680) ·
  [Publication run](https://github.com/arris-labs/arris/actions/runs/46734764434)
