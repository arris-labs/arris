# 02 — Data Model

What lives in a `Model`: the geometry enums and their parametrisations, the
topology entities and how orientation composes over them, what a pcurve and
a tolerance mean, the invariants the checker enforces, the provenance record
an operation returns, and the native format. The crate boundaries and the
operation contract are in [architecture](ARCHITECTURE.md).

## Conventions

- **Units** are the consumer's. Arris carries no unit; `Precision` (below)
  is what makes a model's numbers meaningful.
- **`f64`** everywhere. Angles in radians. Parameters are `f64`; parameter
  ranges are `Interval` from `arris-math`.
- **Points and vectors** are `nalgebra`'s by alias — `Point3`, `Vec3`,
  `UnitVec3`, `Point2`, `Vec2`, `UnitVec2` — with `nalgebra` re-exported
  from `arris-math` (ADR-0001). A `UnitVec3` is unit by construction and
  that is the only invariant it carries.
- **Frames** are right-handed: `Frame { origin, x, y, z }` with `x`, `y`, `z`
  orthonormal `UnitVec3` and `z = x × y`, built only through validating
  constructors (`Frame::new(origin, z, x_hint)`, `Frame::from_z`, which
  picks `x` by the rule of Open CASCADE's `gp_Ax3(P, N)` so an axis-built
  cylinder seams where the oracle's does, `Frame::from_rotation`, and
  `Frame::from_orthonormal`, which the native format reads a frame back
  through). The first two scale a direction by its largest coordinate before normalising it, so
  an axis given at `1e-154` is as unit as one given at `1`, and
  `Frame::new` refuses a hint that is along `z` to rounding, whose
  residue has no direction. An **`Isometry`** (a rotation then a
  translation) moves an analytic surface or conic through
  `Frame::transformed`. It moves a line by transforming its origin
  and direction, and a NURBS by transforming its control points.
  A **`Frame2`** is the (u, v)-plane analogue. A conic pcurve uses its
  handedness to record the direction of traversal. A **reflection**
  (`arris_math::Reflection`) is not an `Isometry` and gives no
  left-handed frame: a mirrored surface is the same kind over a
  right-handed frame with its `u` reflected (`u ↦ 2π − u` for a quadric, the
  identity for a plane and a NURBS surface), so the reflection lives in the
  parametrisation and never in a frame's handedness (ADR-0031).
- **Tolerances** reach an algorithm as `Tolerance { linear, angular }`,
  derived from the model by `Precision::tolerance()` or from an entity's
  own tolerance by the operation that owns it (§Tolerances). Exact
  predicates (`arris_math::predicates::{orient2d, incircle}`) return a
  `Sign` and take no tolerance.
- **Root finding** is `arris_math::roots`: `quadratic`, `cubic` and
  `quartic` return the real roots in ascending order, each once with
  its multiplicity. `POLYNOMIAL_ROUNDING` bounds the evaluation error used
  to recognize a multiple root at a critical point. `newton_in_interval`
  bisects when the derivative is zero or a Newton step would leave the bracket.
- **Orientation** is the two-valued `Orientation::{Forward, Reversed}` and
  composes by XOR: `Forward ∘ o = o`, `Reversed ∘ o = !o`.
- **Parametrisations match Open CASCADE's `Geom` classes** for the analytic
  types (read from the reference tree, `SEED.md` §8), so STEP round-trips
  without re-parametrising and the oracle's pcurves agree with ours.
- **Ids are typed and generational**: `VertexId`, `EdgeId`, `FaceId`,
  `ShellId`, `BodyId` for topology; `CurveId`, `SurfaceId`, `Curve2Id` for
  geometry; each `{ index: u32, generation: u32 }`, ordered by `(index,
  generation)`. `EntityId` is the enum over the five topological ids (what
  a `Shape` wraps) and `GeometryId` over the three geometric ones (what an
  entity references); each orders by kind, then id. In text dumps an id is
  its kind letter and index, `f3`, with `g<n>` appended for a generation
  above zero. Loops and coedges are not entities (§Topology).

## Geometry

Geometry is stored in the arena once and referenced by id; two faces may
share a `SurfaceId` (the two halves of a split face do). A geometry value is
never modified.

### Surfaces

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
| Nurbs | Piegl & Tiller, rational; clamped or not (§NURBS) | knot range | either, where the knots and net wrap or a clamped direction's end rows are one row (its closure) | as the knots say; a clamped end row that is one point is a collapsed row, a singularity |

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
face use's orientation (§Orientation).

The cone's radius grows along `+Z` and nowhere else — `α` is never
obtuse — so a sweep that needs a cone narrowing along its axis places
the cone with `Z` against the axis (`ops::revolve`, 01 §Operations): the
same surface, its `u` running the other way about the axis, which the
pcurves of the rises that cross it carry (§Pcurves). Every surface a
revolve makes shares that one frame's origin on the axis and its `X`
into the profile's plane, so `u = 0` is the profile plane and every seam
lies in it.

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

A surface's parametric domain is unbounded where the table says ℝ; a face
trims it with loops. Periodic directions are stored as a period, and a
pcurve may run outside the fundamental interval. A trim can cross the
fundamental interval's boundary in its written chart. A face closed around
a periodic direction uses a seam edge to close its loop (§Seams and closed
faces).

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
of §Curves takes:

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
| cone–elliptic cylinder, NURBS–NURBS, NURBS–any but a plane or a sphere | `Unsupported` (the extrema; the intersector's NURBS–NURBS arm marches, below) |

Where the base meets the other surface (`d = 0`) the offset has no
direction `n̂`: if the base lies along the surface (a line in a plane, a
ruling) the offset surface is tangent to it there and the pairs are
`Q ± r·n(Q)` at distance `r`; a base crossing the surface gives none, and a
base through another surface's axis has stationary pairs on its circle of
feet that are saddles or maxima, left out as for a curve. Every local
minimum away from the meeting is reported.

`SurfaceKind` is the fieldless twin of the enum, used in errors and
dispatch tables. `Surface::frame()` is the placing frame of an analytic
variant and `None` for `Nurbs`, which is placed by its control points;
`project` onto a `Nurbs` is a search (above). `Surface::to_nurbs(bounds)`
is the part of any analytic surface over a parameter rectangle as an exact
`NurbsSurface` (§NURBS, exact forms). `Surface` and `Curve`
are `Clone`, not `Copy`: the NURBS variants own their knots and control
points.

### Curves

```rust
pub enum Curve {
    Line    { origin: Point3, direction: UnitVec3 },
    Circle  { frame: Frame, radius: f64 },
    Ellipse { frame: Frame, major_radius: f64, minor_radius: f64 },
    Nurbs   (NurbsCurve),
}
```

| Variant | `P(t)` | Domain | Periodic |
|---|---|---|---|
| Line | `O + t·D` | ℝ | — |
| Circle | `O + R(c t·X + s t·Y)` | [0, 2π) | 2π |
| Ellipse | `O + a c t·X + b s t·Y`, `a ≥ b` | [0, 2π) | 2π |
| Nurbs | rational; clamped or not (§NURBS) | knot range | where the knots and control points wrap |

A uniform scale by `s` maps every origin, radius and NURBS control point
by `s`. A 3D line's range scales with it because its direction is unit.
The other curves' edge ranges and the ranges of degenerate edges stay
fixed (ADR-0119).

The tangent is `dP/dt`, never normalised in the enum's own evaluation; a
line's parameter is arc length because `D` is unit. `Curve::eval(t)` returns
`CurveEval { point, d1, d2 }`; `domain()`, `period()` and `kind()`
(`CurveKind`) follow the table as for surfaces. `Curve::project(p)` returns
the nearest point as `CurveProjection { t, point, distance }`, a periodic
`t` in `[0, 2π)`. A line and a circle project by closed form; an ellipse
through the quartic in `tan(t/2)` of `arris_math::roots`, every candidate
polished so the residual `(p − C(t)) · C′(t)` is zero to rounding. A point
on a circle's axis, at an ellipse's centre, or on the open segment of an
ellipse's major axis inside its evolute (two mirror-image nearest points)
is `GeomError::Ambiguous` naming the locus. A NURBS curve projects by
sampling every span (`2p + 2` parameters each) and bracketed Newton on
the derivative of the squared distance around the best sample, across
the seam of a closed or periodic curve, each bracket read on the one
polynomial piece it lies in — at a knot where the curve is only C⁰ that
derivative jumps, and a bracket across it is left to its halves: the
nearest *local* minimum from that sample, never `Ambiguous` and never a
guarantee against a nearer point the sampling missed.

**Extrema.** `Curve::feet(p, tol, meter)` returns every foot of
`p`, not only the nearest: `Feet { isolated, continua }` of
`CurveProjection`s, each a parameter where the distance from `p` is
stationary. A line has one; a circle two, at `t` and `t + π`, or, where
the distance round the circle varies by at most `tol.linear` (a point on
its axis), one continuum at `t = 0`. An ellipse and a NURBS curve go
through their Bézier pieces (an ellipse's exact rational quadratic arcs)
in homogeneous form, with `Q = X − W·p` and `N = X′W − XW′`. The feet are
the sign changes of `h = Q · N` in Bernstein form, each polished on the
curve and kept where the offset has no component along the tangent beyond
`tol.linear`. A zero of even order changes no sign and is no extremum. A
piece's two ends are candidates too, since a symmetric pose puts a foot on
an arc's end. Feet never answer `Ambiguous`.

`extrema_curve_curve(a, b, tol, meter)` returns every stationary pair of
the distance between two whole curves: `Extrema { isolated, continua }` of
`ExtremumPair { ta, tb, a, b, distance }`. Isolated pairs (minima,
maxima and saddles) are sorted by `ta`, then `tb`. A curve of pairs along
which the distance stays within `tol.linear` (it does: a gradient that
vanishes along a curve leaves the function no way to change) is one
continuum entry with one deterministic pair. `nearest()` is the least of
either kind. The pair is solved in one canonical order of the two curves
(kind, then their defining numbers compared exactly) and swapped back, so
the answer swaps exactly with its operands. The table:

| Pair | How |
|---|---|
| line–line | closed form; parallel within `tol.angular` is a continuum at `ta = 0` |
| line–bounded curve | the line's parameter eliminated, `s = d·(C − o)`; `h = Q⊥ · N` with `Q⊥` the part of `Q = X − W·o` across `d`, as for a point. A line within the tolerance of a circle's axis (`2(δ + R sin θ) ≤ tol.linear`) is a continuum |
| any bounded curve–circle | the circle's own projection eliminates its parameter. With `P′ = A − c`, `Q` its part across the axis and `ρ = |Q|`, the distance to the circle at the near and far foot is stationary where `ρ (P′·A′) = ± R (Q·Q′)`. The square, multiplied out on a piece by `W⁸`, is a polynomial of degree `8n − 2`. Its sign changes, and its derivative's (a zero of both feet's factors at once is of even order), are the candidates, each paired with the foot it is stationary at and polished on both curves. A point of `a` on the circle's axis is paired with the points where `(A − B)·A′ = 0`, or with the whole circle, a continuum, where its tangent runs along the axis. Where `a` crosses or touches the axis, the zeros of its two components across the axis (and of their derivatives, for a touch), bracketed on samples and bisected, are candidates too, since the squared condition has only a double zero there that the subdivision places no closer than its depth. Two circles about one axis within the tolerance are a continuum near and one far |
| ellipse–ellipse, ellipse–NURBS, NURBS–NURBS | the common zeros of `R·N_A` and `R·N_B`, `R = W_B X_A − W_A X_B`, per pair of pieces, by `bernstein_n::common_zeros` (Krawczyk). A zero in the isolation's margin outside the piece's square is the neighbouring piece's. Where the isolation gives up on a curve of zeros, or leaves a box uncertified, the region is searched in one variable along its longer side, the other curve's parameter moved to its foot at each sample. A continuum is a region along which the distance stays within `tol.linear` and the tangential offset within `tol.linear` of zero at every sample; otherwise the derivative's sign changes are bisected into isolated pairs |

Where a piece's polynomial is below its own rounding everywhere (a
near-continuum), it is a continuum by the same test on the exact distance,
or its stationary points are bracketed on the exact residual at 64
samples. Every polynomial's rounding floor is `BERNSTEIN_ROUNDING` times the
largest coefficient of the same polynomial built from the inputs' absolute
values, after both curves are translated to the middle of their control
points. Release-build cost, per pair: about 2 ms for two cubic NURBS of
four spans, 6 ms at degree 5 and 6 spans, 38 ms at degree 15 and 128 ms
at degree 25 (`MAX_DEGREE`), and under 5 ms for any of them against a
circle. Two conics or arcs within a thousandth of a radian of a family of
pairs cost up to 20 ms.

`Curve::chord_segments(range, chord)` is the 3D twin of
`Piece::segment_count` (§Pcurves): how many straight segments approximate
the curve over the range within the chord, by the same `|d2| h² / 8`
bound with the same floors and ceiling.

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
the tracer's `points` (§Curves, below).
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
accepted at half of `tol.linear` (§Tolerances). The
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

### Pcurves (`Curve2`)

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
reversed (§Orientation). `Curve2::eval(t)` returns `Curve2Eval { point,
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
3D curve (§Invariants E4). A curve farther than `tol.linear` from the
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

### Profiles

A consumer's sketch is a value, not a shape: `geom::profile` holds it and
the sweeps of `arris-ops` read it (`docs/ARCHITECTURE.md` §Operations).

```rust
pub struct Profile { plane: Frame, outer: ProfileLoop, holes: Vec<ProfileLoop> }

pub enum ProfileLoop {
    Circle  { center: Point2, radius: f64 },
    Ellipse { center: Point2, major: Vec2, minor_radius: f64 },
    Path    { start: Point2, segments: Vec<ProfileSegment> },
}

pub enum ProfileSegment {
    LineTo(Point2),
    ArcTo     { to: Point2, via: Point2 },
    EllipseTo { to: Point2, center: Point2, major: Vec2, minor_radius: f64, ccw: bool },
}
```

The loops are drawn in the plane's own (u, v) — `origin + u·X + v·Y` — and
carry no orientation: the grammar is one-to-one with a recipe's `profile`
step (`tests/fixtures/README.md`), the consumer's sketch as it is drawn.
An arc is three points: `via` decides its centre, its radius and which way
round it goes. An elliptic arc (ADR-0014) is given its ellipse — `major`
runs from the centre to a major vertex, so its length is the major radius
and its direction the axis, and `minor_radius` the other — and its turn,
`ccw` counter-clockwise about the plane's normal, since with the centre
and axes given only the direction is left to state; a full ellipse is
the loop variant, never a segment.

`Profile::edges(tol)` is the validation and the orientation in one, and
returns one `Vec<ProfileEdge>` per loop — index `0` the outer, the holes
from `1` — in walking order:

| Check | Error |
|---|---|
| a path loop has at least two segments | `TooFewSegments` |
| a path loop's last segment ends where the loop started, within `tol.linear` | `NotClosed { loop_index, gap }` |
| a segment is longer than `tol.linear` — its length for a line, the distance between its ends for an arc, so an arc back to its own start is refused rather than taken for a full circle | `ShortSegment { loop_index, segment }` |
| an arc's `via` is off its chord by more than `tol.linear` | `DegenerateArc` |
| an ellipse's `major` and `minor_radius` are finite and each above `tol.linear` | `DegenerateEllipse { loop_index, segment }` |
| an elliptic segment's start and `to` each lie within `tol.linear` of its ellipse | `OffEllipse { loop_index, segment, distance }` |
| a loop's mean width — twice its area over its perimeter: the width of a long thin rectangle, the radius of a disc — is above `tol.linear` | `ZeroArea { loop_index }` |
| a loop has no retained self-intersection candidate | `SelfIntersecting { loop_index, segments }` |
| no two loops meet | `Crossing { loops }` |
| every hole is inside the outer loop | `HoleOutside { hole }` |
| no hole is inside another | `NestedHoles { holes }` |

After checking the tolerance, the validator runs each loop's structural
checks, then each loop's area and self-intersection, then the checks
between loops. The profile errors name the loop or loops and, where
applicable, the segments by the indices the consumer wrote.
Each loop's polygon at `region2`'s
*minimum* segment counts supplies the initial area and self-intersection
checks, the inter-loop crossing check, and by default the orientation and
containment decisions. Its arcs are their chords.
Within one loop, a candidate between a line and a circular arc clears
when both line ends are inside the supporting disc by more than the
linear tolerance and the rounding allowance (ADR-0097). Consecutive
segments can also pass when the line is certified inside the disc beyond
their shared vertex's tolerance neighbourhood (ADR-0098). The first
remaining candidate reports `SelfIntersecting`. When a loop has a cleared
candidate, the curves' signed area determines orientation and must confirm
the mean width. For containment involving that loop, the polygons can
be refined until their deviations and the linear tolerance fit between
the boundaries. If the refinement cannot certify separation, validation
reports the first cleared candidate of the loop whose winding is queried,
or of the other loop if the first had none (ADR-0099). `GeomError` reaches
the caller as `ProfileError::Geometry` for an inconsistent tolerance or a
failure to place a curve on the profile's plane.

The outer loop comes back counter-clockwise about the plane's normal and
every hole clockwise, reversed from the consumer's order where needed. A
`ProfileEdge` is one segment's 3D `Curve` — a `Line`, a `Circle` whose
`Z` is `±` the plane's normal so the parameter runs from the segment's
start through its `via`, or an `Ellipse` whose `Z` is `±` the normal so
the parameter runs in the segment's turn and whose `X` is the major
axis — its `range`, its exact in-plane `Curve2` (by
`pcurve_on`, so same-parameter and checked), its two endpoints in (u, v),
the `(loop_index, segment)` indices *as the consumer wrote them*, and
`reversed`, which says whether orienting the loop turned it round. A
circle loop is one closed edge over `[0, 2π]` whose one vertex sits at
`center + radius · plane.x`, where the oracle's `gp_Circ` on the plane's
`Ax2` puts it; an ellipse loop's sits at `center + a·X`, the end of the
major axis, where `gp_Elips` puts it. An ellipse is normalised before it
becomes an edge: a `minor_radius` longer than `major` names the same
point set, and the edge's axes are swapped with the frame turned a
quarter turn so `a ≥ b`; radii that agree within `tol.linear` give a
`Circle` edge of their mean radius through the same ends, which deviates
from the ellipse by at most half their difference, so a near-circular
section is always a cylinder with every arm a cylinder has. An elliptic
arc's ends are the ellipse's nearest points to the consumer's, within
`tol.linear`, and a reversed walk turns its `ccw`.

`revolve` refuses a circular path arc tangent to the axis in its interior
with `SweepReason::ArcTouchesAxis { loop_index, segment }`, using the
sketch indices carried by the edge.

A **loft section** is a placed `Profile` a loft passes through
(ADR-0065). `match_sections(&[Profile], closed, tol)` returns a
`MatchedSection` per profile: its loops as `MatchedLoop { nurbs, sources }`,
each loop one closed rational quadratic `LoopNurbs` with a double knot at
every vertex, on the knot vector shared by that loop in every section.
`sources` gives, per matched segment, the consumer's segment it came from,
so a split segment's pieces stay traceable.

A ruled loft keeps a ring at every section and builds a span between
consecutive rings. A smooth loft of three or more sections interpolates
each matched segment through the sections in one span. It keeps both
end rings when open and the first ring when closed.

A **loft section parameter** is the dimensionless `v` coordinate of a
loft section, common to every matched segment of every loop in the
smooth loft. An explicit list for an open smooth loft contains one
finite value per section, strictly increasing from exactly 0 to
exactly 1. The constructed surfaces carry that parameterization. The
topology and native format have no loft-specific parameter field
(ADR-0129).

`Profile::area_and_centroid(tol)` is the region's area and (u, v) centroid
by `integrate::region_integral` over those oriented edges, so the holes
subtract themselves.

`Path { start: Point3, segments: Vec<PathSegment> }` is the other half of
a sweep (ADR-0063): a G1 chain of `LineTo`, `ArcTo { via, to }`,
`Helix { axis, pitch, angle }` (from the current point; its radius is that
point's distance from the axis, the sign of `angle` its sense) and
`Nurbs`. `Path::frames(law, tol, meter)` validates it — `Gap` and
`Degenerate` per segment, `Corner { segment, at, angle }` at any joint or
inner C0 knot whose tangents differ by more than the angular tolerance,
and a path that ends within the linear tolerance of its start is closed
and G1 at the closing joint too — and returns a `FrameField`: a
right-handed `(tangent, normal, binormal)` at every arc length, on every
kind of segment. `FrameLaw::RotationMinimizing` (the default) is closed
form on a line, an arc and a helix and double reflection with step
doubling on a NURBS segment, its error under the angular tolerance;
`FrameLaw::FixedBinormal(d)` is `d` projected off the tangent, pointwise,
and refused as `BinormalAlongTangent` where it runs along it.
`FrameField::motion_at(s)` is the rigid motion from the first frame to the
frame at `s`, the profile's motion; `holonomy()` is a closed path's
return rotation about the tangent.

### NURBS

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

## Topology

### Entities

Five arena entity kinds. Loops and coedges live inside the face that owns
them, because nothing outside a face refers to them: provenance, iteration
and a consumer's topological references name vertices, edges and faces.
The entity structs below live in `arris_topo::entity`; the crate root
holds the *handles* of the same five names (`Body`, `Shell`, `Face`,
`Edge`, `Vertex`: id plus orientation, architecture §The model), since
a consumer holds handles far more often than it reads an entity.

```rust
pub struct Vertex { point: Point3, tolerance: f64 }

pub struct Edge {
    geometry: EdgeGeometry,                 // Curve { curve: CurveId, range: Interval } | Degenerate { range: Interval }
    start: VertexId, end: VertexId,         // equal on a closed or degenerate edge
    tolerance: f64,
}

pub struct Face {
    surface: SurfaceId,
    loops: Vec<Loop>,
    tolerance: f64,
}
pub struct Loop   { coedges: Vec<Coedge> }  // ordered, closed
pub struct Coedge { edge: EdgeId, orientation: Orientation, pcurve: Curve2Id }

pub struct Shell { faces: Vec<Face> }        // the handle: FaceId + Orientation

pub struct Body {
    kind: BodyKind,                          // Solid | Sheet | Wire | General
    shells: Vec<Shell>,                      // handles
    free_edges: Vec<Edge>,                   // handles; wire and general bodies
    free_vertices: Vec<VertexId>,            // general bodies
}
```

A reference that carries an orientation — a shell's face use, a body's
shell or free-edge use — is stored as the handle of that kind, since a
handle *is* an id and an orientation. The fields are private: an entity is
built by its constructor (`Vertex::new`, `Edge::new`, …, which check
nothing) and read through getters, and once in the arena it is never
written. The arena appends it through the raw insert (`Model::raw()`,
test scaffolding that stores a dangling reference as given), the builder
(§Euler operators) or `import`.

- A **vertex** is a point and a tolerance.
- An **edge** is a bounded piece of a 3D curve between two vertices, oriented
  by its curve's parameter direction. `range` lies in the curve's domain
  for a nonperiodic curve. On a periodic curve the range can be in any
  translate and spans at most one period (for example `[3π/2, 5π/2]`).
  A **degenerate edge** has no 3D curve and both vertices are the same
  vertex at a surface singularity (a sphere's pole, a cone's apex, a horn
  or spindle torus's pole) and it
  exists only to give the face's loop a pcurve across the singularity; it
  carries the parameter range of its pcurves itself, since there is no
  curve to take one from (`Edge::range()` is the range of either kind).
  It is used by the one face that closes on it, never as a boundary
  between two (S2), and a revolve makes one per face at a cone's apex,
  a sphere's pole or a torus pole on its axis.
- A **face** is a surface trimmed by one or more loops. The face's natural
  normal is its surface's normal.
- A **loop** is a closed ring of coedges. A **coedge** is one use of an edge
  by one loop: the edge, the direction it is traversed in relative to the
  edge's own, and the pcurve for that use. A loop keeps the face's material
  on the *left* when walked in coedge order with the face's natural normal
  up — outer loops counter-clockwise in (u, v), holes clockwise. There is no
  outer/inner flag; that orientation rule and the winding it implies are the
  whole distinction, and on a periodic surface it is the winding number
  through the period that decides.
- A **shell** is a set of face uses. A shell of a solid body is closed and
  its effective face normals point out of the material.
- A **body** is what operations take and return. `Solid`: every shell
  closed, every non-degenerate edge used by exactly two coedges (S2), no
  edge or vertex used by two shells, and the shells nesting into *lumps* —
  a lump an outer shell enclosing positive volume with the void shells
  whose innermost container it is (B1) — so one solid holds a cavity (a `shell` with no opening: the
  body's faces and the offset's, reversed, ADR-0049), the two halves of a
  split, disjoint pieces, and a piece inside another's cavity (ADR-0006).
  The lumps' interiors are disjoint and their boundaries may touch along
  a curve or at a point (*touching lumps*, ADR-0088). Where the contact
  follows an edge or reaches a vertex of both shells, each keeps its own
  copy (ADR-0090). Lumps whose boundaries cross or share an area cannot
  form a solid. At a four-use edge whose radial pairs bound two material
  sectors, those pairs can reconnect through other edges of the same
  shell. S2 counts all four uses in that shell and boolean assembly
  can return `NonManifold` naming the contact edge. When the incident
  faces stay connected through ordinary two-use edges after removing
  the contact rulings from shell adjacency, assigning the ruling uses
  to different shells would also require breaking those ordinary joins.
  A lump is derived, never stored: `arris_check::lumps(&Model, Body)`
  returns them, and an operation stores a body's shells lump by lump, the
  outer shell first. `Sheet`: open shells
  allowed, every edge used by one or two coedges, a face's effective normal
  is the sheet's front. `Wire`: no faces, only free edges. `General`: any
  mix, including a face used by two shells (a face separating two regions
  of one body) and an edge used by more than two coedges.
  Non-manifold structure is thus representable from day one (`SEED.md`
  §9); sheets are built by `ops::planar_face` (a profile), by the STEP reader
  (a surface model) and by `ops::section` (a planar section), and measured
  by `measure::surface_properties` (area, centroid, inertia, any body) and,
  per face, by `measure::face_surface_properties`;
  `transform` and `mirror` take one and return one of its kind; every other
  operation that needs an inside accepts `Solid` only, and `mass_properties`
  refuses a non-solid as `OpError::Degenerate` with `InputReason::NotSolid`.
  The builder's `finish` builds a `Solid` or a `Sheet` — the open shells
  `assemble_sheet` proves, for an operation whose result has a boundary —
  and no other kind (`ClosureError::Kind`).

### Orientation

A handle is an id and an orientation. A body's shell and free-edge uses,
a shell's face uses and a coedge's edge use carry orientation. Edge
endpoints and free vertices carry vertex ids. Orientation composes by
XOR along the path from the handle down to the entity. The rules use
the *effective* orientation at the end of that path.

- effective face normal = surface normal, flipped if the composed
  orientation down to the face use is `Reversed`;
- effective edge direction = curve direction, flipped by the composed
  orientation down to the coedge;
- a loop of a `Reversed` face is walked backwards, which keeps the material
  on the left of the flipped normal — the convention survives composition;
- a mirror reverses every loop's winding about the outward normal, so the
  effective loop of an image is the reverse of the mirror image of the
  original's: a plane's or NURBS face toggles its use orientation and keeps
  its stored loop, a quadric face keeps its use orientation and has its
  stored loop reversed, each coedge use toggled (ADR-0031).

Entities themselves are never oriented: a surface is never flipped to make
a face's normal point outward, a curve is never reversed to make a coedge
forward. A face used `Reversed` by a shell is the same face, in the same
arena slot, that another shell may use `Forward` from the other side.

### Seams and closed faces

A face closed around a periodic direction uses a seam edge twice in the
same loop, once `Forward` and once `Reversed`,
with two pcurves that differ by the period in the periodic parameter (`u =
0` and `u = 2π` on a cylinder). A full cylinder wall is one face, one loop of
four coedges: bottom circle, seam up, top circle, seam down. The seam edge is
an ordinary edge with an ordinary 3D curve; only its two pcurves know it is
a seam. This is the representation truck lacks and every seam-crossing
algorithm quietly needs: tessellation samples the seam once and the wall's
loop polygon carries the two copies a period apart, so the wall's
triangles use the one run of indices twice and the mesh closes across the
seam by construction (architecture §Tessellation).

A divider between two faces on the same circular cylinder may be removed
by `unify_same_domain` when the two bounded trims develop into one simple
loop in a common chart. The operation retains true seams. At a degree-two
junction exposed by divider removal, two consecutive arcs on the same
circle may be joined if they bound the same two faces. The joined edge
keeps the external endpoints and carries a pcurve on each receiving face
(ADR-0141).

### Euler operators

Entities are immutable and Euler operators mutate; the two meet in
`arris_topo::Builder`. A builder holds one body under construction as a
staging area of vertices, edges and faces in tombstoned slots, edited by
Mäntylä's ten operators (*An Introduction to Solid Modeling*, ch. 9,
adapted to coedges and seams; ADR-0002) and frozen into the arena by
`finish(&mut Model, BodyKind) -> Result<Built, BuildError>`, which
appends every live slot in order inside a transaction and returns the
body with the slot → id maps an operation's provenance is built from. The
builder is the only way an operation makes topology; the raw insert and
`import` are the other two paths into the arena, and neither is an
operation's.

`scale_body` starts with `Assembly::of_body` and `KeepGeometry`, maps
the new specs in source-id order and uses its `BodyIndex` for one-to-one
`Modified` provenance from the source body, shells, faces, edges and
vertices. Its transaction contains the geometry, the topology finish
shared with rigid motion, the Fast image check and the face clearance
check (ADR-0119).

| Operator | Makes / kills | Inverse |
|---|---|---|
| `mvfs(Seed)` | the first vertex, a face with one loop of no coedges at it, the shell | `kvfs()` |
| `mev(at, Strut)` | a vertex and the edge to it, used twice in a row by the loop at `at` — `Forward` away, `Reversed` back | `kev(edge)` |
| `mef(from, to, Split)` | an edge between two junctions of one loop and the face on its left: the edge `Forward` then the coedges from `to` around to `from`; the old loop keeps the rest after the edge `Reversed` | `kef(edge)` |
| `mekr(from, to, Join)` | an edge between two loops of one face, joining them | `kemr(edge)` |
| `kfmrh(kill, into)` | removes a one-loop face on `into`'s surface with the opposite orientation; its loop becomes a ring of `into`; genus + 1 | `mfkrh(face, ring)` |

Every operator keeps `V − E + F − (L − F) − 2(S − G) = 0` (`counts()`;
`G` is the builder's own count of handles), and every operator followed by
its inverse restores the builder byte for byte (`dump()`): a kill leaves a
tombstone the next make of that kind fills, most recently freed first,
and loops are kept canonical — rotated to start at their lowest `(edge,
orientation)` use, ordered within a face by that key, a loop without
coedges first by its vertex — so the state is a function of the content
alone. A kill returns the record its make takes, so undoing is a call.

Positions, not vertices: an operator's place in a loop is `Position {
face, loop_index, coedge_index }`, the junction before that coedge and
the effective start vertex of it, because a vertex may stand at several
junctions of one loop (a seam's, a closed edge's) and only the junction
says which. `coedge_index` runs `0..=len`, `len` being the junction after
the last coedge — the same vertex as `0`, the same insertion point for
`mev`, and for `mef` the split that moves every coedge (`from = to +
len`, from any junction) as opposed to none (`from = to`), which is how a
closed edge splits off a cap on either side. `find_position(face, loop,
vertex)` answers the unambiguous case and names every junction otherwise.

Orientations inside the builder are *effective*: a use is walked as seen
from outside the material with the face's outward normal up, and each
face carries the orientation the shell will use it with (`Seed`,
`Split`). `finish` stores a `Reversed` face's loop backwards with every
use flipped, so every stored loop is counter-clockwise about its
surface's normal (§Orientation) — the cylinder's bottom cap, used
`Reversed`, stores its circle `Forward`. `kfmrh` needs the two faces on
one `SurfaceId` with opposite orientations: two coplanar faces with
opposing outward normals and nothing between them, which is what the
floor of a pocket reaching the bottom face is, and the loop moves with
its pcurves.

Geometry is explicit and the builder never computes any of it: `mev`
takes the new vertex's point, the edge's `CurveId` and range and the
*two* pcurves of its two uses on the current face — a seam is exactly a
strut whose two pcurves differ by the period, and only the caller knows
which use it is drawing; `mef` takes the curve, the range, the new face's
`SurfaceId` and one pcurve per side; every pcurve is `Option` and
`set_pcurve(position, id)` gives or replaces one, since a coedge `mef`
moves to a face on another surface keeps a pcurve id that is no longer
its own, and a strut in a face it will leave has none worth giving.
`finish` refuses a coedge without a pcurve, a loop without coedges, an
edge not used exactly twice in a `Solid` or once or twice in a `Sheet`
(a degenerate edge: exactly once, since no
surface closes on one singular point twice) or twice the same way, a geometry id that
does not resolve, and a `Wire` or `General` kind — each a typed `BuildError`
(`Slot` for a key that names nothing, `Euler` for an operator's refusal,
`Closure` for what `finish` and `assemble` refuse, beside `NotFound` and
`Invariant`), and the model exactly as it was — and never evaluates geometry: the
checker, above this crate, is where the finished body is proven.

**Assembly, and kept ids.** An operation that computes its result's faces
outright rather than reaching them by a sequence of edits — a boolean, a
sweep, a transform — enters the builder through `assemble(&Model, tolerance, Assembly) ->
Result<(Builder, AssemblySlots), BuildError>` instead (ADR-0004). An
`Assembly` is a list of `VertexSpec`s, a list of `EdgeSpec`s and the
body's shells, each a list of `FaceSpec`s, every spec `Keep` (an entity
the model already holds) or `New`, with
`VertexKey`/`EdgeKey` naming either an arena id or a position in the
list; a `New` face's loops are `UseSpec`s in effective orientation, as
the operators take them. A `Keep` face is kept whole — its loops,
pcurves, edges and vertices are the model's, and the edges and vertices
are kept with it. `AssemblySlots { vertices, edges, faces }` gives back
the slot `assemble` assigned to each spec, in spec order — `faces` shell
by shell — so a caller that holds a slot per entity of its own operands
looks an output up as `built.vertices[&slots.vertices[i]]` rather than
zipping the builder's slot order against its own list, which an
`Assembly` interleaving `Keep` and `New` specs need not agree with.

`builder::effective_uses(face_orientation, uses)` walks a loop's coedges
between *stored* order (the loop's own, on its own surface) and
*effective* order (as seen from outside the material, each orientation
composed with `face_orientation`, the whole walk reversed when it is
`Reversed`) — composing an orientation with itself and reversing a list
are each their own inverse, so one function walks both ways.
`FaceSpec::from_face(model, face_use, edge_key)` reads a face whole into
a `FaceSpec::New` through it — the surface, the tolerance, every loop's
uses in effective order, each edge named through the caller's own
`edge_key`. `finish`, `keep_face` and a boolean's own assembly walk
their loops through `effective_uses` directly. `Assembly::of_body(model, body,
remap: &mut impl GeometryRemap) -> Result<(Assembly, BodyIndex),
NotFound>` builds on it to describe a whole body shell by shell with
every entity `New`, its curves, surfaces and vertex points named through
`remap` — the identity, `KeepGeometry`, for a caller that wants the same
geometry; `transform`'s own remap moves each by its motion. `BodyIndex`
maps every vertex, edge, shell and face (its shell and spec index) of the
body read to its spec index in the `Assembly` — what provenance is built
from, once `assemble` returns the matching `AssemblySlots`; `transform`
is `of_body` plus this remap, its own work reduced to the geometry move
alone.

A kept slot *is* the arena's entity: `finish` appends nothing for it and
returns its id, so a face an operation did not touch keeps its `FaceId`
and its provenance records nothing (§Provenance). Structural sharing and
the kept/modified distinction are that one rule. Any operator applied to
a kept slot drops the mark — `canonicalise` and `set_pcurve` clear it —
and `finish` appends that slot instead, so the two entry points compose;
`Builder::dump` writes ` kept f3` on a slot that still carries a mark.
`assemble` proves what the operators would have kept true of each shell:
every loop has coedges and closes through effective vertices, every edge
is used exactly twice and in opposite directions — a degenerate edge exactly
once, the singular point of its face, which no Euler line counts — no arena entity is kept
twice, no shell is empty, no edge is used by and no vertex is an end of
edges of two shells, the faces of each shell are one edge-connected
component, and each shell's Euler–Poincaré line closes at a whole genus,
their sum becoming the builder's — each failure a typed `BuildError`
(`LoopOpen`, `EdgeUses`, `SameDirection`, `Duplicate`, `Empty`,
`EmptyShell`, `SharedEdge`, `SharedVertex`, `Disconnected`, `NotClosed`,
`EmptyLoop`, `NoSpec`, `NotFound`), and the model is only read. How the shells nest is
not the builder's to prove: it is B1's. `assemble_sheet` takes the same
`Assembly` as open shells, for a `Sheet`: an edge other than a degenerate
one is used once (a boundary edge) or twice in opposite directions, and
each shell's line closes at a whole genus once each of its `B` boundary
cycles is capped by a face of one loop, `V − E + 2F − L + B = 2(1 − G)`;
a boundary that touches itself at a vertex counts as one cycle there, so
a shell pinched so does not close. `finish` appends one shell per
shell of the assembly, in order, and `Built::shells` lists them; a face an
operator makes out of another belongs to that face's shell, so a builder
of operators makes one.

### Adjacency and iteration

The arena keeps derived indices, maintained on every append because
entities are immutable: edge → coedges (`CoedgeRef { face, loop_index,
coedge_index }`, the address of a coedge, since loops and coedges are not
entities), vertex → edges (each edge once, a closed edge included), face →
shells. The queries — `Model::edge_uses(edge)`, `vertex_edges(vertex)`,
`face_shells(face)` — are model-wide, in creation order of the referencing
entity, and `NotFound` for an id that does not resolve; an entity shared
by two bodies lists both bodies' uses, and a per-body question filters
through the closure. A reference that does not resolve when its entity is
appended (a raw insert with a dangling id) is not indexed: M1 is where it
is reported. The indices are one value shared by every clone of a model
and copied whole on the first append after a clone, so `Model::clone`
stays O(chunks) and the copy is paid once, by the clone that diverges.
After `retain`, and when a model is read from the native format, they
are rebuilt from the entities in slot order — the same lists, in creation
order for a model that never freed a slot.

`Model::shells(body)`, `faces(body)`, `edges(body)`, `vertices(body)`
iterate in a deterministic order — depth-first over the body's shells,
faces, loops and coedges in stored order, then the free edges, then the
free vertices; each entity once at first visit, so a seam edge appears
once and a face used by two shells appears under the first. Every handle
yielded carries its *effective* orientation, composed by XOR from the
body handle down the path it was first reached by (§Orientation); a
vertex's is the orientation of the edge use that reached it — its
effective start first, then its end — which means nothing geometrically
and is there so every handle composes alike. A free vertex inherits the
body handle's orientation. A reference that does not
resolve is skipped; only the body handle itself is `NotFound`.
`closure(body)` is the same reach as sorted, duplicate-free id lists per
kind, geometry included: what the checker, `import`, `retain` and the
text dump walk. That order is the order tessellation numbers `FaceRange`s
in. Provenance does not follow it: an origin's outputs come in **split
order** (§Provenance), the order the operation added them.

## Tolerances

An entity's tolerance `t` says: the true geometry this entity stands for lies
within distance `t` of the stored geometry — a ball around a vertex's point,
a tube around an edge's curve, a slab around a face's surface. It is a
statement about *this* entity, not about the model, so two edges of one face
may carry different tolerances.

- **Ordering.** For every incidence, `vertex.tolerance ≥ edge.tolerance ≥
  face.tolerance`. The edge's curve endpoints must also lie within the
  tolerance balls of the vertices they name (V2). A point-on-edge query
  uses the edge's own tolerance.
- **Boolean edge images.** Placing a block on another face gives its
  edge a tolerance of at least the receiving face's tolerance. The
  edge also covers its source tolerance and the measured pcurve
  residual. The same maximum is a floor for its endpoint vertices
  (ADR-0113).
- **Growth.** With the uniform scale exception below, an operation never
  emits an entity with a tolerance smaller than that of the input entity
  it was `Modified` from, and it raises a
  tolerance only for a reason it can name: an intersection whose curves
  agree only to `t`, a vertex merged from two points `t` apart — the
  section vertices of a boolean being the connected components of its
  candidate points, two the same when their balls meet, so a vertex's
  spread is the component's and not an accident of the order its points
  were found in (`docs/ARCHITECTURE.md` §Operations) — and a section
  edge whose pcurve is moved to end on such a vertex's own (u, v) on a
  face, where its members lie further apart than the face's tolerance
  and no exact curve meets them all, by the move; and a copy — a
  `transform` or a `mirror` — every vertex and edge above
  `default_tolerance` by `RELATIVE_ROUNDING` of the larger of the body's
  coordinates before and after it, since
  evaluating the moved geometry again rounds every gap at the new scale,
  and a tolerance measured to its gap, as a read one is, would fall short
  of it by a few ulps once the body is moved away from the origin. The
  record of why lives in the operation's tests, not in the entity. A fitted section
  curve is *not* such a reason (ADR-0018, ADR-0022): it lies within
  `SECTION_FIT_FRACTION` of the faces' tolerance of the exact section at
  its own parameter — and so of both surfaces, and of any other fit of
  the same section within twice that — and each pcurve fitted to it
  within that tolerance, so its edge's tube holds the true section and
  the edge carries its faces' tolerance as an edge on a closed-form curve
  does.
- **Uniform scale.** `scale_body` scales each copied tolerance, adds
  image rounding and floors the result at `min_tolerance`. Each edge
  first meets the largest incident face tolerance, then adds the largest
  allowance among its fitted pcurves. Each vertex meets the largest
  incident edge tolerance. A factor of one copies every tolerance as
  stored. The output cap applies to all copied tolerances. When a face's
  proportional tolerance is below the floor or at most the rounding
  allowance, the operation checks its pairs with other analytic faces
  within and across shells. An overlap of coincident interiors at the
  image tolerances that the S5/B1 witness did not find on the source
  pair gives `UnrepresentableScale` with both source faces (ADR-0119).
- **Read from a file**, tolerances are measured, never taken from the
  file's global uncertainty (ADR-0025 §4). The STEP reader rebuilds every
  pcurve, fitting one at the gap where an edge curve lies off its face's
  surface — the fit's tolerance a search step that may pass the cap, the
  gap its pcurve leaves what the cap judges — and where two pcurves of a loop end apart in (u, v) past L2's
  band it ends them on one point (`pcurve_ending_on`) — the seam's end
  where one is a seam, else the vertex's own (u, v), as a boolean ends a
  section edge. What the file leaves implicit and Arris's face needs is
  rebuilt: an edge running through a pole or an apex is split there, two
  loops each wrapping a period of the surface are joined by a seam along
  an isocurve (an edge split where the seam must meet it), and one such
  loop is joined to the singular point on its face's side, as a
  `VERTEX_LOOP` is. Each edge then carries the largest distance of its
  pcurves' images from its curve — sampled at the checker's samples and
  at the `PCURVE_SAMPLES` a fit is held to, each peak past the default
  climbed to its top between them, since a fitted pcurve strays furthest
  between samples and a finer look, the mesh's, finds it there (and a
  closed edge its curve's own gap), and, where its two faces cross at an
  angle whose `1 / sin θ` is at most `SECTION_GROWTH_LIMIT`, its distance
  from the line their tangent planes meet in — the tube holds where the
  faces meet, `d / sin θ` from a curve `d` off one of them (ADR-0059);
  each vertex the largest distance from its
  point to the curves' ends and the pcurves' images there and the span of
  a degenerate edge's image, each face the default; every value is
  floored at `default_tolerance` and raised to keep the ordering. A gap
  past `READ_GAP_FRACTION` of the part's size, or past `max_tolerance`,
  is past the read cap. With `Heal::Off` it is refused (`Refusal::Gap`).
  Healing, the default, grows the entity's tolerance to it up to
  `HEAL_GAP_FRACTION` of the part's size, which `max_tolerance` does not
  bound, and names every vertex and edge past the read cap in the
  body's `ReadBody::healing` record; past that ceiling it is refused
  (ADR-0058). Healing never moves geometry, and provenance is unchanged
  by it. Its other half turns back the walk of a face that disagrees
  with every neighbour on its shared edges, named in
  `ReadBody::healing.turned` (ADR-0058 §4).
- **`Precision`** is the model-wide configuration set at `Model::new`:
  `default_tolerance` (what primitives get), `min_tolerance` (the floor no
  entity goes below), `max_tolerance` (an operation that would exceed it
  returns `OpError::Tolerance`, except a new vertex inside an operand
  vertex's tolerance, which may take up to that vertex's: ADR-0076; a body may hold more, which a healed read
  does, ADR-0060), `angular_tolerance` (radians, for
  parallel/tangent decisions), `parametric_tolerance` (how far a pcurve
  may deviate in (u, v) at unit parametric speed; the checker scales it by
  the surface's parametric derivative, so on a cylinder of radius `r` the
  bound in `u` is it over `r`), and `check_samples` (how many parameters the checker samples
  along an edge). Default values are chosen for a model whose features are
  of order 1–1000 units.
- **Straight edge on a receiving plane.** Entity tolerances supply the
  edge–face coincidence verdict. The angles into the two incident trims
  must have the same sign and each clear `Precision::angular_tolerance`
  to establish a same-side departure (ADR-0095). A circular cylinder can
  supply one of those directions along a straight axial pcurve. At both
  ends, the spatial edge and the pcurve's surface image must lie in the
  plane to coordinate rounding or on the side that trim enters (ADR-0102).
  A convex, inward planar corner can still supply a wall-spanning image
  when its block lies in all three planes to coordinate rounding and
  reaches a crossing of each incident face at both ends of the wall
  (ADR-0103, architecture §Operations).
- **Exterior trim touch on coincident faces.** In the receiving polygon's
  boundary band, an exterior edge–edge hit supplies the outside verdict
  when its parameter on the source edge is in the block's closed range,
  including an equivalent period translate. The test uses the same face
  pair and the recorded hit parameter (ADR-0109, ADR-0110).
- **Tangent ruling of a one-tool cut.** A bounded plane–cylinder contact
  can divide both face arrangements when the tangency holds to coordinate
  rounding and the ruling's ends meet existing section vertices on the
  receiving wall's boundary. The angular tolerance checks the pairing of
  the four kept uses into two material sectors. If the pairs reconnect
  in one lump or cannot be resolved, the cut refuses with
  `TangentContact` naming the two faces (ADR-0101).
- **Torus section at a cylinder ruling.** The ruling lies in the plane
  of the torus's extremal circle to coordinate rounding. The pave must
  lie within the larger incident face tolerance of a resolved
  intersection along the ruling. The support derivatives determine
  the order at that node (ADR-0107). A fitted image uses this
  rule when its source edge also bounds the torus in the source shell
  and the cylinder supports agree to coordinate rounding. A common
  block replacing one boundary piece must preserve the written ruling
  to rounding (ADR-0108).
- **Transverse cylinder section at a cylinder ruling.** The ruling's
  distance to the opposite cylinder's axis agrees with its radius to
  coordinate rounding. The positional test uses the larger incident
  face tolerance along the ruling, from the written pave to the closest
  point to that axis. A resolved support derivative gives the bend
  used to order the section at that node (ADR-0111).
- **Circular cap block beside a tangent end.** Exact winding at the short
  arc's midpoint between the near side crossing and the tangent pave
  certifies that the block belongs to the cap arrangement. At the tangent
  pave, the contact ruling ends on the straight end trim and the circle
  touches that trim to coordinate rounding. A tangent pave on the seam
  uses the seam's written chart points. With a distinct seam pave, the
  long blocks connect the far crossing to the seam and the seam to the
  tangent pave, where the short and long blocks meet to coordinate
  rounding at one interior point in the written cylinder chart. The cap
  has one loop of straight trims and any circular trims that clear the
  cap wedge. The diagonal of the rectangle spanned by the corner, near
  crossing and tangent point bounds the wedge's reach. A circular trim
  must clear that bound by its edge tolerance and rounding (ADR-0116,
  ADR-0123).
  The restored block's tolerance covers both incident face tolerances
  and the pcurve residuals sampled over its own range. Its endpoints
  inherit this floor. A floor above the model ceiling returns
  `OpError::Tolerance` naming the face that exceeds it.
  When an upper bound on the cap wedge's mean width fits within L4's
  chart clearance, the fuse gives the short straight end trim a
  cylinder pcurve interpolating between the arc's chart endpoints. The
  end trim joins the long circular cap block at the tangent pave. The edge
  and vertex tolerances cover the normal retreat and the interpolation
  residual along the tangent. Only the cap endpoint of the neighboring
  ruling moves to the corner. Its planar pcurve continues to the corner
  over one displacement and its tolerance covers the local residual. A
  separate seam keeps its ordinary section paves (ADR-0116, ADR-0123).
- **Plane crossing beside a cylinder seam.** A straight axial seam with
  two pcurves on the same ruling can lie in a crossing plane's
  tolerance band. When their separation exceeds the coordinate rounding
  bound, the seam and the section have distinct incidences. Nearby hit
  and trim decisions use the certified support geometry and the resulting
  entities carry their ordinary tolerances. A retained strip between the
  seam and an axial section must clear L4 in the assembled face's stored
  loop order. A strip at or below the clearance returns
  `OpError::Internal(Fault::Split(SplitFault::NoInterior { face }))`,
  with `face` naming the operand cylinder wall. The boolean rolls back
  its changes (ADR-0112).
- **Inward bore seam beside a tangent plane.** For an inward-facing
  circular cylinder, the plane's parallelism to the axis and its distance
  at the radius must hold to coordinate rounding, with the axis on the
  plane's material side. The two written pcurves must agree with the
  axial seam's spatial ruling to rounding. When both ends of that straight
  seam lie on the plane's material side beyond projected rounding and the
  allowance for line evaluation, the pave builder suppresses seam–plane
  coincidence before it produces endpoint hits or an edge image. The cap
  sections meet at the rim touches.
  A seam lying in the plane to coordinate rounding follows the ordinary
  hit rules (ADR-0122).
- **A circular rim at the end of a tangent ruling.** In a binary fuse,
  an unsplit circular cap can classify on the other cylinder's rim.
  The outward cylinder's axis must be parallel to the cap plane at
  the radius to coordinate rounding. The rim must be concentric
  with that cylinder. To rounding, the tangent hit inside the cap
  must be one end of the bounded ruling, and the other end must have
  an existing crossing section vertex on the cap's rim. The trim
  band can give the same rim verdict even when the sample is offset
  from the tangent hit along the cap plane. It supplies the witness
  edge, while the geometric certificate supplies the exterior
  verdict (ADR-0124).
- **No literals.** A tolerance in an algorithm is the entity's, or a field
  of `Precision`, or a named constant in `arris-math` with a comment. `1e-6`
  in an algorithm is a bug (`.agents/rules/kernel.md`).

Exact predicates (`robust`) decide combinatorial questions — which side of a
2D segment a point lies on, whether a triangle is oriented — on the stored
coordinates; tolerances decide whether two things are *the same*. The two
never mix: a predicate is never softened by a tolerance, and a tolerance
comparison never pretends to be exact.

## Invariants

The list `arris-check` enforces. Each item is a `Violation` variant carrying
the entity (and, where relevant, the parameter or the second entity) and has
a test that constructs the violation through the raw insert API and sees it
reported. The level says when it runs (architecture §The checker). The
list at least covers Open CASCADE's `BRepCheck` statuses (read in the
reference tree) mapped onto this representation.

**Model and references**

| # | Invariant | Level |
|---|---|---|
| M1 | Every id referenced by an entity of the body resolves in this model, with the stored generation | Fast |
| M2 | Every reference a parent in the body makes is in the adjacency index of the entity it names — a coedge in `edge_uses` of its edge, an edge in `vertex_edges` of its vertices, a shell in `face_shells` of its faces. A reference that did not resolve when its parent was appended (a raw insert naming a later id) is never indexed; every other row reads adjacency off the closure itself, so this is the only row about the indices | Fast |
| M3 | Every coordinate, parameter and tolerance is finite | Fast |

**Vertex**

| # | Invariant | Level |
|---|---|---|
| V1 | `Precision::min_tolerance ≤ tolerance` (`max_tolerance` bounds what an operation grows, not what a body holds: ADR-0060) | Fast |
| V2 | For every incident non-degenerate edge, each endpoint of the curve range that names the vertex is within the vertex's tolerance of its point | Fast |
| V3 | For every face the vertex lies on (through any coedge), the surface at the pcurve's end is within the vertex's tolerance of the point | Fast |
| V4 | Distinct vertices of one shell are farther apart than the larger of their tolerances. The two ends of a non-degenerate edge can be closer if they are at different points (E2, ADR-0074 and ADR-0090). A boolean can preserve an unchanged pair from one operand shell. | Boolean result guard and explicit V4 check |

**Edge**

| # | Invariant | Level |
|---|---|---|
| E1 | A non-degenerate edge has a curve and a range of positive length. The range is at most one period long on a periodic curve and is inside the domain on a nonperiodic curve | Fast |
| E2 | An edge with one vertex has its curve endpoints within the edge's tolerance of each other. An edge with two vertices and curve endpoints within that tolerance is accepted if all seven interior samples stay within tolerance of the curve's start. This admits short remnants left by blends (ADR-0074). V2 checks each curve endpoint against its vertex | Fast |
| E3 | Every edge in a body is used by at least one coedge, or is a free edge of a wire/general body | Fast |
| E4 | For every coedge of a non-degenerate edge, the surface evaluated along the pcurve is within the edge's tolerance of the 3D curve at the same parameter (and the rounding of their coordinates, since a tolerance raised to a measured gap, or a body moved rigidly, leaves it there), at `Precision::check_samples` evenly spaced parameters with both ends included when the count is at least two. A count of one samples the midpoint. The pcurve and 3D curve share the edge's parameter and range | Fast |
| E5 | `edge.tolerance ≥ face.tolerance` for every face it bounds; `≤ vertex.tolerance` of both vertices | Fast |
| E6 | A degenerate edge has `start == end` and lies on faces whose surface is singular along its pcurve over its range (the image at `check_samples` parameters spans at most the vertex's tolerance) | Fast |
| E7 | A seam edge has two oppositely oriented coedges in one loop. At both ends and the midpoint of the edge range, their pcurves differ by one surface period in a periodic direction and agree in the other, within the speed-scaled `parametric_tolerance` | Fast |
| E8 | The edge does not self-intersect within its range. An analytic curve over a range E1 accepted cannot; a NURBS is tested as a polyline of `check_samples` points per knot span, with at least two per span, two non-adjacent segments closer than the edge's tolerance being the crossing when more than that tolerance of polyline runs between them and the polyline between them leaves the tolerance ball round the nearer point (around a closed edge, either way) — otherwise they are one stretch of the curve, as a periodic section edge's few units in the last place past its knots' end are, or a read edge bending through its first tolerance's length, whose chord across the bend is shorter than the arc | Full |

**Loop and face**

| # | Invariant | Level |
|---|---|---|
| L1 | A loop has at least one coedge and is closed: coedge *i*'s effective end vertex is coedge *i+1*'s effective start vertex, cyclically. Reported once per loop, at the first junction that breaks | Fast |
| L2 | At each coedge junction the pcurves agree in (u, v) or differ by one surface period in a single periodic direction, within `parametric_tolerance` scaled to the surface speed at the preceding pcurve's end. Every junction outside these bands is reported | Fast |
| L3 | An edge occurs once on a face or twice in the same loop of a periodic face as a seam (E7) | Fast |
| L4 | Each loop's width in (u, v) exceeds the chart clearance. A planar loop of four bounded straight pcurves that join exactly and visit the corners of an axis-aligned rectangle in order uses the shorter side and requires finite, nonzero signed area (ADR-0140). The width of any other loop is twice the absolute area divided by the perimeter of its sampled polygon. The clearance is the smaller of the two bands obtained by scaling `parametric_tolerance` to the surface speed at the polygon's first point. Every face has one positive outer loop per connected component, with each negatively wound hole inside an outer loop. For containment, the checker uses the first polygon vertex of the inner loop clear of the outer polygon. At the finest chord it falls back to the first vertex when none is clear. Two outer loops belong to one component when one contains the other. The checker uses the coarsest polygons that answer beyond their deviation, trying the minimum segment counts, then 10⁶ and 10³ times the chord derived from `parametric_tolerance`, and finally that chord | Fast |
| L5 | The loops of a face do not intersect each other or themselves in (u, v). The sweep uses polygons within `parametric_tolerance` of the pcurves. A crossing within a face vertex's tolerance is a meeting at that vertex. A chord crossing of two planar circular trims that are internally tangent to rounding is a meeting at their shared endpoint when both pcurves reach that vertex within its tolerance and the crossing and endpoint sagittas fit its tolerance (ADR-0096). A crescent whose arcs touch can use one loop through the vertex twice, or an outer loop and a hole through it | Full |
| F1 | The face has a surface and at least one non-empty loop. The checker samples pcurves against the surface's non-periodic domain bounds using the speed-scaled `parametric_tolerance`. It checks a torus face's entire unwrapped `v` hull against the regular band (ADR-0080), allowing a pcurve endpoint on a pole if its neighbor is a degenerate coedge at the same vertex (ADR-0092). It reports at most one F1 fault per face | Fast |
| F2 | `face.tolerance ≥ Precision::min_tolerance` and ≤ every incident edge's | Fast |

**Shell and body**

| # | Invariant | Level |
|---|---|---|
| S1 | Every face use in a shell resolves and no face is used twice by one shell | Fast |
| S2 | In a `Solid` body every non-degenerate edge of the shell is used by exactly two coedges, with opposite effective orientation (the two faces agree on which side the material is); in a `Sheet` by one or two; in `General` by any number. A degenerate edge is a singular point of a surface, not a boundary between two faces — a sphere's pole is used once by the one face that closes on it — so it is not counted here. The orientations pair up in every kind: as many forward uses as reversed, but for an odd count, where exactly one is left over. A `Wire` body's shell is not judged here — B3 says it should have none | Fast |
| S3 | A shell is connected through its edges | Fast |
| S4 | A shell of a `Solid` is closed: no non-degenerate edge with one coedge (S2's exemption) | Fast |
| S5 | The faces of a shell intersect only along their shared edges and vertices: their surfaces' intersection is empty, or every point of it that is interior to both faces is within the tolerance of an edge or vertex they share; two coincident surfaces must not carry faces whose interiors overlap. Surfaces meeting in isolated points (the points of a `Meets`: a touch, or a crossing through an apex) are held to the same rule point by point, and every curve is held to it whether it crosses or touches — a point inside both faces that is not within tolerance of a vertex both faces reach, or of an edge they share, is a violation; the vertex clause covers two cones closing on one apex, or a blend sphere touching a plane at the corner of its contact lines, which share a vertex but no edge. A pair whose boxes — each face's edges' curve boxes and its surface's box over its loops, grown by the tolerances — are apart shares no point and is decided without an intersector; for two nonperiodic unit-weight Bézier faces of degree one or two per axis on the unit square, outward-rounded boxes of dyadic cells that reach their trim rectangles also decide them apart when all cell boxes clear twice the larger face tolerance plus the arithmetic allowances (ADR-0105). Analytic pairs are tested over their exact conics, over the curves a ruled pair's tracer fits in the overlap of the two faces' boxes (ADR-0018) — two blend cylinders on skew axes, a corner's sphere against a blend cylinder off its centre, two cylinders a boolean left meeting in a loop — or over the section a torus's tracer walks in its own parameter plane and fits whole, that overlap ignored (ADR-0019): a pin through the tube of a ring, a bend of pipe tangent to the straight one it runs into along a tube circle, a torus and a torus interlocked. For a plane through a spindle torus's axis, the checker samples the two circular arcs clipped at the poles and adds midpoints between their trim crossings. Analytic pairs the checker cannot resolve remain unchecked. A `Nurbs` face against an analytic one is decided over the section traced in the `Nurbs` surface's (u, v), whole (ADR-0061): a line of it the other surface runs along — a walked blend against the face it is tangent to along a contact, or against the table stripe it shares its end arc with — is divided out and returned exact, a crossing on an edge of its domain is traced from a cell cut at the edge, and a touch of an edge it does not cross is a point, or that edge's line over the stretch rounding cannot sign (a walked blend's contact against the table stripe's cylinder at a concave junction, where they agree to fourth order). At a convex junction the cylinder carried on enters the blend beside that corner, a branch the tracer refuses, and the pair is unchecked. Two `Nurbs` faces are decided over their marched section (ADR-0068), with singular-point descent restricted to the surfaces' open parameter intervals and wrapped across closed directions; a pair with a `Nurbs` face in it is held to the rule at the traced branches' own points, isolines and singular points, never the fits of them. A pair the intersector refuses is still decided apart when the same quartering of the two patches separates them (as for B1, below). What neither decides — the tracers' and the marcher's refusals, poses of measure zero (`SectionFault`), among them the neighbours of a shared edge flush over an area or crowded with singular points — is **unchecked**: listed by `Report::unchecked`, never passed and never a violation | Full |
| B1 | A `Solid` body has at least one shell, and its shells nest into lumps (ADR-0006): every shell enclosing positive volume is an outer shell and every one enclosing negative volume — its effective normals turned into the void — a void, a shell enclosing none being neither; no face of one shell crosses or overlaps a face of another, by S5's test with nothing shared but a touch admitted — a curve or a point where the surfaces are tangent and do not cross (`MeetKind::Touch`, and for a `Nurbs` pair a tangent isoline or an isolated singular point), so lumps may touch (ADR-0088). For containment, the checker considers the first sixty-four candidate points of one shell, starting with vertices and then trying face interiors. The first point that clears the other shell's boundary and yields a ray parity decides containment. Each void's innermost container is an outer shell. An outer shell has either a void as its innermost container or no container. `arris_check::lumps` returns the lumps this proves — each outer shell with the voids whose innermost container it is. A face pair the intersector cannot resolve is **unchecked** unless a fallback proves separation. When one face is NURBS, the fallback quarters the two faces' (u, v) boxes wherever their clipped boxes overlap, down to a 256th of each face across and with a budget of 20 000 boxes. A shell no ray could be classified against is also unchecked. A ray meets every analytic surface by closed form and a `Nurbs` one through its Bézier patches, and one whose hit lands at a cone's apex, a sphere's pole or a torus pole lands on that face's degenerate edge, a boundary, and is abandoned for the next direction — so a shell can still be placed by a subsequent ray (ADR-0008, ADR-0019) | Full |
| B2 | A `Solid` body encloses finite positive volume. Each shell integrates `∬ p · (r_u × r_v) / 3` over its faces, with `p` relative to the center of the shell's vertex box, and sums the fluxes with the effective face-use signs. The reported volume is the sum over shells | Full |
| B3 | A `Wire` body has no shells. Each vertex receives at most two incidences from the ends of its `free_edges`. A closed edge contributes both ends at the same vertex | Fast |

For coincident analytic supports, the S5 and B1 interior overlap witness
samples a deterministic grid over each face's polygon bounds in its
chart, with `max(2, check_samples)` samples per direction. A sample
inside one face witnesses overlap when its surface point projects within
the linear tolerance and into the interior of the other face. Uniform
body scale uses the same witness for its face clearance check (ADR-0119).

**Euler–Poincaré** (every level, reported as one line, never a violation on
its own): `V − E + F − (L − F) − 2(S − G) = 0` with `L` the number of loops
and `S` the number of shells. `E` leaves degenerate edges out: a cone's apex
or a sphere's pole is a singular point of the surface, not a boundary
between faces (S2's exemption), and counting it would give a sphere genus 1
and a cone an odd line; the oracle leaves out the edges Open CASCADE marks
degenerate, so both sides count alike. The line is one type,
`arris_topo::euler::EulerLine`: the checker's report and the dump take it
with `EulerLine::of` over a closure, and `Builder::counts`, `assemble`'s
per-shell test and the fixture lint build it with `EulerLine::new` from
their own counts; a builder counts no degenerate edge either, and `finish` refuses one not used exactly
once. The genus `G` is *derived* from the counts,
as the oracle derives it, so the line cannot fail on its genus; what it
checks is its parity — a count set that leaves a residual of one cannot
come from any closed orientable surface, whatever its genus. `Report::euler`
carries the line, `arris_debug::dump_text` prints it, and every fixture
asserts it. The line is linear in the closure, so it is taken at `Fast` too.

## Provenance

Every operation returns a `Provenance`: which output entities came from
which origins, and how. Three relations, in Open CASCADE's
`BRepTools_History` vocabulary (read in the reference tree), because they
are the three a feature tree needs; and an origin is an input
entity *or a role* — what an entity is to the operation that made it from
nothing — so that every chain has a root (ADR-0002):

```rust
pub enum Relation { Generated, Modified, Deleted }
pub enum Origin   { Entity(Shape), Role(Role) }
pub enum Role     { Box(BoxPart), Cylinder(CylinderPart), Extrude(SweepPart), Revolve(SweepPart), File(FileEntity), Consumer(ConsumerKey), Split(SplitPart), PlanarFace(SweepPart), Sweep(PathPart), Loft(PathPart) }   // exhaustive; SplitPart::Cap(PlaneSide { Positive, Negative })
pub struct PathPart { span: usize, part: SweepPart }   // a sweep along a path: the span (the path's segment) and the part of the sketch
pub struct FileEntity { id: u64, instance: u32 }   // a file's #id, and which placement of it
pub struct ConsumerKey { namespace: u32, key: u64 }   // the consumer's own name, opaque (ADR-0028)

pub struct Provenance {
    generated: BTreeMap<Origin, Vec<Shape>>,   // origin → outputs generated from it, in split order
    modified:  BTreeMap<Origin, Vec<Shape>>,   // origin → outputs that are pieces of it, in split order
    deleted:   BTreeSet<Shape>,
}
```

- **Generated**: the output is a new entity of a *different* kind or role
  built from the origin — the wall of a hole from the tool's cylindrical
  face, an intersection edge from a pair of faces (one record per face;
  `generated_pair(a, b)` is their intersection), the side faces of a
  sweep from the profile's segments, every entity of a primitive from its
  role (`Role::Box(BoxPart::Face(Coord::Z, Side::Max))` is a box's top;
  `BoxPart::Edge { along, sides }` and `BoxPart::Vertex([Side; 3])` name
  the rest; `CylinderPart::{Wall, BottomCap, TopCap, BottomRim, TopRim,
  Seam, BottomVertex, TopVertex}` a cylinder's; both have `Shell` and
  `Body`). A sweep's entities are `Generated` from a `SweepPart` naming
  the part of the consumer's sketch (§Profiles) each came from, with the
  consumer's own indices: `StartCap` and `EndCap` from the profile face;
  `Side`, `StartEdge` and `EndEdge { loop_index, segment }` from one
  segment; `Rise`, `StartVertex` and `EndVertex { loop_index, vertex }`
  from one vertex, `vertex` the index of the segment that starts there
  (a circle loop has segment `0` and vertex `0`); `Shell` (the outer
  shell) and `Body`; and `Cavity { loop_index, segment }`, a void shell
  of a full revolve (ADR-0006) — a hole's (`segment` `0`), or a notch's
  closed from a chain of segments running off the axis and back, named
  by the lowest index the consumer wrote among its segments, so two
  notches of one loop are two names. A
  full revolve has no `EndCap`, `EndEdge` or `EndVertex` — its start
  edges are the seams — and in one a segment perpendicular to the axis,
  which sweeps an annulus of two closed rises, has no `StartEdge` at all.
  A revolve's vertex on the axis sweeps no rise and has no
  `EndVertex`; its `Rise` names instead the degenerate edge of each face
  closing there at a cone's apex, a sphere's pole or a torus pole, and in a full turn
  it has a `StartVertex` only where such a face keeps it; a line
  segment along the axis sweeps no `Side` and has no `EndEdge`, its
  `StartEdge` being in a partial turn the edge both flat ends share and
  nothing in a full turn. A sweep along a path names each entity by its
  span as well, `Role::Sweep(PathPart { span, part })` with span `k` the
  path's segment `k` (ADR-0063 §8): a joint edge between spans `k − 1`
  and `k`, and its vertices, are span `k`'s `StartEdge` and
  `StartVertex`; `EndEdge`, `EndVertex` and `EndCap` are the last
  span's; a `Rise` is the rail one profile vertex runs along over its
  span; and `Body`, `Shell` and a hole's `Cavity` are span `0`'s. A path
  that closes has no caps and no ends, and each hole of its profile
  closes into a `Cavity`. A loft names its entities the same way,
  `Role::Loft(PathPart { span, part })`. In a ruled loft, span `k` runs
  from loft section `k` to `k + 1`, with the last span of a closed loft
  running back to section `0`. A smooth loft of three or more sections
  uses span `0` for the whole loft. Closed lofts have no caps.
  `segment` and `vertex` index the *matched* segments in the loop's
  walk (ADR-0065 §4). A solid a reader reads (ADR-0025) has every
  entity `Generated` from its own file entity, `Role::File(FileEntity {
  id, instance })` — the `#id` and which placement of it an assembly
  makes: the body from its `MANIFOLD_SOLID_BREP` or `BREP_WITH_VOIDS`,
  each shell from its `CLOSED_SHELL`, each face from its
  `ADVANCED_FACE`, each edge from its `EDGE_CURVE` and each vertex from
  its `VERTEX_POINT`. A vertex the reader makes is `Generated` from what
  made it: one where an edge is split — at a pole, an apex or a seam's
  end — from that edge's `EDGE_CURVE`, and the singular point a wrapping
  loop is joined to from its face's `ADVANCED_FACE`. An edge the reader
  rebuilds, which the file has no entity for — a degenerate edge the
  writer left out, or the seam joining a `VERTEX_LOOP` to its face's
  other bound — is `Generated` from its face's entity, and an edge split
  at a pole, an apex or a seam from its `EDGE_CURVE`. A solid a consumer
  builds itself — its own Euler operators or `Builder::assemble` —
  and finishes through `ops::build` has every entity `Generated` from
  `Role::Consumer(ConsumerKey { namespace, key })`, the key the
  consumer's `BuildKeys` gave that entity's slot (ADR-0028). The kernel
  never reads a key: keys need not be unique, so two slots under one key
  are two outputs of one role in slot order, and one key may name
  entities of different kinds.
- **Modified**: the output is a trimmed, split or re-tolerated piece of the
  input, same kind — the box's top face with a circle cut out of it, each
  half of a face split by an intersection curve (one input, several
  outputs), a transformed face. A fillet that runs over an edge (a
  run-over, ADR-0071) `Modified`-splits that edge at the two crossings:
  its outer pieces stay on the face the contact left, its stretch between
  the crossings bounds the rolled face and the face across; the face the
  contact left and the closed-form blend are `Modified` into their cut
  pieces, the face across is untouched, and the rolled face and the two
  crossing vertices are `Generated` from the blended edge.
  In same-domain unification, both input faces are `Modified` into the
  joined face and both fragments of a rim into the joined edge. Changed
  caps and re-tolerated neighbours also keep their source relations.
  Interior dividers and orphaned junction vertices have no image and are
  `Deleted` (ADR-0141).
- **Deleted**: the input has no image of its own kind in the output — the
  part of the tool inside the target, a face swallowed by a fuse.
- **Kept** is not recorded: an entity untouched by the operation keeps its
  id and is simply present in the output body. `Provenance::is_kept(input,
  &model, output_body)` is a query, not a relation.

Every entity of every input body is accounted for: it is kept, or it is
recorded — `Modified` into pieces, `Generated` from, `Deleted`, or both
`Deleted` and `Generated` from (the tool face that is gone and whose
image is the hole's wall); never both `Deleted` and `Modified`, since a
piece is an image; and every entity of the output is a kept input or has
an origin. `arris_topo::provenance::audit_many` checks that rule for a
record with one or more output bodies. The corpus runner calls it on
each body-producing step, including both bodies of a split. The
single-output `audit` delegates to it and is used in operation property
tests.

**Python provenance lookup** uses the handle's typed id after checking
that it belongs to the record's model. Standard operation records use
forward keys, as in the provenance audit. A native body record can
also carry reversed keys. `generated_from` and `modified_from` read the
forward list in split order, then append distinct oriented outputs from
the reversed list in its recorded order. A role selects its own key.
`is_deleted` checks both orientations. `origins` reports distinct
recorded pairs for either orientation of an output, ascending by origin
then relation. Origins and outputs keep their recorded orientations in
lookup results and bulk lists.
[ADR-0126](adr/0126-python-provenance-lookups-use-entity-identity.md)

A boolean writes its record from the pieces as it makes them
(ADR-0004). An entity of an operand whose ids are reused is kept when
nothing at it changed; a face whose loops changed at all — a split edge,
a section edge, a re-tolerated vertex — is `Modified` into its
surviving pieces, a split edge `Modified` into its surviving sub-edges,
a vertex a section vertex re-tolerated `Modified` into the new one, and
whatever has no piece left is `Deleted`. Where the two operands share
an entity within tolerance the result holds it once, from the first
operand: a vertex of B merged into a section vertex that a vertex of A
stands for is `Modified` into A's, and a piece of an edge of B that
shares a common block with a piece of an edge of A is `Modified` into
A's piece. A piece of a face of A lying on a coincident
face of B and kept by the normals is `Modified` from A's face and
`Generated` from B's, B's face `Deleted`. A section vertex that is no
operand's vertex is `Generated` from the edge and the face of every hit
it merges, and from both edges of every crossing (from both faces of
the pair for a section crossing — two section curves of one pair
crossing each other — and for a closed section curve no hit paves); a section edge is
`Generated` from both faces of its owning pair and every face added by
section sharing. A later pair that reuses two existing chart incidences
can query the same edge from either of those faces (ADR-0118).
`generated_pair(wall, cap)` is the hole's rim. At a tangent cylinder rim,
the retained section edges come from both walls and the two rim pieces
are `Modified` from the source rim edge (ADR-0104). An omitted same-side
image leaves the origin of each surviving piece on its operand edge
(ADR-0095 and ADR-0102).
An exterior trim touch that places no image keeps the original edge and
its incident faces wherever no other intersection splits them
(ADR-0109, ADR-0110).
A wall-spanning corner that separates cut lumps gives each lump a copy of
the tool edge and its ends, with provenance from that tool edge
(ADR-0103). On a bounded tangent ruling that separates cut lumps, the two
copies of a new ruling are `Generated` from both faces. When the ruling
reuses a tool seam, the two edge copies are `Generated` from the tool
seam. The endpoint origins follow the ordinary section pave rules
(ADR-0101).
When an ordinary rim ends a tangent ruling and certifies a whole cap
in a fuse, the ruling supplies no output topology. The crossing
section edges are generated from their two cylinder walls, and
the surviving pieces of the cap's rim are modified from its operand
edge. The lower contact vertex has the origins of the crossing pave
(ADR-0124).
The tool of a `cut` keeps nothing: every entity of it
is `Deleted`, and a piece of it that survives — the hole's wall from the
tool's wall, the floor of a blind hole from the tool's cap, whole or not
— is a new entity `Generated` from the tool entity it is a piece of, so
no entity is shared between the tool body and the result. A result
shell — the surviving pieces that share edges, several of them being the
lumps and voids of ADR-0006 — is `Modified` from every shell of a
kept-by-id operand (the target of a `cut`, either operand of a `fuse` or
a `common`) a piece of it came from, and one made of a cut tool's pieces
alone, a cavity, is `Generated` from the tool's shell; a shell of a
kept-by-id operand no result shell came from is `Deleted`. The result's
body is `Modified` from the target's in `cut`, from both operands' in
`fuse` and `common`.

A blend writes its record against the blended edge, with no `Role` of
its own (ADR-0007): the blend face, its two contact edges, its two end
arcs and the four vertices where the arcs meet the contacts are
`Generated` from the edge; each of the edge's two faces, each face
across an end and each corner edge the trim shortens is `Modified` into
its new self; the edge and the two corner vertices it consumes are
`Deleted`; the shell and the body are `Modified` one-to-one, and every
other entity of the body is kept by id. A corner edge a mixed corner
lengthens (ADR-0038) is `Modified` as a shortened one is; at a fan
(ADR-0043) each section and each crossing vertex is `Generated` from the
edge too, and each extra edge crossed is `Modified`. Two blends that share a face
modify it once, into the face rewritten by both. At a miter the two
blends' ends are one edge and two vertices, `Generated` from both edges
they join, so `generated_pair` finds them; the corner's third edge,
shortened, is `Modified`; no face across takes an arc. At a miter of unequal
dihedrals (ADR-0044) the miter curve ends at `m`, a vertex `Generated` from
both edges, and the trim arc from `m` to the third edge is `Generated` from
the wider blend's edge; the narrower blend's far face, which takes the arc,
is `Modified` with the third edge. A chamfer's record
is a fillet's with its end segments in place of the arcs, and two
chamfers at a corner meet in a line recorded as a miter's ellipse is. At a
tangent vertex of a chain the two stripes meet in a junction arc (a chord
for chamfers) recorded the same way: it and its two vertices are
`Generated` from both edges, the third edge, shortened, is `Modified` and
the vertex is `Deleted` — at a vertex of four edges both tangent edges are
`Modified` (ADR-0039), at a split rim's seam vertex its seam (both seams
where both faces turn), and at a vertex of two edges nothing is cut
(ADR-0041); every edge of the chain keeps its own blend face. An
open arc's blend face, its contact arcs and its trimmed ends are
`Generated` from the arc. A
closed edge's blend has no ends: its torus or cone face, its two contact
circles, its seam and the seam's two vertices are `Generated` from the
edge; the edge's two faces and the cylinder's seam, shortened to the
contact, are `Modified`; the edge and its one vertex are `Deleted`. At a
corner of three blends each side of the corner face — a great circle of
the sphere, a side of the triangle — is its blend's end arc, `Generated`
from that blend's edge, and each corner point from the two edges whose
contacts cross there; the sphere or the triangle face, and a sphere's
pole, a degenerate edge, are `Generated` from all three edges; no corner
edge is cut and the vertex is `Deleted`. `audit` holds on every
result. A second blend on a blended body is rooted at an edge the first
kept or modified, so the records composed with `then` name each blend
face from the role its edge came from (`blend/second-fillet`: both blend
faces from the extrude's `Rise`s, the side face both trimmed still from
its `Side`).

A convex fillet across a tangent cap split (ADR-0132) records its one
cylinder and all of its boundary edges and vertices as `Generated`
from both selected edges, so `generated_pair` retrieves them. The
slivers, their arcs and the consumed vertices and edges are `Deleted`.
The retained sides, caps and cone, and their shortened trim edges,
are `Modified`. At a concave wall end on a coplanar cap partition,
the partition is `Modified` into its shortened cap edge and the
tail kept between cap and wall.
When a concave contact crosses a coplanar rim, the original cap face is
`Modified` into the pieces beside the two walls. The rim arcs retained
outside the crossings are `Modified` from their operand edges. The three
contact segments and the crossing vertices are `Generated` from the
selected root (ADR-0132).

The ends a blend can have besides the arcs above record the same way. A
cusp with one edge blended (ADR-0042, an overhang tip's included, ADR-0079)
deletes the cusp vertex and `Generated`-from-`e` its two trim vertices and
the cut between them; the next edge and the third edge, shortened, and the
walls are `Modified`. A cusp of two blended edges `e` and `n` is their
mutual trim (ADR-0084): each stripe's face, contacts and far end are
`Generated` from its own edge; the section edge and the two trim vertices
(`T*` on the shared face, `S` on the spine) are `Generated` from both `e`
and `n`, after each edge's own records, so `generated_pair(e, n)` is exactly
those three; `e`, `n` and the cusp vertex are `Deleted`, the spine (cut at
`S`), the walls and the shared face `Modified`, and no face is added. A
vanishing end that stops short of its vertex (ADR-0074) leaves the edge's
remnant from the vertex to the stripe's last arc as a new edge on the same
curve with the edge's tolerance, `Modified` from the edge, and the old
vertex is kept. A concave end across a flush fan (ADR-0082) has its two trim vertices
and its arc `Generated` from the edge, its two corner edges and the two
pieces they lead to `Modified`, and the vertex and the middle pieces kept; the second corner edge's kept part from the
vertex to its trim is a new edge, `Modified` from that corner edge. A walked
junction that slides onto a seam (ADR-0083) leaves the chain vertex and
its piece of the chain edge `Deleted`; the arc (chord) and its two
vertices are `Generated` from both edges, and each seam and the two faces `Modified`.

A split writes one record for both sides (ADR-0051), audited against the
body as the input and `positive` and `negative` as the outputs
(`audit_many`). The plane is no entity, so a cap face is `Generated` from
`Role::Split(SplitPart::Cap(side))` of its side, a section edge from the
body face it lies on and from that role, a section vertex from the edge it
splits and that role. The body's faces, edges, shell and body are
`Modified` into their pieces on each side, in split order (ADR-0009)
positive side first, and the input body is `Modified` into both bodies. The
sides share no entity: each owns its section edges and vertices and its
cap, so `retain` or a boolean on one never reaches the other, and an entity
the plane does not touch keeps its id on the side it lies on.

A shell writes its record beside the offset's, since it adds what the
offset never does (ADR-0049). A wall face is kept and `Modified` into
itself, and each skin face, edge and vertex is `Generated` from its source.
Each opening is `Modified` into its surviving rim patches and `Deleted`
if none remains (ADR-0128). A shared edge leaves pieces between the rim
patches.
Pieces on the original edge are `Modified` from it. Pieces extending beyond
it on the skin are `Generated` from it. The original edge is `Deleted` if
it is absent from the result and no modified piece survives. The shell
holding the kept faces is `Modified`, a void's second shell is `Generated`
from the body, and the body `Modified`. A body of two shells so made is
one solid with a cavity (§Topology, B1).

When an inward cavity closes below the selected opening (ADR-0127), the
selected cap is kept and `Modified` into itself. Each cavity face is
`Generated` from the retained wall whose shifted support bounds that
face. An inner edge or vertex with a unique exterior parent on the same
set of source walls is `Generated` from that parent. New intersections
are `Generated` from all the source walls defining them.

An offset writes its record against the faces it moved and generates
nothing, since topology is kept (ADR-0048): a moved face — a chosen one or
one dragged along a tangent chain — is `Modified` from its old self on its
new surface, a fixed face whose loop changed `Modified` from itself, and a
recomputed edge or vertex `Modified` from the one it replaced, one to one.
Nothing is `Deleted`; an offset that would delete or split an entity is
refused. A new face takes a new id, so "from itself" reads as "its new
self".

Queries: `generated_from(origin) -> &[Shape]`, `modified_from(origin)`,
`is_deleted(input)`, `origins(output) -> Vec<(Relation, Origin)>` (the
inverse), `outputs()`, `origins_recorded()`, and `Provenance::then(&self,
&next) -> Provenance`, which composes two records so that a chain of
operations (eight cuts of a bolt pattern) reports against the original
inputs: an output of the first that the second modifies is replaced by
its pieces and one it deletes is dropped, with the relations chained
(`Modified` then `Modified` is `Modified`; anything through `Generated`
is `Generated`); one the second generates from stays and gains the
children; an input modified into pieces that are all gone is deleted;
intermediate entities appear nowhere. Composition is associative over
well-formed chains — an output is a new entity, and a record names only
what exists when it runs — up to one order: what later records generate
from an earlier record's pieces comes out as the same sets in a
different order under each bracketing (`docs/BACKLOG.md`). The property
tests check associativity on random chains with that one difference
excluded by name. `Provenance::mapped(&IdMap)` translates a record through the id
map `import` returns, leaving ids the map does not hold (origins in
bodies that were not imported) as they are. `Provenance::rerooted(f)` replaces every role
origin `r` by `f(r)` and touches nothing else: how a consumer roots a
primitive's, sweep's or file's record at its own keys, typically a
`Role::Consumer` that prefixes its key to the operation's part
(ADR-0028). Two roles `f` sends to one concatenate their outputs in the
old roles' ascending order, deduplicated, so the result is deterministic
for any `f`; only an injective `f` keeps `Split(k)` meaning one piece.
Re-rooting commutes with `then` over records whose later steps carry no
role of their own.

**A record crossing models** is `mapped`, and what it cannot say is the
point: an id the map does not hold (an origin in a body that was not
imported) is left as it is, so once the body's entities carry the mapped
ids the writer's foreign ids and the body's own overlap — a writer's
operand face `f2` and the body's own dense `f2` become one value in the
record, and neither a stored flag nor a computed one tells them apart
(ADR-0029's amendment). Body bytes therefore carry the record in the
writer's ids beside the writer → dense map, and `body::read` decides
membership in the writer's ids, where no two entities share one. An
entity the returned `Imported::map` does not hold is foreign
(`Imported::foreign`, ascending, in the writer's ids); the consumer that
sent those entities holds their way back, the `IdMap::inverse` of the map
its own import returned. `Imported::translated(foreign)` puts the whole
record into the caller's ids in one pass over one map — the body's
entities through `Imported::map`, the foreign ones through the map given
— so an id both models use is translated once and once only. The same
overlap is inside one model: importing a body into a model that already
holds entities can send an origin onto an id the body also uses, and
`mapped` alone does not separate them.

**Stability** is what the record is for. Rebuilding the same feature tree
with a changed parameter produces, for each output entity, the same
`origins` chain in terms of the *inputs' roles* (the third hole's tool
face, the top face of the base plate) — because the record is built inside
the algorithm from the entity ids it actually split, not recovered afterwards
by geometric matching, and because the chain ends at a `Role` — the
kernel's name for a part of a primitive, sweep or file, or the
consumer's own key where it built the body or re-rooted the record
(`provenance/consumer-rebuild` holds a consumer's body to that). A consumer's
persistent name is therefore a function of the origins chain, and the
roadmap's acceptance corpus asserts that function is constant across
parameter changes.

**Split order** (ADR-0009). Arris ships no name grammar: a consumer
names from the record, and what only the kernel can give it is the order
of one origin's outputs, which is what `Split(k)` in such a name means.
`generated_from` and `modified_from` list an origin's outputs in the
order the operation added them, deduplicated, and every operation adds
pieces in split order; `PartialEq` compares that order; `mapped` keeps
it; `then` nests what it modifies — piece `i`'s pieces before piece
`i + 1`'s — but the outputs later records generate from a piece lose
the piece they came through, so their order depends on the bracketing
(`then_nests_what_later_records_generate_from_pieces`, ignored,
`docs/BACKLOG.md`). **A face's pieces ascend by
their boundary key**: the sorted, deduplicated origins of the piece's
boundary edges as the record names them — an operand edge for a piece of
one, both faces of the pair for a section edge — compared
lexicographically. Every such origin is an input of the operation, whose
ids a rebuild of the same upstream recipe repeats, so the key reads no
output id and no geometry, and the order holds under every parameter
edit that keeps which entities bound which piece. Two pieces with equal
keys, a tie, are ordered by a point strictly inside each in the origin
face's own (u, v), `u` first, coordinates within the model's parametric
tolerance counting as equal. A tie needs a closed face: the pieces on
either side of a seam are bounded by the same origins, since a piece
never contains a seam — the split keeps a periodic face's seam as a
boundary, so a wall cut with the seam inside one region is three faces,
as Open CASCADE builds it too. A `Generated` list of pieces (a cut tool's
face surviving in several) follows the same order. **An edge's pieces
ascend along its curve**, a closed edge's from its range's start — the
boolean cuts an operand edge at its paves, which come ascending by
parameter, and a closed edge's range is one interval across the seam —
and the section edges one face pair generates are ordered along their
own curve. Edges of one origin on *different* curves are not compared:
a face origin pairs with several faces of the other operand, and the
pairs' own order separates them. The `provenance/split-*` fixtures hold
piece `k` of every split origin to the same neighbours, by role, in
every variant of their recipes — a face's by the faces it shares an edge
with, an edge's by its two end vertices.

**A boolean of N operands** (`cut_many`, `fuse_many`) records one origin per
operand, in the caller's order: the target's (or each fuse operand's) pieces
`Modified`, each tool's entities `Deleted` and its surviving walls
`Generated` from that tool's faces; a section edge `Generated` from both
faces of its pair, and a triple point's vertex — where a section of two
operands crosses a face of a third — from the three faces. Split order runs
operands in the caller's order and then as above, so the ids are a function
of the tool order while the geometry (volume, area, counts) is not; an
entity no tool touched keeps its id (`is_kept`), except in an operand
copied because it shares entities with an earlier one (below). A tool that
misses the target is `Deleted` whole.

**Operands that share entities** (one body split from the other and fused
back) are decomposed with the later one copied (architecture §Operations,
ADR-0087), and the record is written against the caller's ids: an origin in
the copy is its original; an entity of the copy the result keeps is
`Modified` from its original, which the result no longer holds by id — the
one case where an untouched entity does not keep its id. A shared entity is
one input: when the result keeps it by id (the earlier operand's,
untouched) it is kept with no record (`is_kept`), the copy's reading of it
dropped as the stand-in it was; otherwise the pieces of both readings are
its pieces, `Deleted` only when neither left one.

## Native format

`arris-io::native` is `serde` of the `Model` under a version header
(`NATIVE_VERSION`): the `Precision`, then every arena's slots in index
order — each slot its generation and, when live, its entity with its ids
as integer pairs — freed slots included, so the model read back has the
same ids and mints the same next one; the adjacency indices are derived
and rebuilt on the way in. Decoding validates the representations of
frames, NURBS, intervals and precision. The checker still owns geometric
and topological invariants. A dangling reference is stored as written
and is the checker's M1 to report. Deterministic byte-for-byte for the
same model (`BTreeMap`s and the shortest round-trip decimal in JSON). A
model that round-trips through it dumps identically before and after,
with the same ids (`arris-io`'s native tests). Use `to_bytes`/`from_bytes`
over `postcard` for storage or `to_json`/`from_json` for diffs. The schema
is the model; for the whole model a file of another
version is `NativeError::Version`, a refusal, since a version bump there
is a design delta that comes with a migration or with exactly this
refusal. Body bytes take the other road: every earlier version reads.

**Body bytes** (`arris_io::body`, ADR-0029) are the format a body
outlives the release that wrote it in. `body::write` imports one body
into a fresh model under the writer's `Precision` — so its geometry and
topology are dense from zero whatever holes the writer's model had — and
encodes that model with the record as the writer holds it and the map
from the writer's ids to the dense ones, under a `BODY_MAGIC` of eight
bytes and `BODY_VERSION`; `body::to_json` is the same body as one line of
JSON, for diffs. Both are deterministic byte for byte. `body::read`
decodes, migrates an earlier version to `BODY_VERSION` one version at a
time through `body::compat`, refuses a newer one (`BodyError::Version`),
refuses a tolerance below the target's `min_tolerance` (one above its
`max_tolerance` reads, ADR-0060) rather than rescaling it (`BodyError::Precision`, naming the entity in
the writer's ids), imports into the caller's model inside a transaction
and runs the checker at `Level::Full` in every build profile. It returns
the body, the record and the map from the writer's ids to the caller's,
or a typed `BodyError` with the caller's model left as it was. A
version's bytes are frozen: one blessed `.bin`, `.json` and dump per
guard body under `crates/arris-io/tests/body/v<N>/` — together covering
every curve, surface and pcurve kind, a consumer-keyed record and a
boolean's record with foreign origins — is read in the suite forever, so
a change to a type that alters how an old file decodes fails a test
instead of shipping. An entity of the record outside the body (a
boolean's operands) is foreign and stays in the writer's ids
(§Provenance).

The text dump (`arris_debug::dump_text(&model, body)`) is a different
thing: a human-readable, deterministic listing that fixtures store as
`dump.txt` and tests diff. It has no reader and is never a format. Its
lines are: the model's `Precision`; the body with its kind; its shells,
faces, loops and coedges depth-first in iteration order (§Adjacency and
iteration), each handle with its effective orientation (`+f0`, `-e1` —
a seam edge appears twice in its loop, once with each sign), each face
with its surface written out and each coedge with its pcurve; the free
edges and vertices; then `edges` (each once, with its vertices, curve,
range, tolerance and the curve written out) and `vertices` (point,
tolerance) in iteration order; then the Euler line `euler V/E/F/L/S
g<G> = <r>` where `G` is the genus the counts imply and `r` the residual
of §Euler–Poincaré's identity once `G` is rounded down, `0` for a line
that closes. Every number is rounded to `DUMP_DECIMALS` (12) places with
trailing zeros trimmed, so an ulp never shows and a real change does; a
reference that does not resolve is written as its id and `?`, never
skipped, so the dump of an invalid body says where.

## Open questions

None: the last, the quadric intersection curves, is decided by ADR-0018
(§Curves).

