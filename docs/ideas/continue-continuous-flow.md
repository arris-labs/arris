# Idea: Continue the continuous flow pilot

- Status: Accepted (Q6: A, Q7: A). The pilot extension is in
  [ADR-0121](../adr/0121-prepare-the-first-pilot-release-at-retirement.md).
  Both tangent-bore cuts pass in [C16](../ROADMAP.md#c16--tangent-contact-face-arrangements).
  The shared checkpoint still carries the second tangent-boss fuse and
  the next pilot decision.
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

## After C15

### Plan selection and shared acceptance

The opening replay cleared the cable-routing panel and left two
reproducible BenchCAD internal faults. A two-site dovetail reproducer
put the cut fix first. The frozen Gym replay showed that 14 of 60
unpaired records reached uniform scale, which justified the second
slot. The sprocket then took the final geometry plan. Scale shipped
in Rust and Python. Its impact on paired scores still depends on
Gym's placement support, wheel pin and rescore.
[C15 checkpoint and selection evidence](../ROADMAP.md#c15--benchcads-remaining-pinned-boolean-faults)

Both fixes and all 40 BenchCAD controls passed Full after native
read-back and met the accepted measurement criteria. CAD-Recode kept
938 of 968 builds and 30 typed degeneracy refusals. The real-part and
script results preserved the previous checkpoint's outcomes. The Dec 1
Nightly review accounted for 13 JUnit reports and the real-part report.
All four property signatures outside the known list reproduced. The
Dec 3 run failed three jobs and awaits reconciliation from the Dec 1
marker. Two gear-loft volume deltas (−10.21% and −8.85%) and the
remaining CAD-Recode contacts still need investigation. All 198
cross-hole bounds agree in Arris, with a Gym rescore pending.
[C15 checkpoint](../ROADMAP.md#c15--benchcads-remaining-pinned-boolean-faults) ·
[Findings](../BACKLOG.md#findings) ·
[Dec 3 Nightly](https://github.com/arris-labs/arris/actions/runs/47003281338)

### Publication

The dovetail retirement `229dd741` surfaced the first candidate at
00:06 UTC on Dec 2. No batch cleared the release gates before the
checkpoint, and the maintainer chose to close C15 before preparing
`v0.13.0`. The tag-triggered run started Dec 2 at 20:41:05 UTC. The
earliest local verification of an included fix was the dovetail fix
`6bd69a1b` on Dec 1 at 23:04:56 UTC, from its local `pass` record.
Following ADR-0106, measure from that record to both successful jobs.
[C15 release decision](../ROADMAP.md#c15--benchcads-remaining-pinned-boolean-faults) ·
[Dovetail fix](https://github.com/arris-labs/arris/commit/6bd69a1b) ·
[ADR-0106](../adr/0106-extend-continuous-flow-through-c14.md#publication-timing-clarification) ·
[v0.13.0 release run](https://github.com/arris-labs/arris/actions/runs/46966056717)

| Batch | crates.io elapsed | PyPI elapsed |
| --- | --- | --- |
| C13 `v0.12.1` | about 64 h | about 64 h |
| C14 `v0.12.2` | 78 h 06 min | 81 h 01 min |
| C15 `v0.13.0` | 31 h 30 min (Dec 3, 06:35:13 UTC) | 31 h 28 min (Dec 3, 06:33:22 UTC) |

Each of the three batches published after its checkpoint. C15 reached
both registries sooner after local verification, but the three intervals
alone cannot establish what caused the difference. C15 did establish
an opportunity to begin preparation at retirement while checkpoint
work remained. ADR-0117's record of a pre-checkpoint publication
decision depends on a batch first clearing the release gates.
[C13 publication](../ROADMAP.md#c13--the-harnesss-sketch-contacts) ·
[C14 publication follow-up](../ROADMAP.md#c14--benchcads-boolean-arrangements) ·
[ADR-0117](../adr/0117-extend-continuous-flow-through-c15.md#decision)

### Constraints and terms

Closure before breadth, consumer ranking and separate cycle approval
still follow ADR-0020. Shared acceptance keeps the checker, oracle and
corpus criteria from the verification-first charter. Extending the
changelog-based release rule needs an ADR extending the temporary
amendment to ADR-0027 Decision 3. Full gate or eligible reuse, green CI,
semver, packaging, public-docs checks and maintainer-controlled tags
still apply. In the glossary, **verified** means a commit passed its
test half. A batch reaches release eligibility after the release
checks. The existing glossary terms cover the proposal.
[SEED.md §6](../../SEED.md#6-core-features) ·
[ADR-0020](../adr/0020-the-direction-after-c3-closure-then-measurement.md) ·
[ADR-0027](../adr/0027-the-changelog-is-written-when-the-change-lands.md#decision) ·
[Glossary](../../GLOSSARY.md#consumers-and-process)

### Options

**A — Extend both parts for one more checkpoint and start release
preparation at first candidate retirement.** Keep the two-plan cap,
Nightly reconciliation at selection, a shared corpus and changelog-based
bumps. When a plan's retirement produces the first consumer-visible
batch, begin the existing release checks against its pinned source.
Bring the eligible batch to the maintainer while checkpoint work
remains. Record the start of preparation, the eligibility time or
outstanding gate, and the maintainer's decision.
Keep the two registry completion intervals. This gives the delivery
trial a concrete trigger. It can cost duplicate checks if `main`
advances, and the checks can compete with checkpoint work. Allow 1–2
process plan steps plus preparation at the first retirement.

**B — Keep evidence-led selection for one more checkpoint and end the
release trial.** Keep the two-plan cap, Nightly review at selection and
shared acceptance. Restore ADR-0027's ordinary bump rule. Between-cycle
patches remain available when a consumer needs one. This keeps the
selection behavior C14 and C15 exercised and saves the effort of a
parallel release attempt. A later evaluation of pre-checkpoint delivery
would need a fresh trial. Allow 1–2 process plan steps.

**C — Return to scope agreed at cycle opening.** Apply ADR-0020's
ranking to current evidence at opening, reconcile Nightly at close and
use ADR-0027 for releases. This gives the cycle a stable scope and
reduces repeated selection review. New consumer evidence has fewer
opportunities to redirect a slot. Allow 1–2 process plan steps.

**D — Defer the decision.** Leave C15 closed and revisit when a new
consumer report or corpus result warrants a decision. This costs zero
plan steps now. Unreviewed Nightly evidence can accumulate while work
waits.

### Recommendation

Choose A for one more checkpoint. C14 and C15 show that current
evidence can change plan selection while the shared corpus holds.
Starting preparation at retirement tests the delivery question the
three batches left open. At the next checkpoint, use the recorded
gate delay and maintainer decision to judge the release trial. If no
batch clears the release gates before that checkpoint, choose B and
review selection on its own evidence.

### Decision after C15

❓ **Q6 — Continue continuous flow after C15?** Extend it for one more
shared checkpoint and begin release preparation at the first candidate
retirement (A), keep only the selection pilot (B), return to scope
agreed at cycle opening (C), or defer (D)?

➡️ Choose A. The recorded preparation and gate times will show whether
a pre-checkpoint publication decision becomes possible.

Q6 (2026-12-03), as given: “yes”. Extend continuous flow for one further
shared checkpoint. Keep the two-plan cap, Nightly reconciliation at
selection, a shared corpus and changelog-based bumps. Start release
preparation at the first retirement that yields a consumer-visible
batch. Use the existing release gates and bring the eligible batch to
the maintainer while checkpoint work remains. Record the start,
eligibility or outstanding gate, the decision and the two publication
intervals. [ADR-0121](../adr/0121-prepare-the-first-pilot-release-at-retirement.md)
records the extension. Opening a cycle requires separate approval.

## Proposed next cycle (2026-12-03)

### Evidence for opening

The Dec 3 Nightly on `f13c1f85` found dangling section edges in the
second fuse of a bar with two tangent bosses (chunk 280, `f22`) and in
the cut of a bored box by a column tangent to the bore (chunk 444,
`f28`). The latter repeats the Dec 1 fault at a different column angle
(chunk 300, `f26`). Local replays on `f13c1f85` reproduced all three
faults on the same faces with the same shrunk operands. The two
properties give closed-form volumes, and the C14 tangent-boss
fixtures give passing controls for nearby contacts. The matching
error text establishes a shared symptom. The incidence behind each
failure still needs inspection.
[Dec 3 property job](https://github.com/arris-labs/arris/actions/runs/47003281338/job/143901500749) ·
[Dec 1 finding](../BACKLOG.md#face-arrangement-is-not-a-subdivision-in-split-and-multi-tool-properties) ·
[C14 controls](../../tests/fixtures/regression/tangent-boss-arrangements.md)

The Dec 3 reports also contain a missed NURBS height minimum and a
CTC-02 AP242 survey timeout. Body-read fuzz was cancelled. These inform
the next selection review alongside the known failures reported in
green jobs. The contiguous Nightly marker in Findings is still Dec 1.
[Dec 3 Nightly](https://github.com/arris-labs/arris/actions/runs/47003281338) ·
[CTC-02 finding](../BACKLOG.md#ctc-02-ap242-e2-survey-timeout-and-drill-counts)

The latest published Gym replay predates `v0.13.0`, and the local Gym
pin work has yet to produce a reviewed corpus result. The known loft
scope is substantial: 93 three-section BenchCAD rows were deferred at
the Gym guard, and the two helical prefixes agree with the independent
drawing-order construction while differing from CadQuery's rephased
sections. A fidelity cycle needs a pairing and interpolation target.
The four audited CAD-Recode contacts still return typed refusals and
need reductions before their mechanisms can be assigned. The C15
cross-hole rescore and the 14 scale records remain consumer follow-up.
[Gym loft ADR](https://github.com/arris-labs/arris-gym/blob/1d577e97620336a122099bce4d01f66d7b4abe82/docs/adr/0026-a-cq-loft-pairs-world-placed-sections-before-smoothing.md) ·
[Gear-loft measurements](../../tests/fixtures/loft/benchcad-gear-loft-validation.md) ·
[CAD-Recode contact audit](../BACKLOG.md#cad-recode-sketch-contacts-after-the-bottom-edge-cut-audit)

### Options and shared acceptance

**A — Tangent-contact face arrangements.** Scope the cycle to those
three draws and their reductions. Require each to build with Full
validation and zero unchecked rows after native read-back and to agree
with the closed-form measures or an accepted independent oracle. Hold
the earlier tangent-boss replays, all 42 pinned BenchCAD rows, the
938 CAD-Recode builds out of 968, and the C15 real-part and script
continuity checks. Allow roughly 4–8 plan steps. Independent causes
may take separate plans under the two-plan cap. This addresses confirmed
faults on kernel-built operands while Gym measures the new wheel.

**B — BenchCAD smooth-loft fidelity.** Establish the intended section
pairing and interpolation first, then hold the reduced rectangle and
tooth examples and the three pinned gear prefixes to that geometry
under Full validation and within the measured 30 s body-worker limit.
Allow roughly 2–3 plan steps to settle the target and 4–8 to implement
and replay an agreed construction. This addresses a larger known
consumer deferral and leaves the tangent-contact faults open.

**C — Wait for the Gym release-wheel replay.** Keep the pilot decision
on record and revisit scope when Gym's `v0.13.0` comparison identifies
which measured gaps persist. Zero plan steps now. The confirmed
tangent-contact faults stay open while that evidence arrives.

### Decision for the maintainer

❓ **Q7 — Open the tangent-contact face arrangements cycle?** Approve
the three draws and shared acceptance in A, choose the loft scope (B),
or wait for the Gym replay (C)?

➡️ Choose A. The failures affect operations Arris already supports,
and the shrunk inputs and closed forms give the checkpoint a bounded
acceptance target under ADR-0020's closure rule.

Q7 (2026-12-03), as given: “yes”. Open **Tangent-contact face
arrangements** as the next cycle and use it as the pilot's shared
checkpoint. Scope it to the second tangent-boss fuse from Dec 3 and
the two tangent-bore cuts from Dec 1 and Dec 3, with oracle-backed
reductions. Require Full validation with zero unchecked rows after
native read-back and agreement with the accepted measures. Preserve
the earlier tangent-boss replays, all 42 BenchCAD rows, the 938
CAD-Recode builds and the C15 real-part and script continuity checks.
[C16](../ROADMAP.md#c16--tangent-contact-face-arrangements) opens under
ADR-0020.
