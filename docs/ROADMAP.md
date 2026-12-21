# 03 — Roadmap

[C16 checkpoint](#c16--tangent-contact-face-arrangements) ·
[Active work](#active-work) · [Measured deferrals](#tilted-circle-venturi-loft) ·
[Completed milestones](#completed-milestones) · [Committed histogram](#fixtures) ·
[Named cycles](#named-cycles-unordered)

Read the cycle or milestone that bears on the decision. Use
[Findings](BACKLOG.md#findings) for the current Nightly marker, open signatures
and replay evidence. Keep one section per cycle and one brief record per
side milestone. Each records why the work was selected, its acceptance and
dated measured deferrals, with links to the detailed evidence. Older history
and exact replay pins remain in the linked records, including the
[pre-compression roadmap][old-roadmap] (`git show 599e91bb:docs/ROADMAP.md`).

## Fixtures

A corpus fixture bundles the recipe, generated oracle expectation and
Arris dump. Acceptance checks Full, oracle STEP, mesh, mass properties,
probe classifications and provenance at the recorded tolerances. An ignored
regression names the desired typed refusal or eventual admission. Real-part
fixtures pin STEP, licence, measures, battery stages and named refusals.
[Fixture format and oracle rules](../tests/fixtures/README.md)

The docs test holds the committed-tier refusal histogram to the fixtures.
Regenerate it with
`cargo run -p arris-debug --example real_parts -- --committed`.

<!-- histogram: committed -->
11 parts, 16 solids: 16 read (2 healed), 0 refused. 54 battery stages: 50 agree, 4 both refuse, 0 Open CASCADE refuses, 0 Arris refuses.

| Cycle | Parts blocked | read | measure | write_read | box_cut | drill_x | drill_y | drill_z | fillet |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| healing | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| NURBS | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| blend network | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| sweep | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

| Refusal | Stage | Count | Blocks |
|---|---|---:|---|
<!-- /histogram -->

## C1 — the vertical slice

**Status: done 2026-09-12, tag `c1`.** Retired the representation risk through the box–cylinder cut, before broadening to the other quadrics and free-form operands.
[Milestone criteria and evidence][old-c1]

### M0 — the harness

**Done 2026-09-05, `m0`.** The workspace, layer check, wasm build and oracle STEP self-test pass.

### M1 — math and analytic geometry

**Done 2026-09-06, `m1`.** Plane–cylinder cases and pcurves pass closed-form and 1,000-case properties at the specified tolerances.

### M2 — topology, the checker, primitives, formats

**Done 2026-09-06, `m2`.** Box and cylinder counts, volume, area, native dumps and IDs survive their round trips. Each checker invariant has an isolated violation test.

### M3 — tessellation and measurement

**Done 2026-09-07, `m3`.** Primitive meshes close within the `2e-3` signed-volume limit. B-Rep measures match at `1e-9` relative.

### M4 — booleans on plane and cylinder (the risk milestone)

**Done 2026-09-11, `m4`.** Boolean identities pass in 200 poses. Provenance recovers 8 of 8 bolt-pattern walls across three parameter sets.

### M5 — sweeps and the cycle's corpus

**Done 2026-09-12, `m5`.** Profiles, extrusions and revolutions pass the corpus. Path sweeps, loft and draft remain outside C1.

### C1 acceptance corpus

The primitive, transform, boolean, sweep and provenance fixtures pass Full, oracle, mesh, measurement and provenance checks.

## C2 — the application gate

**Status: done 2026-09-19, tag `c2`, release `v0.1.1`.** The consumer probe corpus covers holes, enclosed cavity, transversal cylinders, flush union, an axis-touching revolve and chained and mixed-edge fillets in the consumer's units. The cavity has two shells and volume `9.36e-4`. NURBS intersections, path sweeps, loft, shell and healing were deferred.
[Scope, probe values and acceptance][old-c2]

## C3 — every quadric pair

**Status: done 2026-09-24, tag `c3`, release `v0.2.0`.** Every quadric pair intersects in random poses within tolerance. Box and cylinder boolean identities extend over quadric operands, with oracle-checked fixtures and blend pose properties. NURBS operands remained outside C3.
[Scope and acceptance][old-c3]

## C4 — the reader and the real-part corpus

**Status: done 2026-09-26, tag `c4`, release `v0.3.0`.** STEP round trips preserve fixture counts and measures within tolerance. Real STEP parts read checker-green or return typed refusals. The 38-part histogram supplies subsequent cycle selection. Sewing, repair and open shells went to healing.
[Scope, acceptance and original histograms][old-c4]

## C5 — the consumer's API

**Status: done 2026-10-02, tag `c5`, release `v0.4.0`.** Consumer roles and provenance survive native snapshot migration, interruption preserves model state, and mirror and XCAF assembly round trips match the oracle. Public `region2` and later feature work were deferred.
[Scope and acceptance][old-c5]

## C6 — the blend network

**Status: done 2026-10-05, tag `c6`, release `v0.5.0`.** Blend network blockers at fillet fell from 17 to 3 of 38 parts. Each new face pair has oracle-backed fixtures and posed properties. NURBS operands and remaining residue were deferred.
[Scope, histogram and acceptance][old-c6]

## C7 — prismatic features

**Status: done 2026-10-07, tag `c7`, release `v0.6.0`.** Shell, offset, multi-tool booleans and plane split pass oracle, provenance and operand-closure checks. Separately meshed face groups produce bit-identical shared edge polylines. Path sweep and loft went to the NURBS cycle.
[Scope and acceptance][old-c7]

## C8 — the query cycle

**Status: done 2026-10-11, tag `c8`, release `v0.7.0`.** Distance, ray fire, interference and planar section pass oracle fixtures and pose properties. General NURBS–NURBS distance remained outside the admitted projection path.
[Scope and acceptance][old-c8]

## C9 — the healing cycle

**Status: done 2026-10-12, tag `c9`.** Sheets, tolerance-bounded gap and orientation healing, and writer units pass Open CASCADE measure comparisons, sewn-face provenance and unit round trips. Healing blockers at read fell from 14 to 0 of 38 parts. Wire bodies and boolean sheet operands remained outside C9.
[Scope, histogram and acceptance][old-c9]

## C10 — the NURBS cycle

**Status: done 2026-10-22, tag `c10`.** NURBS booleans, path sweep and loft pass oracle fixtures and pose properties. NURBS blockers fell from 6 to 0 of 38 parts and the script corpus gained a pinned baseline. Attributes, IGES and general same-domain merging stayed deferred.
[Scope, histograms and acceptance][old-c10]

## C11 — the blend residue

**Status: done 2026-11-04, tag `c11`.** Tangent blend chains and their refused real-part and script cases became fixtures. Blend blockers fell from 4 to 0 of 38 parts and script fillet refusals from 3 to 0. Remaining refusals name the edge. Variable radius and other chamfer modes stayed deferred.
[Scope, histograms and acceptance][old-c11]

## C12 — the training harness's refusals

**Status: done 2026-11-22, tag `c12`.** Measured training-harness failures took priority over draft, thicken and public `region2` (ADR-0020). Binding point classification and selected blend, sweep and boolean reductions pass checker and oracle or name the typed limit. The real-part and script histograms hold C11's bounds.
[Scope, baselines and acceptance][old-c12]

## C13 — the harness's sketch contacts

**Status: done 2026-11-28.** The 0.11.1 baseline had 75 typed refusals and one checker failure. Pinned reductions selected sketch contacts, dangling sections and notched arcs. Fixtures pass Full against oracle or closed form, or return named same-lump refusals. On the 968 pinned CAD-Recode rows, Arris builds 938 (46 more than the baseline) and names 30 `OpDegenerateError` refusals, with zero checker failures, internal errors or timeouts. All 24 BenchCAD retainer controls agree. The 38-part histogram and 70/71 script baseline hold.

The 2026-11-27 Nightly review accounted for 21 failed jobs, including one lost runner. Four bottom-contact cases, measured BenchCAD bounds, loft and blend reports, and the unused CAD API requests stayed deferred. The maintainer continued the pilot and separately opened C14. The first fix was verified 2026-11-26 05:47 UTC and the batch published 2026-11-28 at 21:52 UTC (PyPI) and 21:53 UTC (crates.io), about 64 hours later.
[Scope, digests and checkpoint evidence][old-c13]

## C14 — BenchCAD's boolean arrangements

**Status: done 2026-12-01.** The pinned 7/6/2 refusal counts selected collars, buckets and I-beams. The Nightly draws selected tangent bosses last. All 39 BenchCAD rows, including 24 retainer controls, built within 240 s and passed Full after native read-back with zero unchecked rows. Eight accepted rows use corroborated independent references. Three boss fixtures, ten saved draws and 31 focused tests pass. CAD-Recode holds 938/968, real parts hold 38 with zero kernel-row blockers, and scripts hold 70/71.

The 2026-11-30 Nightly review covers 39 JUnits and three real-part reports. Other internal errors, 198 cross-hole bounds verdicts, gear-loft volume deltas of −10.21% and −8.85%, four CAD-Recode contacts and the CAD API asks stayed deferred. The maintainer continued the pilot and separately opened C15. The tag ran 2026-12-01 20:10:53 UTC. The 2026-12-02 crates.io and PyPI publications took 78 h 06 min and 81 h 01 min from the earliest included verification.
[Scope, independent measures, pins and publication evidence][old-c14]

## C15 — BenchCAD's remaining pinned boolean faults

**Status: done 2026-12-02.** The opening replay cleared cable routing and reproduced dovetail and sprocket. The two-site dovetail reproducer determined the first plan, scale blocked 14 of Gym's 60 unpaired frozen records and took the side slot, and the sprocket was the last reproduced internal fault. All 42 BenchCAD rows match accepted measures and pass Full with zero unchecked rows after native read-back. CAD-Recode holds 938/968, real parts hold 38 with zero kernel-row blockers, and scripts hold 70/71.

The 2026-12-01 Nightly review accounted for 21 known property failures and four replayed further signatures. Gym's placement and rescore for 14 scale records, 198 cross-hole verdicts, both gear loft deltas and four CAD-Recode contacts stayed deferred. The dovetail batch surfaced at retirement (2026-12-02 00:06 UTC, `229dd741`). The maintainer closed C15 before preparing `0.13.0` because gates remained pending, then extended the pilot through C16. The tag ran 2026-12-02 20:41:05 UTC. The 2026-12-03 crates.io and PyPI publications took 31 h 30 min and 31 h 28 min from verification.
[Scope, pinned corpus and release evidence][old-c15]

## C16 — Tangent-contact face arrangements

**Status: done 2026-12-03.** Two signed bore turns failed around a passing aligned control. Their square-hole closed forms put the bore cuts first, then the second boss fuse still failed on candidate `1393a181` and tested reuse of the first union. One slot stayed free.
[Scope](adr/0121-prepare-the-first-pilot-release-at-retirement.md) ·
[Bore evidence](adr/0122-keep-a-tangent-bore-seam-out-of-the-column-wall.md#evidence) ·
[Boss evidence](adr/0123-preserve-a-cap-crossing-at-an-interior-tangency.md#evidence)

**Shared acceptance.** The three target chunks and ten earlier boss chunks pass with their original seeds at 5,000 cases each. The 31 focused corpus tests pass with oracle caching off. Saved fixtures meet closed forms or oracle references, pass Full after native read-back with zero unchecked rows, audit provenance and preserve operand bytes on interruption. The cancellation count passes.
[Fixture replays](../tests/fixtures/regression/tangent-boss-arrangements.md#c16-candidate-replay)

- **BenchCAD:** 42 pinned rows and native reports preserved, all Full after native read-back with zero violations or unchecked rows. 33 oracle agreements and nine independently accepted rows.
  [Pinned replay](../tests/fixtures/blend/benchcad-sprocket-point-contact/README.md#pinned-42-row-replay)
- **CAD-Recode:** 938 of 968 builds by stem and hash, 30 `OpDegenerateError` refusals, all oracle builds and zero checker failures, internal errors or timeouts. Oracle archive matches C15.
- **Real parts and scripts:** 38-part histogram matches C15. The 27 fetched parts give 146 agreements and seven mutual refusals across 153 battery stages with zero kernel-row blockers. CTC-02 AP242 drill counts are the sole unexcluded failure. Seven waits remain. The excluded AP203 read took 203.5 s against a 60 s cap. Scripts retain 70/71 builds and one `SurfaceCollapses` refusal, and 21 Python controls pass.
  [CTC-02](BACKLOG.md#ctc-02-ap242-e2-survey-timeout-and-drill-counts)
- **Verification:** candidate `bc07c586` reused the full gate on `724e56e8`. Main CI on `f13c1f85` passed 32 applicable jobs. The checkpoint Nightly review is contiguous through run `47003281338` on 2026-12-03. Its 13 JUnits contain 13 known failures and three additional signatures. Both tangent traces clear; the NURBS height minimum (chunk 16) stays open. Body-read fuzz reached four hours without an artifact. Bench reports zero shared cases past 3×.
  [CI](https://github.com/arris-labs/arris/actions/runs/46966042007) · [Current Nightly marker](BACKLOG.md#findings)
- **Deferrals at close:** gear-loft volume deltas of −10.21% and −8.85%, four CAD-Recode contacts, 198 cross-hole verdicts, 14 Gym scale records, and the Open CASCADE STEP import of the reduced second boss.
  [Reader regression](../tests/fixtures/regression/fuse-tangent-boss-second-union-occt-step/fixture.json) · [C15 deferrals](#c15--benchcads-remaining-pinned-boolean-faults)

**Release pilot.** Preparation started at bore retirement `735ae940` on 2026-12-03 11:00:17 UTC. The bore-only `0.13.1` candidate reused the gate on `1393a181` and was eligible at 11:28:11 UTC. The maintainer deferred it to work on the next ideas. The boss fix joined that patch batch. Pilot continuation remains pending.

**2026-12-08.** Preparation resumed at 20:49 UTC on split-side chamfer retirement `6a7744ac`. Two Rust API breaks made the expanded batch minor. A disk-space retry cleared the full gate (3422 passes, 148 skips), semver, Cargo packaging, Python (1009 passes, two skips), mypy and Twine. The batch was eligible at 21:36:00 UTC and the maintainer approved it after reviewing the version and checks. The `v0.14.0` tag triggered at 21:50:07 UTC. The tag and main oracle jobs reproduced the pull-handle STEP self-read change from 7 to 8 vertices and 10 to 12 edges. Both registry jobs were pending at diagnosis.
[Checkpoint pins, exact timings and registry evidence][old-c16]

| C16 replay pins | Runner / corpus |
| --- | --- |
| BenchCAD runner and corpus | `fe5a8446823e3e9d144b012dd5b1fc7a4d59708e` / `5919f578ab09ec283603a082fab07c7639ab56eb` |
| CAD-Recode runner and corpus | `90051d8c7f3f08ebb36f6a6a1c92ac60a042d84e` / `17d554bbc50a23de6cf6a742a3e0ed867f000153` |

## Beside the cycles

[Active work](#active-work) · [Measured deferrals](#tilted-circle-venturi-loft) ·
[Completed milestones](#completed-milestones) · [Earlier tooling](#earlier-tooling)

These plans share the two-plan cap and use current consumer and Nightly
evidence under ADR-0020, ADR-0094 and ADR-0121. The
[C16 checkpoint](#c16--tangent-contact-face-arrangements) is closed.
Its 38-part refusal histogram and 70/71 built script stages remain the
shared baseline. The latest side-plan continuity holds 42 BenchCAD native
digests and Full read-back results and 940 of 968 CAD-Recode builds
with 28 typed refusals.
[Continuity replay](evidence/split-side-dec4-5-seams/README.md#consumer-continuity-replay)

### Active work

#### Fixture follow-ups

The [Dec 20 negative fillet replay](evidence/backlog/nightly-runs.md#december-20-split-operand-replay)
at 0/32 gives a named size refusal and a Full-clean half-radius control.
Batch its missing fixture and oracle with Dec 17–19.
The [four worm screw errors](ideas/benchcad-compound-target-kernel-failures.md)
need turning-point isolation and a 139 s representative replay.

#### Measured deferrals on 2026-12-20

[Exact trim evidence](ideas/exact-world-space-trim-evidence.md) was deferred
with four undecided comparisons and uncertain grading gain.
The [Dec 19 split replay](evidence/backlog/nightly-runs.md#december-19-split-operand-replay)
found a named refusal. Batch its missing fixture with Dec 17–18.

#### Measured deferrals on 2026-12-11

The Dec 11 Nightly real-part report retains zero kernel-row blockers
across 153 battery stages, the CTC-02 drill-count disagreement and
seven named waits. The shared refusal histogram remains 38 parts and
the script corpus baseline remains 70 of 71 stages built. Deferred
consumer work includes the 93 guarded gear-loft deadlines, the outer
Venturi loft's 0.151% volume gap, the two filleted collars'
outward bounds gaps of 3.73 × 10⁻⁴ and 1.01 × 10⁻³, and 11 loose-box
propeller verdicts. The local Gym 0.14.0 pin replay gains 282 BenchCAD
agreements. Its construction checks classify residual oracle measure
differences for 126 clevis pins and 74 shaft collars as `occt_wrong`.
The 198 unclassified cross-hole outcomes belong to the earlier
pinned slice. The explicit Luna prefix still exceeds Gym's volume,
area and centroid agreement thresholds even with the tighter box.
[Nightly review](BACKLOG.md#findings) ·
[Cross-hole rescore](#benchcad-cross-hole-bounds-rescore) ·
[Gym 0.14.0 report](https://github.com/arris-labs/arris-gym/blob/dd7df8d1463d7de1773d2d70abee8090736f9c51/docs/reports/arris-0.14.0.md#fidelity-replay) ·
[Venturi and other fidelity evidence](#tilted-circle-venturi-loft)

#### Measured deferrals on 2026-12-12

One mesh chord still fails for Gym stem 394.
[Stem 394 acceptance replay](../tests/fixtures/boolean/cad-recode-sketch-contact-394/README.md#acceptance-replay)

#### Measured deferrals on 2026-12-13

Boolean result assembly remains deferred under ADR-0143. Its four
structural steps would protect ordered shell and lump assignments but
have no current wrong result or consumer blocker. The split-side seam
work takes priority because it addresses four Nightly fillets with
unchecked S5 pairs. The compound worm-screw section witnesses remain
candidates for replay.
Reconsider assembly when a plan needs the same code or no higher-impact
replay remains.
[Assembly evidence](ideas/refactor-after-c16.md#decision)

### Completed milestones

#### Exact planar bore trim images

Completed 2026-12-21. Two distinct bores share rounded cap coordinates
and previously lacked exact trim evidence. The Rust and Python queries
certify the four pinned Gym plate programs and the adjacent-center and
reordered controls live and after native read-back. All ten pinned
cylinder verdicts hold. Gym retains coverage and grading decisions.
[Query](architecture/queries.md#exact-world-space-trim-images) ·
[Pinned replay](evidence/backlog/planar-bore-trim-images.md)

#### Exact cardinal cylinder trim images

Completed 2026-12-21. Rounded periodic charts previously left exact trim
agreement undecided. The Rust and Python queries certify exact oriented
regions for all ten pinned Gym cylinder programs, including seams, angular
and axial subdivisions, and native read-back. Gym still owns reconstruction
admission and has no measured score gain.
[Query](architecture/queries.md#exact-world-space-trim-images) ·
[Pinned replay](evidence/backlog/cylinder-trim-images.md)

#### Torsion spring outgoing trim containment

Selected 2026-12-21 after eight of fourteen spring cycle failures in one
Gym workflow reached a blocked turn with a crossing on the outgoing trim.
Both common and interference now return named NURBS face and trim
refusals for the eight pairs within 512 MiB. The 014759 refusal and
004860 overlap, exact common volume and Full read-back result are preserved.
Four incoming trims, two cylinder rotations and two dangling sections
remain separate findings.
[Fixtures and replay](../tests/fixtures/boolean/torsion-spring-outgoing-trim-containment/README.md)

#### BenchCAD compound separation cost

Selected 2026-12-20 after repeat trim construction took 89.6–92.7% of
the measured pair query on two impellers and two spur gears. Query-local
reuse lowers their direct median times to 120–197 ms and preserves the
complete results and step counts. The five 30 s Gym rows retain their
body hashes and measures. The observed 5 s admissions rise from two to
five. Spring mass properties remain open.
[Release and replay evidence](evidence/benchcad-compound-separation-cost/README.md)

#### First-curve points after swapping operands

Selected 2026-12-20 after two Nightly chunks exposed conic-first point
gaps of 1.77e-10 and 6.99e-10. Both chunks pass with each hit evaluated
on the first curve at its reported parameter.
[Frozen witnesses, oracle and passing chunks](../tests/fixtures/geom/a-line-through-a-conics-point-misses-it/README.md)

#### CAD-Recode prediction score tessellation

Selected 2026-12-18 to recover three lost Gym scores. Predictions 26,
297 and 954 execute, align and score with bounded shared-edge refinement.
All three Full-clean reductions self-score exactly 1. The 42 BenchCAD
verdicts and 940/968 CAD-Recode builds are the separate construction
baseline.
[Final replay and fixture evidence](evidence/backlog/cadrecode-prediction-score-tessellation.md#retirement-replay)

#### Torsion spring common containment

Selected 2026-12-17 after 014759 returned an invalid common and reported
its volume through interference. Both calls now refuse with NURBS face f0
and edge e5. Under 512 MiB Gym records that refusal in 39.975 s and
preserves the 004860 overlap rejection in 21.210 s. The control retains
the baseline volume, zero Full violations and one unchecked S5.
[Replay and independent trim witness](../tests/fixtures/boolean/torsion-spring-common-containment/README.md)

#### Split rim fillet containment

Selected 2026-12-17 after four Dec 12–13 fillets at radius 0.05 fail
Full and native read-back on `1edf2191`. All four now refuse with the
stripe edge and obstructing ellipse. The four 0.025 controls pass Full
live and after native read-back, and both Dec 14 size refusals keep their
entities. All five seeded chunks pass.
The [Dec 16 chamfer](evidence/backlog/nightly-runs.md#december-split-operand-replays)
now refuses by size. [Differential case 524](evidence/backlog/nightly-runs.md#case-524-probe-attribution)
exposes an Open CASCADE classification error.
[Limits, oracles and replay](evidence/split-rim-fillet/README.md#retirement-verification) ·
[C16 checkpoint](#c16--tangent-contact-face-arrangements)

#### STEP hinge tangency

Selected 2026-12-16 because one BenchCAD hinge reports point contact
along a 23.24 mm ruling at `3305d583`. Its middle tube also triggers a
plane/line refusal. Both STEP pairs now report curve contact in either
order, live and after native read-back. Both strict Gym checks pass
at `eef39c0d`. The 2026-12-17 full gate passes 3,518 tests in 42 minutes.
Gym still excludes touching pairs from compound admission. Sphere
import and the [spring variant replay](#torsion-spring-interference)
stay separate.
[Hinge controls and oracle](../tests/fixtures/regression/step-hinge-tangency/README.md) ·
[C16 checkpoint](#c16--tangent-contact-face-arrangements) ·
[Measured deferrals](#measured-deferrals-on-2026-12-13)

#### Split-side Dec 4–5 seams

Selected 2026-12-12 to decide four Nightly fillets that returned unchecked
S5 pairs. Both Dec 4 draws pass at `13e17fee` before the fixes. Bounding
the Dec 5 cylinder and spline sections clears the two remaining pairs. All four
radius-0.05 fillets pass Full live and after native read-back with audited
provenance. Sixteen property chunks pass. The separate Dec 4 1/3 open mesh
remains in Findings. The locked consumer replay preserves all 42 BenchCAD
verdicts and 940 CAD-Recode builds with 28 typed refusals.
[Seam and continuity evidence](evidence/split-side-dec4-5-seams/README.md) ·
[Retirement verification](evidence/split-side-dec4-5-seams/README.md#retirement-verification) ·
[Open mesh](BACKLOG.md#december-4-split-rim-fillet-yields-an-open-mesh) ·
[C16 checkpoint](#c16--tangent-contact-face-arrangements) ·
[Measured deferrals](#measured-deferrals-on-2026-12-12)

#### BenchCAD compound measures

Selected 2026-12-14 to fix four silent measurement errors in a shared
query ahead of the worm-screw section refusals. The four separated
targets go from preservation failures on `24dc0907` to isolated Gym
`Status.OK` at `ace1727e`, with preserved component measures and zero
unchecked rows live and after native read-back. The original plates meet
`57022.160107 mm³` each and `114044.320214 mm³` combined at relative
`1e-12`. The C1 single-solid control keeps its admission and measures
within the original allowances.
[Baseline, replay and checks](evidence/benchcad-compound-measures/README.md#retirement-verification) ·
[Deferred section and spring work](ideas/benchcad-compound-target-kernel-failures.md)

#### Torsion spring interference

Selected 2026-12-13 after [Gym](https://github.com/arris-labs/arris-gym/blob/c9476b1/docs/reports/benchcad-compound-step-targets.md#deadline-calibration)
recorded 51 spring allocation crashes among 827 compound targets on
0.14.0. Three frozen exports crashed on the starting tree. They return
named refusals under 512 MiB on the reviewed release, with a largest
sampled worker peak of 312,716 KiB. Gym still refuses all three
compounds. The Gridfinity target record and the 16-tick interruption
match the starting results. On 2026-12-17 all 48 remaining variants
finish under 512 MiB at `c210cded` with no admissions. Nine return
unsupported geometry, 16 internal errors and 23 overlap. The replay
identified an invalid successful common on 014759. The subsequent
[containment fix](#torsion-spring-common-containment) turns it into a
named refusal.
[Variant evidence](evidence/backlog/consumer-replays.md#torsion-spring-variants) ·
[Fixture and replay](../tests/fixtures/regression/torsion-spring-interference/README.md#constrained-replay)

**Pull-handle cylinder tangency.** Selected 2026-12-03 to restore closure
for two kernel-built cylinders. All 176 pull handles pass Full after
native read-back within 30 s, with 149 oracle agreements and 27 approved
source-integral comparisons.
[Replay](../tests/fixtures/boolean/fuse-pull-handle-cylinder-tangency/README.md)

**Rigid-motion axis normalization.** Selected 2026-12-04 for three native
Python failures on finite nonzero axes. All three now match the Open CASCADE
reference and pass Full live and after native read-back.
[ADR-0125](adr/0125-normalise-rigid-motion-axes-in-the-python-binding.md)

**Closed walked fillet ranges.** Selected 2026-12-04 for the analytic/NURBS
meridian twin. The exact twin agrees with the oracle with zero Full
violations and three recorded undecided pairs. The four-draw chunk passes.
The full-shard timeout stays open.
[Reduction](../tests/fixtures/blend/meridian-twin-blend-invalid-edge-ranges/README.md)

**Python provenance lookup.** Selected 2026-12-04 for missed lookups on 9 of
12 edges and 8 of 8 vertices. Equal handles now match across binding calls.
[Selection and replay][old-beside]

**Shell offsets across subdivisions and closing rims.** Selected 2026-12-04
after both fused-box shell reductions reproduced. They agree with the
reference and pass Full after native read-back.
[Reduction and replay][old-beside]

**BenchCAD gear loft body validation.** The three first-loft probes pass Full
and retain the pinned evidence for subsequent parameter and bounds replays.
[Gear evidence](../tests/fixtures/loft/benchcad-gear-loft-validation.md)

### Explicit smooth loft section parameters

Known section correspondence isolated two Gym measure gaps of 0.06285 and
0.09520 cubic units. Explicit parameters match the pinned measures and
pass Full after native read-back. Fifteen gear controls retain measure,
face-kind and provenance baselines.
[Gym replay](../tests/fixtures/loft/gym-explicit-loft-validation.md) ·
[Gear replay](../tests/fixtures/loft/benchcad-gear-loft-validation.md#explicit-parameter-change-replay)

### Loft bounds

Selected 2026-12-05 for loose Python padded extents on trimmed lofts.
The wheel matches six reference sides on three Gym lofts and within
`1e-6` on all 15 gear worker replays. Full read-back and native gear
digests hold.
[Gym replay](../tests/fixtures/loft/gym-explicit-loft-validation.md#tight-bounds-release-wheel-replay) ·
[Gear replay](../tests/fixtures/loft/benchcad-gear-loft-validation.md#tight-bounds-release-wheel-replay)

### Box-and-upright fuse

Selected 2026-12-05 for the phone-stand upright. The Gym reduction and both
pinned prefixes yield one solid, match measures and pass Full after native
read-back. Astra finishes both cuts. Sol's next `cq.Plane` call remains unsupported.
[Fixture and replay](../tests/fixtures/boolean/fuse-box-upright-rear-edge/README.md)

### BenchCAD wing fillet corner

Selected 2026-12-05 for 114 bored-hub and wing failures. All 114 targets and
44 controls build and pass Full after native read-back. The separate upper
trim miss is a typed refusal. Bounds and measure gaps remain.
[Frozen replay](../tests/fixtures/blend/benchcad-wing-fillet-corner/README.md#frozen-wing-family-replay) ·
[Open follow-up](ideas/benchcad-turned-prism-chamfer-and-wing-corner.md)

### Cylinder bridge over a tangent pair

Selected 2026-12-05 for the duplicate curve in the reduced chain and the
Gym knob's second fuse. The three lobes join in one genus-zero lump of
volume `0.3830973204570558`. The reduction, frozen prefix and four controls
pass Full after native read-back. The exposed ruling and unsupported
`Solid.cut(Solid)` stay open.
[Fixture and replay](../tests/fixtures/boolean/fuse-cylinder-bridge-over-tangent-pair/README.md) ·
[Exposed ruling](BACKLOG.md#cylinder-bridge-retains-an-exposed-ruling-in-one-lump)

### I-beam through-bore follow-up

Seven focused tests and five Gym runs on 2026-12-05 confirm C14's
transverse cut repairs. The reduction and both source programs pass Full
after native read-back. Source volumes and areas match their integrals
at `1e-9` relative.
[Source and replay](../tests/fixtures/regression/benchcad-i-beams.md)

### Transverse bore bounds

Selected 2026-12-05 for the Gym reduction and 56 pinned pistons. All meet
the `1e-6` padded bounds limit and pass Full after native read-back.
The maximum piston side delta is `2.0000000234e-7`. Frozen non-bounds
measure differences remain recorded.
[Release-wheel replay](../tests/fixtures/query/cq-through-side-bore-cylinder-bounds/README.md#release-wheel-replay)

### BenchCAD overlapping rim chamfer

Selected 2026-12-05 because the 0.11.1 overlap built a Full-refused cam.
All ten programs reproduce the pinned `BlendTooLarge` at the overlapping
chamfer, with the same entity handles and invalid oracle statuses.
[BenchCAD and Gym replays](../tests/fixtures/blend/chamfer-two-rims-use-up-face/README.md#benchcad-cam-and-overlap-cohort)

### BenchCAD rounded-rim bounds

Selected 2026-12-06 for two rounded-rim extents. Both Gym reductions and
both programs meet the `1e-6` six-side limit and pass Full after native
read-back. The full cam's non-bounds deltas remain.
[Fixtures and replay](../tests/fixtures/query/benchcad-rounded-rim-bounds/README.md)

### BenchCAD sprocket body-check profiling

Selected 2026-12-06 after 29 of 58 hit the 30 s deadline and four still
timed out on retry. The five-program x86-64 slice now completes all
120 runs with at least 2.275 s margin.
[Replay timings](../tests/fixtures/regression/benchcad-sprocket-body-check.md) ·
[Historical deadline evidence][old-sprocket]

### BenchCAD tangent keyway

Selected 2026-12-06 for the cut tangent to the chamfered bore rim. The
exact cut and controls agree with the oracle and pass Full after native
read-back.
[Fixture and replay](../tests/fixtures/boolean/benchcad-tangent-keyway/README.md)

### BenchCAD bore-wall keyway

Selected 2026-12-06 for the distinct cylindrical wall contact. The exact
cut and controls agree with the oracle and pass Full after native read-back.
[Fixture and replay](../tests/fixtures/boolean/benchcad-bore-wall-keyway/README.md)

### CAD-Recode sketch contact 366

Selected 2026-12-06 for the first of four remaining contacts. The
cylinder seam and planar corner share the same incidence. The cut agrees
with the oracle and passes Full.
[Fixture and replay](../tests/fixtures/boolean/cad-recode-sketch-contact-366/README.md#acceptance-replay)

### CAD-Recode sketch contact 394

Selected 2026-12-06 for the next exact contact. The two cylinder trims
share an axial join. The cut agrees with the oracle and passes Full.
[Fixture and replay](../tests/fixtures/boolean/cad-recode-sketch-contact-394/README.md#acceptance-replay)

### CAD-Recode sketch contact 71

The common at the shared ruling agrees with the oracle and passes Full.
The exact cut retains `NonManifold (+e49)` for the four coedges in one
lump. Both signed offsets pass Full.
[Fixture and replay](../tests/fixtures/regression/cad-recode-sketch-contact-71/README.md#acceptance-replay)

### CAD-Recode sketch contact 317

The exact second union retains `NonManifold (+v44, +v45)`. Both signed
radius offsets agree and pass Full. The final replay builds 940 of 968,
with 918 agreements, 22 unclassified outcomes and 28 typed refusals.
[Fixture and replay](../tests/fixtures/regression/cad-recode-sketch-contact-317/README.md#acceptance-replay)

### BenchCAD cross-hole bounds rescore

Selected 2026-12-06 for 198 historical bounds verdicts. The 2026-12-07 replay
passes Full after native read-back for all 198 and both boxes meet the
`1e-6` six-side limit. Residual measure differences left those outcomes
unclassified at the historical Gym pin.
[Replay and cohort pins](../tests/fixtures/query/tight-bounds-cross-hole/README.md) ·
[Later Gym replay](#tilted-circle-venturi-loft)

### BenchCAD helical gear loft fidelity

Selected 2026-12-07 for two prefix volume deltas of −10.21% and −8.85%.
Both now meet adaptive measure and padded bounds references and pass Full,
including after native read-back. All ten prefix workers meet the 30 s
deadline at 512 MiB. All 93 guarded three-section programs still time out.
[Correspondence and runtime evidence](../tests/fixtures/loft/benchcad-helical-gear-fidelity/README.md)

### Split-side chamfer Full validation

Selected 2026-12-08 after three returned-body E8/L5 reports. The Dec 7
reduction returns `BlendTooLarge` at 0.04970 and 0.05. The 0.04965
control matches the oracle and passes Full live and after native read-back
in both cap charts. Dec 5 and Nov 30 chunks pass. Dec 7 reaches a separate
undecided fillet pair.
[Reduction, NX comparison and replay](../tests/fixtures/blend/split-side-chamfer-full/README.md)

### Thin-box checker

Gym's first admitted width passes Full after native read-back. The exact
chart threshold and next smaller float still fail. All five Gym attempts
pass with the locked fixture and scorer patch. At Dec 9 selection the split
cylinder still had five native faces versus four after oracle cleanup, and
the Venturi loft had a 0.456% volume gap.
[Checker decision and fixture](adr/0140-use-the-shorter-side-of-an-exact-planar-chart-rectangle.md)

### Same-domain body unification

The split cylinder unifies to one four-face solid, preserving measure and
provenance checks. Cleanup, both chamfers and the cut pass Full after
native read-back. All 15 Gym runs pass. Unfiltered chamfer and general
same-domain merging remain outside the selected circular-trim scope.
[Admission decision](adr/0141-unify-same-domain-circular-cylinder-trims.md) ·
[Fixture and replay](../tests/fixtures/boolean/gym-split-cylinder/README.md)

### Differential binary-cut classification

The Dec 10 probe lies beyond both fuse operands' local upper caps. Arris
returns `Outside` live and after native read-back. Case 237 retains the
known oracle disagreement and three existing exclusions. The fixed-seed
replay retains 722 agreements and zero exclusions.
[Fixture and replay](../tests/fixtures/boolean/differential-binary-cut-classification/README.md) ·
[Open multi-tool probe](BACKLOG.md#differential-multi-tool-probe-classifies-out-instead-of-in)

### Tilted-circle Venturi loft

Selected 2026-12-11 for the explicit three-circle prefix's 0.0195904
padded-box gap. The side certifies in 73 of 96 allowed steps, meets the six
bounds sides within 1.004 × 10⁻⁷ at the 1 × 10⁻⁶ limit and passes Full
after native read-back. Independent integration localizes the remaining
explicit-prefix measure differences. The frozen Luna prediction still
stops at `Solid.makeLoft`.
[Fixture, measure error budget and replay](../tests/fixtures/query/gym-tilted-circle-loft/README.md) ·
[Open Venturi gaps](BACKLOG.md#tilted-venturi-loft-measures-and-admission)

**Measured deferrals on 2026-12-11.** The eight-section outer loft still
has a 0.151% volume gap, 93 guarded helical programs time out, two filleted
collars have outward bounds gaps of 3.73 × 10⁻⁴ and 1.01 × 10⁻³, and 11
propellers have loose-box verdicts. Gym 0.14.0 classifies 126 clevis pins
and 74 shaft collars as `occt_wrong` against independent integrals.
[Gym replay](https://github.com/arris-labs/arris-gym/blob/dd7df8d1463d7de1773d2d70abee8090736f9c51/docs/reports/arris-0.14.0.md#fidelity-replay) ·
[Earlier cross-hole rescore](#benchcad-cross-hole-bounds-rescore)

### Split-side fillet Full validation

Selected 2026-12-11 for returned L5/S5 violations and recurrent undecided
NURBS pairs. The rim refuses radii 0.035 and 0.05 with `BlendTooLarge`
against a 0.034894831338601 rolling-ball limit. The 0.0348 control and three
seam reductions pass Full live and after native read-back. All four pinned
chunks pass and independent signatures retain their Nightly keys.
[Wall, seam and continuity evidence](../tests/fixtures/blend/split-side-fillet-full/README.md#candidate-acceptance) ·
[Open split-side findings](BACKLOG.md#split-side-of-a-body-is-not-an-operand-clean-at-full)

### Split-side blend residuals

Selected 2026-12-11 for three blends on split sides that returned
E8, L5 or S5 violations. The folded chamfer, cap-crossing fillet and
far-cap overrun return `BlendTooLarge` with the implicated edges and
faces. The admitted controls pass Full live and after native read-back
with zero unchecked rows. Seven target and continuity chunks pass.
BenchCAD preserves 42 verdicts and native digests. CAD-Recode preserves
940 builds and 28 typed refusals.
[Reviewed acceptance](evidence/split-side-blend-residuals/README.md#retirement-acceptance) ·
[C16 checkpoint](#c16--tangent-contact-face-arrangements) ·
[Measured deferrals](#measured-deferrals-on-2026-12-11) ·
[Open split-side findings](BACKLOG.md#split-side-of-a-body-is-not-an-operand-clean-at-full)

### Agent reading paths

Selected 2026-12-12 because BACKLOG and ROADMAP account for 86% of growth
across the four entry points since C16 close. The open split-side S5 cases
retain kernel priority. The recorded split-side selection measures 1,954
bytes and its residuals bullet 558. All 57 finding headings, 226 raw ideas and the
committed histogram survive. All 13 docs tests pass.
[Findings and replay links](BACKLOG.md#findings) ·
[Measured deferrals](#tilted-circle-venturi-loft)

### Focused design references

Selected 2026-12-12 because the Operations introduction alone took
120,614 bytes to read by heading. The recorded comparison for the
[split-side reading route](README.md#document-lifecycle) measures 12,260
bytes against the earlier 156,068. All 187 code paths resolve
across the [architecture](ARCHITECTURE.md) and [data model](DATA-MODEL.md)
pages. The open split-side S5 cases retain priority over the
[measured deferrals](#tilted-circle-venturi-loft).

### Split-side S5 contacts

Selected 2026-12-12 because the Dec 9 positive fillet returned an
undecided plane–NURBS pair on a split operand. The fillet at radius `0.05`
passes Full live and after native read-back in all six placements.
The enclosure puts every possible contact outside the plane trim or
within the sole shared vertex tolerance. All nine chunks pass and the
42 BenchCAD verdicts and 940 CAD-Recode builds hold.
[Decision and replay](../tests/fixtures/blend/split-side-s5-contacts/README.md) ·
[C16 checkpoint](#c16--tangent-contact-face-arrangements) ·
[Measured deferrals](#measured-deferrals-on-2026-12-11)

### Split-side Dec 11 blends

Selected 2026-12-12 because a split-side fillet returned two loop
crossings and a face intersection on Nightly. The rim fillet overruns
the bore and the chamfer folds on its wall. Both return named size
refusals. The bore fillet passes Full live and after native read-back.
All twelve chunks, 42 BenchCAD verdicts and 940 CAD-Recode builds hold.
[Witnesses and replay](evidence/split-side-dec11-blends/README.md) ·
[C16 checkpoint](#c16--tangent-contact-face-arrangements) ·
[Measured deferrals](#measured-deferrals-on-2026-12-11)

## Earlier tooling

- The six-plan refactor sequence after C10 unified helpers and decomposed
  the builder, sweep, Bernstein and long function and file concerns. The
  committed fixtures and dumps held.
- The lean gate separates static checks from test verification
  (ADR-0032, ADR-0078 and ADR-0085). Prose and release-only diffs can reuse
  verification and CI (ADR-0069). Fork checks and maintainer landing follow
  ADR-0091. [Current gate rules](../.agents/rules/git.md)
- The differential and nightly measure agreement, typed refusals, coverage
  and regressions. The cold 1,000-draw baseline had 722 agreements and 229
  mutual refusals. The Nightly property budget is 3,600 s at up to 5,000
  cases per shard (ADR-0086). The retained timing and five fuzz baselines
  are in the [original tooling record][old-tooling].
- The first-party Python binding (ADR-0034), `arris.build` and showcase
  (ADR-0067), capability matrix and per-face surface properties support
  code-first modelling. [Architecture](ARCHITECTURE.md) ·
  [Original binding and modelling record][old-tooling]

## Named cycles, unordered

These candidates are unordered. ADR-0020's ranking uses the refusal
histogram over the real-part corpus and current evidence from consumers.
It prioritises a consumer's blocking regressions while it waits on a
swap, and applies the amendments for missing API and measured refusals.
Each cycle takes its number when approved and opened. At the shared
checkpoint, the maintainer considers pilot continuation and opening
another cycle as separate decisions (ADR-0020, ADR-0117).

- **The plugin CAD's remaining asks**: draft, faces tapered about a
  neutral plane or a parting line (a plane turned about a line on planes,
  a cone on a cylinder, ADR-0047); thicken, a sheet body (ADR-0057) grown
  into a solid through ADR-0048's offset; and `region2` as public API over
  `Curve2` with exact predicates, which S5's exact polygon–polygon overlap
  rides on (A5 and A7 of `docs/ideas/plugin-cad-consumer-asks.md`).
  Opened as C12 and moved out at its re-scope. The harness's measured
  sketch contacts ranked ahead of it at C12's close under ADR-0020's
  amendment of 2026-11-16.
- **The attribute cycle** — attributes a consumer attaches to entities,
  carried through every operation by declared rules over the split order
  ADR-0009 fixes, for a consumer with no naming scheme of its own
  (Parasolid's attribute definitions).
- **The breadth-and-speed cycle** — IGES, read and write; same-domain face
  merging; the performance pass the design reserved room for.

## What not to spend agent time on

A sketch constraint solver, rendering, UI, physics, drawings, mesh
processing beyond tessellation, formats beyond STEP and the native one,
and speed as a headline (`SEED.md` §4 non-goals). A backlog line that
lands in one of these is rejected with that reference.

[old-roadmap]: https://github.com/arris-labs/arris/blob/599e91bbf3f6d8e598439f373c9d5b81e98b5f81/docs/ROADMAP.md#03--roadmap
[old-c1]: https://github.com/arris-labs/arris/blob/599e91bbf3f6d8e598439f373c9d5b81e98b5f81/docs/ROADMAP.md#c1--the-vertical-slice
[old-c2]: https://github.com/arris-labs/arris/blob/599e91bbf3f6d8e598439f373c9d5b81e98b5f81/docs/ROADMAP.md#c2--the-application-gate
[old-c3]: https://github.com/arris-labs/arris/blob/599e91bbf3f6d8e598439f373c9d5b81e98b5f81/docs/ROADMAP.md#c3--every-quadric-pair
[old-c4]: https://github.com/arris-labs/arris/blob/599e91bbf3f6d8e598439f373c9d5b81e98b5f81/docs/ROADMAP.md#c4--the-reader-and-the-real-part-corpus
[old-c5]: https://github.com/arris-labs/arris/blob/599e91bbf3f6d8e598439f373c9d5b81e98b5f81/docs/ROADMAP.md#c5--the-consumers-api
[old-c6]: https://github.com/arris-labs/arris/blob/599e91bbf3f6d8e598439f373c9d5b81e98b5f81/docs/ROADMAP.md#c6--the-blend-network
[old-c7]: https://github.com/arris-labs/arris/blob/599e91bbf3f6d8e598439f373c9d5b81e98b5f81/docs/ROADMAP.md#c7--prismatic-features
[old-c8]: https://github.com/arris-labs/arris/blob/599e91bbf3f6d8e598439f373c9d5b81e98b5f81/docs/ROADMAP.md#c8--the-query-cycle
[old-c9]: https://github.com/arris-labs/arris/blob/599e91bbf3f6d8e598439f373c9d5b81e98b5f81/docs/ROADMAP.md#c9--the-healing-cycle
[old-c10]: https://github.com/arris-labs/arris/blob/599e91bbf3f6d8e598439f373c9d5b81e98b5f81/docs/ROADMAP.md#c10--the-nurbs-cycle
[old-c11]: https://github.com/arris-labs/arris/blob/599e91bbf3f6d8e598439f373c9d5b81e98b5f81/docs/ROADMAP.md#c11--the-blend-residue
[old-c12]: https://github.com/arris-labs/arris/blob/599e91bbf3f6d8e598439f373c9d5b81e98b5f81/docs/ROADMAP.md#c12--the-training-harnesss-refusals
[old-c13]: https://github.com/arris-labs/arris/blob/599e91bbf3f6d8e598439f373c9d5b81e98b5f81/docs/ROADMAP.md#c13--the-harnesss-sketch-contacts
[old-c14]: https://github.com/arris-labs/arris/blob/599e91bbf3f6d8e598439f373c9d5b81e98b5f81/docs/ROADMAP.md#c14--benchcads-boolean-arrangements
[old-c15]: https://github.com/arris-labs/arris/blob/599e91bbf3f6d8e598439f373c9d5b81e98b5f81/docs/ROADMAP.md#c15--benchcads-remaining-pinned-boolean-faults
[old-c16]: https://github.com/arris-labs/arris/blob/599e91bbf3f6d8e598439f373c9d5b81e98b5f81/docs/ROADMAP.md#c16--tangent-contact-face-arrangements
[old-beside]: https://github.com/arris-labs/arris/blob/599e91bbf3f6d8e598439f373c9d5b81e98b5f81/docs/ROADMAP.md#beside-the-cycles
[old-sprocket]: https://github.com/arris-labs/arris/blob/599e91bbf3f6d8e598439f373c9d5b81e98b5f81/docs/ROADMAP.md#benchcad-sprocket-body-check-profiling
[old-tooling]: https://github.com/arris-labs/arris/blob/599e91bbf3f6d8e598439f373c9d5b81e98b5f81/docs/ROADMAP.md#L2492-L2610
