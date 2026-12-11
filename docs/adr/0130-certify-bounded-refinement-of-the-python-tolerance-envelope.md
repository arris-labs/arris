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

Allow 64 meter steps per attempted edge, planar face, conical face or
ruled NURBS face. The gear's 196 spline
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

## Cylindrical faces and fitted rims

The fitted rims of transverse bores use periodic quintic NURBS. An edge
over a periodic quintic is eligible for the same clipped curve query and
64-step budget. A cylindrical face is eligible when its trim ranges are
finite and nonempty, it has at least one quintic NURBS pcurve, the ranges
of the quintics lie within their knot domains, and every other trim is
an isoparametric line. Eligibility is independent of the angular chart.
The tight face query bounds the stored lifted trims and their tolerated
joins. Each coordinate along a cylindrical ruling is affine, so the
coordinates at the trimmed endpoints also enclose the interior
(ADR-0093 §§2–3). Padding and conservative fallback follow the rules
above.

Allow 160 meter steps per attempted cylinder face. The direct clipped
rim queries on the Gym reduction take three steps each. The outer wall
takes 16 steps and the bore wall takes 76, including their closure
work. An exploratory replay of the 56 pinned BenchCAD pistons found
18 bore walls over 128 steps. The largest uses 148 steps in
`piston_013598_s20260505`. The cylindrical budget includes room above
that measured requirement. The regression exhausts a 64-step cylinder
budget and checks that the padded query recovers the conservative box.
The public tight query reports interruption with the same budget.

## Planar keyways and toroidal fillets

A planar trim can also be a quintic NURBS pcurve with a finite, nonempty
range within its knot domain. The plane's affine coordinates still reach
their extrema on the lifted boundary. A toroidal face uses the same
eligibility rule as a cylindrical face. At least one trim is a quintic
NURBS pcurve within its knot domain, every range is finite and nonempty,
and any other trim is an isoparametric line. Eligibility uses the stored
trim and keeps whole-period chart shifts. The existing tight query
certifies the lifted trims and their tolerated joins. It includes the
torus's stationary extrema with the winding and ambiguity rules in
ADR-0093 §3.

The planar limit remains 64 meter steps. The cam keyway wall takes 11
steps in the reduction and 13 in the full program. The torus limit is 768
steps per eligible face. The cam's two inner fillets take 665 and 673
steps. The spacer ring's far outer fillet takes 35 steps. The cam's
ranged quintic edges already fit their padded boxes, so the curve
eligibility and limits stay as above.

Both rounded-rim reductions meet the Gym `1e-6` bounds limit on all six
sides before and after native read-back. Their largest deviation from the
exact corners is within `2.011e-7`.
[Rounded-rim fixtures](../../tests/fixtures/query/benchcad-rounded-rim-bounds/README.md)

A checker-valid torus patch exercises whole-period shifts, a tolerated
trim join, an interior stationary maximum and an excluded maximum. Its
four-step budget recovers the conservative envelope.

## Closed biquadratic loft sides

A NURBS skin can also have four quadratic spans with double interior
knots in one clamped-closed direction and a single clamped quadratic
span in the open direction. Every trim is an isoparametric line with a
finite, nonempty range, and both endpoints stay within the open knot
interval. The closed direction can use a translated chart. The
certificate follows the lifted trims and their closure and includes
interior extrema (ADR-0093 §§2, 4). Pad the certified result with the
same edge, vertex and face rules. If the certificate fails and the
trim chart extends beyond the closed knot range, bound the whole
support and its padded boundary, then apply the face tolerance. The
clipped control hull alone can omit wrapped spans in this case.

The tilted Venturi side certifies in 73 steps at its explicit section
placement and 71 with the default placement. Allow 96 steps per
eligible face. The two-circle ruled control takes 12 steps through the
64-step route. The explicit body agrees with all six padded oracle
sides within `1.004e-7` live and after native read-back. The binding
control checks a closed-form interior extremum, unequal edge and
vertex tolerances, a whole-turn chart shift and the conservative box
after an eight-step budget is spent.
[Venturi fixture](../../tests/fixtures/regression/gym-tilted-circle-loft/README.md)
