# ADR-0130 — Certify bounded refinement of the Python tolerance envelope

- Status: accepted (2026-12-05)
- Follows: ADR-0093 §§2–4
- Reference trees read: none.

## Context

The three-section BenchCAD helical gear has exact drawing-order extents
`[-18, -28.42, -17.854] .. [18, 0, 17.854]`. Its edge and surface
control hulls reach ±27.501 in X and ±27.061 in Z. The conservative
Python box includes those poles, although they are outside the loft.

## Decision

Python's `Model.bounds` selects refinement from stored geometry. An edge
over one quadratic NURBS span uses `Curve::tight_bounds_with` over the
edge range, with half the model's default linear tolerance as the
enclosure allowance. Subdivision encloses the evaluated endpoints and
interior extrema with clipped hulls. Each vertex box includes the
vertex's tolerance. The curve box includes the edge tolerance before
joining the vertex boxes.

A bounded NURBS face with isoparametric line trims inside its knot
domain is eligible if a direction has one open linear span. Positive
rational weights preserve straight rulings. The three-section gear has
quadratic spans in both directions. Its section direction is degree
elevated to rounding. Also try faces with an open, clamped, single
quadratic span when the weights along each row in that direction are
equal and its middle point is within the model's default linear
tolerance of the endpoint midpoint on each axis. This test selects
candidates. The tight face query certifies the original geometry,
including lifted pcurves, their tolerated joins and any interior
extrema. Its trim and interior allowances follow ADR-0093.

Pad the union of the tight face box and its padded boundary boxes by
the face tolerance. Shell and body boxes union their members, including
free edges and vertices. Query eligibility and padding use the same
stored data after native read-back.

Allow 64 meter steps per attempted edge or face. The gear's 196 spline
sides complete with 13–14 steps each. The clipped quadratic rail control
exercises a zero-step budget and recovers the conservative box. The
conservative envelope also supplies the result when a candidate is
ineligible or the query reaches its precision limit. Unresolved
references still report the missing entity. The checker and boolean
culling continue to use `FaceDomain::bounds`.

## Evidence

The padded gear box extends the exact box by approximately 2 × 10⁻⁷ on
each side both before and after native read-back. The native body digest
matches the saved reference and both Full reports have zero violations
and unchecked rows. The median padded bounds time over 25 queries in an
installed release wheel is 6.04 ms before read-back and 6.07 ms after,
compared with 2.48 ms and 2.54 ms in the saved `b86b69ba` wheel.

The clipped quadratic rail with X(t) = 10t − 8t² reaches X = 25/8 at
t = 5/8. Its test checks that the refined box encloses the exact curve
with the edge padding and both unequal vertex paddings.

## Planar and conical faces

The same bounded face refinement applies when a planar face has bounded
line, circular or elliptic trims, or when a conical face has bounded
isoparametric line trims. Smooth lofts between rotated polygon frames can
store the planar cap trims as quadratic NURBS. Include a bounded range
inside an open, clamped, single quadratic span with equal weights when its
middle control is within the model's default linear tolerance of the
endpoint midpoint on each plane axis. The tight query certifies the stored
trim. Each world coordinate on a plane is affine, so its extrema occur on
the lifted boundary. A conical ruling is a line segment between its lifted
trim endpoints. The tight query includes the trims and their tolerated
joins, with period shifts in the cone chart. Padding and fallback follow
the rules above.
