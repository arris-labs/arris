# Surface representation

[Data model](../DATA-MODEL.md#surfaces)

## Variants and parametrisations

```rust
pub enum Surface {
    Plane            { frame: Frame },
    Cylinder         { frame: Frame, radius: f64 },
    EllipticCylinder { frame: Frame, major_radius: f64, minor_radius: f64 },
    Cone             { frame: Frame, radius: f64, half_angle: f64 },
    Sphere           { frame: Frame, radius: f64 },
    Torus            { frame: Frame, major_radius: f64, minor_radius: f64 },
    Nurbs            (NurbsSurface),
}
```

With `O, X, Y, Z` the frame and `c = cos`, `s = sin`:

| Variant | `P(u, v)` | Domain | Periodic | Seam / singularity |
|---|---|---|---|---|
| Plane | `O + u·X + v·Y` | ℝ² | — | none. Normal `Z` |
| Cylinder | `O + R(c u·X + s u·Y) + v·Z` | u ∈ [0, 2π), v ∈ ℝ | u, period 2π | seam at u = 0, the line through `O + R·X` along `Z` |
| EllipticCylinder | `O + a c u·X + b s u·Y + v·Z`, `a ≥ b > 0` | u ∈ [0, 2π), v ∈ ℝ | u, period 2π | seam at u = 0, the ruling through `O + a·X`; `X` is the section's major axis. What an extruded elliptic profile segment sweeps (ADR-0014) |
| Cone | `O + (R + v·s α)(c u·X + s u·Y) + v·c α·Z` | u ∈ [0, 2π), v ∈ ℝ | u | seam at u = 0; apex at v = −R / s α, a degenerate edge. `α` ∈ (0, π/2) is the half-angle; `R` the radius at v = 0 |
| Sphere | `O + R c v (c u·X + s u·Y) + R s v·Z` | u ∈ [0, 2π), v ∈ [−π/2, π/2] | u | seam at u = 0; poles at v = ±π/2, degenerate edges |
| Torus | `O + (R + r c v)(c u·X + s u·Y) + r s v·Z` | u, v ∈ [0, 2π) | u and v | seams at u = 0 and v = 0; `R, r > 0` (ADR-0080): a face lies on the regular band, where `R + r c v` exceeds the face's tolerance, and can reach the axis only at a torus pole (ADR-0092). At a pole of a horn (`R = r`) or spindle (`R < r`) torus, a degenerate edge holds the singular row `R + r c v = 0` |
| Nurbs | Piegl & Tiller, rational; clamped or not ([NURBS](nurbs.md)) | knot range | either, where the knots and net wrap or a clamped direction's end rows are one row (its closure) | as the knots say; a clamped end row that is one point is a collapsed row, a singularity |

Under positive uniform scale by `s`, frame origins, radii and NURBS
control points scale. Axes, angles, knots and weights stay fixed. The
surface's chart image is `(su, sv)` on a plane, `(u, sv)` on a cylinder,
elliptic cylinder or cone, and `(u, v)` on a sphere, torus or NURBS
(ADR-0119).

`Surface::singularities()` lists a surface's singular points as
`Singularity { point, fixed, value }` — the cone's apex, the sphere's two
poles, a horn torus's pole (`R = r`) or a spindle torus's two (`R < r`),
a NURBS surface's collapsed rows — each the row of `fixed` at
`value` that is one point. `pcurve_on` ends a pcurve on one at the row's
own value, and a loop runs along the row there on a degenerate edge;
the STEP reader rebuilds that edge where the file left it out (ADR-0025
§1) by the same list.

The surface normal is `∂P/∂u × ∂P/∂v`, normalised. For the analytic types
that is: plane `Z`; cylinder, cone and sphere radially outward; an
elliptic cylinder outward along its section's own normal `b c u·X + a s
u·Y`, which is never singular; torus outward from the tube. It is the
*surface's* normal; a face's normal is the surface's composed with the
face use's orientation ([orientation](topology.md#orientation)).

The cone's radius grows along `+Z` and nowhere else — `α` is never
obtuse — so a sweep that needs a cone narrowing along its axis places
the cone with `Z` against the axis (`ops::revolve`, 01 §Operations): the
same surface, its `u` running the other way about the axis, which the
pcurves of the rises that cross it carry ([pcurves](pcurves.md)). Every surface a
revolve makes shares that one frame's origin on the axis and its `X`
into the profile's plane, so `u = 0` is the profile plane and every seam
lies in it.

## Offsets and skinned surfaces

`Surface::offset(d)` moves a surface `d` along its own normal (positive
the way the normal points) into a surface of the same kind, keeping the
frame so that `u` and every seam stay put: a plane's origin moves `d` along
`Z`; a cylinder's radius is `R + d`; a cone keeps its half-angle and has
radius `R + d / cos α` at `v = 0` (its `v` moves by `−d tan α`); a sphere's
radius is `R + d`; a torus keeps `R` and has `r + d`. It is `None` for an
elliptic cylinder, a NURBS surface, a non-finite `d`, or a radius that is
zero, negative or negligible relative to the larger magnitude of the
original radius and the offset distance. The radius checked is `R + d`
for a cylinder or sphere and `r + d` for a torus. A torus offset may
reach or pass `R` and form a horn or spindle surface (ADR-0080).
An offset plane requires a representable translated frame.

A NURBS surface's offset has no closed form and is fitted:
`NurbsSurface::offset_fitted(d, over, tol)` (ADR-0062). The result is a
non-rational B-spline of degree at least 3 each way over the parameter
box `over`, within `tol` of `S + d·N` at the same `(u, v)`. The surface's
interior knots are its knots one continuity order lower. Past the
surface's domain the offset is of the end span carried on, which is what
`eval` evaluates there. A distance reaching a principal radius on its side
is refused as `GeomError::OffsetFolds`, a collapsed row in the box as
`Degenerate`, and a fit past `MAX_OFFSET_SPANS` a direction or
`MAX_OFFSET_PATCHES` in all as `Fit(Diverged)`. A cone is offset on the nappe its
normal is outward on; whether a face reaches the axis or the apex the
move carries is the operation's to decide per face, so the cone's
surface-level offset never collapses.

A surface through a family of sections is skinned: `fit_skin(section,
range, degree, tol)` (ADR-0062 §1) takes compatible NURBS sections — one
degree, one knot vector, one count of control points, their weights free —
and fits each control point's homogeneous coordinates `(w·P, w)` along
`v` by least squares, both ends interpolated, refining the knots along `v`
until the surface is within `tol` of `section(v)` at the same `(u, v)` at
every check. A walked blend's surface is the ball's exact arcs skinned
along its spine, each arc two rational quadratic segments, so its
isocurves `u = 0` and `u = 1` are the contact curves.

## Domains, periods and derivatives

A surface's parametric domain is unbounded where the table says ℝ; a face
trims it with loops. Periodic directions are stored as a period, and a
pcurve may run outside the fundamental interval. A trim can cross the
fundamental interval's boundary in its written chart. A face closed around
a periodic direction uses a seam edge to close its loop ([seams and closed faces](topology.md#seams-and-closed-faces)).

A periodic parameter is wrapped, differenced and shifted by one toolkit in
`arris-math` (`wrap_into`, `wrap_angle`, `wrap_signed`, `wrap_offset`,
`shift_nearest`, `shift_nearest_uv`, `shift_into_range`, `period_end`),
which takes the period from the entity (`Curve::period`,
`Surface::period`) and the start of the range from its domain; only
`wrap_angle` is written for `2π`, and says so.

`Surface::eval(u, v)` returns `SurfaceEval { point, du, dv, duu, duv, dvv }`
for every finite parameter, inside the domain or not (a periodic parameter
wraps, and so does a NURBS direction closed without being periodic, by
its domain's length); `normal(u, v)` is `None` where the parametrisation is singular —
the apex, the poles, a zero radius, a NURBS point whose two derivatives
are parallel or vanish — decided to rounding (`arris_math::is_negligible`),
never a direction made of noise. `domain()` gives the intervals in the
surface table, including `[0, 2π]` for a periodic analytic direction,
`Interval::REAL` where the table says ℝ, and the active knot intervals for
a NURBS. `period()` gives the period per direction. For a `Nurbs` it uses
`closure()`, which gives the knots' period or the domain's length where
the direction is closed without periodic knots.

## Projection and chord steps

`Surface::project(p)` returns the nearest point of the whole parametric
surface (both nappes of a cone) as `SurfaceProjection { uv, point,
distance }` by the variant's closed form, with a periodic `u` in `[0, 2π)`
and the sphere's `v` in `[−π/2, π/2]`. Where the nearest point or its
parameter is not unique — the axis of a cylinder, cone or torus, the plane
through a cone's apex, a sphere's centre, a torus's centre circle, an
elliptic cylinder's axis or the strip over the segment of its section's
major axis inside the evolute — the
result is `GeomError::Ambiguous` naming the locus, decided to rounding and
never resolved by a silent choice of parameter. A point on a sphere's axis
off its centre projects to the pole with `u = 0`: the point is unique,
only the degenerate parameter is not. An elliptic cylinder projects
through its section's quartic (`Curve::project`'s), `v` being the height.
A **`Nurbs`** projects by search, not by closed form (ADR-0025 §1;
`NurbsSurface::project`), and the search is *global*: the surface is cut
into its Bézier patches, each bounded from below by its control hull
(the larger of the distance to the hull's box and two support bounds), and
a best-first search halves the patches whose bound is within the best
distance found and hands each small survivor to a projected Newton
iteration that descends inside the patch's own box first, is then released
to its knot span, and takes a step only if it decreases the distance by a
fixed fraction of its slope, so a minimum on a kink between spans is a
minimum of each and a patch beside a corner does not run into a worse
basin. What comes out is every local minimum as near as the
nearest to rounding, and two *distinct* points among them are
`GeomError::Ambiguous` at `AmbiguousLocus::MedialAxis` — the surface's
medial axis, the analogue of a quadric's axis — as is a query with more
patches as near as the best one than the search's budget allows (a
continuum: a sphere's centre). Two parameters that name one point are
reported as the lower: a point on the seam of a closed direction at the
start of its knots, one on a collapsed row (a pole) at the row's own `v`
with `u` at the start of its knots, as the sphere's closed form does, and
a periodic parameter inside its domain. A minimum is located to the square
root of rounding in its parameters and to rounding in its distance. A
parameter within the rounding of the point's coordinates of an end of the
domain is that end.

`Surface::chord_steps(chord, bounds)` gives the largest parameter steps
`[hu, hv]` for which a triangle whose corners lie on the surface within
`bounds` deviates from it by at most `chord`, by the second fundamental
form: `INFINITY` along a flat or ruled direction (both on a plane, `v` on
a cylinder, an elliptic cylinder and a cone), the cone's `u` curvature
read at the radius of the region's far `v` bound, an elliptic cylinder's
`u` step bounded by its major radius, a sphere its radius in both directions and a
torus `R + r` in `u` and `r` in `v`, each with the chord shared between
the two directions, a NURBS the form's three coefficients sampled over
`bounds` and one step for both. What tessellation sizes an edge's samples
and a face's interior grid by.

## Surface feet and distance extrema

**Extrema.** `Surface::feet(p, tol, meter)` returns every foot of `p`, not
only the nearest: `Feet { isolated, continua }` of `SurfaceProjection`s,
each a `(u, v)` where the distance from `p` is stationary on the whole
parametric surface (both nappes of a cone, the full plane). It never
answers `Ambiguous`: where a family of feet is at one distance within
`tol.linear` (the distance varies round it by `2ρ`, with `ρ` the
distance of `p` from the axis), it is a continuum with one foot on it.

| Surface | Feet |
|---|---|
| plane | one, the projection |
| sphere | two, the near and the far on the line from the centre; a continuum at the centre |
| cylinder | two rulings in the meridian plane of `p`; a continuum on the axis |
| elliptic cylinder | those of the section ellipse (`Curve::feet`), at the height of `p` |
| cone | two, the projection of `p` onto each of the two lines the meridian plane cuts the cone in, `d = (±sin α, cos α)` from the apex; a continuum on the axis |
| torus | four, the near and the far foot on the centre circle, each lifted to the tube's two sides `B ± r·n̂`; a continuum on the axis, and the tube's meridian circle when `p` is on the centre circle |
| NURBS | the critical points of its Bézier patches, certified (below), nearest and farthest and saddles alike |

`extrema_curve_surface(curve, surface, tol, meter)` returns every
stationary pair of the distance between a whole curve and a whole surface:
`CurveSurfaceExtrema { isolated, continua }` of `CurveSurfacePair { t, uv,
curve_point, surface_point, distance }`, with `nearest()`. Each surface is
reduced so that the unknowns left are the curve's alone, which the solver
of [curve extrema](curves.md#curve-feet-and-distance-extrema) takes:

| Surface | Reduction |
|---|---|
| sphere, cylinder, torus | an offset of its base (a point, the axis, the centre circle) at `R`: the pairs are those of the curve against the base (`Curve::feet`, `extrema_curve_curve`), each lifted to the two surface points `B ± R·n̂`, at the distances `|d − R|` and `d + R` |
| plane | the critical points of the height above it, the roots of `N · n`, with the curve parallel to it a continuum |
| cone | in the meridian plane of the curve's point the distance to either line is `s = ±ρ cos α − (z − z_apex) sin α`; it is stationary where `±ρ′ cos α = z′ sin α`. The square, `(x x′ + y y′)² cos² α = (x² + y²) z′² sin² α`, is a polynomial of degree `6n − 2` on a Bézier piece (a quadratic on a line); its sign changes and its derivative's are the candidates, each polished on the unsquared equation of the line it satisfies |
| elliptic cylinder | the curve flattened onto the section's plane against the section ellipse; a line along the axis is a family of feet of the point |
| NURBS | `Unsupported` |

Where the curve meets the surface the distance is zero and stationary:
`intersect_curve_surface` supplies those pairs, and a curve on the surface
(`Coincident`) is a continuum at distance 0. Every local minimum of the
squared distance is reported. The stationary pairs that are saddles or
maxima on a whole circle of feet — a curve through the axis of a cylinder
or a cone, through a sphere's centre, or across a torus's centre circle,
where the distance to the surface has a concave kink — are not, unless the
curve runs along the axis or the circle within the tolerance, which makes
the family a continuum.

A NURBS surface's critical points of a field — the squared distance from
`p`, or the height above a plane — are found patch by patch. On a Bézier
patch `S = X / W` the gradient of the field is `W²` or `W³` times a pair of
polynomials in Bernstein form (`A_u = H_u W − H W_u` for the height
`H = n·X − (o·n) W`; `A_u = Σ R_k (X_k,u W − X_k W_u)` for the distance,
`R = X − p·W`, and their `v` twins), whose common zeros
`bernstein_n::common_zeros` isolates and certifies as the line against a
NURBS surface does. A box it cannot certify (a zero that is not simple, one
on a pole's collapsed row) is descended by Newton on the surface itself and
kept where the offset has no component along either tangent beyond
`tol.linear`. Where the isolation gives up (a patch parallel to the plane, a
surface of revolution about the point's axis) each box of the front is
descended the same way, and three or more points of one value are one
continuum. The rounding floors are a multiple of the largest magnitudes
that enter each polynomial. Cost, dev profile (`opt-level = 1`): a point's
feet on a bicubic surface of nine patches 0.7 ms, of twenty-five 1 ms; the
height's critical points 5 and 8 ms; one degree-7 patch 9 ms. A minimum at
a knot where the surface is only C⁰ is a kink of the field, no critical
point: the topology's.

`extrema_surface_surface(a, b, tol, meter)` returns every stationary pair
of the distance between two whole surfaces, away from where they meet:
`SurfaceExtrema { isolated, continua }` of `SurfacePair { uv_a, uv_b,
point_a, point_b, distance }`, with `nearest()`. The meeting, along which
the distance is zero, is `intersect_surfaces`'; two surfaces that meet have
no pair at distance 0, and what is stationary away from it is reported.
A pair is solved in one canonical order (a sphere before a cylinder before
a torus before the rest) and swapped back:

| Pair | Reduction |
|---|---|
| sphere–X | the feet of the centre on X (`Surface::feet`), each lifted to `c ± R·n̂`; a ball on a pipe's axis is the pipe's continuum of feet |
| cylinder–X | the curve–surface pairs of the axis against X, each lifted to `B ± R·n̂` |
| torus–X | the curve–surface pairs of the centre circle against X, each lifted to `B ± r·n̂` |
| plane–plane | parallel within `tol.angular`: a continuum at the gap; otherwise they meet |
| plane–elliptic cylinder | the axis along the plane: the two rulings where the section's normal `(cos u / a, sin u / b)` is the plane's horizontal part, each a family |
| plane–cone | the plane's normal at the cone's half-angle to the axis (`|n_z| = sin α`): the one ruling whose tangent plane is parallel to it, a family; a plane always meets the double cone, and the family is stationary away from the meeting |
| plane–NURBS | the critical heights of the patches (above) |
| cone–cone | coaxial: in each meridian plane the rulings are lines, parallel only when the angles are equal, then a family at `|Δζ| sin α`; off a common axis `Unsupported` |
| elliptic cylinder–elliptic cylinder | parallel axes: the section ellipses' pairs, each a family along the axis; otherwise `Unsupported` |
| cone–elliptic cylinder, NURBS–NURBS, NURBS–any but a plane or a sphere | `Unsupported` for extrema. The intersector [marches NURBS–NURBS intersections](../architecture/intersections.md#nurbs-surface-pairs) (ADR-0068). |

Where the base meets the other surface (`d = 0`) the offset has no
direction `n̂`: if the base lies along the surface (a line in a plane, a
ruling) the offset surface is tangent to it there and the pairs are
`Q ± r·n(Q)` at distance `r`; a base crossing the surface gives none, and a
base through another surface's axis has stationary pairs on its circle of
feet that are saddles or maxima, left out as for a curve. Every local
minimum away from the meeting is reported.

## Surface kinds

`SurfaceKind` is the fieldless twin of the enum, used in errors and
dispatch tables. `Surface::frame()` is the placing frame of an analytic
variant and `None` for `Nurbs`, which is placed by its control points;
`project` onto a `Nurbs` is a search (above). `Surface::to_nurbs(bounds)`
is the part of any analytic surface over a parameter rectangle as an exact
`NurbsSurface` ([exact forms](nurbs.md#exact-forms)). `Surface` and `Curve`
are `Clone`, not `Copy`: the NURBS variants own their knots and control
points.
