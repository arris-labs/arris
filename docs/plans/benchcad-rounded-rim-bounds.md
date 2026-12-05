# Plan — BenchCAD rounded-rim bounds

- Started: 2026-12-06
- Milestone: beside the cycles, [roadmap selection](../ROADMAP.md#benchcad-rounded-rim-bounds)
- Idea: [benchcad-through-cut-follow-ups](../ideas/benchcad-through-cut-follow-ups.md) (rounded-rim bounds absorbed from option A)

## Goal

Python's `Model.bounds` encloses the two Gym cuts through rounded rims
with their entity tolerances. The Gym reductions and pinned BenchCAD cam
and spacer ring meet Gym's `1e-6` bounds limit on all six sides before
and after native read-back, with Full validation and the same bodies and
non-bounds measures as the development baseline.

## Non-goals

The tangent keyway at the chamfered bore rim, changes to fillet or cut
construction, full-cam mass-property discrepancies, verdict updates in
Gym, and refinement for unrelated surface and trim families.

## Design deltas

- Use the stored face supports, pcurves and ranged 3D edges to identify
  the box contributors before and after read-back. Start in
  `crates/arris-py/src/geometry/bounds.rs` with ADR-0130's bounded
  refinement. A loose boundary edge can also dominate the body union,
  even after its incident faces have tight boxes.
- Reuse ADR-0093 §§2–3. Certify the ranged 3D curve and lifted trims
  separately. Planes and cylindrical rulings take their extrema on the
  lifted boundary. Include retained torus stationary extrema and
  treat an ambiguous stationary point according to the existing
  certificate. If the public tight query cannot certify a target,
  localize the missing certificate in `arris-ops/src/query/tight/`
  before extending Python eligibility. Record any new certificate in an
  ADR and the stored-geometry eligibility and measured limit in ADR-0130.
- Apply vertex and edge tolerances at their respective boxes, then the
  face tolerance to the union of the face and its padded boundary. Keep
  the union over shell and body members, including free entities.
  Ineligible or uncertified entities use the conservative envelope.
  Checker and boolean culling continue to use `FaceDomain::bounds`.
- Public signatures, types and crate dependencies stay as documented in
  [Architecture, Operations](../ARCHITECTURE.md#operations) and
  [Data Model, Pcurves](../DATA-MODEL.md#pcurves-curve2).
  The affected entry points are Python `Model.bounds(entity)`,
  `Model.tight_bounds(entity, *, cancel=None, budget=None)`, and their
  existing Rust tight query `tight_bounds(&Model, EntityId, &Control)
  -> Result<Option<Aabb>, OpError>`. Use existing glossary terms.

## Steps

Complexity grades also set the tier. **[1]** routine with mechanical
checks. **[2]** careful geometric or numerical work within the design.
**[3]** a robustness or bounding argument to establish.

- [x] Step 1 **[2]** — Pin both Gym reductions with their oracle records
  and closed forms. Capture tight and padded edge, face and body boxes
  before and after native read-back on a wheel from Arris `d6157cc2`.
  Save both full-program baseline bodies and measure reports. Identify
  each entity that contributes the loose upper Y, measure certification
  work, and pin the desired assertions in regression fixtures.
- [ ] Step 2 **[3]** — Certify and pad the affected edges and faces and
  move the regressions to the passing query corpus. Exercise the
  affected entities through both public Python queries, including the
  controls below. Run both pinned Gym reductions on the candidate and
  document eligibility, work limits and certificate evidence.
- [ ] Step 3 **[1]** — Replay both full BenchCAD stems and the continuity
  slices with a release-mode candidate wheel. Record the pinned inputs,
  wheel and report digests, Full read-back results and per-side deltas.

## Acceptance

- Run `tools/py-test.sh tests/test_geometry.py tests/test_queries.py`
  and `ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus
  -E 'test(tight_bounds)'`. For each reduction assert the extrema of
  every contributing edge and face identified in step 1 via the
  public tight query within the model's linear tolerance, and via the
  public padded query with its entity allowances. Save the entity
  roles and independent extrema in the fixture. The critical witnesses
  are the cam's retained end cap at Y = 0 and the spacer ring's
  slot edge on the full-radius wall at Y = `sqrt(52.41² − 1.25²)`,
  ahead of the far fillet lip. Check the body union separately.
- Use checker-valid controls for equivalent periodic charts, unequal
  vertex/edge/face tolerances and a tolerated trim join. For a torus
  certificate exercise both a retained stationary extremum and one
  excluded by the trim. Force a low refinement budget to verify the
  conservative padded envelope. Check public `Model.tight_bounds`
  with an exhausted budget and a set cancellation token. Preserve the
  existing typed `BoundsUncertified` outcome at the precision limit.
- Use the programs and `expected.json` / `oracle.json` records in
  Gym `abecaa23b8fc61ddcabf0a8d40d081c1c1f07e87`, under
  `tests/fixtures/regression/`. Run with the candidate wheel installed:

  ```sh
  python -m pytest tests/test_regression.py --runxfail \
    -k 'cq-keyway-through-filleted-rim-bounds or cq-slot-into-rounded-rim-bounds'
  ```

  The cap and keyway reduction's exact box is
  `[-12, -17.28, -12] .. [12, 0, 12]`. The spacer ring's exact box is
  `[0, -52.41, -52.41] .. [1.57, 52.39509137314296, 52.41]`.
  Check all padded sides within `1e-6` of these values, the recorded
  integral measures at Gym's limits, one shell and genus one. Both
  reductions pass Full with zero violations and unchecked rows before
  and after native read-back.
- Using the same locked Gym checkout, build the candidate with
  `maturin build --release --locked` in Arris, install it in the Gym
  replay environment, and run from Gym with `slice` pointing to a
  temporary slice file and `out` and `chunks` to fresh directories:

  ```sh
  printf '%s\n' cam_001007_s20260505 spacer_ring_002522_s20260505 > "$slice"
  python -E -s tools/cq_corpus.py --corpus benchcad --slice "$slice" \
    --replay-oracle-rows tests/fixtures/c2/benchcad/oracle.jsonl.gz \
    --out-dir "$out" --work-dir "$chunks" --workers 4 --timeout 30
  ```

  Verify the source SHA-256 values from the frozen oracle rows at
  BenchCAD `code_gen` `5919f578ab09ec283603a082fab07c7639ab56eb`.
  Retain both returned bodies in the sandbox for direct padded queries
  and Full before and after native read-back. Require both builds to
  succeed, all six padded sides within `1e-6` of the frozen oracle and
  zero Full violations or unchecked rows. Compare native body digests,
  topology and non-bounds measures to the development baseline.
  Record the frozen Open CASCADE measure deltas separately.
- Repeat the [42-row C16 BenchCAD replay](../../tests/fixtures/blend/benchcad-sprocket-point-contact/README.md#pinned-42-row-replay),
  [56 transverse-bore pistons](../../tests/fixtures/query/cq-through-side-bore-cylinder-bounds/README.md#release-wheel-replay)
  and [Gym loft and BenchCAD gear controls](../../tests/fixtures/loft/benchcad-gear-loft-validation.md#tight-bounds-release-wheel-replay).
  Preserve the previous Full outcomes, accepted measures and bounds
  comparisons.

## Docs to update on completion

- ADR-0130, Data Model §Pcurves, the architecture's kernel-facade entry
  and `Model.bounds` rustdoc record the verified refinement.
- Record the consumer-visible change under `CHANGELOG.md` Unreleased.
  Update the roadmap selection, backlog finding evidence and
  `AGENTS.md` Current state. Link the durable fixture and replay report
  from the roadmap and remove active-plan links when retiring the plan.

## Open questions

- Settled. The [baseline inspection](../../tests/fixtures/regression/benchcad-rounded-rim-bounds/README.md)
  isolates the cam's negative keyway wall and inner fillet and the ring's
  far outer fillet. The ranged 3D edges already meet their padded limits.
  The public tight query certifies the plane with 11–13 steps and the
  limiting torus with 673 steps. Step 2 sets the eligibility and limit for
  the fitted quintic trims and limits any edge refinement to evidence
  from the padded boundary union.
