# Plan — Tight bounds after a transverse bore

- Started: 2026-12-05
- Milestone: beside the cycles, [roadmap selection](../ROADMAP.md#transverse-bore-bounds)
- Idea: [benchcad-through-cut-body-check-and-blends](../ideas/benchcad-through-cut-body-check-and-blends.md) (transverse bore bounds absorbed)

## Goal

The Python tolerance envelope used by Gym's body worker encloses the
cross-drilled piston geometry with its entity tolerances. The Gym
reduction and all 56 pinned BenchCAD pistons meet the existing bounds
comparison on all six coordinates after native read-back.

## Non-goals

Sprocket body-worker timeouts, overlapping rim chamfers, bounds on rounded
rims and cuts tangent to chamfer rims remain in the idea. Consumer verdict
changes for non-bounds disagreements and the historical clevis-pin and
shaft-collar rescore remain separate work.

## Design deltas

- Extend ADR-0130's bounded refinement in
  `crates/arris-py/src/geometry/bounds.rs` to the stored cylindrical faces
  and fitted rim curves that produce the piston overhangs. Reuse
  `Curve::tight_bounds_with` for the clipped 3D rim and ADR-0093 §§2–3
  for the cylindrical face, including lifted pcurves. Use stored
  geometry to select candidates across native read-back. The query
  must certify each original edge and face, including their ranges.
- Join vertex boxes grown by vertex tolerance with curve boxes grown by
  edge tolerance. Grow the union of each certified face and its padded
  boundary by face tolerance. Form the body union from those boxes,
  including any free entities. Use the conservative envelope for a
  candidate that cannot be certified within the measured work limit.
- Extend ADR-0130 in the fixing commit with the eligibility rule, per
  entity work limit, and evidence for the limit. The current 64-step
  budget covers both fitted edges and the outer wall of the Gym
  reduction, while the bore wall takes 76 steps through the public
  tight query. Keep existing controls for eligible loft, planar and
  conical faces.
- The change belongs to `arris-py` above the facade. The Rust
  `ops::query::tight_bounds(&Model, EntityId, &Control) ->
  Result<Option<Aabb>, OpError>` and Python `Model.tight_bounds` supply
  the existing contract. `Model.bounds(entity)` keeps its signature
  and tolerance-envelope contract. Checker and boolean culling keep
  their `FaceDomain` bounds.

## Steps

Complexity grades also set the tier. **[1]** routine with mechanical
checks. **[2]** careful geometric or numerical work within the design.
**[3]** a robustness or bounding argument to establish.

- [x] Step 1 **[2]** — Pin the revolved-cylinder Gym reduction, its
  topology, oracle and source integral. Record edge, face and body
  boxes before and after native read-back. Add the expected padded
  bounds as a failing regression and measure which stored faces and
  curves need refinement and how much work their certificates take.
  [Reduction and baseline](../../tests/fixtures/query/cq-through-side-bore-cylinder-bounds/README.md)
- [x] Step 2 **[2]** — Certify and pad the selected rims and cylindrical
  faces. Move the regression into the passing query corpus. Exercise
  both public bounds queries on the reduction, equivalent periodic
  charts, and a checker-valid unequal-tolerance control. Verify budget
  exhaustion recovers the conservative envelope and the public tight
  query reports interruption. Run `piston_000251_s20260505` through the
  pinned Gym body worker in this commit and record ADR-0130's extension.
- [x] Step 3 **[1]** — Build the release-mode candidate wheel and record
  the 56-row replay, the Gym reduction and C16 continuity against their
  pinned references and existing limits.

## Acceptance

- Pin the Gym reduction and frozen fidelity and oracle tables at Gym
  `1d577e97620336a122099bce4d01f66d7b4abe82`. Select the 56 entries by
  verdict evidence path
  `tests/fixtures/regression/cq-through-side-bore-cylinder-bounds`.
  Use the locked Gym runner `fe5a8446823e3e9d144b012dd5b1fc7a4d59708e`
  and BenchCAD `code_gen` `5919f578ab09ec283603a082fab07c7639ab56eb`.
  Run `tools/cq_corpus.py --corpus benchcad --slice "$slice"
  --replay-oracle-rows "$oracle" --out-dir "$out" --work-dir "$chunks"
  --workers 4 --timeout 30` from the Gym checkout with the candidate
  wheel. Check all 56 source hashes and frozen oracle statuses. Require
  56 successful worker results, all six padded sides within `1e-6` of
  the oracle bounds, and Full after native read-back with zero
  violations or unchecked rows. Compare non-bounds measures and native
  body digests against the development baseline. Keep the frozen
  Open CASCADE measure differences visible in the report.
- Run `tools/py-test.sh tests/test_queries.py` and
  `ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus
  -E 'test(tight_bounds)'`. The reduction has an outer wall box
  `[-6, 0, -6] .. [6, 12, 6]` and a bore wall box
  `[-2, 3, -6] .. [2, 7, 6]`. The two rims have X in `[-2, 2]`,
  Y in `[3, 7]`, and Z in `[sqrt(32), 6]` or `[-6, -sqrt(32)]`.
  Assert each via `Model.tight_bounds` within the model's linear
  tolerance and via `Model.bounds` with the applicable padding.
  Assert the body union separately against
  `[-6, 0, -6] .. [6, 12, 6]`. Run before and after native read-back.
  The closed form has volume `1208.4961250948534`, area
  `799.6028445265863`, centroid `[0, 6.123022240757512, 0]`, one
  shell and genus one. With the candidate wheel installed in Gym, run
  `python -m pytest tests/test_regression.py -k cq-through-side-bore-cylinder-bounds --runxfail`.
  Use the Gym measure limits and retain its OCCT record.
- Reuse the [42-row C16 BenchCAD replay](../../tests/fixtures/blend/benchcad-sprocket-point-contact/README.md#pinned-42-row-replay)
  and the [loft bounds controls](../../tests/fixtures/loft/benchcad-gear-loft-validation.md#tight-bounds-release-wheel-replay).
  Preserve C16's accepted measures and Full outcomes and the loft
  controls' padded extents. Record the candidate wheel and replay
  digests.

## Docs to update on completion

- ADR-0130 and `docs/DATA-MODEL.md` under the curve and surface boxes
  discussion record the new eligibility and certification evidence.
  Update the `Model.bounds` rustdoc and `ARCHITECTURE.md` kernel-facade
  entry alongside the behavior.
- `CHANGELOG.md` under Unreleased describes the tighter padded query.
- `docs/ROADMAP.md`, `docs/BACKLOG.md` §Findings and `AGENTS.md`
  record the replay outcome and current state.

## Open questions

- Settled in step 2. Refine periodic quintic edges and cylinders with
  bounded quintic pcurves and isoparametric lines. Keep the 64-step limit
  for edges and the previously eligible faces. Cylinders receive 160
  steps. The Gym bore needs 76 and the largest measured BenchCAD bore
  needs 148. At 128 steps, 18 walls recovered their conservative
  envelopes and left hull overhangs.
