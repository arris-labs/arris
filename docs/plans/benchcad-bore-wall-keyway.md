# Plan — BenchCAD bore-wall keyway

- Started 2026-12-06
- Milestone beside the cycles. [Roadmap selection](../ROADMAP.md#benchcad-bore-wall-keyway)
- Source finding. [Keyway tangent to the cylindrical bore wall](../BACKLOG.md#keyway-tangent-to-the-cylindrical-bore-wall)

## Goal

The public cut of a through keyway ending exactly at the cylindrical
bore's tangent ruling builds one genus-one shell, agrees with the pinned
Open CASCADE result, and passes Full before and after native read-back.
Crossing and clearance controls retain their verdicts. The release wheel
builds the complete Gym program and preserves the C16 consumer baselines.

## Non-goals

- Changes to chamfer construction, the checker, or the topology model.
- General tangent-contact handling, unrelated cycle-turn faults, and
  additional BenchCAD population claims.
- Changes to Gym dispatch, cycle scope or publication.

## Design deltas

- Keep the 20 × 20 × 10 centred stock, radius-2 through bore and
  0.5 chamfer on the four outer top edges and the bore's top rim. The
  through-tool spans `x = ±0.5` and `0 ≤ y ≤ extent`. At extent 2.0
  the inward cylinder touches the tool's far plane along `(0, 2, z)`
  from the bottom rim at `z = -5` to the chamfer junction at `z = 4.5`.
  Verify the supports, both ends and the stored seams. At 1.99 the far
  plane crosses the cylinder twice within the tool width. At 2.01 it
  clears the cylinder. The existing 2.5 cut touches the separate top rim.
- The ruling is a contact in the pave model. Below the chamfer, the
  far wall bounds surviving stock on both sides of the ruling in its
  plane, and the bore wall beside it is removed by the tool. Check that
  the result has no surviving bore-to-far-wall edge along that span.
  At both ends of the ruling, retain the incidences required by the
  bottom cap and the conical chamfer. The outward tool-cylinder rule
  in ADR-0101 and the inward bore-seam rule in ADR-0122 provide controls.
- Start the trace with `boolean::interferences` and follow the first
  incorrect incidence or turn into `crates/arris-ops/src/boolean/`.
  `SplitFault::Turn` can come from node order, cycle traversal or turn
  measurement in `pieces.rs`. Select the fix after locating the failing
  branch. Keep the existing tolerance, loop winding, shell and provenance
  contracts. [Architecture §Operations](../ARCHITECTURE.md#operations) ·
  [Data Model §Invariants](../DATA-MODEL.md#invariants) ·
  [Data Model §Provenance](../DATA-MODEL.md#provenance)
- Use the existing Rust
  `cut(&mut Model, Body, Body, &Control) -> Result<(Body, Provenance), OpError>`
  and Python `Model.cut(target, tool, *, cancel=None, budget=None)`.
  The plan calls for no public type, signature, crate boundary or glossary change.

## Steps

**[1]** routine with mechanical checks. **[2]** careful geometric or
numerical work within the design. **[3]** a robustness or bounding
argument to establish. The grade sets the tier.

- [x] Step 1 **[2]** — Reproduce the pinned Gym cut and both controls on
  the current tip. Use the inspect skill to trace the failing face in
  its written chart. Record its support, paves, section blocks, contact
  endpoints, node order and the branch returning the fault. Confirm
  Full on both operands and byte-identical rollback on failure. Pin the
  desired cut as an ignored Rust corpus test in
  `tests/fixtures/regression/benchcad-bore-wall-keyway/`, with its
  Open CASCADE record and evidence that the stored geometry selects
  the same path. Capture oracle rows for 1.99 and 2.01.
- [x] Step 2 **[3]** — Correct the first invalid decision and exercise
  the exact case, the two controls and an equivalent bore chart with
  its seam moved relative to the contact. Use the affected stage's
  focused assertion and the public cut. If a geometric certificate is
  added, exercise checker-valid gaps on both sides of its admission
  bound with unequal entity tolerances. Activate and bless the fixture
  under `boolean/`, run the pinned Gym program in this step, and add
  the Unreleased bullet. Record any new arrangement rule in an ADR
  with its evidence and update Architecture in the same commit.
- [x] Step 3 **[1]** — Run the complete consumer and kernel acceptance
  below. Save the pinned inputs, wheel identity, Full reports, oracle
  deltas and continuity verdicts beside the fixture.

## Acceptance

- Replay the [Gym source][gym] at `abecaa23b8fc61ddcabf0a8d40d081c1c1f07e87`.
  Set `.center(0.0, 1.0)` and `.rect(1.0, 2.0)`. The source SHA-256 is
  `b15de75c839a00108e4cbd2300a3a6c46b5a1ae518ae678fb672c9d2013569c2`.
  For each control use literal centre `extent / 2` and length `extent`.
  In locked Gym run `python tools/oracle_run.py --workers 2 --timeout 60
  --out "$out/oracle.jsonl" "$sources"/*.py` with CadQuery 2.3.0 and
  Open CASCADE 7.9.3.0. The exact oracle is one solid with 15 faces,
  volume `3862.6010589298494`, area `1674.408591787047`, centroid
  `(2.3020982314786e-14, -0.00010267922335524054, -0.014421101476686689)`
  and STEP SHA-256
  `9c5248f336613505839a25be372cd2558eb79f1f828b232e640fa5b81c29486a`.
- Use one shell, genus one, zero Full violations and zero unchecked
  rows on each result and its native read-back. Record Arris counts
  separately from oracle counts. Use the existing keyway limits of
  `1e-9` relative for volume and area, `1e-7` absolute per centroid
  coordinate and `1e-6` per padded body bound against the oracle.
  Probe `(0, 2.005, 0)` with expected `In/In/Out` for 1.99/2.0/2.01,
  and `(0.25, 1.995, 0)` with expected `In/Out/Out`. Cross-check with
  Open CASCADE. Audit provenance, including the retained wall from the
  far tool face and an untouched side face. Count polls and interrupt
  the exact cut with caller poll and budget near completion. Require
  `Interrupted`, original native bytes and deterministic successful retry.
- Run the focused kernel corpus with the oracle cache off, the tangency
  properties and the operation-wide cancellation and Python controls.

  ```sh
  ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus \
    -E 'test(benchcad_bore_wall_keyway) | test(cut_bore_tangent_column) | test(tangent_sketch_cut)'
  cargo nextest run -p arris-ops --test tangency_prop --test cancel
  tools/py-test.sh tests/test_tangency.py
  ```

- Build with `maturin build --release --locked` from `crates/arris-py`.
  Install that wheel in locked Gym and run all three complete sources
  through `Sandbox.run(..., dialect="cq", timeout=60)`. Reread their
  native bodies and apply the same Full, topology and oracle checks.
  Use the same wheel for the [42-row C16 BenchCAD replay][c16] and the
  [pinned CAD-Recode replay][cadrecode]. Preserve 33 agreements and nine
  independently accepted BenchCAD rows with Full native read-back,
  and the same 938 CAD-Recode builds and 30 typed refusals by source hash.

## Docs to update on completion

- Carry the measured mechanism into Architecture §Operations and an
  ADR if the fix introduces a decision. Record oracle and replay evidence
  with the fixture, and update the roadmap, finding and AGENTS.md at retirement.

## Open questions

- Settled in Step 1. Both contact endpoints are paved. At the lower
  chamfer rim, the fitted cone–plane section misorders the tangent
  rays in the cone chart. `Arrangement::next` selects a one-sided rim
  stub and returns `SplitFault::Turn`. The [fixture trace] records the
  same branch in the recipe and Gym operands.
- Settled in Step 2. The cone–plane intersector already provides an
  exact rational conic. Its projected spatial endpoint and derivatives
  order the rays in the cone chart. The controls use a separate fixture
  for their oracle count assertions. [ADR-0134](../adr/0134-an-exact-conic-orders-a-section-in-the-cone-chart.md)

[fixture trace]: ../../tests/fixtures/boolean/benchcad-bore-wall-keyway/README.md#paves-and-arrangement

[gym]: https://github.com/arris-labs/arris-gym/tree/abecaa23b8fc61ddcabf0a8d40d081c1c1f07e87/tests/fixtures/regression/cq-keyway-tangent-to-bore-chamfer-rim
[c16]: ../../tests/fixtures/blend/benchcad-sprocket-point-contact/README.md#pinned-42-row-replay
[cadrecode]: ../../tests/fixtures/boolean/fuse-pull-handle-cylinder-tangency/README.md#cad-recode
