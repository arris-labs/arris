# ADR-0142 — Enclose a refused plane section at a shared vertex

- Status: accepted (2026-12-12)
- Follows: [ADR-0061](0061-a-nurbs-section-is-traced-in-the-nurbs-surfaces-parameters.md),
  [ADR-0105](0105-s5-reuses-bounds-of-spline-trim-cells.md)
- Plan: `split-side-s5-contacts` step 2

## Context

The Dec 9 split-side fillet builds a plane and a walked NURBS stripe
whose trace returns `UnresolvedTurning`. The two faces have exactly one
shared vertex. The trace refusal gives no section, and their patch boxes
still overlap at the shared corner. The [saved pair and independent
calculation](../../tests/fixtures/blend/split-side-s5-contacts/README.md#contact-bounds)
account for all the zero-set candidates. They lie outside the planar
trim or within the shared vertex's own tolerance.

## Decision

Use an enclosure after `UnresolvedTurning` for S5 only. Require a plane
with one four-line trim and a clamped, nonperiodic, open tensor NURBS
of degree up to three in either direction. The two faces must share
exactly one vertex and no edge. Any other shared topology leaves the
pair to the ordinary path, so no extension of a shared edge can
authorize a meeting. B1, boolean contacts, and traces that return
sections continue through their existing predicates.

Use the exact spanning axes of the stored plane. If they are `X, Y`
and `N = X × Y`, then `(P − O) · N` vanishes on the plane.
The dot products with `Y × N` and `N × X` give its two
chart coordinates scaled by `N · N`. For each oriented trim line,
take the minimum of zero and the lower signed side bounds of every
pcurve endpoint and checker polygon point, then scale it by that
same factor. Each halfspace contains every line segment, endpoint gap
and point in the polygon's interior, by convexity. A plane with holes
uses the ordinary path. Cover the whole bounded NURBS support, so
the proof retains every point of the stripe trim regardless of its
curves or holes.

On each nonzero knot span, use the B-spline blossom at its two exact
end knots to extract its Bernstein coefficients. In each tensor
direction, coefficient `j` uses the left knot `p − j` times and the
right knot `j` times in the de Boor recursion. Carry the weight
and the products of the weight with the plane equation, four
trim inequalities and three coordinates relative to the shared
vertex. Each quantity is affine before weighting. Round each
operation outward, from stored poles and knots through extraction,
midpoint de Casteljau subdivision, weight division, and the distance
test. A positive lower bound on each homogeneous weight puts each
rational quantity in the hull of its dehomogenized coefficients.

Discharge a cell if its plane equation excludes zero, a trim
inequality is strictly outside, or the upper squared distance from
the shared vertex is at most the lower square of its tolerance. The
first two tests cover the exact intersection and its trim. The last
uses the vertex's tolerance independently of the face tolerances.
Subdivide the other cells at one half, alternating chart axes.
Stop after 256 initial spans, 4096 visited cells, or 64 halvings on
one path. A nonfinite bound, loss of a positive weight bound, or an
unresolved cell preserves uncertainty. S5 accepts the proof only
when every cell is discharged.

## Consequences

The [Dec 9 replay](../../tests/fixtures/blend/split-side-s5-contacts/README.md)
keeps the radius and walked stripes, and validates live and after
native read-back. The controls put a crossing beside a shared
vertex, then move only the plane trim to exclude that branch.
An independent shared-isocurve case keeps its S5 violation.
The checker can still report an undecided pair on curved planar
trims, shared edges, or candidate cells beyond its work limits.

## Alternatives considered

- Repair the trace for this turning fault. That would change the
  section solver used by booleans. A full bounded enclosure can
  settle the checker question with the stored geometry.
- Admit the pair from a nearby vertex and a sampled trace fragment.
  Neither excludes an additional component or an interior crossing.

## Amendment (2026-12-12, retirement review)

The bounded spline support must include the stripe trim where it
overhangs the active knot domain. An open surface evaluates its end
spans there. The saved end pcurve `e151` goes above the final knot,
even though both its ends are within `3.3e-13` of that knot.

Grow the knot rectangle to enclose all trim loops, including holes.
Use outward bounds of the line pcurve endpoints, the positive-weight
pole hulls of NURBS pcurves whose edge ranges lie in their knot domains,
and every checker polygon vertex. The rectangle contains the loop
interiors and the straight gaps between ends. Unsupported pcurves,
unbounded ranges or missing polygons leave the enclosure undecided.

For each widened end span, evaluate the same blossom over the widened
interval using its new end arguments. The knot denominators and active
poles stay those of the original span. Allow the de Boor ratios to
leave `[0, 1]` in this extraction and require a positive interval
weight bound on each resulting Bernstein coefficient before using
its rational hull.
