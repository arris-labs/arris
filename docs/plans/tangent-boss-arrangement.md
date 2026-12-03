# Plan: tangent-boss-arrangement

- Started: 2026-12-03
- Milestone: [C16 — Tangent-contact face arrangements](../ROADMAP.md#c16--tangent-contact-face-arrangements)
- Source: Dec 3 Nightly chunk 280 and the
  [bore retirement replay](../BACKLOG.md#face-arrangement-is-not-a-subdivision-in-split-and-multi-tool-properties)

## Goal

The saved bar and two bosses build through both public `fuse` calls,
including the second fuse with the first union read back from native
bytes. Both unions pass Full with zero unchecked rows after read-back,
agree with independent measures, and have audited provenance. Close the
remaining C16 geometry fault and preserve the existing tangent-contact
controls.

## Non-goals

The shared BenchCAD, CAD-Recode, real-part and script continuity runs
belong to the C16 checkpoint. The roadmap's consumer deferrals, NURBS
height minimum and CTC-02 timeout are separate selection evidence.
Other split and multi-tool arrangement faults and the narrow-cap
selection refusals stay in Findings.

## Design deltas

- [Architecture §Operations](../ARCHITECTURE.md#operations) records the
  rule at the first demonstrated loss of incidence. Inspect the first
  union's written topology and the second fuse's face pairs, edge–face
  hits, paves, section blocks and images. Follow both endpoints of the
  dangling edge into the two written face charts and the face walk.
  Compare the recorded pose with the identity pose and the same second
  boss fused directly to the bare bar. Use the latter to test whether
  the first union's topology is needed to reproduce the fault.
- The first boss is contained in the bar and tangent to its far end.
  Its union keeps the box volume, about `162.74582496406714`. The two
  bosses are disjoint. The second union adds the second cylinder's
  volume less its disk area inside the bar width times the overlapping
  height, giving about `173.23614558185784` in the saved draw. Use
  `BarBosses::boss_volumes` and compare against Open CASCADE's two
  sequential unions. Record oracle volume, area, centroid, counts and
  probe classes for the fixture. Document any equivalent imprint
  differences while requiring one genus-zero shell and Euler residual
  zero. Choose probe points with resolved clearance from the trims.
- Compare the trace with the corner order in
  [ADR-0114](../adr/0114-order-a-circular-image-at-a-merged-planar-corner.md),
  the end incidence in
  [ADR-0115](../adr/0115-a-tangent-rim-meets-a-planar-section-at-one-point.md)
  and the cap crossing in
  [ADR-0116](../adr/0116-preserve-the-cap-crossing-beside-a-tangent-end.md).
  Check [ADR-0118](../adr/0118-reuse-an-existing-straight-section-in-both-face-charts.md)
  if a straight block has two source pairs, and
  [ADR-0122](../adr/0122-keep-a-tangent-bore-seam-out-of-the-column-wall.md)
  if a seam hit diverges. Use the measured incidence to choose the
  narrowest rule and record the decision in an ADR. Keep the written
  chart distinctions and use entity tolerances and rounding bounds
  from [Data model §Tolerances](../DATA-MODEL.md#tolerances).
- The implementation stays in the internal `arris-ops` boolean
  pipeline. Public `fuse`, Rust and Python types and signatures,
  crate dependencies and glossary terms have no planned deltas.
  Exercise the [provenance](../DATA-MODEL.md#provenance) and
  `Control` contracts at the second public fuse.

## Steps

**[1]** routine with mechanical checks, **[2]** careful work in a given
design, **[3]** an unproven algorithm or bound. Grades select
[tiers](../../.agents/tiers.md).

- [x] Step 1 **[2]** — Pin the chunk 280 input and the smallest
  reproduction with Open CASCADE values as an ignored regression
  under `regression/fuse-tangent-boss-second-union`. Use the inspect
  workflow to check the operands at Full and trace the first lost
  incidence. Record the posed, unposed and bare-bar control outcomes.
- [x] Step 2 **[3]** — Repair the demonstrated incidence and record
  its rule in an ADR. Promote the passing fixture to `boolean/` with
  its blessed dump. Cover the saved pose and a passing neighboring
  control. For any new geometric certificate, exercise its boundary on
  both sides and an equivalent periodic chart when applicable.
  Audit both fuses and exercise late budget and caller-poll rollback
  on the second fuse using the chained corpus checks.
- [x] Step 3 **[2]** — Replay the saved draws and focused corpus on a
  pinned candidate, record the acceptance evidence in Findings and the
  fixture notes, and add the consumer changelog bullet for retirement.

## Acceptance

- Run the saved draw with the exact property and seed below. Before the
  repair it must reproduce the second-fuse fault. After the repair use
  the chained fixture to require both operations to build. The property
  also permits typed refusals.

  ```sh
  ARRIS_PROPTEST_SEED=3efe4bf19de852e6d576009d86c39f6573e0ce708b388a3a9bdc73e8f6cab8e5 \
    ARRIS_PROPTEST_CHUNK=280 ARRIS_PROPTEST_CASES=5000 \
    cargo nextest run -p arris-ops --test tangency_prop \
    -E 'test(=a_bar_with_bosses_tangent_to_its_ends_matches_its_closed_forms)'
  ```

- Replay all ten earlier boss chunks with that command and their own
  Nightly seeds and chunk numbers: 311, 421, 123, 223, 107, 592, 233,
  359, 617 and 277. Replay bore chunks 300 (Dec 1) and 444 (Dec 3) with
  their own seeds and the exact filter
  `test(=a_column_tangent_to_a_bore_matches_its_closed_forms)`.
  [Seeds and earlier replay outcomes](../BACKLOG.md#findings)
- Run the oracle-backed fixture and nearby controls with
  `ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus
  -E 'test(fuse_tangent_boss) | test(cut_bore_tangent_column)
  | test(benchcad_i_beam_fillet_seam)
  | test(=boolean_benchcad_dovetail_duplicate_curve)
  | test(=blend_benchcad_sprocket_point_contact)'`.
  Require both unions to pass Full with zero unchecked rows, match the
  stored oracle and closed-form references as applicable, and audit
  provenance. Compare the second fuse on the live and read-back first
  union, including deterministic native bytes and rollback to identical
  bytes on both interruption causes.
- Run `cargo nextest run -p arris-ops --test cancel
  -E 'test(a_budget_stops_every_operation)'`. Rebaseline counted steps
  only for intentional changes. Run the full gate on the pinned tip at
  retirement. The [C16 checkpoint](../ROADMAP.md#c16--tangent-contact-face-arrangements)
  then runs the shared corpus and continuity comparisons.

## Docs to update on completion

- Architecture §Operations, the decision and ADR index. Update Data
  model §Tolerances or §Provenance if their rules change.
- Findings and [tangent-boss fixture evidence](../../tests/fixtures/regression/tangent-boss-arrangements.md)
  with the reduction, oracle and replay record. Update any Nightly
  known signature whose covered cases change.
- Changelog `Unreleased`, C16 roadmap acceptance and `AGENTS.md`
  current state. Point the next action at the shared checkpoint.

## Open questions

- Settled in step 1. The cap block between the end tangency and the
  near side crossing is dropped at midpoint classification. Both end
  and side trims claim its paves. The cylinder chart puts both ends in
  its interior at cap height, opposite the written seam. The failure
  survives removal of the first union and the pose. Use the bare-bar
  reduction and its wider-clearance control in the
  [fixture evidence](../../tests/fixtures/regression/tangent-boss-arrangements.md#c16-second-boss-baseline).
- Settled in step 2. Open CASCADE follows the original corner ruling
  and runs the cap circle to that corner. Arris keeps the tangent vertex
  and the upper continuation of the near ruling. The contained first
  union agrees in topology and measures. The reduced second union uses
  the independent circular-segment measures. The four-pave certificate
  requires separate seam and tangent incidences and joins the short
  block to the long arc in their written cylinder chart. A circular
  trim left by the first boss must clear the corner wedge. The
  existing L4 bound governs whether the straight trim supplies
  the wall twin.
  [ADR-0123](../adr/0123-preserve-a-cap-crossing-at-an-interior-tangency.md)
