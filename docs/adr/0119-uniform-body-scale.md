# ADR-0119 — Uniform body scale preserves supports and maps tolerances in world units

- Status: accepted (2026-12-02)
- Uses [ADR-0030](0030-cancellation.md) and [ADR-0031](0031-mirror.md)

## Context

A consumer needs an independent solid at the same world placement
multiplied by a positive factor. An isometry preserves distances, so its
parameter and tolerance rules do not describe the scaled copy.

## Decision

Multiply every world point by the factor `s`. Keep analytic support
kinds, directions and angles. Scale the frame origins, radii and 3D
NURBS control points and retain the NURBS knots and weights. Only a
3D line's edge range scales, because its parameter is arc length.
Degenerate edges retain their ranges and the singular endpoints of
their pcurves.

The chart image of `(u, v)` is `(su, sv)` on a plane, `(u, sv)` on an
axial surface (cylinder, elliptic cylinder or cone), and the identity on
a sphere, torus or NURBS. The chart and edge parameter maps together
define each coedge's image. Coedges with the same pcurve and both maps
share a pcurve. The remap preserves the periodic translates of both seam
uses. NURBS control points follow the chart map and knots follow the
edge map, with weights retained. A pcurve line whose mapped derivative
is unit to roundoff stays a line. Otherwise the two mapped endpoints
define a degree-one spline. A conic keeps its analytic form if the
cosine and sine vectors still form an orthogonal basis in major-axis
order and its parameter is unchanged. Otherwise `fit_curve2` fits the
bounded chart image at the same parameter and interpolates its ends.

The fit measures deviation in 3D on each receiving surface. Use degree
`PCURVE_FIT_DEGREE` and target `SECTION_FIT_FRACTION` of the smallest
scaled and floored edge tolerance in the group. The existing fitter
checks to half its input target and stops at `MAX_FIT_SPANS`. The edge
carries at least the fit target and any larger deviation measured at
the model's check sample density. The fit and remap both poll.

An entity's initial image tolerance is
`max(min_tolerance, s × source_tolerance + RELATIVE_ROUNDING × magnitude)`.
The magnitude is the largest absolute image coordinate or length used
in the body's supports, vertices and edge ranges. Roundoff covers
re-evaluation at those coordinates. Raise edges to their incident face
tolerances, add the largest fit allowance per edge, and raise incident
vertices to the resulting edge tolerances. Scaling down is an exception
to monotonic tolerance growth because the geometric gaps shrink by the
same factor. Factor one copies the original tolerances exactly.
`max_tolerance` limits every output tolerance, even when a healed input
carries a larger value.

Map the `KeepGeometry` assembly against the source ids in `BodyIndex`.
Read edges and faces in source-id order, preserve shell order, and share
the assembly finish and one-to-one provenance path with rigid copies.
A finite amount above the cap yields `OpError::Tolerance`. Non-finite
image data, collapsed ranges or edges and imprecise trims yield
`Degenerate(UnrepresentableScale)`, naming source entities. Validate
the image with Fast in every build. The transaction rolls back every
appended entity and the next ids on error or interruption.

When a face's proportional tolerance falls below the floor or is at most
the image rounding allowance, test its analytic face pairs for coincident
interior overlap. Use the S5 and B1 coincidence witness at the image
faces' own tolerances and compare any hit with the same pair on the
source. A new overlap within or across shells names both source faces
in `UnrepresentableScale`. A point or edge touch across shells has no
such interior overlap. This pass meters face pairs, analytic
intersections and the sampled interior witness. Other Full rows and
NURBS face pairs are outside this clearance check.

## Evidence

Open CASCADE's `gp_Trsf::SetScale` gives the placed box a volume of 384,
area of 352 and centroid of (10, −6, 4), with exact bounds
(8, −10, −2) to (12, −2, 10). At factor 1.5 the oblique cylinder section
has an ellipse on its cap, a same-parameter spline on its wall and
seam uses a full turn apart. At factor 0.5 the cone has its base at
`z = −1` and its singular apex at `z = 1`. The three pinned fixture
records pass the oracle self-test and their Rust images pass Full.
At a tolerance floor of 0.01, a radius-1 annulus with a radius-0.9 bore
and height 2 retains its clearance at factor 0.101. At 0.099 its walls
are coincident to that precision and scale refuses the pair. Open
CASCADE at its finer precision retains the wall and measures a volume
of 0.001158348. At factor 0.5 both kernels retain the wall and the common
with a box through its axis has volume 0.07461282552.
Two separate boxes with parallel faces 0.1 apart also lose their gap at
factor 0.099. The oracle still measures two solids and volume 0.007762392.
