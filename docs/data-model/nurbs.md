# NURBS representation

[Data model](../DATA-MODEL.md#nurbs)

## Knots, control points and periodic directions

`NurbsCurve`, `NurbsCurve2` and `NurbsSurface` follow *The NURBS Book*:
degree `p` in `1..=MAX_DEGREE` (25, Open CASCADE's bound, which also
sizes the evaluator's stack buffers so evaluation never allocates), a
non-decreasing knot vector of `n + p + 1` knots, `n` Cartesian control
points with their positive weights stored separately, de Boor evaluation
with derivatives to second order (the quotient rule over the homogeneous
sums), and knot insertion as the primitive edit (degree elevation is in
the backlog). A surface's Bézier patches (its knot spans, by the blossom)
are the unit the intersector works on: each patch's homogeneous net,
moved into the other surface's frame and put into its implicit form, is a
tensor Bernstein polynomial (`Implicit::along`), and a surface's
isocurve at a parameter is the net summed there. The constructors validate and return
`GeomError::Degenerate` naming the fault as a typed `DegenerateReason`
(one variant per reason, grouped by family; `GeomError::degenerate_reason`
reads it through the box): a knot value's multiplicity is
at most `p + 1`, and at most `p` strictly inside the domain
`[knots[p], knots[n]]`, which is non-empty and whose last span is not,
and a span that is not empty is at least `f64::MIN_POSITIVE`, since every
derivative divides by it. Two knots a rounding apart at an ordinary scale
are valid; the kernel's own splits and fits make them. A knot vector need not be clamped. A curve or a surface direction is
**periodic** exactly when its structure wraps: the knots repeat `n − p`
places on shifted by the domain's length and the last `p` control points
(rows, for a surface) repeat the first `p`, both to rounding; `period()`
is then the domain's length and evaluation wraps the parameter into the
domain first. Any other parameter outside the domain evaluates the
nearest polynomial piece. Knot insertion (`insert_knot(t, times)`)
leaves the image over the domain unchanged; on a periodic curve it
breaks the wrap the knots implied, so the result's `period()` is `None`.
`NurbsCurve::segment(range)` is the curve over exactly `range`, clamped
there, in the same parameter — the range's ends raised to multiplicity
`p` by insertion and the control points between kept; a periodic curve
takes any range of at most one period wherever it starts, read on the
curve unrolled over two periods, so an edge's block past the knots' end
is a piece like any other (the STEP writer's, architecture §Formats and
tools).

## Exact forms

**Exact forms.** What a file calls a conic, an extrusion or a revolution,
and what an analytic surface is when it must be a `Nurbs`, has an exact
rational form — the same point set to rounding, never a fit
(ADR-0025 §1). `NurbsCurve::circle` and `ellipse` are rational quadratic
arcs of at most a quarter turn each, with weights `1, cos(h), 1` for the
arc's half-angle `h`; the parameter is the angle at every arc end and a
monotone reparametrisation between (a rational arc has no angle
parametrisation). `parabola` is the quadratic polynomial it is, in the
parameter of ISO 10303-42, so `eval(t)` is the parabola's own point;
`hyperbola` is one rational Bézier arc, the homogeneous form
`(a(q² + 1)/2, b(q² − 1)/2, q)` in `q = eᵗ` being quadratic. Every angle
range is **clamped**, and a full turn is therefore *closed* — its first
and last control points coincide — and not periodic: a periodic rational
circle needs its knots doubled at each arc end, and a domain that starts
on a doubled knot ends on one, which the constructor refuses. That is
also what a closed B-spline in a file is, and why the seam handling of
`pcurve_on` onto a NURBS surface treats a
closed direction that is not periodic: `NurbsSurface::closure()` is the
domain's length there, evaluation wraps a parameter outside the domain
by it, and `Surface::period()` reports it, so a seam on a closed
direction is a seam like a periodic one's. `NurbsSurface::extrusion(curve, d,
range)` is `C(u) + v·d`, degree one in `v`, whose parameter is the
distance along `d`. `NurbsSurface::revolution(curve, origin, axis,
angle)` is the tensor product of the curve with the angle's arcs: `u` is
the angle (counter-clockwise about the axis, from the curve as placed) and
`v` the curve's own parameter, the order of every quadric. A control
point on the axis makes a **collapsed row** exactly — a pole or an apex —
decided by `is_negligible` against the coordinates that formed it, never
by a tolerance. `Surface::to_nurbs(bounds)` gives the part of any
analytic surface over a parameter rectangle in these forms (a plane a
bilinear patch; a cylinder and an elliptic cylinder the extrusion of a
conic; a cone, a sphere and a torus the revolution of a line or a conic),
with the parameter linear exactly where the analytic one is linear and
the angle at every arc end otherwise.
