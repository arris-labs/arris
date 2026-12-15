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
see [surface intersection results](#surface-intersection-results-and-exact-cases)). Every pair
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
on that distance as everywhere else (see [curve–surface cases](#curvesurface-intersection-cases)). Two
coplanar conics that are not the same conic meet at the roots of one
quartic in the second's plane (`conic2`), and `curves_coincide` is that
verdict alone. A
`Curve::Nurbs` — the fitted section edge the next boolean meets — is
decided against every analytic surface by its spans put into the
surface's implicit polynomial in Bernstein form, the extrema isolated by
subdivision and the verdict taken on the exact distance, as the closed
forms take it (ADR-0018), and against a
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

The marcher's sampled patch-flush guard applies to the full domains of
the supplied supports. After an `Unsupported` refusal, S5 can retry a
pair of open NURBS supports over rectangles enclosing their trims.
[ADR-0146](../adr/0146-retrace-open-nurbs-supports-over-their-trims.md)

## Surface intersection results and exact cases

`intersect_surfaces(a, b, within, tol)` returns
`SurfaceIntersection::{Empty, Coincident, Meets { curves: Vec<MeetCurve>,
points: Vec<MeetPoint> }}` for the pairs it decides and
`GeomError::Unsupported` naming the pair for every other — plane–plane (a
line), plane–cylinder (a circle, an ellipse, two rulings, one tangent
ruling, or nothing), cylinder–cylinder in every pose by the first table
below — lines and conics by closed form, the quartics traced and fitted
inside the region `within` (below the tracer) — every pair with a cone, a
sphere or a torus in it wherever the two share an axis, by the meridian
arm of the third table (ADR-0008), and elsewhere a plane against a cone
in an exact conic and a cylinder, a cone or a sphere against a cone or a
sphere traced and fitted, and the elliptic cylinder's pairs by the second
table (ADR-0014), and a torus against any of them in a section traced in
the torus's own parameter plane (below the torus tracer, ADR-0019), and a
`Nurbs` surface against any of the six analytic kinds in a section traced
in the `Nurbs` surface's own parameters (below the NURBS tracer,
ADR-0061), and a `Nurbs` surface against a `Nurbs` surface in the marched section
(ADR-0068); no pair of kinds is `Unsupported` (a partial coincidence on a shared axis, below, is
refused by pose, not by kind; a `Nurbs` face flush with the other surface
over an area is refused as `Unsupported`). Every curve and every point
of a `Meets` carries its `MeetKind` (ADR-0018): a curve is a `Crossing`
when the surfaces cross along it and a `Touch` when they are tangent all
along it; a point is a `Touch` when the surfaces are tangent there and
apart around it (a plane tangent to a sphere, two spheres touching) and
a `Crossing` through a singular point (a plane perpendicular to a cone
through its apex, two cones closing on one apex). A `Meets` holds at
least one entry and mixes kinds freely — a circle beside a point, a
touching ruling between two crossing ones; its curves come in the order
the arm documents, the kinds interleaved in it, and its points lie on
the shared axis and ascend along it — a traced section's come in the
tracer's order instead, its exact tube circles before its fitted
branches. The tables name a curve's kind
where it is a touch; every other curve crosses. `tol.angular` decides parallel and
perpendicular, `tol.linear` decides coincident, tangent and empty.

| Two cylinders, radii `R₁`, `R₂` | Result |
|---|---|
| Parallel axes, `d` apart, `d ≤ tol.linear` (coaxial) | `Coincident` when the radii agree within `tol.linear`, `Empty` when they do not |
| Parallel, `d` within `tol.linear` of `R₁ + R₂` or of `\|R₁ − R₂\|` | one touching ruling |
| Parallel, `\|R₁ − R₂\| < d < R₁ + R₂` | two rulings |
| Parallel, otherwise (apart, nested) | `Empty` |
| Crossing axes (nearest approach within `tol.linear`), radii equal within `tol.linear` | two ellipses |
| Crossing axes, unequal radii | the fitted branches of the traced quartic: two loops |
| Skew axes, nearest approach over `R₁ + R₂ + tol.linear` | `Empty` (triangle inequality) |
| Skew axes, nearest approach within that | the fitted branches of the traced quartic — one loop or two, a figure eight's two lobes ending at its singular point, or a touching point alone |

### Elliptic cylinder pairs

**The elliptic cylinder's arms** (ADR-0014). A plane is decided in every
pose; a cylinder or another elliptic cylinder where the axes are
parallel within `tol.angular`, by the two *sections* in the plane across
the first operand's axis through its origin — two conics, `geom`'s
`conic2` — where `F₂(E₁(t))`, the second's implicit form along the
first's parametrisation, is a trigonometric polynomial of degree two:
its extrema come from the quartic in `tan(t/2)` of `arris_math::roots`,
an extremum where the first section is within `tol.linear` of the
second is a touch, every extremum a touch is `Coincident`, and each arc
between two extrema that are not touches whose ends differ in sign holds
one crossing by bracketed Newton. Each meeting is a ruling along the
first operand's `Z` from its section point, ascending by the first
section's parameter — up to four.

| Elliptic cylinder, radii `a ≥ b`, against | Result |
|---|---|
| A plane, normal parallel to the axis within `tol.angular` | the section ellipse at the piercing point, the cylinder's own axes |
| A plane parallel to the axis, offset `d` from the section's centre along its normal `n` against the section's reach `M = √((a n·X)² + (b n·Y)²)` | `\|d\|` within `tol.linear` of `M`: one touching ruling; `\|d\| < M`: two rulings ordered along `n × Z`, negative first; beyond: `Empty` |
| A plane oblique to the axis | one ellipse: the affine image of the section, its semi-axes the singular values of the section's semi-diameters slid along the axis into the plane, `Z` the plane's normal, `X` the major axis |
| A cylinder or an elliptic cylinder with parallel axes | `Coincident`, `Empty`, or a ruling at each meeting of the sections, touching where they touch — both kinds in one `Meets` when the sections both touch and cross |
| A cylinder or an elliptic cylinder with other axes; a cone, a sphere, in any pose | the fitted branches of the traced section |
| A torus, in any pose | the fitted branches of the section traced in the torus's parameter plane (ADR-0019); the two share no axis, an elliptic cylinder being no surface of revolution |
| A NURBS surface against a plane, a cylinder, an elliptic cylinder, a cone, a sphere or a torus | the fitted branches of the section traced in the NURBS surface's parameters (ADR-0061); isolines of the NURBS surface on the other surface and a collapsed row's point come back exact |
| A NURBS surface against a NURBS surface | the marched section (ADR-0068): seeds certified by Bernstein isolation, the walk between them in both surfaces' (u, v), the curve and both pcurves fitted under `SECTION_FIT_FRACTION`; isolines and poles come back exact, a walk that does not visit every seed is `SectionFault::UnvisitedSeed`, a patch flush with the other surface `Unsupported` |

### Coaxial surfaces of revolution

**The meridian arm.** Two surfaces of revolution about one axis meet
where their meridians meet in a plane through the axis. In that plane,
with `ρ` signed across the axis and `z` along it, each surface is a set
of lines and circles symmetric under `ρ ↦ −ρ`, its *meridian sections*:

| Surface | Meridian sections |
|---|---|
| Plane perpendicular to the axis, at height `h` | the line `z = h` |
| Cylinder, radius `R` | the lines `ρ = ±R` |
| Cone, apex at `z_a`, half-angle `α` | the two lines through `(0, z_a)` at `±α` from the axis, both nappes |
| Sphere, centre at `z_c`, radius `R` | the circle about `(0, z_c)` of radius `R` |
| Torus, centre at `z_c`, radii `R, r > 0` | the circles about `(±R, z_c)` of radius `r`; a face holds the regular band (ADR-0080) and can reach the axis at a torus pole (ADR-0092) |

A sphere is a surface of revolution about any line through its centre,
so the arm covers every plane–sphere and sphere–sphere pair too.
*Coaxial* means: the axes of two cylinders, cones or tori parallel within
`tol.angular` and the second's origin within `tol.linear` of the first's
axis; a plane whose normal is parallel to the axis within `tol.angular`;
a sphere whose centre is within `tol.linear` of the axis; two spheres,
whose axis is the line through their centres, or, when the centres are
within `tol.linear`, no axis at all — `Coincident` when the radii agree
within `tol.linear`, `Empty` when they do not. Each pair of sections
meets by its closed form — two lines at one point or, parallel within
`tol.angular`, coincident or apart within `tol.linear`; a line and a
circle at two points, or at the foot of the centre when its distance to
the line is within `tol.linear` of the radius (a touch); two circles at
the two points of their radical line, or at one on the line of centres
when the centres are within `tol.linear` of the sum or the difference of
the radii (a touch) — and the mirror pair of sections meets in the
mirror points bit for bit, so only the half-plane `ρ ≥ 0` is read. A
meeting within `tol.linear` of the axis is a point on it; one beyond is
a circle about the axis of radius `ρ`, crossing or touching as the
sections meet; a point on the axis is a crossing when any two sections
cross there. Two sections that coincide make the pair
`Coincident` when every other meeting lies on a coincident section, as
the apex of two equal coaxial cones does, and `Unsupported` when one
does not — a partial coincidence, not a meeting. `tol.linear` carries over
exactly: a distance in the plane through the axis is the 3D distance
between points at one angle, and a point's distance to a surface of
revolution is its distance to the full symmetric section. Kinds mix in
one `Meets` (ADR-0018): a sphere centred on a cone's axis through its
apex meets it in a circle and the apex. A pair sharing no axis is in
general position: a plane oblique to a cone's axis, or parallel to it
and further than `tol.linear` from it, meets it in a conic (below); two
cones on different axes, a cylinder against a cone off its axis and a
sphere off a cylinder's or a cone's axis meet in a quartic, traced and
fitted (below the tracer); a torus in any of these — a plane oblique to
its axis or parallel to it and off it, a cylinder, a cone or a sphere
off its axis, a second torus on another axis — meets it in a section
traced in the torus's parameter plane (below the torus tracer,
ADR-0019).

### Plane and cone sections

**A plane against a cone off its axis** is exact. In the plane's own
coordinates — `x` along `e₁`, the cone's axis projected onto the plane,
`y` along `e₂ = n × e₁`, from the apex's foot `A − h·n` — the cone is
`(x cos φ − h n·Z)² = cos²α (x² + y² + h²)` for `φ` the angle between
the axis and the plane, so with `k = sin(α − φ) sin(α + φ)` the section
is `k (x − x₀)² − cos²α y² = h² cos²α sin²α / k`. Steeper than the cone
(`φ > α`) it is an ellipse, `Curve::Ellipse` with `Z` the plane's normal
and `X` along `e₁`, the direction of increasing `v`; as steep within
`tol.angular` a parabola, one quadratic Bézier over `y`; shallower a
hyperbola's two branches, the `+e₁` one first, each running with `y` as
rational quadratic arcs of at most `HYPERBOLA_HALF_SPAN` (1) in its own
`u` of `(a cosh u, b sinh u)`, joined at double knots so no arc's middle
weight passes `cosh 1`. A parabola or a branch covers every point of it
in the sphere about `within`, and one that sphere misses is left out: no
`Curve` variant carries them, and they are exact, never fitted. Through
the apex within `tol.linear` the plane meets it at the apex alone, a
crossing, where it is steeper; along one touching ruling `e₁` from the
apex where as steep; and in two crossing rulings from the apex, ordered
along `e₂`, negative first, where shallower.

**A plane through the axis** — its normal perpendicular to a cone's or a
torus's axis within `tol.angular`, the carrier's origin within
`tol.linear` of it — cuts the meridian itself, both halves, each
crossing: a cone in the two rulings through its apex, a torus in its
two tube circles. These are a partial revolve's flat ends against its
cone and torus faces. A sphere's is the meridian arm's (a plane through
its centre), a cylinder's the plane–cylinder rulings.

### Deterministic section frames

An intersection curve's frame is Arris's own deterministic choice,
matching Open CASCADE only where the *surface's* parametrisation is
concerned: a circle on a cylinder takes the cylinder's `X` so the seam is
shared; a plane–cylinder ellipse's `Z` is the plane's normal and its `X`
the major axis in the direction of increasing `v`; a line's origin is its
point nearest the cylinder's origin (plane–cylinder), the first
cylinder's origin (cylinder–cylinder) or the first plane's origin
(plane–plane), and a ruling's direction is the (first) cylinder's `Z`.
Two parallel cylinders' rulings are ordered by their offset along
`Z × ŵ`, `ŵ` the unit vector from the first axis toward the second,
negative first; a tangent ruling is the first cylinder's, `R₁` along `ŵ`
(along `−ŵ` for an inside touch within the larger second). Two crossing
cylinders of radius `R`, axes `a` and `b` with `b` flipped so that
`a · b ≥ 0` and `ψ` the angle between them, meet in ellipses centred at
the midpoint of the axes' nearest points: the first with `Z` along
`a − b`, `X` along `a + b` and major radius `R / sin(ψ/2)`, the second
with `Z` along `a + b`, `X` along `a − b` and major radius `R / cos(ψ/2)`,
both with minor radius `R` along `a × b`, each `Z` and `X` signed so its
largest-magnitude component is positive (the lower index on a tie) —
and the two ellipses cross each other at `±R` along `a × b`, off the
plane of the axes. Swapping two crossing operands gives the same
ellipses bit for bit, so a boolean's pcurve fits do not depend on the
order; swapping two parallel ones gives the same point sets, up to a
line's orientation and the order of two rulings. A circle of the
meridian arm is centred on the axis with the frame of the first operand
whose frame carries the axis — a cylinder, a cone or a torus always, a
sphere when its own `Z` is parallel to the axis — so its seam shares a
plane with that surface's; when neither carries it, a plane against a
sphere takes the plane's frame moved to the sphere's centre, and two
spheres take `Z` from the first centre toward the second with `X` the
first sphere's `X` or `Y`, whichever has the larger component across
that line. The circles come ascending along the frame's `Z`, and so do
the points of a `Meets`; swapping the operands gives the same
point sets, and reverses the order when the second operand's axis points
the other way. A plane through the axis, with normal `n`, orders its two
curves by the side `w = Z × n` of the carrier's own `Z`, `+w` first: a
cone's ruling starts at the apex and runs along the cone's `∂P/∂v` on its
side, so its `t` is the cone's `v` less the apex's; a torus's tube circle
is centred at `O + R·w` (then `O − R·w`) with `X` the side and `Y` the
torus's `Z`, so its `t` is the torus's `v`. Neither depends on the
operand order.

## Curve–surface intersection cases

`intersect_curve_surface(c, s, tol)` returns `CurveSurfaceIntersection::{
Points(Vec<CurveSurfaceHit>), Coincident}` for the pairs with a closed form
— line–plane, line–cylinder, line–elliptic cylinder, conic–plane and
conic–cylinder, *conic* being a circle or an ellipse, a line against a
cone, a sphere or a torus, and a conic in a plane across an elliptic
cylinder's axis — for a conic against a cone, a sphere or an elliptic
cylinder in any other plane and against a torus (below), for a `Nurbs` curve against every
analytic surface (below), and for every curve against a `Nurbs` surface
(below): no arm of the table is `Unsupported`. A
hit is
`CurveSurfaceHit { t, uv, point, tangent }`: `point` is the curve's point
at `t`, `uv` the surface's own projection of it — except at a cone's
apex, whose projection is `Ambiguous`, where it is `u = 0` and the apex's
`v = −R / sin α`, as a sphere's pole takes `u = 0` from the projection —
hits ascending by `t` with a periodic `t` in `[0, 2π)`, a periodic
`Nurbs`'s in `[knots[p], knots[n])`. A line is parallel to a plane or to a
cylinder's axis within `tol.angular`, and then coincident or clear within
`tol.linear`; a circle is `Coincident` when it lies within `tol.linear`
of the surface everywhere, which the extrema of its distance decide. A
hit is `tangent` where the distance along the curve has an extremum
within `tol.linear` of zero — the two crossings such an extremum would
split into are one touch — so a transversal hit is on both operands to
rounding and a tangent one within `tol.linear`. Conic–cylinder finds the
extrema of the radial distance through the quartic in `tan(t/2)` and the
crossings between them by bracketed Newton. Line–sphere is the closed
form of the nearest approach to the centre: two hits, one tangent where
that approach is within `tol.linear` of the radius, or none. Line–cone
and line–torus walk the exact signed distance along the line — to the
cone `ρ cos α − |h| sin α`, `h` the height above the apex; to the torus
`√((ρ − R)² + z²) − r` — which is monotone between its extrema and
kinks: for the cone the point nearest the axis, the crossing of the
plane through the apex and the two stationary points of its smooth
pieces, in closed form; for the torus the roots of the quartic its
squared stationary condition is, in `arris_math::roots`. An extremum
within `tol.linear` of zero is a touch (a run of them with nothing
between, one touch), and each other stretch or tail whose ends differ in
sign holds one crossing, by bracketed Newton on the distance. A line
through the apex at the half-angle within `tol.linear` and `tol.angular`
is a ruling, `Coincident`; any other line through the apex touches the
cone there. The rest are closed forms.
An ellipse is not a separate case anywhere here: a conic reaches `a`
along its frame's `X` and `b` along its `Y`, which is the radius twice
for a circle, and neither closed form assumes the two are equal — so the
oblique section edge a boolean puts on a cylinder wall is tested against
a third face by the same arms. A line against an **elliptic cylinder**
(ADR-0014) is the classifier's ray: a line along the axis within
`tol.angular` is `Coincident` when its section point is within
`tol.linear` of the section and clear otherwise; the section reaches `M
= √((a n·X)² + (b n·Y)²)` along the line's normal `n` in the section, a
line whose offset is within `tol.linear` of `M` touches there, one
farther misses, and one nearer crosses twice at the roots of the
quadratic in the frame that scales the section to the unit circle. A
conic in a plane across the axis within `tol.angular` meets the surface
where it meets the section — the two-conic form above, the conic's own
parameter kept — as `Coincident` or the touches and crossings as hits.

### Conics against quadrics and tori

**A conic against a cone, a sphere, or an elliptic cylinder in any other
plane** is what a boolean asks of an operand face's own circle, or of
the section edge a fillet or a chamfer left, against the face it is cut
by (ADR-0020). A quadric's polynomial `F` along `c + cos t·u + sin t·v`
is the trigonometric polynomial `a₁ cos t + b₁ sin t + a₂ cos 2t + b₂
sin 2t + c₀`, its linear part the first harmonic and its quadratic part
the second with half the constant; between two extrema of it — the roots
of its derivative, the same quartic in `tan(t/2)` — `F` is monotone, so
the signed distance, whose sign it carries, crosses zero at most once
there. Beside those go the distance's kinks: for a cone the crossings of
the plane through the apex, and the axis, which is a minimum of the
distance from it. Where `F` is *constant* along the conic — a conic
concentric with and similar to the surface's section, the one shape
whose derivative says nothing — the extrema of the distance from the
axis are looked at instead, which are where such a conic is nearest the
surface and farthest from it; there is no crossing to find, the sign
never changing. What is decided there is decided on the distance, by the
stops the NURBS arm below has: `Coincident` for a parallel of a cone or
a sphere and for an oblique section lying on an elliptic cylinder, one
`tangent` hit at a stop within `tol.linear` absorbing the crossings
beside it, and one crossing on each other stretch whose ends differ in
sign. A conic through a cone's **apex** touches it there — the distance
has its extremum, of value zero, at a point the conic does not cross —
and takes the apex's `uv`.

**A conic against a torus** has no such trigonometric polynomial to
solve, the torus's `F` being quartic: the conic goes in as the four
rational quadratic quarter arcs a turn is exactly made of (`geom`'s
`arc`), and each one put into `F` is a polynomial of degree eight in
Bernstein form with the torus's sign along it — the substitution and the
isolation the NURBS arm below makes of a span, over a conic's exact
quarters, with the quarters' own ends beside the sign changes of the
derivative, since an extremum at a join is a change of sign neither side
sees. The verdict is the same one, on the same distance: `Coincident`
for a conic lying on the torus — a parallel, a tube circle, a Villarceau
circle — one `tangent` hit at a stop within `tol.linear`, and up to
eight crossings, each hit's `t` the conic's own angle.

### NURBS curves against analytic surfaces

**A `Curve::Nurbs` against an analytic surface** (ADR-0018) is what the
next boolean asks of a fitted section edge. Every analytic surface is
the zero set of a polynomial `F` in its own frame — `z`; `x² + y² − R²`;
`(x/a)² + (y/b)² − 1`; `cos²α (x² + y²) − sin²α h²` with `h` the height
above the apex, both nappes; `x² + y² + z² − R²`; `(x² + y² + z² + R² −
r²)² − 4R²(x² + y²)` — and a rational span `A(s) / w(s)` of degree `p`
put into it and cleared of its denominator, `g = wᵈ F(A / w)`, is a
polynomial of degree `d·p` with `F`'s sign along the span. `g` is built
in **Bernstein form** from the span's homogeneous Bézier points (the
spline's blossom at the span's ends, which reads a periodic curve's
unclamped knots as any others) by products in that basis, never through
power coefficients. It decides only where to look: the sign changes of
`g′`, isolated by halving on the variation of the coefficients' signs
and polished in the bracket, are the extrema of `g`, and between two of
them `g` crosses zero at most once. A coefficient within `64ε` of the
magnitude of the terms it was summed from is zero, and a stretch whose
coefficients all are is looked at in its middle. What is decided there
is decided in length, as the arms above decide it, on the exact signed
distance `δ(t)` the line arms walk: of those parameters and the curve's
distinct knots, the **stops** are where `δ` is an extremum among its
neighbours, and the two ends of a curve that is not periodic. Every stop
within `tol.linear` is `Coincident` — a fitted section curve is, with
both of its surfaces; a stop within `tol.linear` is a hit that absorbs
the crossings beside it, a run of such stops one hit at the one nearest
the surface; two consecutive other stops of opposite sign hold one
crossing, by bracketed Newton on `δ`, so a transversal hit is on the
surface to rounding. A hit at a stop is `tangent` when its run holds an
extremum inside the curve: a curve that only **ends** within
`tol.linear` of the surface meets it there and is no touch — that is a
section edge ending on a face, which makes a vertex. A closed curve that
is not periodic — a clamped B-spline whose two ends are one point to
rounding, as a file's closed curve is and no curve the kernel makes is —
goes round like a periodic one over its domain's length: its end is its
start, read past it by wrapping, so a surface met at the join is one hit
there, at the start parameter, not one at each end. A span of degree 25
against a torus is a polynomial of degree 100, and is held to the line
arm's hits by the property tests.

### Lines and conics against NURBS surfaces

**A line against a `Nurbs` surface** is the ray a classifier or a ray
fire casts at a free-form face. The line is two planes through it, with
unit normals `n₁, n₂` across its direction `d`; a surface point is on
it where both offsets `Φₖ = nₖ·(S − o)` vanish, and `|Φ|` is its
distance from it. On each Bézier patch of the surface (the blossom of
its knots, as for a curve's span) `Hₖ = nₖ·(X − W·o)` over the
homogeneous net are two polynomials of the patch's own degrees in
Bernstein form, `Φ = H / W` with `W > 0`, so the line's meetings with
the patch are the two polynomials' common zeros: isolated by subdivision
and certified one by one by the Krawczyk test, which proves a single
simple zero in a box that Newton's step converges in (the isolation the
torus tracer uses). A patch whose control points lie beyond the tube of
radius `tol.linear` round the line, on one side of either plane, is not
looked at. What is decided is decided on the distance along the line, as
for every arm above: where the line meets the surface at the angle `θ` to
its tangent plane, with the second fundamental form `II` along the line's
direction in that plane, the distance along the line is
`s sin θ − II s² / 2` to second order, its extremum `sin θ / II` along it
at the depth `sin² θ / (2 |II|)`. A meeting whose extremum is within
`tol.linear` is one `tangent` hit at that extremum — located by Newton's
iteration on the gradient of `|Φ|²`, confirmed a critical point on the
surface that the line runs to from the meeting within the tolerance —
and absorbs the meetings on either side of it, as the two crossings an
analytic extremum would split into are one touch. A line that passes the
surface within `tol.linear` without meeting it touches it at a critical
point of `|Φ|²` off the surface: the common zeros of the gradient's two
polynomials, gated to the fold where `d·(Sᵤ × Sᵥ)` vanishes and to the
tube. Touches whose stretches of the line within the tolerance overlap
are one, at the nearest to the line. A **pole** — a row of the net
collapsed to a point, a sphere's or a cone's — that the line passes
within `tol.linear` is, as the tolerance reads it, one it goes through:
the offsets and the gradient are divided by the row's linear factor, the
pole is a hit at the crossing beside it — at its own parameters, `u` at
the start of its knots as a projection reports it, where the line goes
through it — and a touch where the quotient vanishes on the row, the line
along a meridian's tangent there. **Coincident** is a touch from which
the line, parallel within `tol.angular` to a direction the surface does
not curve along there, stays within `tol.linear` across the extent of the
control net — a ruling of an extrusion, a line in a plane. Zeros that are
not isolated — a ruling, or the sliver of near-zeros along a tangency —
make the isolation give up on a region; it is quartered twice to keep
the isolated points beside it, and then every box it still had alive is
searched by a descent on the surface itself. A meeting is reported at the
surface's parameters with a closed direction's in `[lo, hi)` and an open
one's past its end by no more than rounding held at it: a meeting on a
knot line or a seam, found by both patches, is one hit. What the arm does
not look at is a graze of the domain's boundary or of a crease between
patches that is no critical point of either: the line's nearest approach
to a face's edge is the topology's to decide.

**A circle or an ellipse against a `Nurbs` surface** is the line's arm
with a conic for the cut. The conic is the meet of its plane and its
cylinder (an elliptic cylinder for the ellipse); on each patch the
plane's offset and the cylinder's implicit form are two Bernstein
polynomials whose common zeros `common_zeros` isolates and
certifies, and the line's descents, poles and touch search are shared
(`nurbs::line`'s `Cut`). A touch is decided in length on the distance,
the second-order model adding the conic's bend `κ N·n` to the surface's
sag, and each hit's `t` is the conic's angle at the surface point.
`Coincident` is a conic that meets the surface and stays within the tube
of it at 64 points round. Against the exact twin of every analytic
surface it agrees with the analytic arms.

### NURBS curves against NURBS surfaces

**A `Nurbs` curve against a `Nurbs` surface** is the section of two
`Nurbs` surfaces (ADR-0068) with one unknown fewer (`geom`'s
`spline_nurbs`). On a Bézier span `C = A/a` of the curve and a patch
`S = X/W` of the surface, the three components of `D = W·A − a·X` are
tensor Bernstein polynomials in the span's `t` and the patch's `(s, u)`,
`D = aW·(C − S)`, and `bernstein_n` isolates and certifies their common
zeros, the crossings, over every span and patch whose control hulls come
within `tol.linear`. The touches are the critical points of `|C − S|²`
— `D` dotted with `C′`, `S_s` and `S_u`, each times a positive weight
factor — gated to the tube `|D| ≤ tol.linear·aW`, so a curve passing
within the tolerance without meeting the surface touches it; a point is
told a touch from a crossing by the second-order model of the distance
along the curve, the curve's bend towards the normal against the
surface's sag. A box neither isolation certifies is searched by a damped
Gauss–Newton descent on `|C − S|²`. The stops — crossings, touches, an
open curve's ends within the tolerance, and the poles of the net the
curve passes — are read along the curve: two consecutive ones are one
hit where the curve stays within the tube between them, at a pole's own
parameters, a touch's, an end's (not `tangent`) or, for crossings alone,
the farthest point between them. `Coincident` is a curve within the
tube at 16 points of every span. Against the exact twins of every
analytic pair it agrees with the analytic arms, and against Open
CASCADE's `GeomAPI_IntCS` on fitted pairs.

The Bernstein isolator visits cells breadth first and retains a single
parent coefficient set for each pending sibling pair. It splits the
parent on visit and releases a child's coefficients when that visit
finishes. With a 1,024-cell frontier limit, at most 768 parent
coefficient sets coexist across generations, plus the active siblings,
original partials and local polynomial buffers. Gate polynomials count
toward each set. Once the next frontier exceeds the limit, the
isolator retains only its ordered boxes and finishes the current
generation's visits. The continuum report, rounding and work counts
follow the same traversal order.
[Pinned intersection](../../tests/fixtures/regression/torsion-spring-interference/README.md)

## Curve–curve intersection cases

`intersect_curves(a, b, tol)` returns `CurveIntersection::{
Points(Vec<CurveCurveHit>), Coincident}`, a hit being `CurveCurveHit {
ta, tb, point, tangent }` with `point` the *first* curve's point at `ta`
and the second's within `tol.linear` of it, hits ascending by `ta`, a
periodic parameter in `[0, 2π)`. Two lines are the closed form —
parallel within `tol.angular` gives `Coincident` or nothing by the
distance between them, and otherwise the nearest approach is a hit when
it is shorter than `tol.linear`. Every other pair of a line or a conic has a
conic operand and goes through *that conic's plane*: the other curve's hits on
the plane are the candidates, and a candidate is a hit when the conic's
own projection of it is within `tol.linear`, which gives `tb` with it. A
curve the plane reports `Coincident` with is the coplanar case, where the
plane decides nothing: a line against a coplanar conic is that conic
against the plane through the line perpendicular to the conic's — the
same points, the tangency decided in `tol.linear` by an arm that already
exists — and two coplanar circles are the radical line. A coplanar pair
with an ellipse in it is the quartic of `geom`'s `conic2`, in the second
conic's plane: the residual `F₂(E₁(t))`, the second's implicit form
along the first, is a trigonometric polynomial of degree two again, so
each extremum of it where the first's point is within `tol.linear` of
the second is a touch, every extremum a touch is `Coincident` — the edge
a boolean made and the edge a second boolean meets it with — and each
arc between two extrema that are not touches whose ends differ in sign
holds one crossing. A residual with no extremum is constant, a conic
concentric with and similar to the other, and is `Coincident` or empty
by the distance.
A **`Nurbs` curve** (ADR-0018) — the fitted section edge the next
boolean meets — goes through the same planes, its hits on them from the
NURBS arm of `intersect_curve_surface` above. Against a circle or an
ellipse, through the conic's plane; one in that plane meets the conic
where it meets the cylinder the conic is the section of, circular or
elliptic, in the conic's frame and of its radii, so a touch is decided
in `tol.linear` of length by that arm, and a curve on the cylinder too is
`Coincident`. Against a line, through the two planes that hold the line
and are square to each other (the line's `Frame::from_z` gives their
normals): the hits on either within `tol.linear` of the line are the
candidates, those within `tol.linear` of each other, or joined by a
stretch of the curve that stays within it of the line, one hit — at a
shallow angle each plane finds the crossing where the curve's own
offset across it vanishes, the two that offset over the angle's tangent
apart, which can be past `tol.linear` — a crossing
of either plane before a touch, since a curve is tangent to a line only
where it touches every plane through it, then the one nearest the line —
a curve in one plane is the coplanar case, the other plane's hits the
answer, and a curve in both is `Coincident`. A crossing of the line is
transversal to one of the two planes unless the curve runs along the
line there, so it is found to rounding. `Nurbs`–`Nurbs` is the distance's critical pairs per span pair, as the
conic–NURBS arm above; where two fitted curves of one pair meet is also
the tracer's `points` ([section tracing](#section-tracing-and-fitted-curves)).
`curves_coincide(a, b, tol) -> Result<bool, GeomError>` is that
`Coincident` verdict alone, by the same arms, so it answers every pair
the intersector answers. Two `Nurbs` curves coincide when they are
the same spline, every control point within `tol.linear` of its twin
over the same degree, knots and weights — the same section made twice —
and do not when a point of either at an end, a knot or halfway between
two has no hit of the other on the plane square to it there within
`tol.linear` (a projection's sampling could settle on a farther local
minimum; the plane's NURBS arm cannot). Any other two — one curve over
two knot vectors — are `Unsupported` naming the pair.

## Section tracing and fitted curves

### Quadric traces

`trace_quadrics(a, b, within, tol) -> Result<SectionTrace, GeomError>`
is the exact section of two quadrics, one of them ruled — a cylinder, an
elliptic cylinder or a cone against any of those or a sphere, in any
pose — before any fit; the intersector calls it for every such pair
that meets in no conic (the fit below). The ruled operand is
walked as a family of lines by its own angle `s`; a ruling meets the
other quadric where `a(s)w² + b(s)w + c(s) = 0`, and with a cone's
rulings taken from its apex the discriminant is a trigonometric
polynomial of degree two for every ruled kind. Where the number of hits
changes is therefore the roots of one quartic in `tan(s/2)`: the branch
structure is algebraic, nothing is sampled, and no loop can fall between
two samples. A `SectionBranch` is one smooth callable over its own
`domain()`, closed or open — two roots over the same interval are joined
where the section turns back, through a parameter that removes the
square root — lying on the walked surface to rounding and on the other
within `tol.linear`. A critical point of the discriminant where the other
surface is within `tol.linear` of touching the ruling, the discriminant's
value read as a distance (`|D| / 4|a||∇q|`), is a **singular point**
(`SectionPoint`): the value is taken out by a bump reaching twice the
angle at which it would have vanished, so a near miss, a gap and a loop
the tolerance cannot tell from a point are all the one point they are at
that tolerance, branches through it end at it *exactly*
(`BranchEnd::Singular`), and one that no branch reaches is `isolated`, a
touch. That decision is a closed bound, so there is no pose the tracer
guesses at; the poses it refuses are named
(`GeomError::DegenerateSection` with a `SectionFault`): surfaces tangent
along a curve and a ruling lying on the other surface, both a closed
form's, and three turning points within one tolerance, a cusp. Because a
section may run to infinity — two cones, a cylinder along a cone's
ruling — every branch is clipped to the extent of `within` along the
walked rulings (`BranchEnd::Clipped`), again at the roots of a quartic;
everything inside `within` is returned and a loop inside it stays
closed. Which operand is walked is a rule on the two surfaces — parallel
rulings before a cone's, the smaller radius or narrower cone first, then
a circular section before an elliptic one, then the frames coordinate
by coordinate — so swapping the arguments changes
nothing, bit for bit.

### Torus traces

`trace_torus(a, b, tol) -> Result<SectionTrace, GeomError>` is the exact
section of a torus with a plane, a cylinder, an elliptic cylinder, a
cone, a sphere or another torus, in any pose, before any fit (ADR-0019).
There is no ruling to walk, so the torus's own parametrisation goes into
the other surface's implicit polynomial: `f(u, v) = 0` over sixteen
quarter-turn patches, each a tensor Bernstein polynomial in the
half-angle chart of its quarter, of bidegree (2, 2) against a plane,
(4, 4) against a quadric and (8, 8) against a torus. Every component of
the section either turns in `u` or winds round the torus and crosses
`u = 0`, so the turning points — the common zeros of `(f, f_v)`, isolated
by subdivision and each certified alone in its box — and the isolated
roots of `f(0, ·)` seed all of them: the branch structure is proven, not
sampled, as the ruled tracer's is. A branch is graphs `v(u)` joined
through their turning points by the same parameter, each stretch proven
in a cell of its own on the polynomial's coefficients before its root is
followed. Within a thousandth of a radian of a turning point a graph is
walked in `v`, not in `u` — `v` from the square root of the offset, `u`
the root along that `v`, well conditioned where the root along `u` moves
by `√ε` for a rounding `ε` — so two arms meet at the turn in one point
and the branch is continuous through it, as the ruled tracer's anchored
discriminant makes its own; every point of it is on the torus **exactly** — `uv(t)` is its
(u, v) there, unwrapped across both seams and `None` for a ruled branch —
and on the other surface to rounding. A critical point of the other
surface's distance over the torus that is within `tol.linear` of zero is
a **singular point**, taken out by a bump in the Hessian's own metric
(ADR-0019) so that the branches through it end at it exactly; an
isolated one is a touch. A tube circle of the torus that lies on the
other surface within `tol.linear` — a pipe elbow against its pipe, a
sphere or a cone about the tangent to the centre circle — is a factor of
the polynomial, and comes back as one of `SectionTrace::circles`: an
exact `Curve::Circle` on the torus whose `t` is the torus's `v`,
`tangent` where the two do not cross along it, with the rest of the
section traced on the quotient and cut at the circle. A torus is
compact, so `within` is no part of this and every branch is returned
whole. Which of two tori is walked is a rule on the two surfaces — the
smaller over all (`R + r`), then the smaller tube, then the frames
coordinate by coordinate — so swapping the arguments changes nothing,
bit for bit. The poses it refuses are named (`SectionFault`, ADR-0019)
and of measure zero: two tube circles with more of the section besides,
a circle not held to the tolerance wherever the rest is traced, turning
points `f64` does not tell apart, a continuum of them, and a singular
point crowded by another, by a turning point or by a tube circle.

### Sections in a NURBS chart

The same walk runs over a `Nurbs` surface (ADR-0061; crate-private, behind `trace_section`): each
Bézier patch of the surface (its knot spans) goes into the other
surface's implicit polynomial, a tensor Bernstein polynomial of bidegree
`(d·p, d·q)` for the other surface's degree `d`, and the torus's
isolation, cells and singular-point bump run on it unchanged
(`PatchedSection` behind a `Chart`, the torus's quarters or the surface's
spans). The domain is not extrapolated: each direction is mapped onto
`[0, 2π]`, a direction that closes (`NurbsSurface::closure`, periodic or a
clamped full turn) closes over it and merges its patches across the seam,
and a branch that reaches an edge of a direction that does not close ends
at the root of `f` along that edge line, the equation the edge's own curve
meets the other surface by; every such root seeds a march. A branch that
comes nearer such an edge than its polynomial's rounding can sign, the
line down to the edge within the tolerance of the other surface, runs
aground: it follows the edge line while that is within the tolerance, to
an edge root's arm, an isoline's foot or a root along the line, and ends
there, on the edge within the tolerance (ADR-0061, step 10d's amendment). A whole row or
column of the surface on which `f` vanishes (a ruling on a cylinder, a rim
on a plane) is returned as the exact isocurve (knot insertion, no fit) and divided out of its patches, as a tube circle
is; when its control points are one point (a collapsed row) it is a
`MeetPoint`, not a curve. A patch on which `f` vanishes throughout is
flush with the other surface and is `Unsupported`. A crossing of the
section on an edge of the domain is traced from a cell cut at the edge,
its arms beyond it none. A section that touches an edge and does not
enter the domain there is a `MeetPoint`, or, where rounding cannot sign
`f` along a stretch of the edge, that stretch of the edge's own line,
tangent, within the tolerance. A section turning at a knot of `v` where
the surface is only continuous, one touching an edge and entering the
domain there, a crossing at a corner, and isolines of both directions at
once are refused by name (`SectionFault`). Against a twin (`Surface::to_nurbs`) of each analytic
kind the section is the closed form's, within the fit fraction.

### Fitted sections

**A section that is no conic is a fitted `Curve::Nurbs`** (ADR-0018);
the exact form is never stored. Each branch of the trace is fitted at
its own parameter by `fit_curve`, or `fit_curve_periodic` when it is a
loop — so a closed section is one periodic B-spline with no joint, which
the pave model cuts at its paves only — of degree `SECTION_FIT_DEGREE`
(5, measured: the fewest control points where two cylinders meet at a
small angle, the longest fits there are, and the pcurves' degree),
until the fitted point is nowhere farther than `SECTION_FIT_FRACTION` (a
quarter) of `tol.linear` from the exact branch at the same parameter —
from the stretch of the line the branch's root was found along, a
ruling or a tube circle, on which the other surface's value vanishes in
`f64` (`SectionBranch::distance`): the branch's own precision, rounding
wherever that line crosses the other surface at an angle, and up to
`3·10⁻⁶` along the section where it runs a hair from tangent, which the
walked angle's last digit then moves the root by.
That bounds each surface's distance too — a projection's distance is
1-Lipschitz, so the fit is no farther from either surface than the
branch is, which is rounding away from a singular point's reach, plus
that quarter — and it holds what the two surfaces alone do not: where
they meet at an angle `θ`, a point `ε` off both can be `ε / sin(θ/2)`
across from the section. So the edge's tube holds the true section at
every meeting angle, and two fits of one section — traced in two
regions, or by two operations — are within half of `tol.linear` of
each other (ADR-0022, amending ADR-0018 and ADR-0019). The fraction is a
quarter because each face's pcurve is fitted to the 3D curve
afterwards, can come no nearer it than it is to the face, and is
accepted at half of `tol.linear` ([tolerances](../DATA-MODEL.md#tolerances)). The
branches keep the tracer's order, orientation and parameter, which
depend on the two surfaces alone, so swapping the operands gives the
result bit for bit; each is a `Crossing`, and each singular point is a
point of the result — a `Touch` where it is isolated, a `Crossing` where
branches end at it, the one case where a point of a `Meets` lies on its
curves. The region bounds only what runs to infinity: the closed forms
ignore it, and a caller intersecting several pairs on the same two
surfaces passes one region to all, so they get one curve — a boolean
the overlap of its operands' boxes grown by its own diagonal, S5 the
overlap of the two faces' boxes; a torus section ignores it. Every pair
of analytic surfaces is decided in every pose, the spiric sections and
the interlocked tori among them; the tracers' refusals (`SectionFault`)
remain, poses of measure zero — two cones sharing an apex or a ruling, a
cusp of the section, a torus pose of ADR-0019's list — and S5 lists
those pairs as unchecked. A tube circle of a torus section is the one
curve of a `Meets` that is exact and still only within `tol.linear` of
the other surface, the tolerance it was accepted in, as a point of a
`Meets` is; every other conic is a closed form and lies on both surfaces
to rounding. The Villarceau circles of a bitangent plane are not one of
them: they come back as the fitted arms the tracer finds through that
pose's two singular points (ADR-0019).
