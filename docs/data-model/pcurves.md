# Pcurve representation

[Data model](../DATA-MODEL.md#pcurves-curve2)

## Variants and chart transforms

```rust
pub enum Curve2 {
    Line    { origin: Point2, direction: UnitVec2 },
    Circle  { frame: Frame2, radius: f64 },
    Ellipse { frame: Frame2, major_radius: f64, minor_radius: f64 },
    Nurbs   (NurbsCurve2),
}
```

A pcurve is a curve in a surface's (u, v) plane, with the parametrisations
of the 3D table: `O + t·D`, `O + R(c t·X + s t·Y)`, `O + a c t·X + b s
t·Y`. A circle or an ellipse is placed by a `Frame2`, whose handedness is
the direction of traversal: right-handed is counter-clockwise in (u, v),
left-handed clockwise. That is what a `center`-and-radius circle could not
say, and a 3D circle shared by a cap and a wall *is* clockwise on the one
of the two planes whose normal opposes the circle's `Z` — the pcurve keeps
the edge's parameter and the frame records the turn, so the curve is never
reversed ([orientation](topology.md#orientation)). `Curve2::eval(t)` returns `Curve2Eval { point,
d1, d2 }`; `domain()`, `period()` and `kind()` (`Curve2Kind`) follow the
table; `project(p)` returns `Curve2Projection { t, point, distance }` by
the closed forms of the 3D variants in the plane, `GeomError::AmbiguousUv`
at a circle's centre and on an ellipse's ambiguous loci, and by sampling
and bracketed Newton for a NURBS.

A uniformly scaled body maps each coedge's pcurve through its surface
chart and each 3D line's parameter through the scale factor. NURBS knots
follow the edge parameter and control points follow the chart. The image
retains seam offsets. Uses of the same pcurve with the same chart and
edge maps share an image over their union range. A mapped line whose
speed differs from one beyond roundoff is a degree-one NURBS. A conic
whose mapped basis cannot keep its parameter is fitted over that range
at the same parameter. The fit interpolates the range ends and measures
deviation in 3D on each receiving surface (ADR-0119).

## Exact pcurves

`pcurve_on(curve, range, surface, tol)` builds the pcurve, exhaustively
over (curve, surface), and its image under the surface is the curve *at
the same parameter*. On a plane every 3D curve lying in it has an exact
pcurve: a line is a `Line`, a circle a `Circle` and an ellipse an
`Ellipse` whose `Frame2` is right-handed when the curve's `Z` is along
the plane's normal and left-handed when it opposes it, a NURBS a `Nurbs`
with its control points projected (an affine map, so knots and weights
carry over). A line or a conic tilted from the plane by more than
`tol.angular` lies within `tol.linear` of it over the range asked alone
— a piece of an operand edge along a section block on the other face —
and its projection there is not its own shape at its own parameter (a
tilted circle projects to an ellipse), so the projection is fitted, held
to it within `tol.linear` in the plane: off the curve by the curve's own
distance from the plane and no more than that again. On a
cylinder, a circle around the axis is a `Line` at constant v whose `u`
starts at the offset of the circle's `X` from the cylinder's and runs in
the sense of the circle's `Z` against the cylinder's, a line along the
axis is a `Line` at constant u, and an oblique plane section (a 3D
ellipse), or a NURBS, is a sinusoid in (u, v) — not a `Curve2` variant, so
it is fitted (below). The rule: exact where a variant exists, fitted
otherwise, and in both cases the checker verifies the pcurve against the
3D curve ([invariant E4](../DATA-MODEL.md#invariants)). A curve farther than `tol.linear` from the
surface at any of `PCURVE_SAMPLES + 1` parameters over the range is
`GeomError::NotOnSurface` naming the parameter and the distance.

On the surfaces of revolution the exact arms are the six a revolve makes,
each a `Line` in (u, v): on a **cone**, a ruling — the line through the
apex — at constant `u`, and a circle about the axis at constant `v`; on a
**sphere**, a circle about the axis at constant `v` (a parallel) and the
great circle through both poles at constant `u` (a meridian); on a
**torus**, a circle about the axis at constant `v` and a circle of the
tube at constant `u`. A `u` origin is the offset of the circle's `X` from
the surface's, in `[0, 2π)`, running in the sense of the circle's `Z`
against the surface's, as on the cylinder — and `u + π` for a cone's
circle beyond the apex, whose radial factor `R + v sin α` is negative. A
constant-`u` arm's `v` runs with `t` or against it by the turn of the
circle's own axes in the plane of the axis, and a meridian's `v` leaves
`[−π/2, π/2]` where the great circle passes a pole onto the opposite
meridian, which is where the sphere's parametrisation puts it. On an
**elliptic cylinder** (ADR-0014) the exact arms are the two an extrude
makes, each a `Line`: a ruling at constant `u`, the parameter of its
section point, `v` running with `t` or against it by the line's
direction against `Z`; and the section ellipse — centred on the axis,
its `Z` along the axis, its major axis along the surface's `X` either
way, the radii agreeing within `tol.linear` — at constant `v`, `u`
starting at `0` or `π` by its `X` against the surface's and running in
the sense of its `Z` against the surface's, as a parallel does on a
cylinder. On a **NURBS surface**, a boundary curve between coincident pole
rows a period apart has a line pcurve if its rational basis matches the
boundary's and its control points agree within the tolerance (ADR-0092).
Other curves are fitted (below).

## Fitted pcurves and singular points

**The fitted fallback is one, for every surface.** Every other
curve on a cylinder, an elliptic cylinder, a cone, a sphere or a torus —
an oblique section, a small circle about no axis of the sphere, a
Villarceau circle, a traced quartic, any NURBS — and every curve on a
NURBS surface is a `Nurbs` fitted by
`fit_curve2` (below) over the surface's own projection of the curve
(`Surface::project`), held to the curve in 3D. Each periodic parameter —
`u`, and on a torus `v` as well, and on a NURBS surface each direction
with a closure, periodic or closed — is unwrapped along `t`, so a seam
crossing stays continuous and the parameter may leave `[0, 2π)` (the
domain, on a NURBS surface, whose evaluation wraps it back). On a NURBS
surface the curve is on the surface by the global projection's
distance, a start on a seam reads at the knots' start, and a seam's
second use is placed a period along by the caller, as on the analytic
surfaces; the fit's projections start from the unwrapping table's
neighbour by Newton's iteration and fall back to the global search where
that lands farther than the singular band from the curve — the search is
global per call, and a fit asks thousands. The
unwrapping reads a table of `PCURVE_SAMPLES` parameters and halves an
interval over which a parameter swings by a quarter turn, up to
thirty-two times, before it refuses the curve as winding faster than it
resolves: that is what `u` does beside a pole or an apex — by `π` over a
stretch as long as the miss — and the fit follows by halving its spans
there. Measured on a unit sphere at the default tolerance, a small circle
passing a pole fits at every miss from the band below to a hundredth of
the radius: 917 control points just outside the band, 901 at one
tolerance, 767 at `1e-5`, 479 at `1e-3`, 293 at `1e-2`, a quarter of
`MAX_FIT_SPANS` at the worst and 10 to 110 ms. The projection is the only
source of a torus's pcurve, too: the tracer's exact (u, v)
(`SectionBranch::uv`) is the branch's, and the curve an edge carries is
the 3D fit of it, within `SECTION_FIT_FRACTION` of a tolerance of the
branch at the same parameter; the projected pcurve follows the fitted
curve, where the branch's own (u, v) would be off the edge's curve by
the fit's whole deviation.

**A fitted pcurve never runs through a singular point** of the surface —
a cone's apex, a sphere's pole, a horn or spindle torus's pole, a NURBS
surface's collapsed row — where every `u` names one point (on a NURBS surface, every value of whichever
parameter runs along the row). The
decision is a distance: a curve within `PCURVE_SINGULAR_BAND` (a quarter)
of `tol.linear` of the point is on it. A range with that inside it is
`GeomError::ThroughSingularity { curve, surface, t }`, `t` the parameter
of the nearest approach, and the caller splits there; a range that *ends*
there is fitted, and its pcurve ends on the point's own `v` with the `u`
the curve arrives with, the limit along it read from its tangent — on
a surface of revolution as far along it as the curve's middle, where
every distance reads the same, and on a NURBS surface just clear of the
fade below, before the surface bends away from the tangent. The
band is a quarter because a pcurve that ends on the point is off the
curve there by the curve's own miss, which no refinement removes, and the
fit accepts half the tolerance: a quarter leaves the fit the other
quarter, so both sides of a split always fit — and it is how near its
branch, and so its surfaces, a fitted section is held
(`SECTION_FIT_FRACTION`). Within one
tolerance of such an end the curve is carried onto the point, fading out
by four, so that `u` is read as the curve's own end sees it and not as
the point does, to which the miss, however small, is a right angle. A
range may end on the one point twice — a circle through a pole, cut
there, which is what a boolean makes of it — and each end is read on its
own side of the range, half a turn of `u` apart. The exact arms are as
they were: a ruling keeps its one `u` through the apex onto the other
nappe, a meridian its one `u` over a pole — at the sphere's own latitudes
for the range asked, `v = t − π` for the half circle by way of `t = π`
and not the `t + π` the circle's phase alone gives, since a sphere's `v`
is no period of anything and no caller could put a whole turn of it back.
A curve that changes a cone's nappe *beside* the apex — farther
than the band from it and within the tolerance of the surface, which
only a very flat cone has room for — jumps by `π` in `u` and is refused
as winding.

## Section images near a periodic seam

**What a boolean does there** (ADR-0021). A section within the band of
a face's singular vertex is paved by that operand vertex, so no block has
the point inside it and `ThroughSingularity` is never met from a boolean;
the vertex's degenerate edge is paved in turn at each `u` a section edge
arrives with — the node the face's arrangement needs, one vertex standing
for a whole line of (u, v) — and cut there into degenerate pieces on the
same vertex. On a cone *through* also means straight through: a curve
that only comes within the band of an apex turns back there, its tangent
perpendicular to the axis, where one through it leaves along a ruling.
A section that passes the point outside the band and within four polygon
segments of the face's box diagonal (`diagonal × 4 /
MAX_SEGMENTS_PER_PIECE`) is `BooleanReason::BesideSingularity`: the fit above
follows it, and the face's polygons — cut evenly in the parameter, at most
`MAX_SEGMENTS_PER_PIECE` to a piece — do not, built from a miss of `1e-4`
on a ball of radius 2 and not at `1e-5`, for a circle and a traced loop
alike.

## Loop polygons and planar region predicates

**The (u, v) toolkit** is what every algorithm that reasons about a
face's domain shares — the checker's loop, face and body rows,
tessellation, mass properties and classification — and it lives in
`arris-geom` below all of them (decided in M2). `region2`: a loop is a
sequence of `Piece { curve: &Curve2, range, reversed }` walked in order
— `Model::loop_pieces(&Loop)` is the loop's, so the checker's rows,
tessellation and `measure` all ask once —
and `discretise(pieces, chord_tolerance)` is its `Polygon2` — each piece
sampled at the segment count its second derivative bounds the chord
deviation by (`|d2| h² / 8`; a line is one segment, a conic never fewer
than `MIN_SEGMENTS_PER_TURN` per turn and never fewer than
`MIN_SEGMENTS_PER_ARC` — two — however short the arc, so a loop of one
arc and one line keeps the area of its bulge, a NURBS never fewer than
`MIN_SEGMENTS_PER_SPAN` per knot span, and never more than
`MAX_SEGMENTS_PER_PIECE`, the deviation achieved reported by
`chord_deviation()`; `f64::INFINITY` asks for the minimum counts, enough
for a sign) with the pieces taken as written in their chosen chart.
`Polygon2::from_points` is the same ring from points a caller sampled
itself, as tessellation does at the parameters its 3D edges were
discretised at. Over the polygon:
`signed_area()` (shoelace), `winding_number(p)` by `orient2d` crossings
(zero outside, `±1` inside by the turn), `contains(p)` exactly on a
segment, `gaps()` between consecutive pieces (L2), and
`self_intersections()` / `intersections(&other)` over
`segments_intersect`, exact through `orient2d` with touching counted
(L5, S5). The discretisation records each segment's source piece for
L5's circular trim comparison (ADR-0096).
`Curve2::speed_bounds(range)` bounds `|du/dt|` and `|dv/dt|` over a range,
exact for a line, the radius (the major radius) for a conic, and sampled
for a NURBS.

`region2::point_side(polygons, p, boundary_tolerance) -> Side::{Inside,
Outside, Boundary}` is where a (u, v) point lies with respect to the
polygons of a face's loops: within the tolerance of any segment is
`Boundary`, and otherwise the sum of the winding numbers decides. The
tolerance is a distance in the parameter plane and is the caller's — the
checker passes the model's parametric tolerance scaled to the surface, a
boolean the face's tolerance converted the same way; nothing in `region2`
knows the model. `region2::SideIndex::new(polygons)` reads a region once
so that `side(p, boundary_tolerance)` is `point_side`'s answer for every
finite point, taken from the segments filed under strips of `v`: the
winding from `p`'s own strip, which holds every segment that could cross
the ray, and the boundary test over the strips the band meets and one
more either side, which absorbs the distance's rounding. `FaceDomain`
holds one per face. `FaceDomain::side` tests the whole-period translates
of a query that can reach the face's trim box padded by the boundary
band. For each periodic axis, it computes the inclusive integer shift
bounds directly and rounds them outward (ADR-0100).
It returns `Inside` in preference to `Boundary`, and
the first shift that produced that verdict, trying `u` as the outer axis
and each axis by increasing absolute shift, positive before negative at
equal distance. `winds_around` uses the same search with zero padding
and asks whether any translated point has nonzero winding.

`region2::interior_point(polygons, clearance)` is a
point strictly inside the region and further than `clearance` from every
segment: a horizontal is cut by the segments into spans, the spans whose
midpoint has a non-zero winding number are the inside ones, and the
widest of those that clears the segments gives its middle. The height
is the midpoint between two consecutive distinct vertex heights — never
a vertex's own, so the line runs along no segment and through no vertex
— the one nearest the polygons' mid-height first and the next ones
outward when that holds no span at the clearance: deterministic, and
`None` (never a guess) only for a region too thin to hold a point at
that clearance at any of them. A
caller passes the polygons' `chord_deviation` so the point is inside the
*curved* region and not merely inside its polygon; a boolean classifies a
piece there rather than at its centroid, which for a sliver rounds onto
its own boundary (ADR-0004).

## Spatial and chart bounds

`Curve::bounds(range)` and `Surface::bounds([u, v])` are the axis-aligned
box each fills over a parameter range, `None` when a range is not finite.
Exact where the geometry is affine or separable — a line's two endpoints,
a conic's extrema per axis, a plane rectangle's four corners, a
cylinder's sinusoid in `u` and travel in `v` — and an outer bound where
the two parameters multiply (a cone, a sphere, a torus) or where the
geometry is a NURBS, whose control hull of the patch clipped to the range
contains it. `Curve::tight_bounds(range, eps)` gives an outer box with each
side within `eps` of the curve to rounding. It uses the exact bounds of a
line or conic and subdivides a NURBS only where its clipped control hull
extends more than `eps` past the box of evaluated points. Periodic ranges
can cross a seam. `Curve::tight_bounds_with` counts each subdivision against
the caller's meter. At the available numeric precision, a range that cannot
be bounded to `eps` gives `None`. For the checker's and boolean's face pair
culling, `FaceDomain` unions the tolerance-grown boundary boxes with the
surface box over the loops' (u, v) bounds and grows that union by the face's
tolerance. The *tight* box of an entity, `ops::query::tight_bounds`
(ADR-0093), encloses the geometry with each side within the model's default
linear tolerance of a point the entity reaches, to rounding. The query
returns `None` for an empty or unbounded entity and refuses a finite face
or edge it cannot certify as `QueryReason::BoundsUncertified`.

Python's `Model.bounds` uses that query to refine bounded planar faces
with line, conic, nearly degree-elevated line or fitted quintic trims and
eligible conical and ruled NURBS faces with isoparametric trims.
Cylindrical and toroidal faces can use the tight query when they have
bounded quintic pcurves within their knot domains and the other trims
are isoparametric lines. The cylinder's rulings reach their coordinate
extrema on the certified lifted boundary. The torus certificate also
includes stationary extrema on the retained trim region (ADR-0093).
The curve query refines single-span quadratic and periodic quintic edges
(ADR-0130).
It pads vertex points by vertex tolerance and curve boxes by edge
tolerance, then pads the union of
the lifted face and its boundary boxes by face tolerance. Shell and body boxes
union their members, including free vertices and edges. The query attempts
refinement from stored geometry before and after native read-back. The
conservative envelope supplies a box when refinement is inapplicable or
reaches its work or precision limit.

## Chart edits and lifted loop measurements

`Curve2::translated(by)` (and `Frame2::translated`) is the same pcurve
moved in (u, v) with its parameter carried along: how a boolean puts a
section edge's pcurve on a periodic surface into the copy of the domain
the face's loops are written in, by whole periods in each periodic direction.
`integrate::region_integral(pieces, grid, f)` is `∬ f du dv` over
the region by Green's theorem — `∮ G dv` with `G = ∫_{u₀}^{u} f ds` —
where `u₀` is the least `u` sampled on the boundary. It uses
Gauss–Legendre quadrature of `GAUSS_ORDER` points per interval, a
conic piece split at quarter turns and a NURBS at its knots — a
periodic one's repeated by whole periods, since a block of a closed
section wraps past the knots' end (`NurbsCurve2::breaks_within`) — signed by
the loop's turn so holes subtract themselves: `f = |∂P/∂u × ∂P/∂v|` is
an area, `f = P · (∂P/∂u × ∂P/∂v) / 3` summed over a solid's faces with
their use orientation is Gauss's volume (B2, `measure`). The *inner*
integral is split at every break of a `Grid`'s `inner` it crosses — the
surface's own quarter turns or knots, repeated by its period, so a
feature of the integrand there is an interval's end and never its
middle — at most `MAX_INNER_INTERVALS` (4096, a fitted surface's most spans) intervals, beyond which it falls
back to that many equal ones: a strip that crosses a whole turn of
`cos u` is not one interval's work, so a caller passes
`integrate::surface_grid(surface)` — quarter turns on the quadrics,
sixteenths on an elliptic cylinder, whose area element `√(a² sin²u + b²
cos²u)` is no trigonometric polynomial and has complex singularities
`atanh(b / a)` off `u = 0` and `π` that a quarter turn resolves to
`1e-7` at an aspect of eighteen and a sixteenth to `1e-11`, a NURBS's
own `u` knots, repeated by its closure — where its derivatives jump at a
knot of multiplicity its degree, which Open CASCADE's converted
quadrics have at every arc's end, and which a grid of its smallest span
anchored at zero put inside an interval, off by `1e-5` of a volume — and
`Grid::NONE` on a plane. With that grid one inner interval integrates
a polynomial in `u` of degree below `2 · GAUSS_ORDER` exactly.
For NURBS, each direction's grid includes its knots and subdivides spans
as needed to give at least as many panels as the degree. A horn torus
also places quarter-turn breaks in `v`. The grid's `outer` breaks split
boundary panels at crossings and at search samples exactly on a grid
line. The sample breaks preserve resolution for nonpolynomial densities
along trims that follow a grid line. A line or NURBS piece with constant
`v` gives `dv = 0`. One with constant `u = u₀` gives `G = 0`. Both
contribute zero and bypass the quadrature (ADR-0105).

Surface measurements integrate each B-Rep loop separately. At an L2
junction with a whole-period difference, the integrator lifts the next
written pcurve into the current chart. A loop with a closed lift joins
the residual gaps adjoining a spline-backed pcurve by straight segments.
An analytic tolerance sewing keeps its original boundary convention,
as does a walk with net period winding. Signed profile integration uses
each supplied contour as written.

## Planar projections and fitted pcurves

`project_to_plane(curve, plane)` is the orthogonal projection onto a plane
for a consumer's sketch (architecture §How a consumer's kernel facade maps on): a point-set projection
whose parameter is the variant's own — a line stays a `Line`, a circle
becomes a `Circle` when parallel and an `Ellipse` otherwise (its
semi-axes the singular values of the projected axes, its parameter the
circle's shifted by a phase), an ellipse an `Ellipse`, a NURBS a `Nurbs`
with its control points projected. A projection that collapses to a
point or a segment is `Degenerate`. Every arm is affine in the
parameter, which is how `ops::query::project_to_plane` carries an edge's
range into the projected curve's: a line's `s = |D'| t` with `D'` the
direction's in-plane part, a NURBS's `s = t`, and a conic's `s = t + φ`,
the phase `φ` read off the image at `t = 0` in the image ellipse's own
frame from the projected point's and tangent's local `x`
(`a cos φ` and `−a sin φ`), which involve the major radius alone and so
stay exact for a conic seen nearly edge-on. The carried conic range
starts in `[0, 2π)` and keeps its length. A range copied unshifted would
draw another arc of the same ellipse.

**Fitting** is `fit_curve2(f, range, degree, deviation, tol)`: a global
least-squares B-spline approximation of `f: t ↦ (u, v)` at the *given*
parameter (*The NURBS Book* §9.4.1) — so the result is same-parameter by
construction and interpolates both ends — with the knot vector refined
where the caller's `deviation(t, fitted point)` exceeds `tol` (checked at
`4p + 4` parameters per span, accepted at half the tolerance so the
result meets it between the checks too). The deviation is the caller's
measure in the caller's units: for a pcurve, the 3D distance between the
surface at the fitted point and the true curve. Refinement is bounded by
`MAX_FIT_SPANS` (4096, a budget and not a tolerance: the loop two
metre-scale tori of nearly equal radii share runs 100 to 170 units and
takes 1000 to 1300 spans at degree 5, where the cylinder pairs take
under 200): beyond it the result is `FitError::Diverged`
(`GeomError::Fit`), never a loop. `fit_curve` is the same fit of a 3D
curve `t ↦ P` into a `NurbsCurve`, for the section curves no exact
`Curve` variant carries. `fit_curve_periodic` fits a closed one over
one period `range` with a *periodic* knot vector instead of a clamped
one: `m` spans, `m` free control points, control point `i` being free
point `i mod m`, so the result's `period()` is `range.length()`, its
image is closed and `C^(p−1)` across the seam by construction, and no
point of the loop is singled out as a joint — nothing is interpolated.
Its normal equations are a band with corners (each free point is
coupled to its `p` neighbours cyclically), solved by the same Cholesky
factorisation kept to the matrix's envelope, whose fill stays inside
it. A curve whose start does not reach its end within the fit's margin
is refused as `FitError::Degenerate` before anything is fitted.
