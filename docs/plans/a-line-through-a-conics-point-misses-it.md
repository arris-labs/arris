# Plan: a-line-through-a-conics-point-misses-it

- Started: 2026-12-20
- Size: Medium under [ADR-0143](../adr/0143-prioritize-work-by-impact-and-effort.md).
  Two focused steps enforce an existing contract in one private helper.
  Implement in session with independent review.
- Milestone: [First-curve points after swapping operands](../ROADMAP.md#first-curve-points-after-swapping-operands)
- Requested directly from the [Nightly finding](../BACKLOG.md#a-line-through-a-conics-point-misses-it).

## Goal

Return the first curve's point at the reported first parameter in either
operand order. At `cf45d0c9835b698916e909bb7dfcd25cea68bee2` both seeded
calls find the constructed crossing. With the conic first the point misses
its own evaluation by 1.77e−10 for the November circle and 6.99e−10 for
the December ellipse. Restore both results while preserving the line-first
controls and the other callers of the same swap. No measured consumer gain.

## Non-goals

Leave intersection discovery, projection, tangent classification, root
merging, model tolerances, near-parallel decisions and other dispatch
paths alone. No new public contract, representation, ADR or glossary term.

## Design deltas

[Curve–curve intersection cases](../architecture/intersections.md#curvecurve-intersection-cases)
and [curve parametrisations](../data-model/curves.md#variants-parametrisations-and-derivatives)
already specify the result. Keep the public signature
`intersect_curves(&Curve, &Curve, Tolerance, &mut Meter) -> Result<CurveIntersection, GeomError>`
and `CurveCurveHit` unchanged. All production changes stay in
`arris-geom/src/intersect_curves.rs` under the existing crate boundaries.

Pass the caller's first curve to private `swapped` at each dispatch
(conic/line, line/NURBS, conic/NURBS). Evaluate it at the old `tb` as
the new `ta`. Retain the exchanged parameters, tangent flag, sorting by
new `ta`, empty lists, coincidence, errors and meter behavior. The first
curve here is always analytic. Do not project again or introduce a cutoff.
Correct the stale explanations in the helper and in `tests/oracle.rs`
and `tests/intersect_spline_curves.rs`.

## Steps

**[1]** routine, **[2]** careful geometry within a given design,
**[3]** unproven algorithm or bound. Each step is one commit.

- [x] Step 1 **[2]** — Freeze the two minima and December circle control
  together under `tests/fixtures/regression/a-line-through-a-conics-point-misses-it/`.
  Preserve the generated frames and directions at full precision. Add an
  ignored regression in `crates/arris-geom/tests/intersect_curves.rs`
  with the desired assertions below. Run it explicitly before the fix.
  Stop after six ordered calls (60 s excluding compilation). If reconstruction
  loses the discrepancy, compare the stored axes with the generated ones
  before proceeding. Require the line-first controls to pass and isolate
  the failure to the conic-first point.
- [x] Step 2 **[2]** — Restore the first point in the shared swap, move the
  witnesses into `tests/fixtures/geom/` with their oracle record and enable
  the regression. Exercise each swapped dispatch through the public query,
  including the existing spline controls. Check the first operand explicitly
  where the spline test currently accepts either. Run acceptance and add
  the caller-visible correction under Unreleased in `CHANGELOG.md`.

## Acceptance

Use the construction in `line_through_a_conic` as the analytic oracle.
The line reaches the constructed point at 1.5. The conic angles are
5.744785767938429 for November and 0 for December, including the circle
of radius 9.962984624950415 in the same frame. Record the world points
from the frame and trigonometric formula independently of the solver.
Require one non-tangent hit in each order within `tol().linear` of that
point. Compare Euclidean distances to evaluations at the **returned**
parameters. Require the first within existing `EXACT` (1e−10) and the
second within `tol().linear` (1e−7). Preserve exchanged parameters,
canonical angles, order and deterministic repeats. The gap between the
two evaluations is symmetric and already below the model tolerance.

Replay both original chunks separately and require both to pass.
Run from the repository root with a clean property environment.

```sh
set -e
replay_conic_chunk() {
  ARRIS_PROPTEST_SEED="$1" ARRIS_PROPTEST_CASES=5000 ARRIS_PROPTEST_CHUNK="$2" \
    cargo test --locked -p arris-geom --test intersect_curves -- \
    a_line_through_a_conics_point_hits_it_there --exact
}
replay_conic_chunk 82f092903953279ea0c40b5afd8d0b2a07b20e89fb811fc07bdd1596b1ce6ccd 296
replay_conic_chunk 952a36392a498b426923405e19fb1fadf321dc0e7b9c36b3b26ddc13d4866a5d 511
cargo test --locked -p arris-geom --test intersect_curves \
  --test intersect_spline_curves --test intersect_nurbs_curves --test oracle
```

The last run includes the enabled regression, coplanar multiple hits,
tangencies, coincidence and stored Open CASCADE comparisons. Keep their
existing thresholds. Check cancellation with a stopped meter on a metered
path and compare its outcome with the baseline. Record any independent
failure separately before widening scope.

## Docs to update on completion

- Link the fixture and both passing chunks from the backlog and roadmap.
  Replace temporary plan links and update `AGENTS.md` Current state.
- Verify the Unreleased entry and that the architecture still describes
  the first-curve guarantee.

Baseline fixture run: all line-first checks pass. The conic-first gaps
are 1.77045e−10, 6.99126e−10 and 6.99125e−10 respectively. The December
circle control reproduces the ellipse gap with the same frame and radii.

### Settled during verification

The shared swap reaches four boolean corpus snapshots. All four pass on
the base and reach the dump comparison with the corrected intersection.
Refresh only the five generated dumps whose coordinates or entity order
change. The keyway pcurves round differently. The two CAD-Recode fixtures
place a vertex on the analytic curve. The frustum assigns different
handles and loop starts to the same printed geometry and incidences.
Keep each fixture’s recipe, oracle and tolerances.

## Open questions

None. The existing contract settles which point to return.
