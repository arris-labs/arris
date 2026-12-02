# Plan for uniform body scale

- Started 2026-12-02.
- Consumer milestone beside C15. [Roadmap](../ROADMAP.md#uniform-body-scale-selection-2026-12-02)
- Idea: `docs/ideas/arris-gym-uniform-body-scale.md` (absorbed).
  [Gym decision](https://github.com/arris-labs/arris-gym/blob/5cd081cde46d17b02f6aeae52300ffb9f9bdb9c8/docs/ideas/solid-scale.md#decision)
- Cross-architecture CI ref `plan/arris-gym-uniform-body-scale`.

## Goal

Rust and Python callers can copy a solid body by mapping each world point
`p` to `s × p` for one positive finite factor. The copy preserves analytic
curves and surfaces, trims, shells, lumps, cavities and orientation. It
carries one-to-one Modified provenance and can be checked, measured, moved
and used in booleans alongside the source. Unrepresentable requests return
typed errors with the model intact, including its next ids.

## Non-goals

Nonuniform or orientation-reversing scale, arbitrary scale centers, sheet,
wire and general bodies, Gym's CadQuery forms, wheel pin and frozen replay,
and the C15 shared checkpoint.

## Design deltas

- Architecture §Operations and §How a consumer’s kernel facade maps on. Add
  `arris::ops::scale_body(m: &mut Model, body: Body, factor: f64,
  control: &Control<'_>) -> Result<(Body, Provenance), OpError>` in
  `arris-ops`, re-exported by the facade. Bind
  `Model.scale_body(self, body: Body, factor: float, *, cancel: Cancel | None = None,
  budget: int | None = None) -> tuple[Body, Provenance]` in `arris-py`.
  Factor 1 still copies. The existing isometry and point-scale APIs keep
  their meaning.
- Data Model §Curves, §Surfaces, §Pcurves and §Euler operators. Multiply
  points, frame origins, radii and 3D NURBS control points by `s`. Keep axes,
  angles, knots and weights. For evaluation at the image of a parameter,
  multiply line edge ranges by `s`; keep other edge ranges, including pole
  edges. Map plane charts by `(su, sv)`, cylinder, elliptic cylinder and
  cone by `(u, sv)`, and sphere, torus and NURBS by identity.
- A coedge's new pcurve at `t'` must be the chart image of its old pcurve at
  `t`, where `t' = s × t` for a 3D line and `t' = t` otherwise. Keep seam
  offsets and singular endpoints by mapping each use, including both uses
  of seams. Remap NURBS control points and, for a line edge, its pcurve
  knots. Keep analytic pcurves where the mapped basis still represents the
  same parameter. Use an exact degree-one spline when a pcurve line's
  image would run at a different speed. For an oblique conic in a mixed
  chart whose mapped axes are no longer orthogonal, use a bounded,
  metered same-parameter `fit_curve2` over the mapped old pcurve, with
  interpolation at both ends and deviation measured in 3D.
- Share the assembly and provenance path in `transform.rs`. Use
  `Assembly::of_body` with `KeepGeometry`, then remap its new specs
  fallibly, using `BodyIndex` for source ids and edge ranges. Share
  the transactional finish with rigid copies and retain their existing
  policies. Geometry mapping stays in private `arris-ops` code over
  existing lower-crate APIs. Keep a stable visitation order and retain
  sharing when both the chart map and edge parameter map agree.
- Data Model §Tolerances. Record the scale law and exception to
  monotonic tolerance growth in a new ADR. On each face, edge and
  vertex, scale the source tolerance, floor it at `min_tolerance`,
  and cover rounding at the image's geometry scale. Add any measured
  pcurve-fit allowance to its edge and propagate it to the incident
  vertices. Preserve `vertex ≥ edge ≥ face` and check new tolerances
  against `max_tolerance`. Factor 1 copies the original tolerances
  subject to the cap.
- Use `Degenerate` with `InputReason::{NonFinite, NotPositive, NotSolid}`
  for invalid operands and `OpError::Tolerance` for a finite required
  tolerance above the cap. Add `InputReason::UnrepresentableScale` for
  image overflow, collapsed features and trims that cannot meet the
  precision, naming source entities. Python maps this to its existing
  `OpDegenerateError` with the stable reason string. The public Rust
  enum addition gets a Breaking entry. Preflight finite data and
  collapsed ranges or features; run the Fast output check before
  committing in every build profile. Report source ids for precision
  refusals. Poll during the remap and the fit.

## Steps

**[1]** routine with mechanical checks. **[2]** careful within an established
design. **[3]** unproven algorithm or bound. Grades select execution tiers in
`.agents/tiers.md`.

- [x] Step 1 **[3]** Start with the oblique cylinder section, cone apex
  and placed box. Add the `scale_body` fixture recipe and
  `gp_Trsf::SetScale` oracle in `crates/arris-debug` and `tools/oracle`.
  Pin the oracle values before choosing fit or rounding thresholds.
  Land the Rust operation and ADR with Full and the oracle self-test
  passing. Test stop by poll and budget through the facade, invalid
  factors, non-solid bodies, overflow, range collapse and tolerance-cap
  rollback, comparing model bytes and next ids.
- [x] Step 2 **[2]** Prove closure with the through bore, cavity, disjoint
  lumps, scaled boolean tool and a NURBS solid. Include a lobed knob
  with a bore using the chained-cylinder fixture as a starting point.
  Add oracle records, check shell order and provenance, and test Full
  after native read-back. Exercise translate-then-scale, tight bounds and rigid motion
  after scale while keeping both bodies live. Add property tests for
  unequal measured gaps, periodic chart translates, rational knots and
  weights, and factor 1.
- [x] Step 3 **[1]** Bind `Model.scale_body` with its stub and example.
  Test measures and placement through the wheel, foreign handles, typed
  refusals, cancellation, budget and source reuse. Add a committed
  body-byte and provenance digest to the determinism corpus and verify
  it locally.
- [x] Step 4 **[1] [CI]** Dispatch `wheels.yml` on the verified
  `plan/arris-gym-uniform-body-scale` ref once authorized. Record the
  candidate SHA, arm64 digest check and x86-64/arm64 wheel test results
  with artifact links for Gym's pin plan. Use
  `gh workflow run wheels.yml --ref plan/arris-gym-uniform-body-scale`.

## Wheel candidate for Gym

The candidate is `e3ff92f279bd19ae6eac8e037304ef87c75171b3`.
[Wheels run](https://github.com/arris-labs/arris/actions/runs/46846043648)

- Linux arm64 passed both determinism tests, including the committed
  `scale-oblique-cylinder` body and provenance digests.
  [Determinism job](https://github.com/arris-labs/arris/actions/runs/46846043648/job/143338471547)
- Linux x86-64 passed all 890 pytest tests against the installed manylinux2014
  `arris-0.13.0.dev0` wheel.
  [Wheel test job](https://github.com/arris-labs/arris/actions/runs/46846043648/job/143338471771) ·
  [Wheel artifact](https://github.com/arris-labs/arris/actions/runs/46846043648/artifacts/15589650198)
- Linux arm64 passed all 890 pytest tests against the installed manylinux2014
  `arris-0.13.0.dev0` wheel.
  [Wheel test job](https://github.com/arris-labs/arris/actions/runs/46846043648/job/143338472200) ·
  [Wheel artifact](https://github.com/arris-labs/arris/actions/runs/46846043648/artifacts/15587024634)

## Acceptance

- `cargo nextest run -p arris --test corpus -E 'test(/^transform_scale_/)'`.
  Run `cargo test -p arris --test corpus_lint` and
  `uv run --project tools/oracle tools/oracle/selftest.py tests/fixtures/transform/scale-*`.
  Check the placed `2 × 4 × 6` box centered at
  `(5,-3,2)` at scale 2 for bounds `(8,-10,-2)` to `(12,-2,10)`,
  centroid `(10,-6,4)`, area 352 and volume 384. For the radius-2
  cylinder with radius-1 bore and height 3, scale ½ gives area `6π`
  and volume `9π/8`. A sealed cavity retains both shells. Two disjoint
  unit cubes at scale 2 give volume 16 in two lumps. A scaled
  radius-1 through tool leaves volume `256 − 4π` in `8 × 8 × 4` stock.
- `ARRIS_PROPTEST_CASES=256 cargo nextest run -p arris-ops --test scale_body`
  and `cargo nextest run -p arris --test corpus -E 'test(/^transform_/)'`
  for the existing motion controls. Compare measures against the power
  laws and pcurve images against the scaled source within the fixture's
  recorded model precision.
- `tools/py-test.sh` and `cargo test -p arris --test determinism`.
  The committed digest agrees on Linux x86-64 and Linux arm64.
  [Determinism policy](../adr/0064-transcendentals-go-through-one-pure-rust-libm.md)

## Docs to update on completion

- Architecture §Operations and §How a consumer’s kernel facade maps on,
  Data Model §Curves, §Surfaces, §Pcurves, §Euler operators and §Tolerances,
  the ADR index and the fixture recipe reference. Document both public
  entry points as they land.
- Update Unreleased with the capability and enum addition. Record results
  in the C15 side-plan entry and AGENTS.md current state.

## Open questions

- Settled in [ADR-0119](../adr/0119-uniform-body-scale.md). The placed box,
  oblique cylinder section and cone apex pass Full at the recorded
  model precision with `RELATIVE_ROUNDING` at the image geometry scale.
  The conic fit uses the existing degree and span cap, a target of
  `SECTION_FIT_FRACTION` of the smallest image edge tolerance, and a
  measured 3D allowance. The oblique cylinder section already carries a
  spline on its wall. A separate mixed-chart oblique conic test exercises
  the fit and its budget.
