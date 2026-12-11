# Intersection algorithms

[Architecture](../ARCHITECTURE.md#geometry-dispatch)

## Analytic surface pairs and traced sections

A pair may be supported in part: two cylinders meet by closed form when their
axes are parallel (rulings, or `Coincident` or `Empty` when coaxial),
when their axes cross at equal radii (two ellipses), and when skew axes
are further apart than the two radii (`Empty`); crossing axes of unequal
radii and skew axes within the radii meet in a quartic no variant
carries, which `trace_quadrics` traces exactly by the rulings of one
cylinder and the intersector fits to `Curve::Nurbs` within a fraction of
the tolerance, clipped to the region the caller passes (ADR-0018,
`docs/DATA-MODEL.md` §Curves has the table). Every pair
with a cone, a sphere or a torus in it is supported where the two share
an axis — a plane perpendicular to it, a cylinder, cone or torus on it, a
sphere centred on it, and every plane–sphere and sphere–sphere pair — by
one arm over the meridian sections in the plane through the axis rather
than a table of pairwise closed forms (ADR-0008): circles about the axis,
points on it, `Coincident` or `Empty` — and where a plane holds a cone's
or a torus's axis, its meridian: two rulings through the apex, or two
tube circles. The checker handles a spindle's axial meridian.
[Axial meridian of a spindle torus](checker.md#axial-meridian-of-a-spindle-torus)

In general position a
plane meets a cone in an exact conic — an ellipse, or a parabola's or a
hyperbola's branches as rational quadratic NURBS over the region — and
a cylinder, a cone or a sphere meets a cone or a sphere in a traced and
fitted section. A torus sharing no axis with the other surface has no
ruling to walk, so its section is traced by the second tracer,
`trace_torus`, in the torus's own parametrisation — the torus put into
the other surface's implicit polynomial in Bernstein form over sixteen
quarter-turn patches, the branches proven by isolated turning and
singular points rather than sampled, a tube circle the other surface
holds returned as an exact `Curve::Circle` — and fitted by the same
code path as a ruled pair's, over the whole torus rather than a region
(ADR-0019). Both tracers are reached through `trace_section`, and a
branch, or a stretch of one, is fitted by `fit_branch`: the intersector's
sections and a blend's end that the face across cuts in no closed form
share the one dispatch and the one fit rule (ADR-0037). The elliptic cylinder an extruded elliptic segment sweeps
(ADR-0014) is decided against a plane in every pose and against a
cylinder or another elliptic cylinder with a parallel axis by closed
form, through the two sections in the plane across the axes — the
pairs an extrude's faces make — against those on other axes, a cone or
a sphere by the ruled tracer, and against a torus by the torus's; the
pave model takes a face on it as an operand face like any other, its
pcurves fitted over its own projection (ADR-0021).

## Curve pairs and curve–surface intersections

A circle or an ellipse — the edge an operand face already carries — is decided against every analytic
surface: by the closed forms of the table where there is one; against a
cone, a sphere or an elliptic cylinder in any plane by the quadric's
polynomial along the conic, a trigonometric polynomial of degree two
whose extrema leave the signed distance monotone in between; and against
a torus by the conic's four exact rational quarter arcs put into the
torus's polynomial, degree eight in Bernstein form — the verdict taken
on that distance as everywhere else (`docs/DATA-MODEL.md` §Curves). Two
coplanar conics that are not the same conic meet at the roots of one
quartic in the second's plane (`conic2`), and `curves_coincide` is that
verdict alone. A
`Curve::Nurbs` — the fitted section edge the next boolean meets — is
decided against every analytic surface by its spans put into the
surface's implicit polynomial in Bernstein form, the extrema isolated by
subdivision and the verdict taken on the exact distance, as the closed
forms take it (ADR-0018, `docs/DATA-MODEL.md` §Curves), and against a
line, a circle or an ellipse through the same arm on a plane — the
conic's, or two through the line — and in a conic's plane on the
cylinder the conic is the section of; two fitted curves are
`Unsupported`, the tracer's points saying where one pair's meet.

## NURBS surface pairs

A NURBS surface against an analytic one is traced in the NURBS surface's own
(u, v), as a torus is; two NURBS surfaces take the marcher (`march`: seeds
certified by `bernstein_n`, the walk in both surfaces' (u, v), ADR-0068),
with the NURBS curve arms in `spline_nurbs`; analytic pairs never route
through it. A walked skin's corner saddle, its arc knot and its tangent
arc are decided at `Full` (ADR-0061).
