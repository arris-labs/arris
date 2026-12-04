# Plan for tight loft bounds

- Started 2026-12-05
- Consumer follow-up after C16 ([roadmap](../ROADMAP.md#loft-bounds))
- Idea: `docs/ideas/loft-tight-bounds.md` (absorbed)

## Goal

Python's `Model.bounds` reports the trimmed world extents of the three
Gym lofts and the three-section BenchCAD helical gear with the existing
per-entity tolerance padding. The same extents reach the Gym body worker
after native read-back. The lofts retain their geometry, Full verdicts,
provenance and mass properties.

## Non-goals

- Section correspondence, interpolation, loft guards and gear volume fidelity.
- Arbitrary curved trims, bore and notch bounds, and a general Gym migration
  to the unpadded query.

## Design deltas

- [ADR-0093 §§2–4](../adr/0093-a-tight-box-is-outer-within-the-linear-tolerance.md)
  supplies the certificates. On the saved `b86b69ba` wheel, its unpadded query
  already matches all four references before and after native read-back.
  The overestimates come from the UV rectangle of a cap, independent angular
  and axial ranges on a tilted cone, and spline trim and edge control hulls.
- In `arris-py`, select refinement from stored geometry so the same path
  handles a newly made or imported body. Cover bounded planar caps with
  line, conic or nearly degree-elevated line trims, conical faces with
  isoparametric trims, and trimmed NURBS sides with isoparametric trims
  within the knot domain and a single open span through the rulings. See
  the settled eligibility below.
  An affine planar coordinate,
  a cone ruling and a straight NURBS ruling take their extremes on the
  lifted boundary. Include the lifted trims and tolerated joins, as well
  as the vertex points and 3D edge curves. Across the rulings of the
  three-section gear, test all rail endpoints and interior extrema.
- Reuse the tight curve and face query with bounded work. A clipped
  single-span quadratic rail needs refinement in the edge query as well
  as on the face. Keep each vertex's padding, grow each curve by its
  edge tolerance, and grow the union of those boxes and the lifted face
  box by the face tolerance. Form shell and body unions as today, including
  free edges and vertices. Use the existing envelope where certification
  is inapplicable or its work or precision limit is reached. Preserve
  missing-entity errors and empty or unbounded results.
- `Model.bounds(entity)` retains its signature and tolerance-envelope
  contract. `Model.tight_bounds(entity, *, cancel=None, budget=None)` and
  the Rust query retain their contracts. The binding already depends on the
  facade. Cite the new ADR in [Data Model §Pcurves](../DATA-MODEL.md#pcurves-curve2)
  and document the refinement and fallback in the Python query docstring.
  Checker and boolean culling use `FaceDomain::bounds`. Each behavior
  commit updates its documentation and Unreleased changelog entry.

## Steps

**[1]** routine, with a specified design and mechanical checks.
**[2]** careful, with a geometric or numeric case to get right.
**[3]** unproven, with robustness or a bound to establish. Grades are
execution tiers ([tiers](../../.agents/tiers.md)).

- [x] Step 1 **[3]** — Reproduce the three-section gear on the current
  wheel. Refine the spline side and quadratic rail boxes through
  `Model.bounds`. Use the saved gear reference and a clipped quadratic
  rail with poles `(0,0,0), (5,0,1), (2,0,2)` over `[1/4, 3/4]` as the
  first tests. Its X maximum is 25/8 at `t = 5/8`.
  Compare work and results against the current conservative path and
  record the ADR's eligibility, padding and stopping rules.
- [x] Step 2 **[2]** — Bound the planar caps, tilted cone and bilinear
  sides through the same query. Add the three pinned Gym reductions to
  the binding regression tests. Exercise the certificate controls below
  using Rust binding tests for constructed topology and forced fallback.
- [x] Step 3 **[2]** — Replay the pinned Gym programs and three BenchCAD
  prefixes on an installed release wheel. Record the wheel and source
  hashes, worker outcomes, bounds deltas and Full reports in the loft
  fixture notes.

## Acceptance

- Run `tools/py-test.sh -q tests/test_geometry.py tests/test_queries.py`.
  Assert enclosing, padded boxes for vertex, edge, face, shell and body,
  before and after native read-back. Use Full-valid controls with
  unequal edge, vertex and face tolerances and a lifted trim displaced
  within its edge tolerance. Exercise a cone with an equivalent chart
  shifted by a full period, a rational ruled patch with positive unequal
  weights, and an ineligible or uncertified trim. Force the internal
  work or precision limit and verify conservative fallback. Run the
  existing public `tight_bounds` interruption tests for cancellation and
  zero budget.
- From the Gym checkout at `ba2c8496c328b3d7ca205958bc486b1a50a43346`,
  install the candidate wheel in the test environment and run
  `python -m pytest tests/test_regression.py -k 'cq-loft and bounds' --runxfail`.
  Compare all six coordinates with the closed forms
  in the saved `expected.json` files at Gym's existing tolerances. The
  identifying sides are triangle X min −1, tilted cone Y max
  1.9822429838754991 and twisted polygon X min −9.396926207859085.
  Verify Full with zero violations and zero unchecked rows before and
  after native read-back. Compare the other measures with the saved
  expectations.
- Run `cargo test --release -p arris --test corpus loft_benchcad_` and
  `cargo test --release -p arris --test corpus tight_bounds_loft_`.
  Follow [gear replay](../../tests/fixtures/loft/benchcad-gear-loft-validation.md#replay)
  for five fresh workers per prefix at 30 s and 512 MiB. Check the
  three-section box against `[-18, -28.42, -17.854] .. [18, 0, 17.854]`
  with outward padding and at most `1e-6` absolute error per side. The two
  other gear boxes agree with their saved references at the same limit.
  Require the recorded native digests, Full reports, face kinds, provenance
  and non-bounds measures for all three prefixes.

## Docs to update on completion

- [Architecture §How a consumer's kernel facade maps on](../ARCHITECTURE.md#how-a-consumers-kernel-facade-maps-on)
  and Data Model §Pcurves describe the padded query alongside the tight one.
- Record the final replay under [Roadmap §Loft bounds](../ROADMAP.md#loft-bounds),
  close the gear bounds item in the backlog, and update the AGENTS.md
  current state. The geometry terms already appear in the glossary.

## Open questions

- *Settled:* Use 64 meter steps per attempted edge or face. The gear's
  spline sides take 13–14 steps each. Its stored rulings are
  degree-elevated quadratics to linear tolerance. Include these as
  candidates and use the full tight face query to certify their true
  geometry, including interior extrema. [ADR-0130](../adr/0130-certify-bounded-refinement-of-the-python-tolerance-envelope.md)
  records the eligibility, padding, and stopping rules.
- *Settled:* Rotate the upper profile's frame in the twisted Gym
  reduction. Its planar caps store clamped single-span quadratic pcurves
  with equal weights and midpoint controls within the model's default
  linear tolerance on the plane axes. Include these candidates and certify
  the stored trim with the same tight query and 64-step budget (ADR-0130).
