# Backlog

[Findings](#findings) · [Raw ideas](#raw-ideas) · [Rejected](#rejected)

## Findings

**Last contiguous Nightly run reviewed:** `50600062244` (2026-12-20).

[Dec 20](evidence/backlog/nightly-runs.md#december-20) covers all jobs,
including 20 JUnit failures, 17 in green jobs, and cancelled body-read fuzz.

[Dec 19](evidence/backlog/nightly-runs.md#december-19) covers all jobs,
including 16 JUnit failures, ten in green jobs, and cancelled body-read fuzz.

[Dec 18](evidence/backlog/nightly-runs.md#december-18) covers all jobs,
including 22 JUnit failures, seven in green jobs, and cancelled body-read fuzz.

[Dec 17](evidence/backlog/nightly-runs.md#december-17) covers all jobs,
including three split failures in a green job and cancelled body-read fuzz.

[Dec 16](evidence/backlog/nightly-runs.md#december-16) and
[Dec 15](evidence/backlog/nightly-runs.md#december-15) cover all jobs,
including 11 and ten failures respectively in green jobs.

[Dec 14 review](evidence/backlog/nightly-runs.md#december-14) covers
all jobs including 10 failures in green jobs.

[Dec 13 review](evidence/backlog/nightly-runs.md#december-13) covers
all jobs including 15 failures in green jobs.

Split-side blend residuals selection reviewed the available reports from
the [Dec 11 Nightly](https://github.com/arris-labs/arris/actions/runs/48844036096)
on `af8a24ec0ad475fdce94872a9ffc5d90c9468fbb`. The real-parts report
repeats the CTC-02 AP242 drill-count disagreement and seven named waits.
Its 27 surveys give 146 agreements and seven mutual refusals across 153
battery stages, with zero kernel-row blockers. Bench reports zero shared
cases past 3×. The differential and property jobs were still running.
At selection the contiguous marker was still at Dec 10.
[Real-parts report](https://github.com/arris-labs/arris/actions/runs/48844036096/artifacts/16555698592) ·
[Bench report](https://github.com/arris-labs/arris/actions/runs/48844036096/artifacts/16559077765)

**Final Dec 11 review.** This supersedes the partial review at selection.
All jobs are accounted for. The 13 JUnit reports
contain 15 property failures, including two omitted NURBS minima under
a signature outside the current triage list. The real-part drill-count
disagreement and seven waits persist. Body-read fuzz reached four hours.
[Run and replays](evidence/backlog/nightly-runs.md#december-11) ·
[Extrema](#extrema-surfaces-and-neighbours-fail-on-nurbs-grids)

During the continuous flow pilot (ADR-0094, ADR-0121), review Nightly
runs on `main` after the marker in creation order. Set the limit on
`gh run list --workflow nightly.yml --branch main` to reach the marker.
Account for failing jobs and known signatures in green jobs. Advance
the marker only through the last contiguous reviewed run. Pending jobs
or insufficient evidence leave a gap. Record findings even when both
plan slots are occupied. At the shared checkpoint, `/close-cycle`
reconciles Nightly and reviews open findings and their replay evidence.

Keep one heading per finding. Record What, Where, Seen (run, commit,
seed and case count), Reproduce (command or artifact), Evidence and
State. A raw finding needs a reduction. A measured finding has numbers.
A fixture or named exclusion pins its result. Record the next action
when known. Store shared run details once in the
[Nightly records](evidence/backlog/nightly-runs.md) and link longer evidence
from the finding. Match signatures in
[`tools/nightly-known.txt`](../tools/nightly-known.txt) to the headings
here and retain them while their draws recur.

C16 candidate `bc07c586` reproduced the 16 ignored cases and four
coplanar-solids cases with the oracle cache off. The swept-thread
regression still takes minutes and reports the recorded centroid gap.
[Checkpoint replays](evidence/backlog/checkpoint-replays.md)

### Gym admission for exact trim evidence

The Rust and Python queries certify exact trim regions for the ten pinned
cylinder programs and four pinned bored-plate programs before and after
native read-back. Gym still needs to prove whole-body coverage and run
the grading admission controls in both operand orders. Score impact
remains unmeasured.
[Cylinder replay](evidence/backlog/cylinder-trim-images.md) ·
[Plate replay](evidence/backlog/planar-bore-trim-images.md) ·
[Gym admission](https://github.com/arris-labs/arris-gym/blob/2f0626a56a733decac4deaec9da37a16ab02f434/docs/adr/0061-grade-proven-reconstruction-boundary-agreement.md)

### Torsion spring common returns an invalid body

Closed for 014759. At `c210cded`, its common failed L4 and L5 and
native read-back while interference reported 2.534297467303131 mm³.
Both calls now return the same named refusal on original NURBS face f0
and edge e5. The 004860 overlap control retains its volume and unchecked
S5. The other unchecked commons and the arrangement errors remain open.
[Baseline and current evidence](evidence/backlog/consumer-replays.md#torsion-spring-variants)

### Compound mass properties change after combining separated solids

Four BenchCAD STEP exports on local main `24dc0907` fail Gym's
component preservation check despite passing Full with zero unchecked rows.
The original chamfered plates also miss the independent volume by
`1.4359e-5 mm³` each. The fixed-face replay traces the drift to
reference-dependent flux across tolerance-sized trim gaps. At `ace1727e`
all four return `Status.OK` with preserved volume, area, centroid, bounds
and counts in isolated Gym workers. Both plates, their combination and native
read-back meet the dimension-derived volume at relative `1e-12`.
The tall frustum and axially translated trim-gap controls hold the prism
certificate to the signed radial result when axial flux cannot be certified.
[Baseline and reviewed replay](evidence/benchcad-compound-measures/README.md#retirement-verification) ·
[ADR-0144](adr/0144-measure-volume-and-moments-in-shell-local-frames.md)

### Cylinder bridge retains an exposed ruling in one lump

- What: a bridge cylinder joins two tangent lumps while their contact ruling remains on the boundary of the resulting lump. ADR-0088 requires `TangentContact`.
- Where: `regression/fuse-cylinder-bridge-over-tangent-pair-exposed`.
- Seen: `9b428dde`, Open CASCADE 8.0.1.
- Reproduce: `ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus --run-ignored only -E 'test(=regression_fuse_cylinder_bridge_over_tangent_pair_exposed)'`.
- Evidence: at bridge center `y = 0.26`, the left wall's seam touches the right wall's interior. Arris reports 14 vertices, 29 edges and 17 faces, with no Full findings. Open CASCADE reports 14 vertices, 31 edges and 18 faces and imprints a four-use ruling. Its STEP returns `not a closed shell` in Arris. Open CASCADE reads the Arris STEP with Arris's trim counts and agrees on measures and probes. [Fixture evidence](../tests/fixtures/boolean/fuse-cylinder-bridge-over-tangent-pair/README.md#controls)
- State: ignored regression with the desired `TangentContact` refusal.

### Gym knob bore call and reduction comparison

- What: the frozen Matched Luna knob stops at Gym's `UnsupportedApi: Solid.cut(Solid)`. The pinned reduction's pytest comparison raises `KeyError: 'area'` after a successful build.
- Where: Gym `lobed_knob_008476_s20260505` and `cq-fuse-cylinder-bridge`.
- Seen: Arris `9b428dde`, Gym `901a1cffee90df1e6acbf6dd4b1e04e9e54bc3e2`.
- Reproduce: replay the frozen knob and run `python -m pytest --runxfail tests/test_regression.py -k cq-fuse-cylinder-bridge` in the pinned Gym environment. [Replay commands and evidence](../tests/fixtures/boolean/fuse-cylinder-bridge-over-tangent-pair/README.md#frozen-gym-prediction)
- Evidence: the fourth lobe and boss agree with the oracle and pass Full after native read-back. The bore call leaves zero paired scores and reward −1.0. Filling the reduction's missing area, centroid, shell count and genus from the oracle in scratch lets pytest pass.
- State: open in the Gym adapter and regression fixture.

### BenchCAD wing fillet oracle STEP trim

- What: Arris's STEP reader reports a gap past the cap on the single-arc upper fillet reduction exported by Open CASCADE.
- Where: `blend/benchcad-wing-fillet-contact-single-rim`.
- Seen: `64769b02`, Open CASCADE 8.0.1.
- Reproduce: `ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus -E 'test(=blend_benchcad_wing_fillet_contact_single_rim)'`.
- Evidence: the reader reports a gap of `5.444560248716591` on entity #146. The live oracle and its reading of the Arris STEP agree on the measured result. The Arris result passes Full before and after native read-back. [Reduced fixture](../tests/fixtures/blend/benchcad-wing-fillet-contact-single-rim/fixture.json)
- State: excluded from the fixture's plain oracle STEP read-back stage.

### Analytic elbow tolerance sewing retains the written trim convention

- What: `boolean/pipe-elbow-fuse-band-ends` joins the cylinder's end to the torus while its inherited seam starts one axial shift away from that ring. Including the chart gaps in the integration changes the default volume by `−2πd/3` and the area by `−2πd` for `d = 2.5e−8`.
- Where: the native seam and the same seam written to STEP. [Fixture](../tests/fixtures/boolean/pipe-elbow-fuse-band-ends/fixture.json)
- Seen: `b4486a4a` with the full gate. All four native dumps and STEP outputs match the pre-fillet-plan source `5cbf3491`.
- Reproduce: `cargo nextest run -p arris --test corpus -E 'test(=boolean_pipe_elbow_fuse_band_ends)'` on `b4486a4a`.
- Evidence: the default volume is `27.3707771374534` with the gaps included and `27.37077718981327` under the written trim convention. Open CASCADE reproduces the latter on the unchanged Arris STEP. Moving the operand end to the shared ring while keeping the free end fixed reproduces the closed-section measures.
- State: open. Keep the written-trim measure convention for analytic sewings until the retained seam can agree with both native and STEP geometry.

### coplanar-solids-property-finds-four-faults

- The coplanar-solids property found fuse, chain and interference
  faults on boxes and cylinders with coplanar bottoms. Four ignored
  coplanar fuse cases reproduce on C16 with the oracle cache off. Trace
  the plane/line section request in the pave or coincident-face path.
- Seen and reproduce: [Recorded draws and replay](evidence/backlog/boolean-replays.md#coplanar-solids-property-finds-four-faults).

### split-side-of-a-body-is-not-an-operand-clean-at-full

- [Dec 20 replay](evidence/backlog/nightly-runs.md#december-20-split-operand-replay)
  on `f7db8cdc` gives a named size refusal for negative fillet 0/32
  and a Full-clean half-radius control. Batch the fixture and oracle
  with Dec 17–19. Positive 3/43 still awaits replay for unchecked S5.
- [Dec 19 replay](evidence/backlog/nightly-runs.md#december-19-split-operand-replay)
  on `3fd09c87` gives a named size refusal for positive fillet 0/29
  and a Full-clean half-radius control. Batch the exact fixture and
  oracle with Dec 17–18.
- [Dec 18 replay](evidence/backlog/nightly-runs.md#december-18-split-operand-replay)
  on `fe275067` gives a named size refusal for chamfer 1/24 and a
  Full-clean fillet for 3/30. Batch both minima with the missing Dec 17
  fixtures and oracles.
- [Dec 17 replay](evidence/backlog/nightly-runs.md#december-17-split-operand-replay)
  on `fe275067` gives two named size refusals with unchanged model
  bytes and one clean fillet. All three half-size controls pass Full
  live and after native read-back. Exact fixture coverage remains open.
- Both Dec 9 fillets in `split_prop::a_side_is_an_operand_of_every_operation`
  pass Full live and after native read-back. The positive fillet
  (shard 2/chunk 10) meets the plane trim only within the tolerance
  of the shared vertex. The negative control is shard 1/chunk 58.
  [Plane–NURBS bounds and replay](../tests/fixtures/blend/split-side-s5-contacts/README.md)
- The Dec 1 chamfer and the Dec 8 and Dec 9 returned-body crossings now
  return named size refusals and their controls pass Full. The Dec 7
  chamfer and Dec 10 far-cap fillet return the recorded refusals. The
  seam controls pass Full.
  [Reviewed outcomes](evidence/split-side-blend-residuals/README.md#retirement-acceptance)
- At size `0.05` the Dec 11 fillet 3/72 overruns the bore and chamfer
  0/96 folds on the wall. Both return `BlendTooLarge` with the rim and
  obstructing face. Fillet 2/12 meets at its shared arc and passes Full
  live and after native read-back. [Witnesses and controls](evidence/split-side-dec11-blends/README.md)
- The four Dec 12–13 split rim fillets that failed Full and native
  read-back at radius 0.05 on `1edf2191` return `BlendTooLarge` with the
  stripe edge and obstructing ellipse. All four 0.025 controls pass Full
  live and after native read-back. Dec 14 1/52 keeps its named refusal
  at both radii. [Exact verdicts and proof](evidence/split-rim-fillet/README.md#pose-and-cancellation-replay)
- On `c210cded` all five Dec 12, 14 and 15 positive fillets with
  unchecked S5 pairs pass Full live and after native read-back. The
  Dec 16 positive chamfer 1/33 returns `BlendTooLarge(e44, f31)` and
  leaves the model unchanged. [Exact replays](evidence/backlog/nightly-runs.md#december-split-operand-replays)

#### Dec 4–5 seam closure

All four nominal radius `0.05` fillets build with zero Full violations
and zero unchecked rows live and after native read-back. The Dec 4 draws
1/3 and 3/100 follow their shared isocurves. Dec 5 draw 0/135 confines
cylinder–spline contact to the tolerance of shared arc `e120`. Dec 5 draw
2/131 confines the NURBS trace to retained charts and finds shared arc
`e98`. Both sides pass Full and the exact fillets preserve model and
provenance bytes. The Dec 11 draw 2/12 stays clean.
[Historical and current verdicts, oracle records and replays](evidence/split-side-dec4-5-seams/README.md)

### December 4 split rim fillet yields an open mesh

The negative split side's radius `0.05` fillet from Dec 4 shard 1/chunk 3
passes Full live and after native read-back. Its independent corpus recipe
reaches the mesh stage and yields an open mesh at chord `0.001`. Trace the
open boundary in this fixture before promoting its mesh check.
[Ignored regression and oracle](../tests/fixtures/regression/split-side-dec04-1-3-mesh/README.md)

### Traced S5 branches at a shared vertex

- On `a2941c75`, the ordinary successful plane–NURBS trace reports
  `FacesIntersect` at both shared radii in
  `full::s5::tests::s5_plane_contact_uses_the_shared_vertex_tolerance`.
  The branch lies inside the larger radius. Its faces share a vertex
  but no edge, so the shared-edge check misses it.
- Run `cargo nextest run -p arris-check -E 'test(/s5_plane_contact_uses_the_shared_vertex_tolerance/)'`.
  The test checks the enclosure at both radii and asserts the outside
  violation. Apply S5's shared-vertex rule to traced branches and assert
  admission at the larger radius while preserving the outside witness.
  [Exact branch and thresholds](../tests/fixtures/blend/split-side-s5-contacts/README.md#chart-pose-and-tolerance-controls)

### cut-many-differs-from-the-chain-of-cuts

- [Dec 20](evidence/backlog/nightly-runs.md#december-20) Chain 3/34 adds two vertices and edges.
- [Dec 19](evidence/backlog/nightly-runs.md#december-19) Check two extra edges and vertices in each chain at 6/23 and 7/58.
- [Dec 18](evidence/backlog/nightly-runs.md#december-18) Check the two extra edges and vertices in each chain at 0/38 and 5/35.
- `multi_tool_prop` reports two extra edges and vertices in the serial
  chain and relative volume gaps of `1e-8` to `1e-7`. The Dec 3
  shard 6 chunk 57 counts reproduce on C16. Dec 10 shard 1 chunk 29
  gives `[1, 9, 36, 24]` against `[1, 9, 38, 26]`.
- Pin count and volume cases and trace the split that adds the edges.
- Seen and reproduce: [Recorded draws and replay](evidence/backlog/boolean-replays.md#cut-many-differs-from-the-chain-of-cuts).

### face-arrangement-is-not-a-subdivision-in-split-and-multi-tool-properties

- Common and interference give named face and trim refusals on the eight
  outgoing spring cases. Four incoming trims still lack a crossing
  witness and two cylinder cycles turn three times. Reduce those groups
  separately from the two dangling sections.
  [Spring evidence](evidence/backlog/consumer-replays.md#outgoing-trim-containment).
- [Dec 20 comparison](evidence/backlog/consumer-replays.md#spring-001140-and-cadrille-779)
  on `f7db8cdc` separates spring 001140's arrival at a stub from
  Cadrille 779's twice-turning planar boundary. Investigate the spring
  node independently. The sketch crosses itself before extrusion.
- [Spring replays](evidence/backlog/consumer-replays.md#exact-results-by-export)
  on `c210cded` add 16 internal errors in compound interference.
  Fourteen cycles fail to turn once and two sections dangle on f6.
  A shared cause with the property failures remains unproven.
- Split, section and reversed `fuse_many` return typed arrangement
  errors. Tangent-boss and tangent-bore controls from C16 pass in
  `boolean/`. The Dec 4 first-boss draw and independent split, section
  and multi-tool draws still need reductions. Dec 8 also reported a
  dangling section on f29 in tangent-column chunk 8 on the pre-fix tip.
  [Dec 8 run and replay](evidence/backlog/nightly-runs.md#december-89)
- Seen and reproduce: [Recorded draws and replay](evidence/backlog/boolean-replays.md#face-arrangement-is-not-a-subdivision-in-split-and-multi-tool-properties).

### a-narrow-unmerged-cap-piece-has-no-selection-verdict

- What: Separate crossings on the side and end trims close a small cap
  piece between the two trims and the boss rim. Its interior sample is
  classified on the rim. Piece selection has no transverse side verdict
  for the loop made of two trim stubs and a coplanar image, and `fuse`
  returns a typed `Unsupported` naming the cap and circular edge.
- Evidence: At the default incident tolerance `1e-7`, tested boss
  offsets from `0.00045` through `0.0008` reach this refusal. Offsets
  `0.0009` and `0.001` build and pass Full. At `0.001`, raising just
  the incident tolerance to `1.4e-7` reproduces the refusal with the
  positive control's oracle measures and topology. The side crossing
  stays about `5e-7` from the corner. The selection fault occurs
  before a retained loop can be checked by L4.
- Reproduce: `cargo nextest run -p arris --test corpus --run-ignored only
  -E 'test(/^regression_fuse_tangent_boss_coplanar_cap_corner_(narrow|short_seam)$/)'`.
- State: fixture `regression/fuse-tangent-boss-coplanar-cap-corner-narrow`
  and `regression/fuse-tangent-boss-coplanar-cap-corner-short-seam`.
  [Narrow reduction](../tests/fixtures/regression/fuse-tangent-boss-coplanar-cap-corner-narrow/fixture.json)
  The merged-corner order is resolved by [ADR-0114](adr/0114-order-a-circular-image-at-a-merged-planar-corner.md).
- A tangency at the boss seam can end both the short rim image and
  the adjoining end-trim piece. Closed endpoint comparisons to
  rounding restore the cap walk. When the two-coedge loop has no
  interior sample, a written junction beyond L2 or a mean width
  below L4 yields the same named refusal. The short-seam reduction
  exercises both reasons with identical paves and images.
  [Merged short-seam reduction](../tests/fixtures/regression/fuse-tangent-boss-coplanar-cap-corner-short-seam/fixture.json)

### drill-seam-within-the-collar-cap-tolerance

- What: A transverse drill seam half a face tolerance below a filleted collar's cap gives `SplitFault::Turn` on the drill wall, with both operands clean at Full.
- Evidence: The cap receives an image of the drill seam between two torus hits within tolerance. The same drill cuts successfully with the seam on its exposed side. Its Open CASCADE measures preserve the result's symmetry.
- Reproduce: `cargo nextest run -p arris --test corpus --run-ignored only
  -E 'test(=regression_benchcad_shaft_collar_seam_within_tolerance)'`.
- State: fixture `regression/benchcad-shaft-collar-seam-within-tolerance`.
  [One-flank regression](../tests/fixtures/regression/benchcad-shaft-collar-seam-within-tolerance/fixture.json)
- The fix is: resolve near-cap seam images and section crossings consistently when the ruling and the cap plane are separated.

### narrow-i-beam-strip-changes-in-step-transfer

- What: A filleted beam cut with a `5e-8` inboard seam gap passes Full at
  `4.9e-8` parametric tolerance. Open CASCADE reads the Arris STEP as two
  shells with volume `912.1347160619`. Its direct recipe gives one shell
  with volume `935.8714080355`. Arris measures `935.8712429465` in memory.
- Reproduce: `ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus --run-ignored only -E 'test(=regression_benchcad_i_beam_fillet_seam_narrow_chart_step)'`.
- State: fixture `regression/benchcad-i-beam-fillet-seam-narrow-chart`.
  [Reduction and Open CASCADE record](../tests/fixtures/regression/benchcad-i-beam-fillet-seam-narrow-chart/fixture.json)
- The fix is: trace the narrow drill-wall strip through STEP transfer and compare the resulting topology against the direct recipe.

### cylinder-rim-pave-off-tangent-ruling

- What: An off-centre fitted cylinder crossing yields `SplitFault::Turn`
  at its tangent rim.
- Reproduce: `cargo nextest run -p arris --test corpus --run-ignored only
  -E 'test(=regression_fuse_cylinder_rim_pave_off_ruling)'`.
  [Two-cylinder fixture](../tests/fixtures/regression/fuse-cylinder-rim-pave-off-ruling/fixture.json)
- Evidence: The edge–face touch is on the exact ruling. The resolved
  rim pave lies `1.37e-7` across the ruling, outside both `1e-7` face
  tolerances. The order certificate in ADR-0104 requires a pave within
  the face tolerance. Open CASCADE gives one genus-0 shell with volume
  `321.294142` and area `292.4311376`.
- State: fixture `regression/fuse-cylinder-rim-pave-off-ruling`.
- The fix is: place the resolved hit on both supports at the tangent
  ruling before ordering the section rays.

### near-cap-arc-wall-crossings-refuse-fuse

- A plate cap half a model tolerance below the ruling between two
  circular prism walls leaves short crossings near that ruling. The
  arrangement returns `TangentContact` on the cap. Open CASCADE gives
  one shell of genus 1 and volume `75516.38824`.
- Reproduce: `cargo nextest run -p arris --test corpus --run-ignored only
  -E 'test(=regression_cad_recode_edge_vertex_contact_670_near_cap)'`.
- State: fixture `regression/cad-recode-edge-vertex-contact-670-near-cap`.
  Resolve the nearby crossing blocks independently of the one-sided
  ruling image rule in [ADR-0102](adr/0102-axial-trims-decide-planar-ruling-images.md).
  [Reduction](../tests/fixtures/regression/cad-recode-edge-vertex-contact-670-near-cap/fixture.json)

### near-wall-planar-corner-refuses-cut

- A rectangular through-cut whose corner is displaced half a model
  tolerance from a slanted prism wall still reports plane–line
  `Unsupported`. At four tolerances the inward offset leaves connected
  material and the outward offset separates it. Open CASCADE 8.0.1
  treats both half-tolerance offsets as a shared edge contact.
- Reproduce: `cargo nextest run -p arris --test corpus --run-ignored only
  -E 'test(=regression_cad_recode_edge_vertex_contact_167_near_wall)'`.
- State: fixture `regression/cad-recode-edge-vertex-contact-167-near-wall`.
  Resolve the offset crossings in the coincidence band independently of
  the exact planar split in [ADR-0103](adr/0103-a-planar-corner-can-span-a-wall.md).
  The [translated reduction](../tests/fixtures/boolean/cad-recode-edge-vertex-contact-167-far-wall/fixture.json)
  pins `Unsupported` for both signs after a common translation.
  [Reduction](../tests/fixtures/regression/cad-recode-edge-vertex-contact-167-near-wall/fixture.json)

### tangent-through-bore-far-pose-arrangement

- A cut whose bore touches two side walls fails at f10 because the face
  arrangement has a cycle that does not turn once. Both operands pass
  Full after a shared 90° rotation about `(1, 2, 3)` and translation by
  `(10000, 0, 0)`. The [ignored fixture](../tests/fixtures/regression/tangent-through-bore-far-pose/fixture.json)
  reproduces the fault before and after ADR-0101. Open CASCADE builds
  two solids with combined volume `17.71681469281793` and area
  `62.28318530716295`.
- Reproduce: `cargo nextest run -p arris --test corpus --run-ignored only
  -E 'test(=regression_tangent_through_bore_far_pose)'`.
- State: fixture `regression/tangent-through-bore-far-pose`.

### pull-handle-cylinder-section-incidences

- A common 15° turn about `y` leaves a dangling section on the crossbar
  wall. Its lower rim touch stays unpaved and both section blocks at
  that end are dropped before cap selection. The
  [turned reduction](../tests/fixtures/regression/fuse-pull-handle-cylinder-tangency-turned/fixture.json)
  records the same Open CASCADE solid and measures as the unturned fuse.
- A penetration of two entity tolerances leaves a piece of the upright
  top cap with no interior point at its chart clearance. The
  [shallow-overlap reduction](../tests/fixtures/regression/fuse-pull-handle-cylinder-tangency-narrow/fixture.json)
  records the Open CASCADE result, including touching wires on the
  crossbar wall. Four tolerances clear the arrangement band.
- Reproduce with `cargo nextest run -p arris --test corpus --run-ignored only
  -E 'test(/regression_fuse_pull_handle_cylinder_tangency_(turned|narrow)/)'`.

### cad-recode-sketch-contacts-after-the-bottom-edge-cut-audit

- Stems `47`, `322`, `791`, `366` and `394` build and agree with the
  pinned oracle. The interference and common for `71` also pass.
  Exact `71` cut and `317` union preserve typed refusals for same-lump
  contact. Supporting them requires a Solid contract decision.
- Replay `71` and `317` with the candidate wheel and pinned prefix
  procedure. Clarify Python `Model.fuse` documentation for refused
  source edges and vertices.
  [Prefix audit](../tests/fixtures/boolean/tangent-sketch-cut-from-bottom/README.md#cad-recode-prefix-audit)
- Seen and reproduce: [Recorded draws and replay](evidence/backlog/consumer-replays.md#cad-recode-sketch-contacts-after-the-bottom-edge-cut-audit).

### cad-recode-380-oracle-mass-properties-at-the-second-union

- Stem `380` builds through the second union. The frozen measure gap
  persists on C16. Adaptive Open CASCADE measurements agree with Arris
  within `1e-9`. Validate adaptive integration on the consumer oracle
  and regenerate the affected reference measures.
- Seen and reproduce: [Recorded draws and replay](evidence/backlog/consumer-replays.md#cad-recode-380-oracle-mass-properties-at-the-second-union).

### benchcad-retainer-cap-near-contacts

- What: Full reports L5 on signed plate offsets of `±5e-8`. At `+1e-7`
  the cylinder face split has a dangling edge. At a mesh chord of `0.001`,
  the `±1e-5` offsets and a cylinder seam at 100° leave cap chords crossing.
- Where: the retainer near-contact and seam-mesh corpus regressions.
- Seen: the [C13 retainer plate replay](../tests/fixtures/boolean/retainer-plate-arc-union/README.md#retainer-plate-arc-union-replay)
  closes the 24 original programs. The offset and seam controls expose
  these separate failures at `b85a5ad0`.
- Reproduce: `cargo nextest run -p arris --test corpus --run-ignored only
  -E 'test(/regression_retainer_plate_arc_union_(near|offset|separated|intersecting|seam)/)'`.
- Evidence: Open CASCADE builds the intermediate offsets as one genus-zero
  solid. The finer `1e-5` chord closes the mesh for the `±1e-5` offsets.
  See the [near-contact cases](../tests/fixtures/boolean/retainer-plate-arc-union/README.md#remaining-near-contact-cases).
- State: fixture `regression/retainer-plate-arc-union-near-contact` and
  `regression/retainer-plate-arc-union-seam-mesh`.
- The fix is: reconstruct and split the near circular intersections and
  keep the valid cap boundaries ordered at coarse chords.

### Tilted Venturi loft measures and admission

- The explicit three-circle prefix meets Gym's padded bounds limit
  and passes Full live and after native read-back. The frozen prediction
  still receives `unsupported_api` at `Solid.makeLoft`.
- Against Gym's frozen Open CASCADE measures, the explicit
  loft's relative volume and area gaps are `2.37084e-7` and `2.71171e-9`.
  Its centroid distance over the oracle diagonal is `9.91782e-6`.
  Converged integration of the stored surfaces gives `3.91810e-9`,
  `2.71171e-9` and `9.45335e-10`. The unresolved Z first-moment
  interval is `[-3.72e-16, 3.72e-16]`.
  [Measure replay](../tests/fixtures/query/gym-tilted-circle-loft/README.md#measure-error-budget)
- The frozen CadQuery factory remains a Gym admission question.
  The eight-section outer loft still has a 0.151% volume gap.

### benchcad-cross-hole-bounds-on-the-pinned-baseline

- All 198 pinned programs (126 clevis pins, 72 collars) build and pass
  Full after native read-back. Both boxes meet the `1e-6` limit on all
  six sides. Maximum tight delta is `1.24e-7`.
- All 198 historical rows remain unclassified on residual volume and
  normalized centroid gaps, with area outside the limit on 197.
  Match independent references by stem and source hash.
  [Replay report](../tests/fixtures/query/tight-bounds-cross-hole/report.json)
- Seen and reproduce: [Recorded draws and replay](evidence/backlog/consumer-replays.md#benchcad-cross-hole-bounds-on-the-pinned-baseline).

[benchcad-c14-pinned-report]: https://github.com/arris-labs/arris-gym/blob/1d577e97620336a122099bce4d01f66d7b4abe82/tests/fixtures/c2/benchcad/arris-report.md
[benchcad-c14-pinned-replay]: https://github.com/arris-labs/arris-gym/tree/1d577e97620336a122099bce4d01f66d7b4abe82/tests/fixtures/c2/benchcad
[benchcad-c14-pinned-fidelity]: https://github.com/arris-labs/arris-gym/blob/1d577e97620336a122099bce4d01f66d7b4abe82/tests/fixtures/c2/benchcad/fidelity.json.gz

### benchcad-piston-bounds-after-a-transverse-bore

- Seen: 56 piston rows in the pinned BenchCAD fidelity table cite
  `cq-through-side-bore-cylinder-bounds`. The reduction of
  `piston_000251_s20260505` revolves a radius-6 blank from Y = 0 to 12
  and drills along Z with radius 2 at Y = 5. All six extrema survive.
  [Reduction and independent measures](https://github.com/arris-labs/arris-gym/tree/1d577e97620336a122099bce4d01f66d7b4abe82/tests/fixtures/regression/cq-through-side-bore-cylinder-bounds) ·
  [Pinned fidelity table][benchcad-c14-pinned-fidelity]
- Replay: on Dec 5, all 56 pinned hashes matched the fidelity and oracle
  archives. The 0.13.0 and `da1c6faa` development wheels built all 56
  with Full after native read-back, zero violations and zero unchecked
  rows. Padded bounds miss the `1e-6` limit on all 56, with a maximum
  coordinate delta of `0.011918`. Tight bounds meet that limit on all
  56, with a maximum delta of `1.16e-7`. The frozen oracle also differs
  on non-bounds measures, including a relative volume delta of
  `3.24e-6` on the source piston.
- State: resolved for padded bounds. With the release wheel, the Gym
  reduction and all 56 pinned pistons meet the bounds limit. The
  largest piston delta is `2.0000000234e-7`, and all 56 pass Full after
  native read-back. The non-bounds measures and native body digests
  match the development baseline. The 56 frozen verdicts remain
  unclassified with measure differences.
  [Reduction and replay](../tests/fixtures/query/cq-through-side-bore-cylinder-bounds/README.md#release-wheel-replay)

### benchcad-rounded-rim-bounds

- What: the padded box extends above the retained cap of
  `cam_001007_s20260505` by `0.0004628821772632914`. Its Gym
  reduction, `cq-keyway-through-filleted-rim-bounds`, has the same
  excess. The slot on `spacer_ring_002522_s20260505` leaves its highest
  Y at the edge of the full-radius wall, `52.39509137314296`. Arris
  reports `52.4100001`. Its Gym fixture is
  `cq-slot-into-rounded-rim-bounds`.
- Seen: the frozen Gym report for Arris 0.13.0 has two successful builds.
  Their maximum bounds deltas from the oracle are `0.0004627821772632914`
  and `0.014908626857035756`, respectively, against a `1e-6` limit.
  The full cam also has relative volume and area deltas of approximately
  `0.001505` and `0.003129`. The ring's relative volume delta is
  `9.15e-7`; its section integral supplies the independent measure.
  [Frozen Gym 0.13.0 report](https://github.com/arris-labs/arris-gym/blob/abecaa23b8fc61ddcabf0a8d40d081c1c1f07e87/tests/fixtures/c2/benchcad/arris-report.md)
- State: resolved for padded bounds. Both pinned programs and both Gym
  reductions meet the `1e-6` bounds limit on all six sides and pass Full
  before and after native read-back. Both programs keep their baseline
  native bodies and non-bounds measures. The full cam's volume, area,
  centroid and face-count differences from Open CASCADE remain open.
  [Reduction fixtures and replay report](../tests/fixtures/query/benchcad-rounded-rim-bounds/README.md)

### keyway-tangent-to-the-cylindrical-bore-wall

- What: a 1-wide through keyway ending at `y = 2.0` touches the
  radius-2 cylindrical bore along a ruling below the top chamfer. The
  original cut raises `OpInternalError` because a cycle of face `f22`
  does not turn once.
- Seen: Arris 0.13.0 and the release-mode development wheel from
  `71215b8d`, with Gym `abecaa23b8fc61ddcabf0a8d40d081c1c1f07e87`.
- Reproduce: in the [pinned Gym reduction][gym-tangent-keyway], change
  `.center(0.0, 1.25)` to `.center(0.0, 1.0)` and `.rect(1.0, 2.5)` to
  `.rect(1.0, 2.0)`. Run the resulting source through
  `arris_gym.Sandbox().run(program, dialect="cq", timeout=60)`.
  Program SHA-256 `b15de75c839a00108e4cbd2300a3a6c46b5a1ae518ae678fb672c9d2013569c2`.
- Evidence: Gym's `tools/oracle_run.py` with CadQuery 2.3.0 and Open
  CASCADE 7.9.3.0 builds one solid with 15 faces, volume
  `3862.6010589298494`, area `1674.408591787047` and centroid
  `(2.3020982314786e-14, -0.00010267922335524054, -0.014421101476686689)`.
  Its STEP SHA-256 is
  `9c5248f336613505839a25be372cd2558eb79f1f828b232e640fa5b81c29486a`.
  Arris and the oracle build the `1.99` and `2.01` controls.
- State: resolved 2026-12-06. The exact cone–plane conic orders the
  section rays at the chamfer junction. The cut and both controls
  match the pinned measures and probes and pass Full before and after
  native read-back. The exact cut retains one far wall and both
  contact vertices.
  [Bore-wall fixture and replay](../tests/fixtures/boolean/benchcad-bore-wall-keyway/README.md) ·
  [ADR-0134](adr/0134-an-exact-conic-orders-a-section-in-the-cone-chart.md) ·
  [Chamfer rim fixture](../tests/fixtures/boolean/benchcad-tangent-keyway/README.md)

[gym-tangent-keyway]: https://github.com/arris-labs/arris-gym/tree/abecaa23b8fc61ddcabf0a8d40d081c1c1f07e87/tests/fixtures/regression/cq-keyway-tangent-to-bore-chamfer-rim

### split-sides-differ-from-the-body-by-1e-8

- [Dec 16](evidence/backlog/nightly-runs.md#december-16) adds a distinct
  area mismatch on reversing a section plane, shard 2 chunk 152.

- Split volume or refusion deviates beyond the identity property's
  bound. Reversing the plane can also change the cap's area. Dec 10
  `a_section_is_the_splits_cap::shard_0`, chunk 7 gives
  `101.53991413747444` against `101.53991370685668`.
  [Dec 10 seed](evidence/backlog/nightly-runs.md#december-10)
- Seen and reproduce: [Recorded draws and replay](evidence/backlog/boolean-replays.md#split-sides-differ-from-the-body-by-1e-8).

### blend-properties-leave-s5-undecided

- [Dec 20](evidence/backlog/nightly-runs.md#december-20) Oblique chains 1/55 and 3/76 leave S5 unchecked.
- [Dec 19](evidence/backlog/nightly-runs.md#december-19) Oblique chains 2/30 and 3/79 leave f64/f72 unchecked.
- [Dec 18](evidence/backlog/nightly-runs.md#december-18) Oblique chains 2/37 leave f43/f53 unchecked.
- [Dec 12](evidence/backlog/nightly-runs.md#december-12) adds a distinct
  cylinder/torus pair at the four-edge vertex (0/41) and repeats the
  oblique plane/NURBS pair (2/35).
- Full leaves plane/NURBS, torus/torus and fitted-skin pairs undecided.
  Dec 8 four-edge fillet shard 1/chunk 61 leaves torus f35/f36. Dec 10
  oblique-chain shard 1/chunk 46 leaves plane/NURBS f43/f53. Reduce
  the pairs to test whether the bounded faces cross.
  [Dec 10 seed](evidence/backlog/nightly-runs.md#december-10)
- Seen and reproduce: [Recorded draws and replay](evidence/backlog/blend-replays.md#blend-properties-leave-s5-undecided).

### extrema-surfaces-and-neighbours-fail-on-nurbs-grids

- [Dec 20](evidence/backlog/nightly-runs.md#december-20) Check three omitted feet, a height maximum and a cone/cylinder minimum.
- [Dec 19](evidence/backlog/nightly-runs.md#december-19) Grid minima omitted at n2/114 and h0/101.
- [Dec 18](evidence/backlog/nightly-runs.md#december-18) Separate three missed surface-pair minima from four NURBS grid omissions and a nonstationary curve point.
- [Dec 17](evidence/backlog/nightly-runs.md#december-17) Separate cone/cylinder s2/68 from the three missing NURBS feet.
- `extrema_surfaces` omits NURBS extrema found by the grid or sampler.
  Dec 10 `nurbs_heights` shard 0/chunk 169 omits a minimum at
  UV `[1.8268229166667507, 1.4462890625]` from three returned points.
  Reduce the feet, heights and surface-pair failures independently.
  [Dec 10 seed](evidence/backlog/nightly-runs.md#december-10) ·
  [Dec 11 minima, h1/68 and h0/90](evidence/backlog/nightly-runs.md#december-11)
- Seen and reproduce: [Recorded draws and replay](evidence/backlog/geometry-replays.md#extrema-surfaces-and-neighbours-fail-on-nurbs-grids).

### nurbs-trace-and-section-properties

- [Dec 20](evidence/backlog/nightly-runs.md#december-20) NURBS/cone 0/307 and torus/torus 0/351 refuse turning points.
- [Dec 17](evidence/backlog/nightly-runs.md#december-17) Separate the cone/cone fit limit from the missed line hit and two turning-point refusals.
- Section properties report unresolved torus/cone turning points,
  missed trace coverage and horn/spindle sections outside their band.
  On Dec 10 `random_horn_and_spindle_sections_keep_their_band` recurs
  in chunk 365. Reduce the reports by signature.
  [Dec 10 seed](evidence/backlog/nightly-runs.md#december-10)
- Seen and reproduce: [Recorded draws and replay](evidence/backlog/geometry-replays.md#nurbs-trace-and-section-properties).

### tight-bounds-of-a-trimmed-rational-curve-exceed-sampled-extremum

- [Dec 19](evidence/backlog/nightly-runs.md#december-19) Check the Y maximum against analytic extrema at 0/106.
- What: the tight-bounds property searches near its best grid sample.
  That sample can be the trim endpoint even when the curve reaches a
  larger coordinate at a stationary point elsewhere in the span.
- Where: `tight_bounds_of_rational_curves_hold_on_trimmed_ranges` in
  `crates/arris-geom/tests/bounds.rs`, `junit-boolean-crossing+workspace-rest`.
- Seen: 11-29 Nightly `46251923125` chunk 217 and 11-30 Nightly
  `46410379211` chunk 77, with the commits and seeds in the table.
  Both assertions reproduce on `6bd8932d` with the same reported bounds.
- Reproduce: set either run's seed, `ARRIS_PROPTEST_CASES=5000` and
  its chunk, then run `cargo nextest run -p arris-geom
  --test bounds -E 'test(tight_bounds_of_rational_curves_hold_on_trimmed_ranges)'`.
- Evidence: both JUnit reports give degree-4 curves. For each trimmed
  span, an independent calculation builds the homogeneous numerator
  and denominator from the reported knots, controls and weights with
  rational Cox–de Boor polynomials. It isolates the roots of
  `N' D − N D'` and evaluates `N / D` at each root and span endpoint.
  - Chunk 217 reports upper Y `61.487342230369094` versus the
    test witness `61.42194491823669`. The maximum is
    `61.487342075550236` at `t=0.98124337773998755`, within
    `1.55e-7` of the returned upper bound.
  - Chunk 77 reports upper X `-3.446629292177741` versus the
    test witness `-3.460090021741561`. The maximum is
    `-3.4466300478393461` at `t=0.66880177927914936`, within
    `7.56e-7` of the returned upper bound.
- State: measured. Both bounds meet the requested `1e-6` tolerance
  on the reported axis. The independently evaluated minima are
  within `9.73e-8` and `7.38e-8` of the returned lower bounds.
- The fix is: find witnesses for every stationary extremum in the
  property's trimmed spans. Retain the independently evaluated maxima
  as regression references.

### nurbs-twin-and-spline-equalities-fail

- [Dec 18](evidence/backlog/nightly-runs.md#december-18) Sphere/elliptic-cylinder twins exhaust the fit budget at 7/23.
- Section counts differ after converting analytic surfaces to NURBS.
  Line/NURBS and spline equality checks also recur. Dec 9 gives
  analytic twins shard 0/chunk 40 and line/NURBS shard 0/chunk 45.
  [Dec 9 seed](evidence/backlog/nightly-runs.md#december-89)
- Seen and reproduce: [Recorded draws and replay](evidence/backlog/geometry-replays.md#nurbs-twin-and-spline-equalities-fail).

### Drawn differential common area and lump assembly

- [Dec 20](evidence/backlog/nightly-runs.md#december-20) Recheck the
  shrunk common area in case 231 independently. Separately trace
  `Internal(Lumps)` in drawn recipe 336. Both await local replay.

### differential-multi-tool-disagreements

- [Dec 20](evidence/backlog/nightly-runs.md#december-20) Attribute the extra vertex and edge in case 139.
- [Dec 19](evidence/backlog/nightly-runs.md#december-19) Attribute the extra vertex and edge in case 87.
- [Dec 18](evidence/backlog/nightly-runs.md#december-18) Case 556 builds only in Arris. Establish whether a solid remains.
- [Dec 17](evidence/backlog/nightly-runs.md#december-17) Case 410 disagrees on In versus On. Attribution remains open.
- [Dec 13](evidence/backlog/nightly-runs.md#december-13) case 883
  disagrees on volume and still needs an independent check.
- [Dec 16 case 524](evidence/backlog/nightly-runs.md#case-524-probe-attribution)
  reproduces on `c210cded`. Both points are outside the union. Open
  CASCADE reports In on a distant solid. The differential still fails
  and neither probe has a pinned oracle exception.

- Multi-tool boolean comparisons with Open CASCADE disagree on counts
  and measures. Preserve separate reductions for topology and measure
  differences and replay the recorded differential cases by seed.
- Seen and reproduce: [Recorded draws and replay](evidence/backlog/boolean-replays.md#differential-multi-tool-disagreements).

### Smooth loft uses an edge twice in the same direction

- [Dec 20](evidence/backlog/nightly-runs.md#december-20) Section reversal 1/44 repeats the e0 builder error.
- [Dec 19 seed and loft JUnit](evidence/backlog/nightly-runs.md#december-19)
  report a builder refusal on e0 in
  `loft_prop::reversing_the_sections_keeps_volume_and_area`, shard 0,
  chunk 131. Raw. Replay the smooth profiles in each order on current
  main and isolate the first inconsistent edge use.

### sweep-props-leave-faces-crossing-away-from-their-edges

- [Dec 19](evidence/backlog/nightly-runs.md#december-19) Check shared S5 crossings in both sweep properties at 3/5.
- The sweep checker and STEP round-trip properties report S5 crossing
  away from shared edges after construction. Both recur on Dec 9,
  shards 0 and 2, chunk 4. Reduce a sweep and compare the output
  and round-trip with the oracle.
  [Dec 9 seed](evidence/backlog/nightly-runs.md#december-89)
- Seen and reproduce: [Recorded draws and replay](evidence/backlog/geometry-replays.md#sweep-props-leave-faces-crossing-away-from-their-edges).

### inward-shell-below-the-chamfered-rim-transition

- Where: inward shell of a 10 × 8 × 6 box with the four top edges
  chamfered by 3.9 and the top face selected.
- Evidence: thickness 0.05 builds an open shell of volume 13.2248646994.
  The opposing planes meet the opening at thickness 0.1 / √2. At that
  transition the inward shell returns `OffsetReason::Vanishes`. At
  thicknesses 0.1 and 1 the cavity clears the opening and keeps the cap.
- State: the sealed cavity is supported (ADR-0127). Topology-changing
  inward shells with a surviving opening remain outside the rewrite's
  support.

### offset-and-inverse-no-exact-offset

- What: `an_offset_and_its_inverse_return_the_body` draws an offset of every face by 0.0928919459890184 that is refused `degenerate result: the face's surface has no exact offset of its own kind (+e140)`.
- Where: `offset_prop.rs`, shard 2 of 4 (`ops-rest`).
- Seen: run 41027790791 (10-30, `83b4152d`), seed `c9c37f3f041ea4694d0764b4b1dbf3d53551e7be57c4a4823ed2b6981db13c90`, 5000 cases; once.
- Reproduce: `ARRIS_PROPTEST_SEED=c9c37f3f041ea4694d0764b4b1dbf3d53551e7be57c4a4823ed2b6981db13c90 ARRIS_PROPTEST_CASES=5000 cargo nextest run -p arris-ops --test offset_prop -E 'test(/an_offset_and_its_inverse/)'` (about 70 s).
- Evidence: the refusal names an edge, not a face.
- State: measured.
- The fix is: shrink; the property rejects that named refusal, or the offset of the face is built.

### twin-ruling-edges-blend-no-closed-form-nurbs-pair

- What: `ruling_edges_blend_as_their_twins` draws a half disc whose two NURBS twin faces the twin fillet refuses (`no closed form for +f10 (NURBS surface) against +f11 (NURBS surface)`).
- Where: `twin_prop.rs`, shard 0 of 2 (`twin-rest`), after 12,579 s.
- Seen: run 41027790791 (10-30, `83b4152d`), seed `c9c37f3f041ea4694d0764b4b1dbf3d53551e7be57c4a4823ed2b6981db13c90`, 5000 cases; once (the job ran to the end).
- Reproduce: `ARRIS_PROPTEST_SEED=c9c37f3f041ea4694d0764b4b1dbf3d53551e7be57c4a4823ed2b6981db13c90 ARRIS_PROPTEST_CASES=5000 cargo nextest run -p arris-ops --test twin_prop -E 'test(/ruling_edges_blend_as_their_twins/)'`.
- Evidence: `HalfDisc { radius: 1.0, height: 1.0, far: false }` at 0.34709188265045926 on faces 6 and 7.
- State: measured.
- The fix is: the property rejects the refusal by name, or the twinned ruling is blended (the backlog's line on a NURBS face against a coaxial cylinder is the nearest).

### flush-walked-skins-at-a-square-seam-junction-are-undecided

- What: two walked fillet skins meeting at a seam junction in the vertex's normal plane (the loop crossing the seam square, no slide) overlap as surfaces past their faces, so the NURBS march refuses them as `is_flush` (`Unsupported`) and S5 leaves the pair unchecked (`S5? … is not decided`); the slid junction's skins, cut at one ball, are decided since plans/walked-seam-junction step 3a.
- Where: `two_skins_adjoining_on_a_slid_seam_junction_are_decided`'s case (`crates/arris-ops/tests/multi_tool_prop.rs`) with the second pin turned 0.0710581 rad about its own axis, so its seam crosses the top face's loop square.
- Seen: 2026-11-01, local, no seed (deterministic; measure zero in the random draw).
- Reproduce: in that test, `transform` the second tool by a rotation of 0.0710581 about its cylinder's axis before `cut_many`, fillet the first edge at 0.05, check at `Full`.
- Evidence: skins' `v` domains [3.0549, 5.3091] and [0.4331, 3.2283] overlap over 0.17; the march's `is_flush` is true; `unchecked` holds `S5?` for the pair.
- State: measured.
- The fix is: S5 for two NURBS faces flush over part of their surfaces reads the faces' regions on the shared part (as `regions_overlap` does for coincident analytic surfaces) and marches the rest, or the walked junction trims both skins at its ball as the slid one does.

### provenance-origins-misses-a-body-face-read-back-with-its-orientation

- What: `Provenance.origins(face)` returns `[]` for a face taken from `Model.faces(body)` when the body holds it reversed, though `generated` and `modified` list the face as an output: the lookup compares the shape with its orientation, the record stores outputs forward.
- Where: seen building `crates/arris-py/examples/bracket.py`; the example reads `generated` and `modified` instead.
- Seen: 2026-10-17, local, no seed (deterministic).
- Reproduce: `model.cut_many(extruded_L, [cylinder])`, then `record.origins(f)` for each `f` in `model.faces(body)` against `record.modified`: the faces with `f.reversed` are empty, the forward one answers.
- Evidence: output `Face(13)` `reversed=False` answers `[('generated', Face(9))]`; the body's own `Face(13)` has `reversed=True` and answers `[]`.
  The `6bd8932d` wheel reproduces this with the bracket's L polygon
  extruded 40 along z and a radius-2 cylinder from `(40, 4, -1)` to
  `(40, 4, 41)`. The reversed lower cap and cylinder wall give empty
  lists despite their modification and generation records. The
  `bc07c586` wheel reproduces both empty lists on the same cut.
  The local development extension reproduces both misses. Its existing
  blind-hole fixture also exposes a reversed wall whose `Generated`
  origin appears in the bulk record and is absent from `origins`.
- State: fixed. The Python lookup methods use entity identity across
  orientations (ADR-0126). The blind-hole fixture checks the reversed
  wall and modified cap, and the native body round trip checks the bulk
  and inverse records with imported ids.

### strip-pcurve-fit-deviates-in-occts-step-of-a-blend

- What: the reader refuses Open CASCADE's STEP of the turned dome's three-rim fillet: `#773 on face #769: fit: the fit still deviates by 2.4383 with 3673 spans, the most it may use` (replayed 2026-10-12: 2.4383 with 3589 spans; 2026-10-22 on `29f6c6b`: 2.4383 with 3617).
- Where: `regression_turned_dome_three_rim_fillet` (`#[ignore]`d), the corpus's read-back stage of Open CASCADE's own STEP of the fixture.
- Seen: reached by `/work` on 2026-10-04 (plans/nightly-failures step 8) once the seam edge `#139` reads; commit after `610c11c`, no seed (a fixture).
- Reproduce: `cargo nextest run -p arris --test corpus --run-ignored only -E 'test(regression_turned_dome_three_rim_fillet)'`; the STEP is `target/inspect/occt-regression-turned-dome-three-rim-fillet-default.step`.
- Evidence: the edge's curve `#143` is a rational degree-14 B-spline of one piece, domain [1.5e-16, 7.66], poles within 3e-11 of unit weight, closed; its pcurve on the strip's B-spline face does not fit within 3673 spans, 2.4 off.
- State: fixture `regression/turned-dome-three-rim-fillet`.
- The fix is: decide whether a pcurve for a closed high-degree strip edge is fitted from the face's own parameterisation (the projection jumping over the face's seam is the candidate) before more spans; then the fixture moves to `blend/` and the `oracle-subdivides-faces` exclusion is lifted if the lint asks.

### step-round-trip-meets-a-section-beside-a-pole

- What: a ball cut by a box whose face passes the ball's pole without running through it is refused `OpError::Degenerate` (`BooleanReason::BesideSingularity`), and the STEP round-trip property, which treats every typed refusal that is not an excluded `Internal` as a failure, fails on it.
- Where: `a_written_body_reads_back_as_itself::shard_3`, `crates/arris-io/tests/step_round_trip.rs`, `Shape::build`'s `fail(e)` arm; the failure is `crates/arris-debug/src/prop.rs:236`.
- Seen: Nightly [36690407229](https://github.com/arris-labs/arris/actions/runs/36690407229), commit `69273fc`, seed `9f2abc6e8bb0893aeca81e91a6ffa64ac8c9a2fc23360734ad01637b19b6f9ad`, 5000 cases, shard 3 of 8.
- Reproduce: `cargo nextest run -p arris --test corpus --run-ignored only -E 'test(regression_ball_beside_pole_slice_cut)'`.
  The historical round-trip shard 3 failed in 17 s on `613f564`. The
  property now skips this refusal by name, verified at the original
  seed on `bc8225d` and `09b7a8c`.
- Evidence: shrunk to `Boolean(0, QuadricPair { solid: Ball { radius: 0.5 }, tool: Box { min [-0.183051, -0.625, -0.65], max [0.183051, 0.625, 0.65], rotation [-0.335223, 0.769555, 0.517768, 0.165301], translation [0.017776, -0.048635, -0.189086] }, pose: rotation [0, 1, 0, 0] })`. The message is "a section passes a face's apex or pole without running through it, nearer than the face's (u, v) resolves (+f1, +f11, +v3)": the refusal `regression/ball-beside-pole-slice-cut` already holds, ignored, as its desired result is the built body (the backlog's line on polygons by span and chords in length).
- State: fixture `regression/ball-beside-pole-slice-cut`.
- The fix is: resolve a section beside a pole in the (u, v) polygons, which moves `ball-beside-pole-slice-cut` out of `regression/`. The round trip rejects the refusal by name meanwhile (done), so a night no longer fails on it; the case is still a refusal a consumer meets.

### mass-properties-of-a-many-faced-prism

- What: `measure::mass_properties` costs about 0.2 ms per face even on planar faces, so a prism of a 20-tooth spur gear (240 side faces, 200 of them cylinders) takes 90 ms, against 38 ms for fusing it with a plate. The plugin CAD measures every feature's body, so a width edit of its acceptance part spends 190 of its 315 ms here (asked by ArriX, its C1 benchmark: the 150 ms budget for the first coarse mesh after an edit is missed at 324 ms).
- Where: ArriX's `crates/arrix-cli/tests/c1_benchmark.rs`, the evaluation of its bracket; replayed here through `arris_debug::corpus::build` and `measure::mass_properties` with `Control::NONE`.
- Seen: ArriX commit `9fba374` on `arris` 0.5.0; replayed 2026-10-08 on `v0.5.0` and on `a83751b` (0.7.0-dev), release build, Ryzen 9 7950X, median of 9.
- Reproduce: from Arris alone, a regular n-gon of radius 10 mm extruded 5 mm (`profile` of n `line_to`, `extrude`), measured; or ArriX's recipe `crates/arrix-kernel/tests/recipes/bracket-mass-properties/fixture.json` (the bracket's last body, the gear joined and an edge filleted) built and its result measured.
- Evidence: n-gon prisms, all faces planar: 30 sides 7.9 ms, 60 15.6, 120 31.2, 240 53.9, 480 107.6 (linear, about 0.22 ms a face). The gear's prism 90.8 ms on `a83751b`, 53.8 with its 200 arcs made lines; ArriX's recipe 103.0 ms on `a83751b`, 90.2 on `v0.5.0`, where its fuse takes 31 ms and its fillet 7. A 40 × 30 × 5 box measures in about 1 ms.
  The `6bd8932d` release wheel took 5.09, 10.43, 20.73, 41.42 and
  73.84 ms for the same planar prisms, with nine calls per median.
  The `bc07c586` wheel's nine-call medians were 4.64, 9.47, 18.53,
  37.00 and 74.85 ms for the same side counts.
- State: measured.
- The fix is: profile `integrate_faces` on the 240-gon first; a planar face's integrals have a closed form over its boundary (and a cylinder's over its rulings), so the per-face cost should not be a quadrature's. A `regression/` fixture wants a time budget the corpus runner does not yet assert.

### mass-properties-of-a-thick-torus-inertia

- What: `measure::mass_properties` gives the inertia tensor of a quarter turn of a disc of radius 0.95 about an axis 1 from its centre 4.3e-9 of itself off the closed form, above the corpus's `inertia_rel` default of 1e-9; volume, area and centroid agree to 1e-12.
- Where: `sweep/sweep-fold-near-limit`, whose exact build is that torus, and `revolve` of the same disc; found by `/work sweep` step 5, which gave the fixture `inertia_rel` 1e-8.
- Seen: `/work` on 2026-10-15, commit after `8b8f07bf`, no seed (a fixture).
- Reproduce: `cargo nextest run -p arris --test corpus -E 'test(sweep_sweep_fold_near_limit)'` with the fixture's `tolerances` removed; or `revolve` of `Profile` circle `(1, 0)` radius 0.95 in the xy plane about y through `(2, 0, 0)` by π/2, `mass_properties`, `inertia[0][0]`.
- Evidence: Arris 2.0275787696491587, the oracle 2.0275787784535417, a Gauss–Legendre quadrature of the torus wedge 2.0275787784535177 (minor/major 0.95, so the tube's `(R + r cos v)` factor is nearly singular).
  The `6bd8932d` and `bc07c586` wheels return the same Arris inertia for
  the direct quarter-turn revolve.
- State: measured.
- The fix is: refine the torus's grid in `v` (`surface_grid` splits `u` only) where `minor/major` is near 1, then `sweep-fold-near-limit` returns to the default tolerance.

### check-full-of-a-swept-thread-takes-minutes

- What: `check(thread, "full")` on the script corpus's `bottle-cap` takes 464 s where it took 0.6 s, and the fused and filleted bodies about 156 s each; `test_part[bottle-cap]` is 40 min locally and CI's `python` job went from about 2 to about 71 min. The verdict is right: the three NURBS × NURBS face pairs it left unchecked are now decided, green.
- Where: `crates/arris-py/tests/test_script_corpus.py::test_part[bottle-cap]`.
- Seen: the 0.9.0 release's local run, commit 52b039f5; bisected over 751524ca..52b039f5 to ef6371e6 (`feat(geom): dispatch and fit the marched section`, which routed NURBS × NURBS pairs to the marcher), 8621d107 before it fast. Deterministic, no seed.
- Reproduce: `tools/py-test.sh tests/test_script_corpus.py -k bottle-cap --durations=1`.
- Evidence: the time is the checker's S5 on the 2.5-turn helical sweep's faces against each other; sweep, fuse and fillet each take a second or less.
- Seen again 2026-11-17 at flat-edge-read-as-tangent-contact's retirement: a run killed at 25 min read as a hang; the same at the plan's parent b4186b63, so not the plan's. A stack at the `thread` stage's `check(…, "full")`: `Checker::s5_face_pairs` → `nurbs_pair_meets` → `section::trace_nurbs_nurbs` → `Marcher::boundary_seeds` → `spline_nurbs::isolate` (Bernstein subdivision).
- Fixture: `regression/swept-thread-full-check-slow` (`regression_swept_thread_full_check_slow`, ignored), the thread stage alone with Open CASCADE's values.
- C16 checkpoint: the ignored Rust fixture reaches its measure stage
  after about 293 s and reports a centroid gap of `1.1598168892e-7`
  against a `1e-7` tolerance. The C15 release and C16 checkpoint wheels
  give the same centroid for this sweep, with `y = 1.7119069010344385`
  against the oracle's `1.7119070170161275`.
- State: fixture `regression/swept-thread-full-check-slow`.
- The fix is: find why the march takes hundreds of seconds on long helical spans (the seed search in `isolate` or the step count), un-ignore the fixture, and `SLOW` in `test_script_corpus.py` loses `bottle-cap`.

### cusp-corner-complement-fillets-no-closed-form-torus-pair

- [Dec 20](evidence/backlog/nightly-runs.md#december-20) Mutual trim 1/0 and rollback 0/291 refuse e15/e22.
- [Dec 18](evidence/backlog/nightly-runs.md#december-18) Rollback draw 0/297 hits the torus pair refusal.
- The rollback and mutual trim properties refuse cusp fillets with
  torus/torus `no closed form` on e15/e22. The Nov 30 crescent replays
  on C14. Dec 11 mutual trim shard 3/chunk 131 repeats at the gap above.
  Reduce a case before deciding whether to build or hold the refusal.
- Seen and reproduce: [Recorded draws and replay](evidence/backlog/blend-replays.md#cusp-corner-complement-fillets-no-closed-form-torus-pair).

### every-quadric-pair-torus-cone-section-turning-points

- [Dec 19](evidence/backlog/nightly-runs.md#december-19) Horn/spindle 0/245 refuses torus/cone turning points.
- [Dec 18](evidence/backlog/nightly-runs.md#december-18) Torus/cone 0/259 and horn/spindle 0/432 refuse unresolved turning points.
- What: the section of a torus against a cone is refused as degenerate, `the section of the torus surface and the cone surface is degenerate: turning points of the section that cannot be told apart`, and `every_quadric_pair_meets_on_both_surfaces` panics on it.
- Where: `arris-geom` test `intersect_surfaces`, `every_quadric_pair_meets_on_both_surfaces::shard_2` (of 8).
- Seen: run 42356866658 (11-07, `1a7bc1e6`, seed `5f5f00655a43300dd98229aff1e3274c8a8bf1f185b5647b95a5c01de04e29df`), workspace-rest job, 5000 cases; failed at 633 s.
- Reproduce: `ARRIS_PROPTEST_SEED=5f5f00655a43300dd98229aff1e3274c8a8bf1f185b5647b95a5c01de04e29df ARRIS_PROPTEST_CASES=5000 cargo nextest run -p arris-geom --test intersect_surfaces -E 'test(=every_quadric_pair_meets_on_both_surfaces::shard_2)'`.
- Evidence: the failure names the pair: a torus (major radius 3.2003, minor 3.1003) against a cone (radius 0.1, half angle 0.774). The shrunk input is not read.
- State: measured.
- The fix is: review the tracer's turning-point rule for a torus
  against a cone, covered by the [trace finding](#nurbs-trace-and-section-properties).
  Pin the shrunk pair in a `regression/` fixture first.

### torus-and-elliptic-cylinder-section-refuses-as-curve-tangent

- What: a torus against an elliptic cylinder returns a degenerate section
  because it reports the surfaces tangent along a curve. The property
  fails on the typed refusal.
- Where: `arris-geom` test `intersect_surfaces`,
  `every_quadric_pair_meets_on_both_surfaces::shard_1`.
- Seen: [Dec 10 Nightly property job](https://github.com/arris-labs/arris/actions/runs/48597705697/job/149334935863),
  commit `af8a24ec0ad475fdce94872a9ffc5d90c9468fbb`.
  `junit-boolean-crossing+workspace-rest` retains the shrunk pair.
- Reproduce: use the Dec 10 seed, `ARRIS_PROPTEST_CASES=5000` and
  `ARRIS_PROPTEST_CHUNK=24` with
  `cargo nextest run -p arris-geom --test intersect_surfaces -E 'test(=every_quadric_pair_meets_on_both_surfaces::shard_1)'`.
- State: measured in Nightly. Local replay and diagnosis are pending.

### Meridian twin blend reports invalid edge ranges

- What: a debug output-check panic reported `E1 e26` and
  `E1 e27: no curve or an invalid range`. The original Nightly shard
  timed out at 7200 s.
- Where: `meridian_rows_blend_as_their_twins::shard_6` in
  `crates/arris-ops/tests/twin_prop.rs`.
- Seen: Dec 1 Nightly above, `junit-blend-rest`.
  [Job](https://github.com/arris-labs/arris/actions/runs/46724009680/job/142916918498)
- Replay the draw: use the Dec 1 seed and 5000 cases with
  `ARRIS_PROPTEST_CHUNK=2 PROPTEST_VERBOSE=2 PROPTEST_MAX_SHRINK_TIME=1000
  cargo nextest run -p arris-ops --test twin_prop
  -E 'test(=meridian_rows_blend_as_their_twins::shard_6)' --no-capture`.
- Evidence: `junit-blend-rest` retains the checker panic. The timeout
  left no chunk or shrunk input in Nightly. The first draw of chunk 2
  prints the same `E1` rows, including on C16 candidate `bc07c586`.
  It fillets corner 3 of a turned part with both faces twinned and
  fraction `0.07098228651492282`.
- Dec 4 local replay at `45cf66dc` repeated both rows on the first draw.
  The debugger showed a closed reflected skin starting its two contact
  edges at `1.5987211554602254e-14` while their shared fitted domain starts
  at `1.6009964071562788e-14`. Their upper endpoints agree.
- State: the fitted endpoints fix both E1 rows. The
  [pinned fixture](../tests/fixtures/blend/meridian-twin-blend-invalid-edge-ranges/README.md)
  has zero Full violations before and after native read-back, with
  three recorded undecided S5 pairs. All four draws in chunk 2 pass at
  the 5,000-case setting. The original full-shard timeout remains open.

### CDT area mismatch for a star with a hole

- What: triangulated area is 1.810193359837562 against polygon area
  1.8112234259395341.
- Where: `random_stars_with_holes_and_interior_points_triangulate_validly`
  in `crates/arris-mesh/tests/cdt.rs`.
- Seen: Dec 1 Nightly above, `junit-boolean-crossing+workspace-rest`,
  chunk 276.
- Reproduce: use the Dec 1 seed, `ARRIS_PROPTEST_CASES=5000` and
  `ARRIS_PROPTEST_CHUNK=276` with
  `cargo nextest run -p arris-mesh --test cdt
  -E 'test(=random_stars_with_holes_and_interior_points_triangulate_validly)'`.
- Evidence: the JUnit and local replays, including on `bc07c586`,
  shrink to an eight-vertex outer ring with a triangular hole and no
  interior points.
- State: measured, fixture pending.

### nightly-tests-time-out-at-four-hours

- [Dec 20](evidence/backlog/nightly-runs.md#december-20) Both shard 0 sweeps and the unsupported surface pairs timed out.
- [Dec 19](evidence/backlog/nightly-runs.md#december-19) Sweep shard 0 twice and unsupported surface pairs timed out at two hours.
- [Dec 18](evidence/backlog/nightly-runs.md#december-18) Two sweep shard 1 tests and the unsupported surface pairs test time out at two hours each.
- `sweep_prop` STEP round-trip and checker-or-refusal tests exceed
  the Nightly 7200 s cap inside a chunk. The surface-pair test
  `every_other_pair_is_unsupported` also times out, including Dec 10.
  Keep the known keys. Profile one expensive sweep chunk to identify
  the slow pass. [Dec 10 seed](evidence/backlog/nightly-runs.md#december-10)
- Seen and reproduce: [Recorded draws and replay](evidence/backlog/geometry-replays.md#nightly-tests-time-out-at-four-hours).

### differential-multi-tool-booleans-fail-with-internal-lumps

- What: the differential's multi-tool booleans return a typed `Internal(Lumps)` error on some of 1000 recipes, where the oracle returns a body; the test fails.
- Where: `arris_and_the_oracle_agree_on_multi_tool_booleans`, `crates/arris/tests/differential.rs`.
- Seen: run 42771888324 (11-10), commit `148e0bfa`, seed `146a623ac4a8012181e40b52ebd863a16cb1f15e5f3c8cbb3699e78c13516055`, 1000 cases (job 129681410801).
- Reproduce: `ARRIS_PROPTEST_SEED=146a623ac4a8012181e40b52ebd863a16cb1f15e5f3c8cbb3699e78c13516055 ARRIS_DIFF_CASES=1000 cargo nextest run -p arris --test differential`; the JUnit is the artifact `junit-differential` of the run.
- Evidence: case 323 is the sole `Internal(Lumps)` in the 1000-recipe
  report. The artifact retains the recipe after the differential's
  64-candidate shrink. Its final step `r2` fuses a shelled cylinder, a
  partial revolve and a posed cylinder. Replaying that JSON recipe
  through `corpus::build` on `6bd8932d` and `bc07c586` returns
  `Internal(Lumps(Undecided))` on cone f58 against cylinder f85.
- State: measured.
- The fix is: pin the shrunk recipe in a `regression/` fixture and
  trace the result's lump construction at the final fuse.

### torus-horn-and-spindle-section-test-panics

- What: `random_horn_and_spindle_sections_keep_their_band` fails at `crates/arris-geom/tests/trace_torus.rs:563`, the test's own geometric `assert!(d <= 2.0 * across, ...)`: a cell of the torus's band, where the section passes through it, lies farther than twice the cell's diagonals from the trace of the other surface. It is an assertion about the trace's coverage, not a kernel panic, and apart from the known `refused:` signature of the same test (`nurbs-trace-and-section-properties`), which is a typed refusal. The triage key is `file:line`, so an edit above line 563 reads this failure as new.
- Where: `random_horn_and_spindle_sections_keep_their_band`, `crates/arris-geom/tests/trace_torus.rs:563`.
- Seen: run 42771888324 (11-10), commit `148e0bfa`, seed `146a623ac4a8012181e40b52ebd863a16cb1f15e5f3c8cbb3699e78c13516055`, 5000 cases, chunk 63 (job 129681411106).
- Reproduce: `ARRIS_PROPTEST_SEED=146a623ac4a8012181e40b52ebd863a16cb1f15e5f3c8cbb3699e78c13516055 ARRIS_PROPTEST_CHUNK=63 ARRIS_PROPTEST_CASES=5000 cargo nextest run -p arris-geom --test trace_torus -E 'test(/random_horn_and_spindle_sections_keep_their_band/)'`.
- Evidence: The triage key is `panic crates/arris-geom/tests/trace_torus.rs:563`.
  On `282761c2` and `263156f1` the replay reports that cell (0, 0) of
  a horn torus of radius 5.917397341 is 8.355747936 from the trace of a
  second horn torus of radius 7.119366254.
- Dec 6: chunk 123 reports cell (0, 0) about 4.912 units from the
  trace. Replay with the Dec 6 seed and the filter above.
- State: measured.
- The fix is: shrink the case to a `regression/` fixture, then decide whether the trace misses a branch of the section near the horn or spindle (a kernel defect) or the band test's bound is wrong.

### turned-end-fillet-edge-self-intersects

- What: `turned::ends_fillet_as_their_sections` fillets a turned end whose output edge fails the checker: `E8 e55: self-intersects at t = 0.9888273288845362 and t = 0.9888273314615901`, two parameters 2.6e-9 apart near the edge's end.
- Where: `crates/arris-ops/tests/blend_prop/`, shard 2 of 4 (job `properties (blend-rest)`), at the harness's `prop.rs:609`; no panic in the kernel.
- Seen: run 44504517451 (11-19), commit `85a71a62`, seed `089e3699fe7f6a61be3e4b84016bbd5e19699ac5f2d61dd718ac968d5ca17a31`, 5000 cases, chunk 36.
- C13 selection: Known signatures in 11-22 `junit-blend-rest` ×1.
- Reproduce: `ARRIS_PROPTEST_SEED=089e3699fe7f6a61be3e4b84016bbd5e19699ac5f2d61dd718ac968d5ca17a31 ARRIS_PROPTEST_CHUNK=36 ARRIS_PROPTEST_CASES=5000 cargo nextest run -p arris-ops --test blend_prop -E 'test(/turned::ends_fillet_as_their_sections::shard_2/)'`.
- Evidence: the failure prints the minimal `EndCase`; not read further. Once in seven nights; the blend commits of 11-17 (`c3ac1729`, `60ed9a19`) came before it.
- State: measured.
- The fix is: shrink the `EndCase` to a `regression/` fixture, then decide whether the self-intersection is a real fold near the edge's end or the E8 sampling reads two near points as a crossing.

### two-random-planes-line-origin-off-the-frame

- What: `two_random_planes_meet_along_a_line_on_both` fails its own `assert!((origin - a.frame().unwrap().origin()).dot(direction).abs() <= EXACT)`: the line where two planes meet does not start at the foot of the first plane's origin within `EXACT`.
- Where: `crates/arris-geom/tests/intersect_surfaces.rs:690`, shard 0 of 1 (job `properties (boolean-crossing+workspace-rest)`), at the harness's `prop.rs:607`.
- Seen: run 44282488347 (11-18), commit `4596f5fd`, seed `43db3cb95c2941e29ec982f2ece5013251a48de9e99763392a364919f1f2145e`, 5000 cases, chunk 214.
- Reproduce: `ARRIS_PROPTEST_SEED=43db3cb95c2941e29ec982f2ece5013251a48de9e99763392a364919f1f2145e ARRIS_PROPTEST_CHUNK=214 ARRIS_PROPTEST_CASES=5000 cargo nextest run -p arris-geom --test intersect_surfaces -E 'test(/two_random_planes_meet_along_a_line_on_both/)'`.
- Evidence: once in seven nights. The same assertion fails at
  `282761c2` and `6bd8932d`. Rebuilding the reported frames with
  `Frame::from_orthonormal` and calling `intersect_surfaces` gives
  planes `3.7651e-3` rad apart and a line origin `2.3137e4` from the
  first frame's origin. Its along-line offset is `1.1823e-10` against
  the property's bound of `1e-10`.
- State: measured.
- The fix is: pin the reported frames and compare the origin against a
  higher-precision evaluation of the foot before choosing a bound.

### a-line-through-a-conics-point-misses-it

- [Dec 18](evidence/backlog/nightly-runs.md#december-18) shard 0 chunk 511
  reproduced the identical printed minimum on
  `fe275067002432bf10b0b62550ed6307009f6db8`. Prioritize this incorrect
  success under ADR-0143. The [hit contract](../crates/arris-geom/src/intersect_curves.rs)
  requires `point = a.point(ta)` and the second curve within `tol.linear`.
  The [property](../crates/arris-geom/tests/intersect_curves.rs) allows
  `EXACT = 1e-10` on the first curve and `1e-7` on the second.

  ```sh
  ARRIS_PROPTEST_SEED=952a36392a498b426923405e19fb1fadf321dc0e7b9c36b3b26ddc13d4866a5d \
  ARRIS_PROPTEST_CASES=5000 ARRIS_PROPTEST_CHUNK=511 \
  cargo test --locked -p arris-geom --test intersect_curves -- \
    a_line_through_a_conics_point_hits_it_there --exact
  ```

  In a scratch copy, before `common_properties`, call `intersect_curves`
  on the minimum in both orders and repeat with a circle in the same
  frame at the common radius `9.962984624950415`. Stop after those four
  calls, with 60 s per replay excluding compilation. All four return
  one non-tangent hit within `8.42e-10` of the constructed point at
  conic parameter zero. Euclidean distances from the hit to each
  curve evaluated at its returned parameter are as follows.

  | First / second | First residual | Second residual |
  | --- | ---: | ---: |
  | Line / ellipse | 0 | 6.991261e-10 |
  | Ellipse / line | 6.991261e-10 | 0 |
  | Line / circle | 0 | 6.991254e-10 |
  | Circle / line | 6.991254e-10 | 0 |

  The line crosses the plane at a shallow angle (direction dot normal
  `−1.455e-5`). `through_plane` keeps the line point at
  `1.4999999991585942` and projects it to conic parameter `4.69914e-11`.
  `swapped` exchanges the parameters but retains the line point.
  Only conic-first calls violate the contract. The constructed hit is
  present. Consumer impact and the extent across other swapped pairs
  remain unknown.
- What: `a_line_through_a_conics_point_hits_it_there` reports "the hit is not the first curve's point at ta": a line drawn through a point of a circle (radius 8.5437, origin [-99.676, 0, -57.849]) gives a hit that is not that point.
- Where: `crates/arris-geom/tests/intersect_curves.rs:46` (harness `prop.rs:609`), shard 0 of 1, job `properties (boolean-crossing+workspace-rest)`.
- Seen: run 44891309220 (11-21), seed `82f092903953279ea0c40b5afd8d0b2a07b20e89fb811fc07bdd1596b1ce6ccd`, 5000 cases, chunk 296; once; the property failed in 0.035 s. No recent commit touches `intersect_curves` (the commits since 11-14 in `crates/arris-geom/src` are revolve work).
- Reproduce: `ARRIS_PROPTEST_SEED=82f092903953279ea0c40b5afd8d0b2a07b20e89fb811fc07bdd1596b1ce6ccd ARRIS_PROPTEST_CHUNK=296 ARRIS_PROPTEST_CASES=5000 cargo nextest run -p arris-geom --test intersect_curves -E 'test(/a_line_through_a_conics_point_hits_it_there/)'`.
- Evidence: The same assertion fails at `282761c2` and `6bd8932d`. The minimal input
  in the failure is a line from [-98.44, -9.88, -58.35] along
  [0.152, 0.976, 0.159] and the circle. This signature makes the job red.
- State: fixed. The swap evaluates the first curve at its returned parameter.
  Both Nightly chunks (296 and 511) pass.
  [Frozen witnesses, oracle and replay commands](../tests/fixtures/geom/a-line-through-a-conics-point-misses-it/README.md).
- Dec 20 selection on `cf45d0c9835b698916e909bb7dfcd25cea68bee2`.
  Run the Dec 18 command above for both seed/chunk pairs, 60 s per
  test excluding compilation. Both fail the first-curve assertion
  on the conic. In a scratch copy print the line-first hit's distances
  to `l.point(h.ta)`, `c.point(h.tb)` and the constructed point before
  the reverse call. For the Nov 21 minimum they are 0, 1.77045e−10
  and 1.88429e−10. The circle parameter at construction is
  5.744785767938429. The same swap retains the line point in both
  failures. Other swapped pairs have no measured failure here.

### nurbs-plane-and-sphere-traces-miss-the-section-grid

- What: grid cells containing the section are farther from the trace than the test's coverage bound.
- Where: `crates/arris-geom/tests/trace_nurbs.rs:1220`, a test assertion.
- Seen: run `45158930788` (11-23, commit and seed above), `junit-boolean-crossing+workspace-rest`, 5000 cases.
- Reproduce: `cargo nextest run -p arris-geom --test trace_nurbs -E 'test(/random_nurbs_and_(plane|sphere)_pairs_trace/)'` with chunk 618 for the plane and 441 for the sphere.
- Evidence: Both chunks replay at `282761c2` and `263156f1` with the same distances.
  The plane's cell (34, 8) is 1.40768 from the trace and the sphere's
  cell (95, 27) is 1.52364 away.
- State: measured.
- The fix is: shrink both examples and localise the missed part of each section.

### dec-10-binary-cut-probe

- What: Arris reports `Outside` where Open CASCADE reports `In` at one
  binary-cut probe.
- Where: `arris_and_the_oracle_agree_on_drawn_recipes` in
  `crates/arris/tests/differential.rs`.
- Seen: Dec 10 Nightly run `48597705697` on
  `af8a24ec0ad475fdce94872a9ffc5d90c9468fbb`, case 237 of 1,000 draws.
- Reproduce: use the Dec 10 seed and the commands in the
  [binary-cut fixture](../tests/fixtures/boolean/differential-binary-cut-classification/README.md#differential-replay).
- Evidence: Open CASCADE first disagrees on the ellipse prism before its
  pose. Inverse poses put the saved probe beyond both fuse operands'
  upper caps, and the measured trimmed-boundary clearance on every
  operand and prefix is at least 8.0895 units. The two cap controls
  agree on both kernels. Dec 10 case 237 is the sole known oracle
  disagreement and the three original exclusions hold. The fixed seed
  has 722 agreements, zero exclusions and zero known disagreements.
  Both replays pass, and the BenchCAD and CAD-Recode continuity rows
  match the same-domain baseline.
- State: pinned oracle disagreement under ADR-0015. The fixture
  requires `Outside` live and after native read-back.

### differential-multi-tool-probe-classifies-out-instead-of-in

- What: the multi-tool differential classified a probe as Out where Open CASCADE reported In.
- Where: `arris_and_the_oracle_agree_on_multi_tool_booleans` in `crates/arris/tests/differential.rs`.
- Seen: run `45602865976` (11-25, commit and seed above), `junit-differential`, case 276 of 1000.
- Reproduce: `cargo nextest run -p arris --test differential -E 'test(/arris_and_the_oracle_agree_on_multi_tool_booleans/)' --no-capture` with the differential settings above.
- Evidence: the artifact retains the 64-candidate shrink and prints
  the `o2-x+-in` probe at `[-87.56098577850292, 49.00743808918173,
  5.684550737906425]`. Build that JSON through `corpus::build` and
  classify the probe with `query::classify_points`. On `263156f1` and
  `bc07c586` the result still reports `Outside`.
- State: measured.
- The fix is: shrink the recipe and pinpoint where its result or probe classification diverges.

### ctc-02-ap242-e2-survey-timeout-and-drill-counts

- [Dec 20](evidence/backlog/nightly-runs.md#december-20) The drill_x counts disagreement persists.
- [Dec 19](evidence/backlog/nightly-runs.md#december-19) The drill_x counts still differ by six edges, faces and loops.
- CTC-02 AP242 solid `#14911[0]` intermittently hits the 1200 s
  survey cap. Its first-axis drill yields 643 faces and 1446 edges
  against Open CASCADE's 649 and 1452. Dec 10 completes 27 surveys
  and 153 stages (146 agree, seven mutual refusals), with seven named
  waits and zero kernel-row blockers.
- Replay with `ARRIS_ORACLE_CACHE=off tools/real-parts.sh --jobs 4`.
  The ignored cylinder-drill fixture is a candidate for an exact oracle
  or a named exclusion. [Reduction](../tests/fixtures/regression/nist-ctc-02-ap242-drill-x-nurbs-cylinder/fixture.json)
- Seen and reproduce: [Recorded draws and replay](evidence/backlog/consumer-replays.md#ctc-02-ap242-e2-survey-timeout-and-drill-counts).

## Resolved finding evidence

### benchcad-internal-faults-outside-the-c14-slice

The 17,900-program BenchCAD baseline at arris-gym
`1d577e97620336a122099bce4d01f66d7b4abe82` recorded 18 internal errors
with Arris 0.12.0. The pinned oracle built all three programs outside
the C14 arrangement signatures. [Pinned BenchCAD report][benchcad-c14-pinned-report]

| Stem | Program SHA-256 | Historical Arris refusal |
|---|---|---|
| `cable_routing_panel_010569_s20260505` | `9f34121d8659d3b10d74e29abd3ecfd2580366b5f7ad7d2704460e9eeec21931` | One coedge uses e12. |
| `double_simplex_sprocket_006913_s20260505` | `6bbf8daa9497bf7315cd776eecd76a8bb21c68d9101d97918acebda24dfe5d9f` | A shared-face point contact is missing. |
| `dovetail_slide_019418_s20260505` | `ac06d30d97ca0f1198036e61732c104f2d668a52f43fb92051467cb6a6aabcfd` | A face arrangement enters one curve twice. |

The C15 opening replay on 2026-12-02 used Arris `263156f1`, locked
arris-gym `fe5a8446` and the same pinned oracle rows. All hashes matched.
The panel agreed and the sprocket and dovetail repeated their original
faults. The opening fidelity table SHA-256 is
`be0f996be4e324528289c86e22e0ba268849e24cd0e725b89562bb4d9b35220f`.
[Pinned replay][benchcad-c14-pinned-replay]

The C15 candidate `db787eb8` passes the 42-program replay including
the panel control and both oracle-backed reductions.
[C15 acceptance](ROADMAP.md#c15--benchcads-remaining-pinned-boolean-faults) ·
[Dovetail fixture](../tests/fixtures/boolean/benchcad-dovetail-duplicate-curve/README.md) ·
[Sprocket fixture](../tests/fixtures/blend/benchcad-sprocket-point-contact/README.md)

## Raw ideas

[Consumers and APIs](#consumers-and-apis) ·
[Booleans, splits and provenance](#booleans-splits-and-provenance) ·
[Blends, offsets, sweeps and lofts](#blends-offsets-sweeps-and-lofts) ·
[Geometry, checker and meshes](#geometry-checker-and-meshes) ·
[STEP and native format](#step-and-native-format) ·
[Tooling, tests and maintenance](#tooling-tests-and-maintenance)

Pick up an idea with `/idea` if it needs design work or `/plan` if the
action is clear. Remove the line when its plan or roadmap cycle takes it.

### Consumers and APIs

- Gym CadQuery adapter: support the `cq.Plane` call used after the Matched Sol phone-stand upright union. The fuse passes Full and the unsupported call keeps the prediction unpaired. [Replay evidence](../tests/fixtures/boolean/fuse-box-upright-rear-edge/README.md#frozen-predictions-and-scoring)
- The other 14 script-corpus parts on `arris.build` (`build.py` beside each `part.py`), after the first four showed the layer's line counts and models' sizes (`corpus/README.md`).
- Sheet values in `arris.build` (a face or a shell as an operand, thicken's input): the layer holds solids only, with sheet bodies waiting on the boolean's sheet operands.
- `Selection.untagged()` (the faces no tag names yet): the showcase and three corpus ports each write the same helper to tag what an operation made (modelling-layer step 8); and `created_by` finds nothing after a `fuse`, whose record does not name its tool's own faces
- BenchCAD helical worker deadlines: all 93 diagnostic three-section programs time out in two audits. The program and body worker counts are 44 and 49 in the first audit, then 49 and 44 at retirement. Reduce the cost in face selection, native read-back, Full and measurement using the saved reproductions. [Deadline traces](../tests/fixtures/loft/benchcad-helical-gear-fidelity/README.md#tracing-the-deadlines)
- BenchCAD helical frozen area and Gym admission: both pinned prefixes match adaptive CadQuery areas, and 004294 retains the frozen area gap at the first loft. Admission awaits a Gym scoring decision and completions within the existing worker limits. [Pinned area evidence](../tests/fixtures/loft/benchcad-helical-gear-fidelity/README.md#area-integration)
- Python padded bounds: add a ruled NURBS control on each side of the near-degree-elevated candidate threshold (ADR-0130). The gear exercises admitted rulings within rounding and the planar controls straddle the tolerance.
- Python padded bounds: add a checker-valid non-ruled skin outside the closed biquadratic eligibility conditions and check its conservative box (ADR-0130).
- Check the padded outer wall and body with the unequal-tolerance transverse-bore control. The control checks the rims and bore wall, and the default-tolerance reduction checks the remaining boxes (ADR-0130).
- If BenchCAD sprocket deadline misses recur, measure reuse of the native read's Full report in the body worker on the affected host and worker setting. [Profiling evidence](../tests/fixtures/regression/benchcad-sprocket-body-check.md#recommendation)
- The Python binding's mesh does not carry the kernel's per-corner normals and (u, v) block (`MeshRequest::with_corners`, ADR-0012), which a renderer wants; bind it, and `vt`/`vn` in the OBJ writer with it (python-binding step 9)
- `topo::Model` has no public iteration of its bodies, so Python cannot list the bodies of a model read by `Model.from_native`; add the kernel API and `Model.bodies()` (python-binding step 10)
- `Imported.translated()` raises when the written record names entities outside the body (a boolean's inputs): import those entities too, or take an `IdMap` for them, so a cut's whole record crosses models (python-binding step 10)
- The STEP product tree as Python values is read-only: `step.write_products` has no binding, so an assembly cannot be written from Python (python-binding step 10)
- Python wheels for musllinux, Windows arm64, 32-bit targets and Python builds without abi3: each is one line in the `wheels.yml` matrix, if someone asks (ADR-0034)
- CI pins: `PyO3/maturin-action` has no `maturin-version` and `uvx twine` is unpinned, so release builds follow whatever is current; pin both and bump deliberately (plans/python-wheels review)
- A typed lineage value (`Provenance::lineage(output)`, a tree down to `Role`s), if a second consumer asks for one rather than walking the record itself (ADR-0009 alternative)
- `region2` as public API over `Curve2`, with exact predicates, so a consumer's sketcher shades exactly the regions `extrude` accepts; weigh against the backlog's narrowing of `pub` internals (plugin-cad-consumer-asks A5)
- A `no_std`-friendly `arris-math`, if an embedded or wasm consumer ever wants it
- Pin an independent first-axis drill oracle for CTC-02 AP242 e2 and investigate the difference between Open CASCADE's removed volume and its classifier. [Evidence](evidence/backlog/idea-evidence.md#pin-an-independent-first-axis-drill-oracle-for-ctc-02-ap242-e2-and-investigate-the-difference-between-open-cascades-removed-volume-and-its-classifier)
- A JS binding over the facade for browser and Node callers, its ADR first checking wasm-bindgen under `forbid(unsafe_code)` as ADR-0034 checked pyo3; ranked after the MCP server (ideas/developer-first-positioning, Q10)

### Booleans, splits and provenance

- Compare the face-piece boundary key against the full generated edge origins when a boolean section is shared. ADR-0009 describes all boundary origins, while the key currently uses the owner pair for a shared section. Seek an ordering regression before changing the key.
- Exercise the ADR-0112 plane and drill seam in a multi-tool cut where a third candidate falls outside the certified seam neighborhood. Check whether proximity merging can connect the two labeled incidences through that candidate.
- Three `PipeElbow` outcomes in `crates/arris-ops/tests/tolerance_band.txt` (Radius +4 under fuse, common and cut: a torus against a cylinder, 4 units of tolerance band) went from `generic`/`flush` to `INTERNAL Geometry(the section of the torus surface and the cylinde)` when the libm switch moved a last digit (plans/libm-everywhere step 5); the section of those two surfaces is ulp-sensitive there, and its seven band neighbours already fail the same way. Blessed as the record; shrink it to a `regression/` fixture and fix the section
- Point-contact copying exposed six tolerance-band faults previously masked by `NonManifold`. A rod tilted in its bore and a pipe shifted away from its elbow leave an edge with one use (`regression/band-tilted-rod-fuse-open-edge`, `regression/band-tilted-rod-common-open-edge`, `regression/band-elbow-pipe-fuse-open-edge`). Two cuboids tilted across a shared edge leave crossing shells (`regression/band-tilted-edge-boxes-fuse-overlap`). Repair the face selection and split at these near-coincident boundaries.
- Faces tangent along a shared edge, such as two cylinders meeting along a ruling that is also a seam, can have tied radial directions. The boolean refuses such a shared edge as `NonManifold` (ADR-0090).
- Contact edges that reach the boolean split with incomplete common blocks. A triangular void touching the convex edge of its host box reports `TangentContact` during face splitting. Three asymmetric wedges sharing an edge can report a missing common block or reach the face splitter's `TangentContact`, depending on operand order. Complete the common blocks before building the face arrangements (ADR-0090).
- Split by a surface other than a plane, by a face of the body, or by another body, and a split's pieces kept as one compound (the roadmap's C7 out-of-scope, split-by-plane)
- Split of a sheet: a face split by a curve, a surface trimmed by a plane (the healing cycle's sheet bodies; split-by-plane non-goal)
- Promote `regression/box-edge-touching-split` and add a `section` assertion for the same plane. For a 10-cube touched along an edge by `x − y = 10`, public `split` returns `NoCrossing` and `section` returns `None` in both the C15 release and C16 checkpoint wheels. The ignored Rust split fixture passes on C16 (planar-section step 2 finding).
- Bless and promote `regression/cylinder-rim-touching-split` and add coverage of its `section`. The plane `x + z = 2` crosses a cylinder of radius 3 and touches its top at `(−3, 0, 5)`. Both the C15 release and C16 checkpoint wheels build the two sides and report a section area of `35.6054452765236`. The C16 Rust split replay reaches the missing dump after its checker and oracle stages (planar-section step 7 finding).
- `section` takes solids only; a sheet, a shell or a wire body is `NotSolid` (planar-section non-goal)
- Second moments of a section (`I_x`, `I_y`, `J`, the engineering section properties): area and centroid only today (planar-section non-goal)
- Many parallel sections in one decomposition (a slicer, a stack of drawing views): each `section` runs its own pave; 20 sections of the real tier's largest part (nist-ctc-04, 517 faces) took 21.9 s in a release build, about 1.1 s each (planar-section step 7)
- Resolve nearly coincident touch vertices at cylinder seam rulings across the recorded angular band. [Evidence](evidence/backlog/idea-evidence.md#resolve-nearly-coincident-touch-vertices-at-cylinder-seam-rulings-across-the-recorded-angular-band)
- Sheet bodies as operands of the boolean, and wire bodies: a sheet's boolean is its own case (roadmap's C9 out-of-scope)
- The boolean's remaining hot passes are sequential: the edge-on-face hits of the pave model and the ray cast that classifies every piece (`classify_point`), plus the checker that runs after every operation in debug builds. `parallel` covers the face-pair intersections and the per-face splitting and buys 1.4× on the eight-cut bolt pattern; the hits are a candidate for the same treatment, and the classifier needs its ray casts to stay in a fixed order (M4 step 13 finding)
- `interference` of a cone face against a cone face is refused as `OpUnsupportedError` (8.6% of the training harness's pairs: a cone-bearing body shifted by 0.03 to 0.3 of its diagonal; the frustum `polygon([(0, 0), (2, 0), (1, 3), (0, 3)])` revolved about y against itself moved 0.3 along x). Out of C12: the harness scores those pairs exactly by `classify_points` instead; a cycle that grows the cone–cone section in the boolean takes it
- A cone apex against the interior of a planar face is still `Unsupported` in `common` and `interference` (plane against the apex vertex). The two surfaces meet at a single `Crossing` point with no section edge, and the classifier's `On` sample has no transversal side. Open CASCADE reports point contact in both operand orders, held by `regression/interference-cone-apex-on-face`. The fix needs to distinguish contact at the trimmed apex from a crossing through a singular point (plans/interference step 3 finding).
- The boolean's isolated-touch retry is eligible when a surface pair has any isolated touch. The pair's touch can lie outside the trims or away from the original sample. The retry still requires a clear sample within the same piece and a certified side. A regression that exercises an unrelated `On` sample would establish whether eligibility also needs the touch coordinates (point-touch retirement review).
- Resolve near-parallel and near-tangent face contacts in the tolerance band (1,236 of 4,312 failures). Include grazing edge crossings and the missing shallow edge-overlap fixture. [Evidence](evidence/backlog/idea-evidence.md#resolve-near-parallel-and-near-tangent-face-contacts-in-the-tolerance-band-1236-of-4312-failures-include-grazing-edge-crossings-and-the-missing-shallow-edge-overlap-fixture)
- Decide how to build, omit or refuse unresolved slivers near tangency. Exercise thin lenses, a split seam just outside its vertex band, a near-meridian sphere cut and posed overlapping box edges. [Evidence](evidence/backlog/idea-evidence.md#decide-how-to-build-omit-or-refuse-unresolved-slivers-near-tangency-exercise-thin-lenses-a-split-seam-just-outside-its-vertex-band-a-near-meridian-sphere-cut-and-posed-overlapping-box-edges)
- Diagnose the 488 builder, checker and fit failures near tangency, including single-use edges, missing shells, V2/V3, touching lumps and singular fits. [Evidence](evidence/backlog/idea-evidence.md#diagnose-the-488-builder-checker-and-fit-failures-near-tangency-including-single-use-edges-missing-shells-v2v3-touching-lumps-and-singular-fits)
- Separate the tolerance band's 114 empty-edge/common-block, 899 dangling, 360 turn/seam and 81 fit outcomes into mechanism defects and undecided contacts. [Evidence](evidence/backlog/idea-evidence.md#separate-the-tolerance-bands-114-empty-edgecommon-block-899-dangling-360-turnseam-and-81-fit-outcomes-into-mechanism-defects-and-undecided-contacts)
- A shell touching itself at a vertex — a wall left two pieces that meet only at a singular point of a section, pinched between a drill's two exits where the drill touches the wall from inside — is refused as `InputReason::NonManifold` naming the vertex, where Open CASCADE builds the body. Admitting it is a data-model change with the `General` body (every vertex-fan walk downstream assumes one fan), taken when a consumer's regression asks (`regression/singular-bore-cut`, plans/c3-tolerance-apart step 7)
- Lift the differential's pinned exclusions by fixing split, geometry, lumps, builder, L5, cavity-shell, counts, seam and meshing cases individually. [Evidence](evidence/backlog/idea-evidence.md#lift-the-differentials-pinned-exclusions-by-fixing-split-geometry-lumps-builder-l5-cavity-shell-counts-seam-and-meshing-cases-individually)
- A touch within tolerance of a face's own rim rebuilds what it touches under new ids: a cylinder tangent to a box face along a ruling within `√(4 R tol)` of the face's corner puts the corner on the wall, and a cap's rim grazing the face's edge does the same to that edge, and `cut(box, cylinder)` returns the box with that vertex, its edges and faces remade where it should keep every id — the touch paves an existing vertex instead of reusing it. `boolean_prop` excludes both by name (`touch_at_the_face_rim`; `a_touch_at_a_box_corner_keeps_its_ids`, `a_rim_grazing_the_face_edge_keeps_its_ids`, ignored) (plans/measuring-harness step 6 finding)
- `Provenance::then` breaks ADR-0009's nesting across a composition: an origin split into pieces, then a later record generating from one piece and another from another, lists the generated outputs in a different order under each bracketing — the same sets — because the flat generated list of the composed record no longer says which piece each came through. `Split(k)` over a chain of a split then a blend is where a consumer meets it. Keeping the piece each output stands for through `then` is a representation change to `Provenance` and an ADR-0009 amendment (`then_nests_what_later_records_generate_from_pieces`, ignored; the property excludes the symptom by name) (plans/measuring-harness step 6 finding)
- Fix the cut-and-fuse identity of an elliptic prism and near-axis pipe, then lift its shared split-fault exclusion. [Evidence](evidence/backlog/idea-evidence.md#fix-the-cut-and-fuse-identity-of-an-elliptic-prism-and-near-axis-pipe-then-lift-its-shared-split-fault-exclusion)
- A split fault on the healed parts' battery: FTC-11 AP242's box cut
  still returns `OpError::Internal(Fault::Split)` where Open CASCADE
  builds it (`regression/nist-ftc-11-ap242-box-cut-split-fault`).
  The C13 survey at `282761c2` found that FTC-07 AP242's box cut and
  three drills now agree. The survey still reports the fillet count
  disagreement (348 Arris faces and 953 edges against 340 and 929).
  Its ignored fixture
  `regression/nist-ftc-07-ap242-box-cut-split-fault` stops at the fillet
  with no blocking cycle where it records `blend network`. Both
  exclusions remain in `tools/real-parts.waits` (ADR-0058, ADR-0060).
- A drill's geometry fault on the fetched tier: CTC-04 AP203's battery drill along its second principal axis returns `OpError::Internal(Fault::Geometry)` where Open CASCADE builds the drilled part (`regression/nist-ctc-04-ap203-drill-geometry-fault`). Excluded in `tools/real-parts.waits`.
- Coincident quadrics under different frames are not one surface to the boolean's split: a ball united with a copy of itself turned half a turn about its axis (and so a body mirrored in a plane through its centre) fails with `kernel bug: the face arrangement is not a subdivision: a section edge of f0 ends at a node nothing else reaches`, where Open CASCADE returns the ball; `tests/fixtures/regression/coincident-spheres-rotated-frame` holds the desired result (mirror step 5)
- A sort-and-sweep over face boxes for the multi-tool boolean's face-pair search, once a pattern of a thousand tools is asked for: `cut_many` is 23× the chain on a 10×10 grid already, so it is not taken unmeasured (multi-tool-boolean step 7)
- `common` of N operands, and the General Fuse's cells output (every region of the arrangement kept, labelled by the operands it lies in), for the consumer that asks (multi-tool-boolean non-goals)
- `cut_many` and the chain of `cut`s disagree by one NURBS section edge and one vertex on three skew cylinders through a cylinder (`multi_cut` draw, `cut_many_is_the_chain_of_cuts`, volume, area, faces and checker equal): the chain splits a traced section where the call keeps it whole; find which splits it without a vertex the section needs (multi-tool-boolean step 8)
- A multi-tool `fuse` of revolves and extrusions has 3 shells and 46 faces where Open CASCADE's has 2 and 55, volume and area aside: `tests/fixtures/regression/multi-tool-fuse-counts-differ` (the differential's multi-tool draw, case 46 of the default seed at 200 recipes) holds the desired counts; not yet known whether Arris keeps a lump apart that the oracle joins or the reverse (multi-tool-boolean step 8)
- A full revolve cut in one call by a box and an extrusion has one vertex, one edge and two loops more than Open CASCADE's result, the faces (26) and the shell agreeing: a closed edge of one vertex lying as an inner loop on two faces, so Arris's genus is 5 against the oracle's 4 (`tests/fixtures/regression/revolve-cut-many-box-extrusion-counts-differ`, the multi-tool differential's case 230 of the fixed seed, reached since sweep and loft joined the draw on 10-16 and 10-17; the same counts at `cd10106`, so older than C10; excluded as `extra-ring-edges`; found by C10's close)
- A multi-tool `fuse` of a cylinder, a box and three revolves has 54 faces and 57 loops where Open CASCADE's has 84 and 88, the shells agreeing at 3 (the differential's case 46 of the fixed seed at 1000 recipes, CI run 37537615402, commit `814e94c`; `regression/multi-tool-fuse-fewer-faces`, `#[ignore]`d, the differential's `fewer-faces` exclusion); not investigated: Open CASCADE may split faces Arris keeps whole, as in `oracle-subdivides-faces`, or Arris may be dropping faces
- Repair the builder's single-use edge on the prism cut by overlapping cylinder and box. Trace the tools' mutual section at the target bottom. [Evidence](evidence/backlog/idea-evidence.md#repair-the-builders-single-use-edge-on-the-prism-cut-by-overlapping-cylinder-and-box-trace-the-tools-mutual-section-at-the-target-bottom)
- Keep the section block tangent to a hole rim at its midpoint. Check the 31 tolerance-band changes caused by switching to check points. [Evidence](evidence/backlog/idea-evidence.md#keep-the-section-block-tangent-to-a-hole-rim-at-its-midpoint-check-the-31-tolerance-band-changes-caused-by-switching-to-check-points)
- Attribute the half-cup split oracle's volume gap to the Open CASCADE splitter or compound recipe and pin the closed-form measure. [Evidence](evidence/backlog/idea-evidence.md#attribute-the-half-cup-split-oracles-volume-gap-to-the-open-cascade-splitter-or-compound-recipe-and-pin-the-closed-form-measure)
- `interferences` and `interferences_many` pass operands that share entities by id (a body and its split sides fused back) straight to the pave model, which reads each shared face as both operands' and faults on the face against itself; the booleans and `interference` copy the later operand first (`boolean/shared.rs`, ADR-0087), so the two public pave-model calls want the same, with the copy's ids mapped back in the value they return (plans/flat-edge-read-as-tangent-contact review)
- `shared::apart` meters its `copy_body` on a `Meter` of its own, not the boolean's, so a budget set on the call does not count the copy of an operand that shares entities: thread the boolean's meter through (`crates/arris-ops/src/boolean/shared.rs`; plans/flat-edge-read-as-tangent-contact review)
- `same_curve` in `boolean/pieces.rs` (the arrangement's "one curve entered twice" guard) holds two half-edges' midpoints to a 3D `min_tolerance` measured as a (u, v) distance, at the parameter midpoint: on a cylinder an angle scales by the radius, and two pcurves of one curve parameterised differently miss each other's midpoint, so such a pair falls back to `TangentContact`; convert the tolerance through the face's `bands` (`docs/DATA-MODEL.md` §Pcurves) and compare a point of one against the other curve (plans/flat-edge-read-as-tangent-contact review)
- Add oracle-backed public cut fixtures that bracket the torus ruling's half-chord and pave-distance limits (ADR-0107), and a fitted edge image on cylinders that pair within face tolerance but fail the rounding-level support check (ADR-0108).
- `coplanar_prop`'s chained-fuse property accepts "both refuse" when the chain and `fuse_many` both refuse, without comparing the refusals: hold them to the same reason and entities (plans/flat-edge-read-as-tangent-contact review)
- Use signed swept volume in `BandPair::volume_bound` to catch unchanged tilt bodies, and pin the half-tolerance PipeElbow tilt refusal. [Evidence](evidence/backlog/idea-evidence.md#use-signed-swept-volume-in-bandpairvolume_bound-to-catch-unchanged-tilt-bodies-and-pin-the-half-tolerance-pipeelbow-tilt-refusal)

### Blends, offsets, sweeps and lofts

- Global self-intersection of a sweep: a path that comes back through its own tube. The local fold is refused (`SweepReason::SweepFolds`); the global case is left to the checker's face-pair test, and Open CASCADE does not detect it either (sweep non-goal)
- A NURBS segment in a `Profile` (`ProfileSegment` has lines, arcs and elliptic arcs only), so a swept or revolved outline cannot be a spline
- A point as a loft's end section (a cone or dome tip), guide rails, and end tangency for a loft: ADR-0065 refuses a point section and has no rail or tangent input; picked up when a consumer asks
- Finish loft review follow-ups for coincident closing sections, tolerance constants, near-zero pivots, S-shaped cap orientation and reversed circular profiles. [Evidence](evidence/backlog/idea-evidence.md#finish-loft-review-follow-ups-for-coincident-closing-sections-tolerance-constants-near-zero-pivots-s-shaped-cap-orientation-and-reversed-circular-profiles)
- Frame laws beyond rotation-minimising and fixed binormal: Frenet, a guide rail, an auxiliary surface, a twist or scale law (ADR-0063, decision 2); picked up when a consumer asks
- The round (arc) join at an outward convex edge of `offset_faces`, and at a concave edge of an inward `shell` (a convex one of an outward), which meet sharp today (ADR-0048 §2, ADR-0049): add it when a fixture or a consumer asks.
- `offset_faces` keeps a filleted pocket wall's floor dragged with it (the tangent chain is transitive); a press-pull that keeps the floor and re-blends the fillet at its old radius is the blend's, if a consumer asks (ADR-0048 §6).
- An `offset_faces` that changes topology (a face vanishing and its neighbours meeting, a degree-four vertex splitting into an edge) is refused as `Vanishes` or `VertexSplits`; the global arrangement (the idea's option B) is raised only if the real-part corpus asks.
- Qualify the remaining unsupported blend face pairs, including elliptic cylinders, against consumer and oracle evidence. Keep the C6 and walked-stripe coverage as controls. [Evidence](evidence/backlog/idea-evidence.md#qualify-the-remaining-unsupported-blend-face-pairs-including-elliptic-cylinders-against-consumer-and-oracle-evidence-keep-the-c6-and-walked-stripe-coverage-as-controls)
- Variable-radius blends, and blends over blends (a fillet whose edge lies on an earlier blend's face beyond the chain, corner and miter cases C6 built): left by C6, for the first consumer or real part that asks
- The concave overhang tip's fitted cap: FTC-06's 8 concave requests (4 tangent chains), which Open CASCADE builds with degree 8 x 8 caps up to 1.14 from any torus, are `TangentChain` here; the exact torus cut changes the volume by 1.0325 against its 0.9953 (`regression/nist-ftc-06-concave-overhang-fillet`, ignored; ADR-0079 step 3 amendment)
- A second oracle's record for FTC-06's 11 cusps Open CASCADE builds invalid: Arris can build checker-green bodies, but their measures have no accepted oracle yet (ADR-0073; the exact overhang-tip construction is ADR-0079)
- The chamfer along the crease where two equal-radius cylinders whose axes meet cross (NIST CTC-01) is an `EllipticCylinder`, which `Surface` has, and waits for a consumer to ask; the fillet is built since nurbs-face-blend step 9b, a walked stripe that narrows to a pole at the vertex where the cylinders turn tangent (`blend/nist-ctc-01-crossing-cylinders-crease-fillet`)
- Extend cusp handling to other edge pairs or opposite blend senses. Start with the recorded oracle examples. [Evidence](evidence/backlog/idea-evidence.md#extend-cusp-handling-to-other-edge-pairs-or-opposite-blend-senses-start-with-the-recorded-oracle-examples)
- The cusp pair census does not yet say whether each overhang-tip pair is convex or concave: a convex pair is the candidate for the mutual trim under a non-plane wall, a concave one is the fitted cap of the line on FTC-06 above (`real_parts --cusp-pairs`, cusp-corner-patch step 8)
- The cusp closure fixtures `cusp-corner-crescent-{chamfer,fillet}-{box-cut,split-top,split-oblique}` (and the chamfer second-blend) still carry the 5e-9 volume and inertia tolerance of the cut-on-the-section reason, measured only for the oblique split: measure each and tighten to the smallest round value that passes, as the spandrel and the fillet second-blend were.
- An S-bend (inflection) chain, where a blended edge's next edge turns the other way through a tangent vertex: no part in either tier has one (the census of `cusp-run-out` step 1 named all 21 of FTC-06's chain ends cusps), so it waits for a consumer to ask
- Resolve cusp node `Q` when the cut trace and adjacent wall meet within linear tolerance. Replay the pinned cusp closure examples. [Evidence](evidence/backlog/idea-evidence.md#resolve-cusp-node-q-when-the-cut-trace-and-adjacent-wall-meet-within-linear-tolerance-replay-the-pinned-cusp-closure-examples)
- A cusp corner fillet whose big arc's torus is a spindle (`r > big / 2`, crescent big 1.5, small 0.45, h 1.78, both top arcs at 0.84, 0.8 of ADR-0084 §5′'s bound): it builds, at the mutual trim's volume to 4e-11, but `Full` leaves the plane against that torus undecided (S5, "not decided"); a single-edge fillet of that arc is refused, a chamfer is decided (`cusp_corner::a_cusp_corner_fillet_with_a_spindle_torus_is_decided`, ignored, cusp-corner-patch step 7 finding)
- A cusp corner fillet in some poses: the line's cylinder against the arc's torus, or two tori, is refused `Unsupported` (no closed form) and builds at rest, turned alone, moved alone and chamfered, so rigid-motion covariance fails; the same root as the line above, the trim point at a node matched within `tol.linear` to the traced section's end (`cusp_corner::a_cusp_corner_fillet_in_a_pose_that_failed_builds`, ignored; found by `cusp_corner::cusp_corner_fillets_are_the_mutual_trim`, cusp-corner-patch step 7 finding)
- `offset_faces` of a fillet's face to a spindle torus (tube past the major radius): the seam's section on the plane through the axis is `Unsupported` (the shared-axis arm refuses a spindle's tube circles, horn-torus step 3), surfacing as an internal geometry fault where a spindle result of a built offset should be the section's band arcs (horn-torus step 7 finding)
- A blend of an edge off its face: an edge whose line lies 1.3e-7 off one of its planes in the file, inside the edge's tolerance and outside the face's, faults as `Internal(Geometry(NotOnSurface))` — the blend's curves are drawn on the face at the faces' tolerance, which the edge's should widen, or the construction should start from the edge projected onto both planes; NIST FTC-06's two such edges, shrunk to `regression/edge-off-its-plane-fillet` (C6 blend-pairs step 3 finding)
- Handle loosely written corners in planar blends on CTC-03 using the two recorded edge selections and oracle builds. [Evidence](evidence/backlog/idea-evidence.md#handle-loosely-written-corners-in-planar-blends-on-ctc-03-using-the-two-recorded-edge-selections-and-oracle-builds)
- A ruling blend chained over a ledge: the ogive bar's tip ruling, a cylinder against a cylinder below a step and a cylinder against a plane above, both edges filleted, meet at a vertex of five edges and are refused `Degenerate` ("the corner at the edge's end is one the closed forms do not cover") where Open CASCADE builds the chain; `regression/ogive-bar-step-chain-fillet` holds it (parallel-cylinder-blend step 5 finding)
- A chamfer's cone ending on a plane parallel to its axis and off it (an open arc's chamfer at a side face off the axis): the end is a hyperbola, exact as `plane_cone` writes it, which neither tracer takes, so the end stays `Unsupported` naming the cone and the plane where the fillet's torus there is traced (blend-residue step 6 finding)
- Edges written as B-splines where their faces meet in a circle or a line (a plane and a cylinder, two planes): the blend refuses them as `Unsupported` naming the curve, 287 edges in 5 parts at C6 blend-pairs step 3; the reader, or the blend from the faces' own intersection, could see the conic
- B-spline edges where two analytic faces meet in a conic (a fillet's NURBS curve × plane or × cylinder: CTC-02 #14911, FTC-11 #1299, FTC-10 #6434): the blend asks `intersect_curve_surface` of a NURBS curve, which it takes, but the edge is a blend's, so it waits on the blend plan (nurbs-analytic-section step 1)
- Reduce the walked-blend spine's cubic spans while preserving the original fit accuracy and downstream checks. [Evidence](evidence/backlog/idea-evidence.md#reduce-the-walked-blend-spines-cubic-spans-while-preserving-the-original-fit-accuracy-and-downstream-checks)
- Support fillets between a fitted NURBS face and a coaxial analytic surface using the pinned twin-face cases. [Evidence](evidence/backlog/idea-evidence.md#support-fillets-between-a-fitted-nurbs-face-and-a-coaxial-analytic-surface-using-the-pinned-twin-face-cases)
- Draft (faces tapered about a neutral plane or a parting line) and thicken (a sheet grown into a solid): the plugin CAD's A7 beside shell and offset, left out of the prismatic-features cycle (C7) by its scope; draft on planes stays analytic (a plane turned about a line), on a cylinder it is a cone (ADR-0047) — C10's side-slot line, unstarted at its close (2026-10-22) and at C11's (2026-11-04); the named cycle "the plugin CAD's remaining asks" with A5's `region2`, out of C12 at its re-scope (ADR-0020, amendment of 2026-11-16)
- Chamfers with two distances, or a distance and an angle (`BRepFilletAPI_MakeChamfer`'s other modes): `ops::chamfer` takes one distance measured on both faces (fillet-and-chamfer non-goal)
- A revolve of an elliptic profile segment, refused today as `SweepReason::EllipticRevolve` (ADR-0014): it needs a surface of revolution with an elliptic meridian — a variant or a `Nurbs` — and ellipse sections in the meridian arm's table (ADR-0008), with its own corpus; for the first consumer or corpus that revolves an ellipse (facade-swap step 3)
- A split rim's pairs that `split-rim-vertex` step 4 left without a fixture: a split concave cone's base (Open CASCADE refuses it, `not done`, though it builds the whole circle), a sphere against a cylinder or a cone and a cone against a torus (Open CASCADE writes no valid split operand: the sphere's pole breaks its closed-edge split, and no revolve of the other pair was drawn)
- A split pin's chamfer: Open CASCADE's volume of the split ring is 2.2e-4 below its own whole-circle chamfer, which Arris matches to 1.3e-7, so the fixture waits for a closed form with all four measures held under `analytic.measure_differs` (split-rim-vertex step 4 finding)
- A flush fan on a curved surface (pieces on one cylinder or sphere, `blend/flush-cylinder-pieces-vertex-blend`): refused as `VertexBlend` since flush-fan-end; Open CASCADE builds it
- Flush-fan loose ends (flush-fan-end review): no `blend/` fixture holds a three-piece end against Open CASCADE (the step and knuckle fixtures have two pieces; only the property exercises a middle piece); `blend/flush-fan-arc-past-its-wall` may refuse at the stripe, not the end; the census's `flush_fan` accepts opposed normals and a convex edge where the kernel refuses; `flush_fan_at`'s vertex-distance test is vacuous
- A blend whose vertex has a smooth, seam or collinear extra edge (`stc_06`, `stc_07`, the committed `ctc-04` smooth cylinder × plane 4): Open CASCADE builds 2 of the 37 asked on the fetched tier and the rest invalid or refuses, so it is tangent continuation's or the NURBS cycle's, not a fan; ftc-06's dihedral jump on a collinear run (a four-edge vertex whose second face changes, Open CASCADE builds none) is the NURBS cycle's too
- A miter where a plane–cylinder ruling blend meets another blend (a half disc's chord–arc edge and its chord's cap edge): the ruling blend's contact on the cylinder meets the sharp third edge — a circle — away from the other blend's contact, so the corner is two arcs — refused as `VertexBlend` since fillet-and-chamfer step 7; C6 left it (blend-miters)
- A chamfer of a plane–cylinder edge along a ruling is a walked NURBS surface (ruled, its control net planar), not the `Surface::Plane` that `ChFiKPart`'s is: the chord rule matches Open CASCADE to 9 digits (`blend/d-chord-edge-chamfer`), the exact plane through the contact line on the plane and the cylinder's ruling at the chord would keep the face analytic for the booleans (nurbs-face-blend step 7 finding)
- A fillet corner of three planes none of which is square to the other two (the corner where a cube's vertical edge meets an oblique cut, all three filleted): the sphere about the ball's centre is the same, but no frame puts every side on its equator or a meridian, so one side is a tilted great circle with a fitted pcurve on the sphere — refused as `VertexBlend` since fillet-and-chamfer step 9, while three chamfers there build. Its blocker is gone: `pcurve_on` fits a pcurve on a sphere over the projection since c3-conic-hits step 1, so what is left is the corner's own construction; the blend-network cycle's vertex blends
- `turned::ends_fillet_as_their_sections` (shard 3 of 4) draws a torus against a cylinder that `fillet` refuses with "no closed form" (nightly 37188921465, 2026-10-04, commit `99d62f2`, seed `3549c46a3bbfd1f05533dd68eaf3d366417cc144c7893ef277c02e7312a83909`, 5000 cases; still fails on `main` at that seed); not investigated It failed again in nightly 37287480847 (2026-10-05, seed `d4a556f7dbf159f188099ef40f99e1d5e30251d293acdcece479a68d0e8179ce`, 5000 cases, shard 0 of its split); the 10-06 nightly was green; not investigated
- `offset_faces` and `shell` of a body cut by skew cylinders fail the checker or fault (`projection … onto a ellipse curve is ambiguous`, pcurve jumps at section vertices) on the chain's result as on the one call's, and `fillet`/`chamfer` of an arbitrary edge of one fault with `the corner edge's curve through the trim point was not found`; shrink to fixtures when the blend cycle opens (multi-tool-boolean step 8, `a_multi_tool_result_is_an_operand_of_every_operation`)
- Reduce and fix L5 after filleting or chamfering a multi-tool cut cylinder rim using the oracle-backed fixture. [Evidence](evidence/backlog/idea-evidence.md#reduce-and-fix-l5-after-filleting-or-chamfering-a-multi-tool-cut-cylinder-rim-using-the-oracle-backed-fixture)
- Fix the offset of a box cut by two skew cylinders. Check whether the triple-point section causes the V2, V3 and L2 rows. [Evidence](evidence/backlog/idea-evidence.md#fix-the-offset-of-a-box-cut-by-two-skew-cylinders-check-whether-the-triple-point-section-causes-the-v2-v3-and-l2-rows)
- Measure the multi-tool cut ellipse fillet with a second oracle to attribute its volume and area gaps and retain its S5 evidence. [Evidence](evidence/backlog/idea-evidence.md#measure-the-multi-tool-cut-ellipse-fillet-with-a-second-oracle-to-attribute-its-volume-and-area-gaps-and-retain-its-s5-evidence)
- Repair offset and shell through a split cap's traced curve. Compare the V2, V3 and L2 output with the equivalent half-space common. [Evidence](evidence/backlog/idea-evidence.md#repair-offset-and-shell-through-a-split-caps-traced-curve-compare-the-v2-v3-and-l2-output-with-the-equivalent-half-space-common)
- Two blends on different axes whose bands overlap on one face (adjacent holes in a plate, say) are not compared by the crowded-contacts check (`blend/crowd.rs` reads only coaxial closed edges on a plane, a cylinder or a cone): the overlap reaches the build rather than a refusal naming both edges (tangency-faults review)

### Geometry, checker and meshes

- A cheaper `FaceDomain` for a many-faced B-spline part: building the classifier for NIST FTC-07's first solid (269 faces) takes about 0.29 s of the 0.39 s that `classify_points` takes for 10,648 points (release), almost all of it sampling the faces' B-spline pcurves at the model's tolerance (`Piece::sample`, 10^5 points a face) and indexing the polygons (`SideIndex::new`); the 10,648 classifications are 0.1 s. A lazy domain, a coarser sampling for the box only, or a sampler that walks a knot span once would each cut it; `classify_points`' 0.15 s bar was relaxed to 0.6 s on that account
- Two `unwrap_or` fallbacks the `unwrap_or` read could not justify by reading, no input reproduces either: `trace_torus.rs` takes vanishing order `0` when no patch ends at the edge's `v0` (`along` empty), and `check.rs`'s seam `PeriodMismatch` reports `period: 0.0` when neither direction is periodic. Find a case or prove each unreachable
- A ray through a sphere's pole or a cone's apex is refused by `ray_fire` as `QueryReason::Singular`, since the surface has no normal there; the hit could carry the limit normal (the cone's axis side, the sphere's radial direction) — add it when a consumer's pick lands on one (C8 ray-fire step 7 finding; no `query/` fixture ray goes through one)
- Cone–cone off a common axis, cone–elliptic cylinder, elliptic cylinder–elliptic cylinder not parallel, and a NURBS surface against any analytic surface but a plane or a sphere are refused by `extrema_surface_surface` (and a curve against a NURBS surface's interior by `extrema_curve_surface`): none reduces below three unknowns, so the pairs need a certified solver in three or four unknowns; add it when a corpus shows the refusal (minimum-distance steps 3 and 4, ADR-0054 §4)
- A minimum of the distance at a knot where a NURBS edge or surface is only C⁰ is a kink, no stationary pair, so `extrema_*` do not report it; the distance recursion has to treat such a knot as a vertex (minimum-distance step 7)
- Two tolerance fractions are named constants in `arris-geom` (`SECTION_FIT_FRACTION`, `PCURVE_SINGULAR_BAND`), where `.agents/rules/kernel.md` and DATA-MODEL §Tolerances ask for `arris-math`: move them, or let the rule name the crate whose algorithm owns the constant (C4 close drift review)
- NURBS degree elevation as a primitive edit (data-model §NURBS names it; no C1 step needs it — knot insertion is enough for M1's fitting)
- Knot insertion on a periodic NURBS that keeps the wrap: today the result's knots no longer imply a period and it extrapolates outside its domain (data-model §NURBS); needed once a periodic curve from STEP is edited
- S5's coincident-surface arm tests face overlap on a grid of interior points carried through 3D, so an overlap thinner than the grid spacing passes; an exact (u, v) region intersection replaces it once a boolean can produce such faces (M4 finding candidate). Reviewed at M4 step 10: the boolean's exact overlap test is the (u, v) arrangement in `arris-ops`, above `arris-check`, so S5 cannot call it; the exact test for the checker is a polygon–polygon overlap in `region2` (segment crossings plus one containment), still to write
- The checker's L5 (`full.rs`, loops that intersect) asks `Polygon2::self_intersections` and `intersections` for every crossing pair only to test for one, and a ring whose segments all meet makes that quadratic in memory: a body read from bytes the `body_read` fuzz target mutated allocates 4 GiB (`crates/arris-io/tests/body.rs`, ignored). An early-exit `any` form of the sweep is the fix (body-bytes step 8 finding)
- `TriMesh::push_position` casts the position count to `u32` with no bound, so a mesh past four billion vertices wraps silently instead of returning a typed error (M3 finding, confirmed by the kernel-seams review)
- `obj::write` offsets each mesh's `f` indices by a running `u32` total of the positions and corners before it, so several meshes past four billion vertices together overflow it (a panic in debug, a wrap in release) though each fits alone; a typed `MeshWriteError` as binary STL's count has (C2 close-cycle drift review)
- The tessellation property test measures a NURBS face's mesh deviation against a closed form only (`crates/arris-mesh/tests/tessellate.rs` skips `project` for `SurfaceKind::Nurbs`), covering the analytic kinds and one hand-built saddle; `Surface::project` onto a NURBS surface exists since the reader (ADR-0025), so the deviation can be measured by projection on any NURBS face, the exact `to_nurbs` twins and read files' B-spline faces included (M3 finding)
- Repair coarse tessellation of the two tangent arcs at a cusp so the minimum chord segmentation still produces a valid loop. [Evidence](evidence/backlog/idea-evidence.md#repair-coarse-tessellation-of-the-two-tangent-arcs-at-a-cusp-so-the-minimum-chord-segmentation-still-produces-a-valid-loop)
- The torus tracer's isolations to `Halving::LookAhead`, the halving the line–NURBS arm takes: under the old score a system linear in one variable is halved along the other to the bottom before it certifies (C8 ray-fire step 1); switching moves the last digits of six blessed dumps' traced curves, a `fixtures:` re-bless
- `CrowdedSingularity` on the NURBS twins of a cone against a plane square to its axis (the cone first) and of some sphere × cylinder poses, about 1 pair in 20 of `nurbs_nurbs_prop`'s draw and 3 of 192 booleans of `twin_prop` with both operands twinned (nurbs-nurbs-operands step 2): an uncertified box left of the cone's continuum in the seeds loop (`march/walk.rs`); `the_twins_of_a_cone_and_a_plane_and_of_a_sphere_and_a_cylinder_are_met` holds the answers, ignored
- A section across a NURBS crease: where a patch is only C0 (an interior knot of multiplicity at least its degree, a bilinear patch's every knot line), the section has a corner there, and `fit_branch` fits it smooth at its own parameter, refining toward the corner until `MAX_FIT_SPANS` (`FitError::Diverged`) — the fit wants the crossings as C0 breaks; `every_other_pair_is_unsupported` exempts a creased operand and `a_section_across_a_bilinear_patchs_knot_lines_is_fitted` holds the answer, ignored (CI at 1000 cases, 2026-10-21)
- The tilted Steinmetz pairs (two equal cylinders on crossing axes, in a pose that mixes the axes) both twinned are refused `TubeCircle` or `CrowdedSingularity` by the marcher: the loop condition vanishes on the rulings through the tangent points and `bernstein_n` halves the short parameters of 600-long twins to the bottom, never the long ones, so boxes far from any zero outgrow the front or come back uncertified (nurbs-nurbs-operands step 5; four halving rules tried broke `march_` tests); `the_tilted_twins_of_two_equal_cylinders_on_crossing_axes_meet_in_two_ellipses` holds the answer, ignored
- The twins of two circles tangent outside, in a general pose, meet at no distance-zero pair in `intersect_curves`: `extrema_curve_curve` misses a non-simple zero (`System::settle`); `two_circles_touching_outside_are_one_touch_as_their_twins_are` holds the answer, ignored
- The `intersect_surfaces` fuzz target on NURBS pairs found no crash in 1218 runs, but its slow units reach 819 s for one input (the 10-minute run took 6285 s), on analytic pairs with no twin and on twins alike: a walk or an isolation with no bound (`fuzz/artifacts/intersect_surfaces/slow-unit-*`; nurbs-nurbs-section step 9)
- A NURBS face flush with another surface over an area, refused by the intersector as `Unsupported` (a patch on which the other surface's implicit form vanishes throughout); the boolean's coincident arm is same-kind only (nurbs-analytic-section non-goal)
- A NURBS section that turns at a kink of a B-spline (a knot of `v` where it is only continuous), touches an edge of the domain and enters it there, crosses an edge at a corner, or meets isolines of both directions of the other surface at once (a face with a boundary edge of `u` and one of `v` on the other surface, `z = uv` on `z = 0`) is refused by name as a `SectionFault`; random B-splines were refused at 3 of 2457 poses (nurbs-analytic-section steps 3 and 4; a touch that does not enter the domain and a saddle on an edge are traced since nurbs-face-blend step 6)
- `Surface::project` misses a point of a kinked rational B-spline by 2.9e-6 (`tests/nurbs_project.rs`, ignored; nurbs-analytic-section step 3)
- Profile the CTC-02 AP242 box cut after the L4 speedup and target the remaining measured cost. [Evidence](evidence/backlog/idea-evidence.md#profile-the-ctc-02-ap242-box-cut-after-the-l4-speedup-and-target-the-remaining-measured-cost)
- Shorten Full on long NURBS neighbors using the swept-thread flank pairs and the recorded controls. [Evidence](evidence/backlog/idea-evidence.md#shorten-full-on-long-nurbs-neighbors-using-the-swept-thread-flank-pairs-and-the-recorded-controls)
- `sweep_prop`'s `the_checker_is_green_or_the_sweep_is_a_named_refusal` and `a_swept_body_round_trips_through_step` cost about 40 s a case in debug builds (9,600 and 10,400 CPU-s at 256 cases, 2026-10-21), so each runs a 16th of the cases: find which pass of a random G1 sweep is the cost, and lower the cost when it is fixed (C10's close)
- Adaptive or curvature-driven mesh refinement beyond a chord tolerance, if a consumer's mesh sizes come out too coarse or too dense against `arris-mesh`'s uniform (u, v) grid (M3 non-goal)
- Resolve axial sections of horn and spindle tori where the tracer leaves joined branches at the axis. [Evidence](evidence/backlog/idea-evidence.md#resolve-axial-sections-of-horn-and-spindle-tori-where-the-tracer-leaves-joined-branches-at-the-axis)
- F1's NURBS pcurve extent and turn checks are sampled. A narrow interior turn between samples may touch a torus pole undetected. Use a certified extent and turn bound for that case.
- The discretisation chord from the surface's speed over the face's (u, v) box (`Surface::speed_bounds`), not at the first pcurve's first point, before NURBS faces or blends on tori with a large R/r ratio (kernel-seams review)
- ADR-0005's ribbon flattening detects a ruled direction only through an infinite `chord_steps`, so a ruled NURBS never gets it: a `Surface::is_ruled(direction)` query (kernel-seams review)
- S5 and B1 compare every face pair behind a box test: sort-and-sweep the boxes before the intersector (kernel-seams review)
- Mass properties that do not depend on where the body is: the boundary integral runs over each face's own fitted pcurves, which meet their neighbours' only within the edge's tolerance, so the gaps between them are measured at their distance from the origin — two crossing cylinders' common 108 from it has its centroid 4.6e-6 off the exact centre when the seam runs through a crossing vertex and 1.5e-7 at a generic turn, both 1.4e-10 at the origin, and the first is past `fitted_rel`'s bound. Measuring about a point of the body (its box centre) and moving the moments back is the likely fix; `mass_properties`' own accuracy claim and `fitted_rel`'s doc then change with it (plans/seam-parametrisation-faults step 6 finding)
- Two cones sharing an apex meet in up to four rulings through it, and the tracer refuses the pose as `SectionFault::SharedRuling`; a closed form (the rulings where the two cones' directions agree) when a consumer's cones meet so (quadric-intersection-curves step 5 finding)
- Fit and discretize pcurves beside poles and apices per knot span and local surface chord. Check the checker, meshing and measures together. [Evidence](evidence/backlog/idea-evidence.md#fit-and-discretize-pcurves-beside-poles-and-apices-per-knot-span-and-local-surface-chord-check-the-checker-meshing-and-measures-together)
- The procedural `Curve::Intersection { surfaces, chart }` on the fitted section's spline as its chart, ADR-0018's upgrade path (option C): taken when a tripwire fires — a fixture whose tolerances grow through chained booleans across a fitted edge, or a consumer re-evaluating at a finer precision than the model was built at (ADR-0018)
- A section fit that reuses the tracer's samples across the face pairs on the same two surfaces: one region per boolean already makes their curves bit for bit the same, but each pair traces and fits again — if profiling asks (quadric-intersection-curves docs list)
- Add a march along `v` for sections that stay near a torus tube circle and bound the turning cubic next to the fit. [Evidence](evidence/backlog/idea-evidence.md#add-a-march-along-v-for-sections-that-stay-near-a-torus-tube-circle-and-bound-the-turning-cubic-next-to-the-fit)
- Two tube circles on the other surface with more of the section besides (an elliptic cylinder along a chord of the centre circle) is `SectionFault::TubeCircle`: the quotient by both factors has no closed form to walk, so the residual branches cannot be traced. Two circles with nothing else is returned (c3-torus-pairs step 3 finding)
- A cone off a tube-circle pose by less than the tolerance with its apex by the torus is `SectionFault::TubeCircle`: `Implicit::firmness`, the lower bound of `|∇F|` on the surface that holds the residual within `tol.linear` once the circle is divided out, has no bound by a cone's apex (c3-torus-pairs step 3 finding)
- The Villarceau circles of a bitangent plane come back as four fitted arms through two singular points, not as exact `Curve::Circle`s: a "bitangent within `tol.linear`" detector would have to stay consistent with the tracer's own singular-point rule, for one pose of measure zero (ADR-0019, c3-torus-pairs open question 2)
- The joint exclusion (`excluded_together`) runs for `N > 2` only; turning it on at `N = 2` is a measured change of its own: the 2-D isolations' box counts and dumps would move, so it wants the goldens re-recorded and a corpus run showing the saving (plans/one-bernstein, Q3)
- `PolyN::mul` (N >= 3) and `PolyN::mul_axiswise` (the 2-D isolations) are one product summed in two orders, last bits apart; `BernsteinAlgebra::mul` picks by `N == 2`. One order for every N is a measured change: re-record the N >= 3 goldens and check the `march`/`spline_nurbs` dumps hold (plans/one-bernstein step 2 and review)
- The oracle refuses a curved pcurve on a surface of linear extrusion by name: `measure.py`'s area of such a face is the Green contour integral of the basis arc length against `dv`, exact where the trim is rulings and arcs, and a boolean that cuts an elliptic cylinder with anything else — two crossing elliptic prisms, whose walls meet in two conics — has no oracle. It wants a quadrature of that integral along the pcurve, and Open CASCADE's own measurement of the same shape is 6e-4 (fixed order) to 1.2e-3 (adaptive) out, so the fixture cannot be checked against it either (c3-conic-hits step 4 finding)
- Reduce traced-section cost for thin elliptic cylinders. Measure the saved fuzz slow units and preserve interruptibility. [Evidence](evidence/backlog/idea-evidence.md#reduce-traced-section-cost-for-thin-elliptic-cylinders-measure-the-saved-fuzz-slow-units-and-preserve-interruptibility)
- `crossing_cylinders` solves for the axes' nearest points over `1 − c²`, which rounds to zero for axes a hair from parallel, the fault `plane_plane` had (15449a4, the nightly's `intersect_curves` fuzz job). Taking it as `|a × b|²` there moves the last digits of `boolean/short-cross-cylinders-fuse`'s dump and the tolerance band's record, so it waits for a fix with a failing case of its own rather than riding along (plans/measuring-harness step 12 finding)
- A cone against a cylinder beside its apex defeats the section fit: on the second nightly seed (`e4bc2ddf…`, 5000 cases) a cone of half-angle 80.5° and a cylinder of radius 8.9 across it fit to 7.6e-8 at 3472 spans, the most `fit_curve` may use, and `intersect_surfaces` refuses with `FitError::Diverged` (`a_flat_cone_and_a_cylinder_fit_within_the_span_cap`, ignored; the property's `fit-diverged` exclusion) (plans/measuring-harness step 7 finding)
- Reduce and repair the false isolated points in traced sections of two cones on parallel axes. [Evidence](evidence/backlog/idea-evidence.md#reduce-and-repair-the-false-isolated-points-in-traced-sections-of-two-cones-on-parallel-axes)
- A mesh point off its face on the fetched tier: FTC-10 AP242's solid meshes at chord 0.001 with a point of f95 1.4e-4 from where its (u, v) evaluates, past the face's and its boundary's 4.6e-6 (`regression/nist-ftc-10-ap242-mesh-off-face`); CTC-04 AP242's, read healed since the healing cycle, a point of f410 6.5e-4 off where its 1.5e-4 allows (`regression/nist-ctc-04-ap242-mesh-off-face`). Excluded in `tools/real-parts.waits`.
- The checker at `Fast` is 0.98 s of the corpus benchmark's 25.68 s of reading, where it was 0.074 s of 20.99 s when ARCHITECTURE first recorded it (measured 2026-10-02); `git bisect` the benchmark, `L4`'s loop discretisation (`bfe62da`) being the first suspect, and see whether the face's domain chord can be shared with the classifier's rather than recomputed (close-cycle drift review)
- `a_random_line_crosses_a_quadric_where_its_distance_changes_sign` (`arris-geom/tests/intersect_curve_surface.rs`) fails on a line against a cone of radius 2.0 and half-angle 0.634 whose root lies at t = −933342.92, a crossing a million units from the origin where the distance shows no sign change (nightly 37287480847, 2026-10-05, seed `d4a556f7dbf159f188099ef40f99e1d5e30251d293acdcece479a68d0e8179ce`, 5000 cases, `workspace-rest`; the 10-06 nightly was green; `arris-geom`'s intersector was not touched by C7; not investigated)
- A public `Orientation` constructor from a direction flag in `arris-topo`, so the hand-written `if … { Forward } else { Reversed }` left in `sweep/`, `boolean/pieces.rs`, `arris-io`'s STEP assembly and `arris-debug` (outside `rebuild::along`'s crate-private reach) can go; with it, `offset/faces.rs` stops converting an `Orientation` to a flag and back (the review of the rewrite seams).
- `copy_body` (`transform`, `mirror`) adds the moved coordinates' rounding to each measured tolerance on every copy, so a part moved back and forth many times keeps widening them, by tiny amounts; a bound or a reset to the file's measure, with a mirror case far from the origin as its test (plans/nightly-panics review)
- Pin the far-origin rigid copy V3 failure at axis scales `1.25390625` and `2**900` and account for coordinate rounding. [Evidence](evidence/backlog/idea-evidence.md#pin-the-far-origin-rigid-copy-v3-failure-at-axis-scales-125390625-and-2900-and-account-for-coordinate-rounding)
- The near-parallel verdict of two NURBS lines has no property since `MIN_SKEW` keeps `two_skew_lines…` off parallel: one that only asserts not-`Coincident` within a tolerance of parallel (`crates/arris-geom/tests/intersect_nurbs_curves.rs`; plans/nightly-panics review)

### STEP and native format

- Determine how to sew duplicate STEP vertices at a crescent cap touch. Compare the count-only case and the crescent wall rejected as an open loop. [Evidence](evidence/backlog/idea-evidence.md#determine-how-to-sew-duplicate-step-vertices-at-a-crescent-cap-touch-compare-the-count-only-case-and-the-crescent-wall-rejected-as-an-open-loop)
- A whole sphere bounded by one `VERTEX_LOOP` and no seam, as Open CASCADE writes the sphere of a cut-out void, is refused by the STEP reader ("a VERTEX_LOOP beside other than one EDGE_LOOP"): map it to the seamed sphere Arris builds — `shell/sphere-closed-in` and `-out` hold it as `occt_step_refused` (shell step 4 finding)
- The STEP reader gives an edge of the two-rim collar two uses in the same direction. Open CASCADE reads the same file as one genus-1 solid. The desired read is held by `regression/benchcad-shaft-collar-two-rims-occt-step`.
- The STEP reader rebuilds a cap circle's pcurve across the planar end trim when Open CASCADE places the circle's end at the bar corner. Full reports L5 on the cap. The desired read is held by [the second tangent boss STEP regression](../tests/fixtures/regression/fuse-tangent-boss-second-union-occt-step/fixture.json).
- Faceted B-reps (`FACETED_BREP`, the tessellated entities) in STEP are refused as `Refusal::Unsupported`, until a faceted body kind exists and the real-part histogram ranks it (ADR-0025 §2): faceted solids in 1 part (FTC-08's `-tg`, 2)
- The near-seam cylinder fuse agrees in memory with the closed-form volume `7.634070148223195`. Open CASCADE 8 measures `7.634061487980539` after reading the Arris STEP and also reports a smaller area. Isolate the discrepant trim or face integral in [the seam cusp regression](../tests/fixtures/regression/fuse-cylinder-tangent-inside-seam-cusp/fixture.json).
- Open CASCADE 8’s all-NURBS STEP conversion of the retainer plate union reads but reports L5 on caps f1 and f4. The analytic exports pass Full. Trace the rebuilt B-spline trims and their chord candidates in [the converted STEP regression](../tests/fixtures/regression/retainer-plate-arc-union-nurbs-step/fixture.json).
- Free-edge sewing: faces that share no edge in a STEP file, matched by position and merged into one shell (`BRepBuilderAPI_Sewing` proper); no part of the corpus needs it, every surface model read so far is a one-face open shell (ADR-0058 §6)
- General shape fixing beyond gaps and orientation remains deferred, including small-edge and face removal and merging same-domain faces beyond the admitted circular cylinder trims ([ADR-0141](adr/0141-unify-same-domain-circular-cylinder-trims.md)).
- The reader refuses Open CASCADE's own STEP of CTC-02 AP242 e2's box cut (`regression/nist-ctc-02-ap242-box-cut-nurbs-plane`): `#17219: the edge's end is at 0.3598 on its curve, not past its start at 0.4185`, an edge on a B-spline curve whose end parameter precedes its start; Arris's own result for the recipe is checker green and within the oracle's measures (nurbs-analytic-section step 7 finding)
- A lenient Part 21 reading of a string's lone `\` that starts no directive, which a file breaks the standard with and the parser refuses whole (D2MI `827-9999-904 rev c`, line 45 751) — the real-part histogram (ADR-0026 §5, 38 parts, docs/ROADMAP.md §C4): 1 part
- Offsets read from STEP (`OFFSET_SURFACE`, `OFFSET_CURVE_3D`) are refused as `Refusal::Offset`: an offset variant, or an exact form where the basis allows one, once the real-part histogram ranks it (ADR-0025 §2) — the real-part histogram (ADR-0026 §5, 38 parts, docs/ROADMAP.md §C4): none
- Composite curves and surfaces and curve-bounded surfaces in STEP (`COMPOSITE_CURVE` and its subtypes, `RECTANGULAR_COMPOSITE_SURFACE`, `CURVE_BOUNDED_SURFACE`) are refused as `Composite` and `CurveBounded`: split into their segments, or trimmed by their boundary, once the real-part histogram ranks them (ADR-0025 §2) — the real-part histogram (ADR-0026 §5, 38 parts, docs/ROADMAP.md §C4): none
- Prototype sharing: a body per product with its occurrences placing it, instead of one baked body per instance, if a consumer's assemblies are large enough that the copies cost (ADR-0033 non-goal)
- A STEP placement by `CARTESIAN_TRANSFORMATION_OPERATOR_3D` is refused as `Unsupported` for every solid below it: read the rigid ones (unit scale, orthonormal axes) once a file in the real-part corpus writes one — the real-part histogram (ADR-0026 §5, 38 parts, docs/ROADMAP.md §C4): none
- Reading a real part's all-B-spline conversion takes minutes: Open CASCADE's `occt_step.py --nurbs` of FTC-06 cut by a speck, 150 faces, reads in 300 s, CTC-04's, 523 faces, in 520 s, against 1–13 s for the same parts' own files; the corpus skips that read-back for a recipe on a `step` operand. Profile it beside the fetched tier's 790 s and 900 s reads (ADR-0026, amendment of step 7)
- Reading back Open CASCADE's smooth loft is slow: `loft/loft-closed-torus-like`'s two read-back stages (plain and `--nurbs`) take 12 s each on Open CASCADE's B-spline approximation of the ring, against 4 s for everything else the fixture runs, and `loft/loft-duct` is about 22 s in all; profile it beside the line above (plans/loft step 5)
- Lumps stored on the `Body` entity and in the native format rather than derived by `arris_check::lumps`: every STEP write and corpus count of a multi-shell body re-runs B1's face-pair meeting test and ray casts, so storing becomes worth it once that shows up as a cost (multi-shell `⚠ OPEN` 3)
- Diagnose the turned-shoulder chamfer STEP open-loop refusal by separating the written pcurve from singular-row handling. [Evidence](evidence/backlog/idea-evidence.md#diagnose-the-turned-shoulder-chamfer-step-open-loop-refusal-by-separating-the-written-pcurve-from-singular-row-handling)
- Diagnose the bead-root and cut-torus-rim fillet STEP pcurve fit refusal and the slow NURBS cap/cylinder read-back. [Evidence](evidence/backlog/idea-evidence.md#diagnose-the-bead-root-and-cut-torus-rim-fillet-step-pcurve-fit-refusal-and-the-slow-nurbs-capcylinder-read-back)
- Open CASCADE's STEP of a sphere cap converted to B-splines — a dome on a cylinder, its pole a vertex at the end of the seam with no degenerate edge — is refused by the reader as an unsupported entity, "a face of one loop wrapping a period, with no singular point on its side": the converted surface's collapsed pole row is not found as the singular row the loop closes on — `regression/dome-cap-nurbs-read-back`; `blend/dome-rim-fillet` names it by `analytic.occt_nurbs_refused` (plans/c6-blend-pairs step 6 finding)
- Slow B-spline fits on CTC-02 AP203: with its gap healed, the read reaches the refusal of a NURBS band whose seam has no exact curve in 176 s, past ADR-0026 §6's 60 s: the pcurves of edges #5818 and #5831 on B-spline faces #1167 and #1169 take 72 s and 84 s to fit under the read cap, and do (`regression/nist-ctc-02-ap203-slow-band-fits`). Excluded in `tools/real-parts.waits` (gap-and-orientation-healing step 5 finding)
- The whole-model native format adopts body bytes' migration machinery: today a file of another `NATIVE_VERSION` is refused, which is right until a consumer comes to store whole models (ADR-0029 decision 9; body-bytes non-goal)
- A dedicated wire schema for body bytes (flat tables rather than `serde` of the model's types), so a consumer in another language can write them: taken when a second consumer asks for one (ADR-0029 option B; body-bytes non-goal)
- The STEP reader builds no outer loop (`L4 f0: no outer loop`) for the torus face of Open CASCADE's STEP of a mirrored ring, whose torus frame is left-handed: it reads left-handed surface frames (a `Mirror`'s image, `BRepBuilderAPI_Transform` with a reflection) as if right-handed; a fixture at `tests/fixtures/regression/mirror-torus-ring` holds the desired read-back (mirror step 4)

### Tooling, tests and maintenance

- GitHub setup for outside contributions (ADR-0091). Create `full-ci`, protect `main` from force pushes and deletion, and confirm the two CI tiers on PR #2 after its changelog conflict is resolved.
- `.githooks/*` runs the whole `fast` profile, though only the shell tests the static half already runs read it: place it (ADR-0085)
- Verification robustness (verify-after-commit review): the runner's pid in `post-commit` assumes `setsid` execs rather than forks (absent on macOS), and a crashed `running` file can hang `--status` on a reused pid, so a per-sha `flock` held by the runner is the fix; a stale `arris-verify/next` after an aborted commit can let `post-commit` record a stale `pass`; an inline `pass` tests the working tree, unstaged edits included
- If the C11 stale-build failure recurs, retain and diff both test binaries before cleaning and evaluate `CARGO_INCREMENTAL=0` for the full gate. [Evidence](evidence/backlog/idea-evidence.md#if-the-c11-stale-build-failure-recurs-retain-and-diff-both-test-binaries-before-cleaning-and-evaluate-cargo_incremental0-for-the-full-gate)
- Verification resources (verify-after-commit review): the 20G/24G bound is unmeasured and the hook's 48G plus 24G exceeds the 61 GiB machine; `target/verify` is about 53G with /home at 85%; `hook-flow-test` and `verify-test` assert on wall-clock sleeps and are flaky under load, and CI runs neither
- `pre-push` checks tips only, so commits behind a pushed tip can be red; "`main` always green" means every pushed tip (verify-after-commit review)
- A time breakdown per plan (agent, gate, CI, human) in `/retro`'s session digest, from the transcripts
- Another harness's tier table in `.agents/tiers.md` and its conductor, a driver script that starts the harness's command line once per step on the tier's model, when one first runs a plan here (development-throughput idea)
- Two plans at once in two worktrees, once verify-after-commit has run a cycle and its memory numbers are in: the hook's lock is per worktree, so they would compete for memory, not queue (development-throughput idea)
- `/retire` runs the full gate while the docs are edited, and a review's hard fix lands after it with only the fast hook; the gate's scope has no unit name, so its `MemoryPeak` cannot be read to check the 48G bound (development-throughput review)
- `crates/arris/tests/docs_refs.rs` reads any hyphenated word before `step N` as a retired plan's slug, so prose like "two-step 3" would trip it; clean today, an allow-list when it first does
- `opt-level = 3` for the test profile: measured 1.35× (139 s → 99 s on four corpus tests, 148 s → 109 s on a `twin_prop` shard) against slower builds (plans/hook-gate-speed, ADR-0066). Hook split, 2026-10-31 replay of five code commits: its nextest stage (compile, link and run together) is 20–485 s, the largest stage; this item acts there, so it ranks with the relink line below (verify-after-commit step 1)
- The `arris-debug` split: a light testkit above topo, a corpus crate and the renderer, so the crate (3.5× its size at the kernel-seams review) stops linking into every lower crate's test build; its own idea and ADR with a layer row, after a measured relink time (the `refactor-after-c10` review)
- The 116 s relink of the test binaries after a lower-crate change is now the larger half of a small hook; an idea if it stays so (plans/hook-gate-speed, ADR-0066). The 2026-10-31 hook split cannot see the relink apart from the test compile it sits in (the nextest stage, 20–485 s on five commits), so the measured order of D's items is: this and `opt-level` inside that stage first, `real_nist_ftc_07` not in the hook at all (verify-after-commit step 1)
- Reduce the Oct 12 counts disagreement, distant cone crossing, cone-offset rejects and body read-back L4 from Nightly run `38126162322`. [Evidence](evidence/backlog/idea-evidence.md#reduce-the-oct-12-counts-disagreement-distant-cone-crossing-cone-offset-rejects-and-body-read-back-l4-from-nightly-run-38126162322)
- The differential's case 18 on the 10-14 nightly (run 38529547057, commit `cd10106`, seed `cf1ac2a9beae735e35b1444074ecd7837d84c90c6d23124248f8d68577b96438`, 1000 differential cases) classifies a probe point differently from Open CASCADE: shrunk in 47 candidates, probe `o1-x--in` at (-6.5695, -1.0920, -3.4704) is Out for Arris and In for the oracle; no panic, not replayed on a later commit (C10's close)
- `real_nist_ftc_07` takes about 16 minutes in the default profile (959 s on 2026-10-10, the same before minimum-distance; ADR-0032 measured 163 s), so one test is most of the full gate's wall time: find which pass slowed (the ray-fire commits and C7 are the suspects) or move it to the nightly set (minimum-distance retirement finding). The pre-commit hook never runs it: the `fast` profile excludes `real_*` (`.config/nextest.toml`), so it costs a code commit nothing and weighs on the full gate only (verify-after-commit step 1)
- Branch per plan with a PR at retire, a ruleset on `main` requiring CI (the maintainer bypassing it for release commits), `CONTRIBUTING.md`, and a job that lets prose-only PRs skip the heavy CI jobs: once a second writer commits, an outside contributor or two agents at once (branch-per-plan-and-changelog, option A; ADR-0027)
- `polyhedron` in the measuring harness's random recipes (`prop::recipe` and the differential), so a consumer's own topology is an operand of the random booleans and blends too, not only of the committed `build/` fixtures (consumer-roles non-goal)
- An ABC-dataset subset for the real-part corpus's fetched tier, filtered to models whose licence is confirmed: the Onshape grant covers a public document by a free-plan user after 2018-08-07, or one before it without a LICENSE tab, and ABC's metadata records neither the plan nor the tab. Needs a way to read both, for example through Onshape's API (ADR-0026 §2)
- Narrow `pub` internals: ops `boolean` interference types, topo `Staged*`/`RawInsert`/`CHUNK_SIZE`, geom tuning constants and `segments_intersect`/`interior_knots`, check `Report::with_*`; one export scheme per crate (kernel-seams review)
- The workspace paths derived five ways into one `paths` module honouring `CARGO_TARGET_DIR` (kernel-seams review)
- `Builder` kill operators and `Slots::len` are linear in the whole builder: a live slot count and an incremental edge-use index, once a blend runs local operators on large bodies (kernel-seams review)
- `a_multi_tool_result_is_an_operand_of_every_operation` takes 877 s in its slowest shard at 1000 cases on the dev machine (the other three failed in 286 to 419 s, shrinking included), and a failing run's shrinking took CI's `test` job to its 6 h limit and a cancel at 12:42Z; the cases are unprofiled — find which operation of the property dominates (an offset or a shell of a multi-tool result on traced faces) before CI's gate has to carry it again
- Two ignored regression fixtures pass whole on `main` at `d4a9f2c`, fixed by an earlier commit and never moved: `regression/mirrored-revolve-common-seam-fault` and `regression/revolve-fuse-extrude-cut-loop-crosses-itself`; find the commit that fixed each, move them to `boolean/` with their dumps and drop their ignores (split-by-plane step 4 finding)
- The `parallel` shard of `hash:3/4` takes 113 minutes against 63–70 for the others (ci-reuse-gate step 5): a few long tests land together under the name hash. Find which and split or speed them (`sweep_sweep_thread_chamfer` alone is 22 minutes locally) before adding shards, which would not shorten a run while `test`'s shards are longer (plans/ci-reuse-gate step 5 finding)
- The reuse gate's `gh api` parse (`total_count` of successful `push` runs for a sha) is exercised only in CI, never by `--self-test`; a recorded response replayed through the lookup function would hold it (plans/ci-reuse-gate review)
- `tools/nightly-known.txt` keys that depend on drawn values or are shared can hide or re-read failures: `the point the line was drawn through is not among [CurveSurfaceHit { t` carries a drawn hit, the bare `(left == right)` stem covers any `assert_eq!` of its test, and `trace::random_cone_pairs_trace assert -` covers any assert whose message opens with a brace; a stronger key per signature (ADR-0086 §3)
- Coverage tests on `prop::check`, such as `the_general_profile_sweeps_every_surface_kind` (`crates/arris-ops/tests/revolve.rs:717`), can fail falsely when the nightly budget stops a shard before it has drawn every kind, as the oblique floor did (fixed in `4853bec1`): count the cases run, or take the budget out of them
- `crates/arris-ops/tests/revolve.rs:754` calls `prop::try_check` directly, so it ignores `ARRIS_PROPTEST_BUDGET` and runs 4 x 5000 cases at night: route it through the budgeted entry points

## Rejected

None yet.
- A browser playground in this repository: its viewer is UI, a `SEED.md` §4 non-goal; it belongs to a consumer (ideas/developer-first-positioning, Q10)
- The modelling layer as a build123d backend: build123d is written against OCP's classes throughout, so it is a port, not an adapter, and its selectors are positional where provenance makes them unnecessary (ideas/developer-first-positioning, Q2)
- Neighbours that share an edge between two NURBS faces are refused by the intersector (the S-bend under an oblique top, `blend/s-bend-oblique-top-fillet`, leaves its f37/f38 `UnresolvedTurning` in `march/walk.rs`), so S5 leaves them `Unchecked::FacePair` and `twin_prop` and `loft_prop` keep their exemptions: `Unsupported` for a flush split (a twinned cylinder cut at its seam), `DegenerateSection` `TubeCircle`, `UnresolvedTurning` and `CrowdedSingularity` along the shared edge, and unbounded sections of twinned planes (nurbs-nurbs-operands step 3, 32 cases of `twin_prop` with the exemption off)
- A twin boolean whose lumps B1 cannot prove apart: a B-spline frustum cut by a slab 0.04 thick tilted across its wall leaves the wall's two pieces on one surface, the tracer refuses the pair and the box proof (`patches_apart`, 20 000 boxes) spends its budget along the tilted strip before the boxes are thinner than the gap, so the cut is `Internal(Lumps(Undecided))` where Open CASCADE builds two solids (`regression/nurbs-frustum-thin-slab-cut-lumps-undecided`; `twin_prop`'s quadric shards 1 and 4 at 16 cases, tolerated there as undecided NURBS pairs only). A tighter bound than an axis-aligned box per patch (oriented boxes, or the patches' distance by `extrema_surface_surface`) would decide it (nurbs-nurbs-operands review)
- `patches_clear` (`arris-check` `full.rs`) bounds every quarter of the second patch again for each quarter of the first, a knot insertion per clip, so a refused pair can spend seconds of its 20 000-box budget on boxes it has bounded; bound each level's quarters once (nurbs-nurbs-operands review)
- `sweep/sweep-thread-chamfer` and `loft/loft-twisted-square-edge-fillet` cover Open CASCADE's walked-blend miss by widened tolerances (the thread's removed volume `1.4e-3` short of its closed form `1.0538990`, the loft's radius held to 0.25): the thread's whole volume in closed form would let `analytic.measure_differs` hold it to the exact value instead (ADR-0015; nurbs-nurbs-operands review)
- `tolerance_band.rs`'s `fault_kind` strips a `Builder` fault's group by trimming up to the first `(`: it would mangle `BuildError::NotFound(..)` and `Invariant { face }` keys if the band ever reaches them; match the group instead (plans/builder-split review)
- `FitError::Degenerate(String)` still carries free text, so `tests/fit.rs` matches a substring of it; type it as `DegenerateReason` was if `FitError` is next touched (plans/builder-split review)
- `revolve`'s *chain* (a run of a loop's segments off the axis) collides with the glossary's blend *Chain*; rename it in `ARCHITECTURE.md` and `revolve.rs` (plans/sweep-skeleton review)
- `skeleton::unmade_slot` reports a missing ring vertex as `Fault::Invariant` where revolve returned `Fault::Unmade { segment }`; unreachable, but `ring_edges` and `rails` could take the loop and index and name the segment again (plans/sweep-skeleton review)
- A lean far enough that `c*` lies past the walked spine's reach was looked for with the rounded block's recipe at tilts of 45° to 70° (step 4 of plans/three-edge-run-vertex): none is `VertexBlend`. At 45° the fillet is `degenerate result: the blend leaves its face through an edge that is not the corner's own`, from 50° `no closed form for` the corner cylinder against the cut plane, and Open CASCADE's cut leaves two solids even at 30° to 40° for that recipe, so the recipe wants shrinking before either is a fixture; no `VertexBlend` fixture of the reach exists yet
- What `VertexBlend` leaves on CTC-02 AP242 e2 (the census after plans/three-edge-run-vertex step 7; FTC-07 AP242 has none): 36 edges in four sites. A vertex of three edges where two cylinders meet, 12 edges, Open CASCADE refuses all 12; a vertex of three edges at a cylinder × plane edge, 20 edges of which 10 were asked, Open CASCADE builds 4 and refuses 6; a vertex of four edges, cylinder × cylinder (2) and plane × plane (2), Open CASCADE builds all 4 (the four-edge lean of the idea's non-goals, with its count)
- A leaning junction's reach is held only by `leaning`'s tolerance comparison of the spine's foot and `walked_cut` clamps `within` to the domain; an explicit `REACH_RADII` test returning `VertexBlend` for a `c*` past it, and `leaning` building both runs' ends before it writes either, would make the bound and the all-or-nothing visible (plans/three-edge-run-vertex review)
- ADR-0061's 2026-10-28 amendment decides a candidate, turning box or singular point as the isoline's or the touch's when a `CIRCLE_SAMPLES` grid stays within `tol.linear` of the other surface; a narrow crossing between samples would be dropped: a property that poses a real crossing beside such a touch would hold it (plans/three-edge-run-vertex review)
- A chain's walked blend past the fit's span cap (found by plans/tolerant-tangency step 8's census): CTC-05 AP242's plane-and-torus edges at (-140.35, 69.85, 44.85) and (-135.91, 70.81, 46.89), filleted alone at 0.978, and their mirror and AP203 copies (12 edges), chain through a kink and refuse `OpError::Internal` where the fit stays 6.6e-8 off at 3363 spans; they were `TangentChain` before, and Open CASCADE builds them valid (`regression/nist-ctc-05-ap242-chain-fit-span-cap`)
- A kink's junction that is not found (same census): STC-08 AP242's #9306 plane-and-torus edge at (67.31, 39.69, 48.26) alone at r 0.5 refuses `OpError::Internal` ("a kink's junction of two runs was not found"), where it was `Unsupported end` before; Open CASCADE builds it valid (`regression/nist-stc-08-ap242-kink-junction-not-found`)
- A fitted NURBS part's volume is not pose-independent: FTC-11's slot part read and moved by a random rotation measures 1e-6 of itself different (5135.0762 against 5135.0752), a hundred times the fillet's 1e-4 share, so `result − part` differs 5e-4 between poses; found by `real_part_kinks::slot_chain_through_its_kink_is_pose_independent`, which holds counts instead
- CTC-05 AP203's e256 is built at r 0.889 and refused (`no closed form for +f265 (NURBS surface) against +f267 (torus surface)`) at r 0.8895 and 0.895, while 0.885, 0.8881, 0.8885 and 0.8899 build: the vanishing end's radius window is not contiguous; found by `real_part_kinks::an_elbows_vanishing_end_is_pose_independent`, which holds the file's radius
- The two new `Internal` refusals of plans/tolerant-tangency's census (the walked fit's span cap, a kink's junction not found) name no entities: map them to `TangentChain` naming the edges and vertex, as the junction's own `refused` does, until their fixtures build; `end_meets_nothing` re-raises an `Internal` from its probe and aborts the build rather than declining the chain.
- ADR-0077's sample skip (a vertex stands for the samples inside its tolerance) and ADR-0076's ceiling (a new vertex up to an operand vertex's tolerance) are each exercised by one healed part: a property over a loosely healed vertex (5e-2) holding the mesh's chord deviation and the vertex bound, and a small closed edge on a loose vertex that E2 (relaxed for a short edge between two vertices) must still flag.
- The two FTC-06 convex overhang ends Open CASCADE builds are held only to checker-green: their volume and area change against the oracle is uncompared, since the census verdict carries no measures (`overhang-tip-cap` review); `regression/nist-ftc-06-concave-overhang-fillet/census.json`, read by a passing census test, moves beside the real part when that regression is fixed; and the census test's uncached time in CI is unmeasured
- The parallel-cylinder blend's untested corners (parallel-cylinder-blend review): a mixed pair (a concave wall against a convex one, a crescent tip, unequal radii) is in neither the `ruling_ball` property nor the operation property, so the `σ = −1` branch is unexercised; the chamfer's `d ≥ 2R` refusal has no test and compares a sine to `tol.angular`; the `ruling_ball` property is a bare `proptest!`, not a seeded `prop_shards!`; a coaxial pair reads `BlendTooLarge`
- The parallel-cylinder ruling edges of STC-10, concave between tori, are refused `Unsupported` torus × torus at their ends, where the plan's acceptance wanted a cause other than `Unsupported`; Open CASCADE refuses them too, so it is a census residue, not a regression
- `blend/sphere-cylinder-shallow-seam-fillet` holds `BlendTooLarge` where Open CASCADE builds: the seam ball lies past the spine's reach (`REACH_RADII`), a limit to lift by carrying the spines on farther, not a refusal by design (walked-seam-junction review)
- A fixture for `slide`'s far-end refusal (a run shorter than r·cot θ between the seam vertex and the run's next vertex, `BlendTooLarge`) and a `slide`-level test of two disagreeing seams giving `VertexBlend`: both are held only at the helper level (walked-seam-junction review)
- `seam_ball` reports a failed `Surface::project` at a sample (a contact at a sphere's pole, any projection fault) as no root, so `slide` says `BlendTooLarge` where the cause is a fault: distinguish the two (walked-seam-junction review)
- The step-3a march change (`crates/arris-geom/src/march/walk.rs`) drops a singular point that projects within `tol.linear` of an exact isocurve and an edge-line hit on one, even a transversal: a third section branch crossing the shared isocurve loses its seed. No test holds a branch through the isocurve (walked-seam-junction review)
- `multi_tool_prop`'s seam-independence property (`walked_blend_is_independent_of_the_seam`) costs 132 s a shard at 16 cases, about 35 min at the full gate's 256 and 2.3 h at CI's 1000: cut its per-case cost or its case count before CI runs it (walked-seam-junction review)
- A walked fillet or chamfer of the ball-and-pin loop (the truncated ball of `regression/sphere-cylinder-oblique-seam-fillet`, pin at y 0.3 to 0.7, r 0.05 to 0.15) whose ball seam does not cross the loop is refused `degenerate result: the blend leaves its face through an edge that is not the corner's own` (the loop is then a ring with the pin's seam vertex alone): found by the seam-independence property (plans/walked-seam-junction step 7), whose seams all cross the loop; a fixture with an oracle comes with its fix.
- A walked chamfer of the same loop with the ball's seam through it at the pin's axis height (`y = off`, the seam at azimuth `asin(off / 2)`, off 0.3 and 0.7, r 0.09) is refused `degenerate result: the blend leaves its face through an edge that is not the corner's own`, where the fillet and every other seam height build: found by plans/walked-seam-junction step 7; the property's reference seam stays off that height. The fillet is refused near it too, at isolated heights within 0.03 of a pin radius of the axis (off 0.3, r 0.144, seam at `y = off` and 0.015 radius above; off 0.4576, r 0.05, 0.03 above; the neighbouring heights build), found by the property's gate at 256 cases; the property skips `t` in (-0.1, 0.1).

- `tools/gate-test.sh` scratch repositories inherit `GIT_INDEX_FILE`, so their `git add` can corrupt the temporary index of `git commit --only`; clear that variable for scratch Git commands and cover the inherited-index case in the tooling tests.
