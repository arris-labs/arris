# ADR-0105 — S5 reuses bounds of spline trim cells

- Status: accepted (2026-11-29)
- Follows: ADR-0029, the transactional Full check of imported bodies
- Follows: ADR-0061 and ADR-0068, the NURBS section tracers

## Context

The BenchCAD first-loft prefixes have up to 196 NURBS side faces. Their
whole-face boxes overlap across many pairs because a narrow side can
travel far between sections. The worker checks the imported body at Full
twice and measures it. The three-section gear spent about 31 s per S5
pass tracing sections and 28 s measuring the body. Its trim rails lie
along grid lines that the quadrature sampled as if they crossed them.

## Decision

S5 may build a cover for a nonperiodic unit-weight Bézier surface of
degree one or two in each direction, clamped on the unit square. The
two-section BenchCAD lofts have degree `[2, 1]` side surfaces and the
three-section loft has degree `[2, 2]` sides. S5 uses the existing
face boxes first and then tests the cover when both faces have one.
A missing box or cover and overlap at the stopping depth leave the
pair to the ordinary trace and its post-refusal subdivision. B1 and
the boolean's inherited contact search use their usual pair predicates.

Split the unit square eight times along `v` and once along `u` using
exact dyadic parameter endpoints. Keep every cell intersecting
`FaceDomain::uv_box`, which includes the pcurves' chord deviation.
An S5 witness on these surfaces projects to the unit domain and must
wind inside the nonperiodic trim polygon to count. Retaining every
intersecting closed cell also covers trim boundaries and holes.
Split the control net by de Casteljau at each midpoint. Each new pole
is a midpoint with both operations rounded out, so each interval
contains its exact pole. The convex hull property then encloses the
exact surface over each retained cell. Inner nodes take the union of
their children's boxes.

An S5 test uses the rounded projection point. A plain clipped control
hull need not enclose it. Let `ε` be `f64::EPSILON` and `M` the maximum
absolute input coordinate, with a floor of 1. Require finite coordinates
and `M ≤ sqrt(f64::MAX)/8` for headroom in coordinate differences
and their squared norm. On a unit-domain span the recurrence for
each basis axis uses `x` and the rounded complement `1−x`.
Their rounded sum is exactly 1. The exact complement is rounded by
at most `ε/4` in absolute value. In degree at most two, the resulting
Bernstein coefficients are in `[0, 1]` and each differs from the exact
coefficient by at most `2ε`. For a row with entries bounded by `B ≥ 1`,
the error from at most three such coefficients, three products and
three partial sums is bounded by `16εB`. The first tensor pass then
has magnitude at most `2B`, so the error after the second pass is at
most `48εB`, including propagation of the first pass through the exact
basis. Apply this with `B = M` to each numerator and `B = 1` to the
denominator, whose exact value is 1. The final division puts the
coordinate error below `256εM`, including underflow in the bounded sums.
Expand each leaf outward by that amount.

For a pair, let `t` be the larger face tolerance. Both S5 section tests
require the candidate to project inside both trims with measured distance
at most `t` to each projection. Tolerances below `sqrt(f64::MIN_POSITIVE)`
use the ordinary path so a component of magnitude greater than `t`
has a normal square. For the remaining tolerances, rounded subtraction,
squaring and square root imply a per-coordinate gap of at most
`t(1 + 8ε)` to each projection. The norm sums nonnegative terms and
is at least the square root of each rounded square. Grow one cell
outward by twice that bound on every axis. If all leaf pairs are
disjoint after expansion, the pair cannot supply an S5 witness.
Shared edge and vertex tolerances can excuse a meeting during tracing.

Keep the section solver's coefficient order, split values and work
meter. Reuse scratch space across the fibres of a tensor Bernstein
split, and read first-difference ranges directly from neighbouring
coefficients when an isolation uses only the range of a derivative.

An axis-aligned line pcurve is constant in one coordinate. A NURBS
pcurve is also constant in any coordinate shared exactly by all its
control points because its rational basis is a partition of unity. The
quadrature omits searches for crossings of grid lines in those
coordinates. The piece's own breaks, transverse grid crossings and
Gauss order still set its quadrature panels.

## Evidence

A translated constant-height polynomial patch checks the exact height
from partition of unity and the rounded evaluator against each leaf.
The review's rational bicubic had a constant exact height of
`100000000000.3`. At one sample, its plain clipped box missed the
rounded height by four ulps, exceeding the original separation margin
at the default tolerance. Rational patches use the ordinary path.

The pair tests compare S5 with and without covers for overlapping
whole-face boxes, unequal tolerances, gaps on both sides of the
two-tolerance cutoff, shared edge and vertex ids and a cross-through.
A periodic spline crossed in two equivalent charts exercises the
ordinary tracer in both charts. The folded loft, tangent pair and
loose B1 wall also retain their controls. The quadrature tests cover a crossing
exactly on a search sample and a transverse crossing between samples
for both line and NURBS trims along a grid line. The mass query's budget test also runs on a NURBS box.

The [BenchCAD replay](../../tests/fixtures/loft/benchcad-gear-loft-validation.md)
compares the three Full reports, measures and provenance to the baseline.

## Amendment — retain panels on nonzero Green integrals

Retirement review found that dropping panels along an exactly constant
coordinate could under-resolve the boundary integrand. A bilinear NURBS
with u-major weights `[1, 100, 1, 100]` maps the unit square onto itself
by `P(u, v) = (u, 100v / (1 + 99v), 0)`. Its area is exactly one. A
single panel gives 0.9746586252915901. Uniform weights also require
resolution for nonlinear patches. The polynomial strip
`P(u, v) = (u, v, 30(v − 1/2)²)` has area density
`√(1 + (60(v − 1/2))²)`. Its two degree-based panels leave an area error
of about `7.87e-7` against the closed form
`√901 / 2 + asinh(30) / 60`.

Retain the previous panels on every contributing piece, including the
break at each crossing sample that lies on a grid line. Evaluate each
crossing sample once. Skip only pieces whose Green term vanishes
identically. If `v` is constant, `dv = 0`. If `u` equals the fixed
inner origin `u₀` throughout the piece, the inner strip has width zero.
Test line direction components and spline control point coordinates
exactly. The rational basis is a partition of unity for any allowed
weights. This supersedes the grid-crossing shortcut above.

Public measurement tests build both pieces as sheets with exact
isoparametric edges. The rational square passes Full and its area,
centroid and inertia match the closed forms through face and body
queries. The polynomial strip checks area through the body query.
Open CASCADE 8.0.1.0 also validates both faces and measures their areas
as 1.0000000000000004 and 15.076574723542477 with adaptive surface
integration. Its square centroid is `(1/2, 1/2, 0)` and its centroidal
tensor is `diag(1/12, 1/12, 1/6)` to rounding.
