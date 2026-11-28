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

S5 may build a cover of a nonperiodic NURBS face with at most sixteen
control points. Intersect the rectangle of `FaceDomain::uv_box` with
the spline's domain on both axes. The trim rectangle includes the
pcurves' chord deviation. The nonperiodic surface clamps evaluation at
its domain ends, and an interior projection used by S5 lies in the
rectangle. Split the rectangle eight times along `v` and once along
`u`. Every leaf uses `Surface::bounds` on its own rectangle. This is
the hull box of the clipped control net or of the active spans. Positive
spline weights keep the surface in that hull. The inner nodes are unions
of their children's boxes. The cover keeps boundary cells and cells
across holes, so the leaf union contains the whole trimmed image.

For a pair, let `t` be the larger face tolerance. Both S5 section tests
require the candidate point to project inside both trims within `t`
of each surface. The projections can then be at most `2t` apart.
Compare boxes with one grown outward by `2t` on every axis. If all
leaf pairs are disjoint after that expansion, no such projection pair
exists. The shared edge and vertex tolerances can admit a meeting and
do not create one. For a coincident pair the interiors cannot overlap
when these bounds are disjoint.

Use the existing face boxes first. Missing bounds, periodic charts,
invalid ranges and overlapping cells at the stopping depth use the
ordinary trace and the existing post-refusal subdivision. Shared edges,
shared vertices and tangent contacts can keep boxes overlapping. The
cover has no special verdict for these cases. Only S5 uses the cover.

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

The tests compare S5 with and without covers for overlapping whole-face
boxes, unequal tolerances, gaps on both sides of the pair tolerance,
shared boundaries and a cross-through. The folded-loft, tangent-pair,
periodic-chart and loose B1 wall controls exercise the existing
predicates. The quadrature test keeps a transverse crossing exactly on
one of the search samples for both a line and a NURBS trim. The mass
query's budget test also runs on a NURBS box.

The [BenchCAD replay](../../tests/fixtures/regression/benchcad-loft-body-check.md)
compares the three Full reports, measures and provenance to the baseline.
