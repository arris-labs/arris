# Sweeps and lofts

[Architecture](../ARCHITECTURE.md#operations)

## Profiles and planar faces

Sweeps take a planar `geom::Profile` — an outer loop and holes of lines
and arcs in a plane's own (u, v), validated and oriented by
`Profile::edges` (data-model §Profiles) — so a consumer's sketch never has
to become topology before it becomes a solid. A sweep's faces are known
outright, so it enters the builder through `Builder::assemble` as
`transform` does, in one fixed order — vertices per loop in walking order
(the start ring, then the end ring), edges (start, end, rises), faces
(start cap, end cap, sides per loop per segment) — so the ids are a
function of the profile alone; every tolerance is `default_tolerance`,
and every entity is `Generated` from a `Role` naming the part of the
sketch it came from (data-model §Provenance, `SweepPart`).

## Revolving a profile

`ops::revolve(m, &profile, axis: Axis, angle, control)` sweeps the profile about
an axis lying in its plane within the tolerances
(`SweepReason::AxisNotInProfilePlane` otherwise): a partial turn with two flat
ends — the profile face, its outward normal against the turn, and its
copy rotated by `angle` — or a full turn with seams when `angle` is within
`angular_tolerance` of `2π` (`SweepReason::AngleAboveTurn` above it,
`NotPositive` at or below zero). The profile lies wholly on one side of
the axis (`SweepReason::ProfileCrossesAxis` across it, `ZeroThickness` within
`default_tolerance` of it everywhere). An arc on an off-centre circle
can sweep the outer sheet of a spindle or horn torus. An arc clear of
the axis sweeps a regular-band face, and an arc meeting the axis at an
endpoint closes at a torus pole (ADR-0092). Interior tangency returns
`SweepReason::ArcTouchesAxis { loop_index, segment }` in sketch order.
An arc sweeping the inner sheet returns `SweepReason::ProfileCrossesAxis`.
An elliptic segment or a full-ellipse loop is `SweepReason::EllipticRevolve`
naming the first of them in the sketch's own order, the surface it would
sweep having no variant (ADR-0014); an ellipse whose radii agree within
`default_tolerance` is a circle edge and sweeps as one. It may
touch the axis: a vertex within `default_tolerance` of it is *on* it and
sweeps no rise — one vertex, shared by both flat ends of a partial turn
and not made in a full turn, since no face keeps it there — and a line
segment with both ends on it lies *along* it and sweeps no face: in a
partial turn the one edge both flat ends share, in a full turn nothing,
so a rectangle with a side on the axis turns into a solid cylinder of
three faces. A face closing at a cone apex or a sphere or torus pole
holds a degenerate edge there in place of the rise, its
pcurve the line at the singular `v` over the rise's range, one per
boundary row, and a full turn keeps the vertex for it: the first
degenerate edges an operation makes, which `Builder::assemble` takes used
once and the Euler line leaves out. A circle within tolerance of
tangency to the axis moves radially by its gap to tangency and seats its
seam at the touch point. The torus face of a partial turn has two
boundary rows a period apart at that one pole vertex. A full turn touching
the axis at a vertex with no segment along it is `InputReason::NonManifold`,
since the surface would touch itself there. A partial turn's flat ends make
that vertex manifold. Every other segment sweeps one face: a segment
parallel to the axis a cylinder, perpendicular a plane (an annulus, or a
sector of one), oblique a cone with its apex on the axis; an arc centred
on the axis a sphere, elsewhere a torus of `R` its centre's distance and
`r` its radius. Every pair of faces a revolve makes shares its axis or
has a plane through it, so S5 and B1 decide them by the meridian arm and
`classify_point` casts against them by the line arms (ADR-0008); a
revolve's faces are all boolean operands, its spheres and tori
included (see [Booleans](booleans.md)). The
surfaces of revolution share one frame: origin on the axis, `X` the unit
radial from the axis into the profile's plane — so `u = 0` *is* the
profile plane and every seam lies in it — `Z` the axis direction, except
a cone whose radius shrinks along the axis, which takes `Z = −axis` since
the data model's cone grows along `+Z`. Every vertex sweeps a circular
*rise* about the axis over `[0, angle]`; each side face's loop is start
edge, rise, end edge, rise — the end edge the start edge's second use
across the seam in a full turn, a rise at a vertex on the axis left out,
so a side reaching the axis closes there — walked that way when the material sweeps
along the profile's normal and the other way otherwise, and the face's
use orientation is the surface normal against the segment's outward
in-plane normal at its midpoint (material on the loop's left), uniform
over a face by construction. Every pcurve is exact through `pcurve_on`,
then translated by whole periods into the copy of the domain the loop is
written in (the profile plane at `u = 0`, a seam's second use one period
on), since `pcurve_on` reports a periodic parameter in `[0, 2π)`. A full
turn closes the profile into one lump (ADR-0006) of a shell per *chain* —
a maximal run of a loop's segments off the axis, a loop that never lies
along it being one chain: the chain whose ends span every other's along
the axis is the lump's outer shell, stored first, and every other chain —
a hole, a notch cut in from the axis — a void directly inside it, stored
by loop and lowest segment and `Generated` from `SweepPart::Cavity {
loop_index, segment }`, `segment` the lowest index the consumer wrote
among its segments; a partial turn's flat ends join everything into one
shell.

## Extruding a profile

`ops::extrude(m, &profile, direction: Vec3, length, control)` sweeps the profile
along `direction` by `length`: `direction` is any vector off the profile's
plane (an oblique extrusion builds an elliptic cylinder for an arc or circle
segment, ADR-0014, ADR-0063), `length` finite and above `default_tolerance`,
with the normal component times `length` above the linear tolerance
(`NotPositive` at or below zero, `ZeroThickness` within the tolerance).
The sweep snaps to the plane's exact normal when within `angular_tolerance`.
The profile face keeps its plane's frame whichever way the sweep goes — a
planar face's frame *is* the answer a consumer reads back — and is the cap
whose outward normal opposes the sweep; the other cap is its copy translated
by the sweep. A line segment
sweeps a plane whose `X` is the segment and `Y` the sweep, an arc a
cylinder whose frame is the arc's centre with `Z` the sweep and `X` the
profile plane's, so a circle loop's seam stands at its vertex's rise as
Open CASCADE's does; every vertex sweeps a straight rise. Each side
face's loop is start edge, rise, end edge, rise — a circle loop's one
rise its seam, used twice — walked that way when the sweep runs along the
profile's normal and the other way otherwise, with the face use and the
pcurves decided as for a revolve. `extrude`, `revolve`, `sweep` and `loft`
build through one crate-private skeleton (`sweep::skeleton`): the spec and
role lists, the vertex and edge rings, the rails, the four-use side cycle,
the shells of a closed sweep and the assemble, finish, verify and record
tail are written once, and each operation keeps only what is its own.
`planar_face` is that cap taken alone: a `Profile` becomes a one-face `Sheet` — the face `Forward` on the profile's
plane, so its front is the plane's normal — assembled by
`Builder::assemble_sheet`, every entity `Generated` from a
`Role::PlanarFace(SweepPart)` (`StartVertex`, `StartEdge`, `StartCap` for
the face, `Shell`, `Body`). Both operations use `Profile::edges` to
validate and orient the sketch before building the cap. A line and
circular arc in one loop can pass validation when only their sampled
chord geometry crosses and the finite line is certified clear away from
any ordinary shared joint (ADR-0097, ADR-0098). After clearing such a
crossing, validation orients the loop from the curves and certifies their
separation from any other loop used in a containment decision (ADR-0099).

## Path sweeps

`ops::sweep(m, &profile, &path, law, control)` carries a placed `Profile`
along a `geom::Path` under a `FrameLaw` (ADR-0063). The profile is taken
where the consumer put it: it need not touch the path or stand normal to
it. Each span of the path builds its own faces, by the first row that
holds:

| Span | Frame motion | Faces |
|---|---|---|
| line | a translation | extrude's kinds; an oblique circle or ellipse gives the exact `EllipticCylinder` |
| arc | a rotation about the arc's axis, the axis in the profile's plane | revolve's kinds |
| anything else (helix, NURBS, an arc the profile's plane misses) | any | NURBS, one skin per span by `fit_skin` through the carried profile, ADR-0062's budget |

A bent pipe of lines and arcs is therefore all-analytic and an operand of
every quadric boolean and blend; a spring, a thread or a spline path
carries NURBS faces, operands of a boolean and a blend against any face but one flush with them over an area. Each
profile vertex's rail is built once and shared by its two faces; on a
fitted span every pcurve is an isoline. A closed path whose frame closes
sweeps a body with no caps. A path corner (`OpError::Path`), a profile
whose plane holds the start tangent (`SweepReason::ProfileAlongPath`), a
fold where the profile reaches past a span's radius of curvature
(`SweepReason::SweepFolds`) and a closed path whose frame comes back
turned (`SweepReason::FrameDoesNotClose`) are refused by name.
`extrude` takes any direction off the profile's plane through the line
span. Global self-intersection of the swept tube is not detected.

## Lofts between sections

`ops::loft(m, &sections, kind, closed, control)` joins two or more placed
`Profile`s, its loft sections, loop for loop (ADR-0065). `geom::
match_sections` pairs loop `k` of every section from each loop's start
point; sections of unequal segment counts are cut by arc length at one
another's vertices, and every matched segment is a rational quadratic
(`LoopNurbs`) on one knot vector. `LoftKind::Ruled` makes one ruled span
between consecutive sections, by the first row that holds:

| Span | Faces |
|---|---|
| two line segments coplanar within the tolerance | a `Plane` |
| two circles coaxial in parallel planes, the arcs at one angle | a `Cylinder`, or a `Cone` where the radii differ |
| anything else | a degree-1 NURBS between the matched segments, no fit |

`LoftKind::Smooth` makes one span through three or more sections:
`geom::interpolate_skin` interpolates the sections' points by the
polynomial of degree n − 1 at chord-length parameters, as Open CASCADE's
`ThruSections` does (at most nine sections).
`ops::loft_with_section_parameters(m, &sections, &section_parameters, control)`
builds the same open smooth loft through 3 to 9 sections at caller-supplied
`v` coordinates. It checks the parameter list and its numerical
conditioning before building any skin (ADR-0129). Python's `Model.loft`
and `Sketch.loft` take the same list as the `section_parameters` keyword
for open smooth lofts. Omission or `None` uses control-net chords. A
numeric sequence supplied with ruled or closed mode raises `ValueError`.
An invalid numeric list on an open smooth loft raises `OpLoftError`
with the kernel's refusal detail.

An open loft has two planar caps from the end sections. A closed loft
returns to its first section and has no caps. A frustum is therefore an
operand of every quadric boolean and
blend, and a NURBS span is one against any face but one flush with it. Fewer
than two sections (three when closed), unequal loop counts, an invalid
section, a loop no rational quadratic holds, two consecutive sections
equal and more than nine smooth sections are `OpError::Loft(LoftError)`,
by name; self-intersection of a twisted loft is left to the checker.
