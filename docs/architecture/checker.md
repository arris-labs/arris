# Checker implementation

[Architecture](../ARCHITECTURE.md#the-checker)

## L4 loop winding and clearance

L4 checks loop winding and nesting. A planar loop of four bounded straight
pcurves qualifies as a rectangle when its written endpoints meet exactly
and visit the four corners of an axis-aligned rectangle in order. L4
requires the shorter side to exceed the chart clearance and uses the
winding to sign the product of the sides. Other loops use the sampled
polygon's mean width. The Boolean's seam-strip query shares this decision
(ADR-0112 and ADR-0140).

## L5 loop crossings

L5 sweeps the face's loop polygons and resolves candidates between
internally tangent circular trims on a plane against the two supporting
circles and their shared trim vertex. The circle comparison is bounded
by arithmetic rounding. The vertex's tolerance bounds the junction's
location and the contact region's depth behind the inner circle's
tangent line (ADR-0096).

## S5 face pairs

S5 also tests a pair's hierarchical bounds when both faces have
bounded boxes and both surfaces are nonperiodic, unit-weight NURBS
of degree one or two in each direction with a single clamped unit
span. The hierarchy keeps the dyadic cells that reach each trim's
(u, v) rectangle. Outward-rounded de Casteljau splits enclose the
surface. Arithmetic allowances cover the rounded evaluator and
projection distance. The test rules out the pair if its cell boxes
stay disjoint after expansion by these allowances and twice the
larger face tolerance. The ordinary face-pair test handles any
remaining pair. B1 and the boolean's inherited contact search
continue to use their usual pair predicates (ADR-0105).

The NURBS pair marcher constrains each singular-point descent to its
open parameter intervals and follows wrapped directions through their
seams (ADR-0068). Two walked stripes that meet at a seam supply an exact
isocurve to the section. S5 tests that isocurve against both trims using
the shared-edge tolerance.

## Face domains

`arris_check::domain::FaceDomain::of(&model, face_id, tolerance) ->
Result<FaceDomain, NotFound>` is the one answer to "where is this (u, v)
point on this face": a face's loops read once as polygons within a chord
of their pcurves, its (u, v) and 3D boxes, and `FaceDomain::side(uv) ->
(Side, Vec2)`, which tests the whole-period translates that can reach
the (u, v) box grown by the boundary band. The box gives the integer
shift range independently on each periodic axis. The domain's
`region2::SideIndex` answers each candidate using the segments near the
point. Across candidates, inside wins over boundary and boundary wins
over outside. The result carries the first shift with that side in
axis order, nearest zero on each axis and positive first at equal
distance (ADR-0100). `FaceDomain::winds_around` uses the same search with
zero padding to decide a boundary point that no vertex or edge claims.
`FaceDomain::boundary_entity` checks the entity tolerances, trying periods
on a closed edge. The free `domain::boundary_entity(model,
edges, point)` does the same over a whole body's edges, which the
classifier below asks of one. The checker, the classifier and the boolean's
`FaceInfo` use this domain for operand faces (ADR-0004). The checker's
`Full` rows and the classifier build it at the model's parametric
tolerance. A boolean builds it at each face's tolerance. Tessellation
reads the domain box at the requested chord and builds its triangulation
polygons from the shared edge parameters. S5's `regions_overlap`
and `curve_is_interior_to_both` use the larger tolerance of the two
faces. The classifier tests each face with its own tolerance and
uses the corresponding entity tolerances for edges and vertices.
It lives in `check` because the classifier and B1
are already there, and `ops` and `mesh` already depend on `check`.

## Point classification

`arris_check::classify::Classifier` is B1's ray cast made public and
complete, built once and asked of many points: `Classifier::of_body(model,
body)` reads the body's faces — their `FaceDomain`s — once, and
`.classify(point) -> Result<Classification, ClassifyError>` answers
`Inside`, `Outside`, or `On(Shape)` naming the most specific entity the
point is within the tolerance of — the vertex, else the edge, else the
face. `classify_point(&model, body, point)` is the one-shot wrapper over
a fresh `Classifier`. The boundary test comes first, by the entities' own
tolerances; only a point that is on nothing is cast for, and then the
eight fixed directions are tried in order, a direction abandoned on a
boundary, tangent or coincident hit, with all eight abandoned reported as
`ClassifyError::Undecided` naming the body and the point. A ray meets
every analytic surface by closed form (ADR-0008) and a NURBS one through
its Bézier patches (data-model §Curves). A failed intersection returns
`ClassifyError::Geometry`. A hit at a cone's apex or a sphere's pole
lands on that face's degenerate edge and abandons its direction.
The ray is tried only against the faces whose boxes it
enters, through `arris_check::tree::FaceTree` (ADR-0053), so a face the ray
cannot reach neither costs a surface intersection nor abandons a direction
by lying in a plane it is far from. B1 is the same
code over one shell's faces — `Checker::shell_classifier` and `nesting`
build one `Classifier` per shell rather than one per ray, and a boolean's
piece selection builds one per operand rather than one per piece it
classifies — so the row that proves a shell nesting and the predicate
that decides which piece of a split face a boolean keeps can never
disagree about a point (ADR-0004). It lives in `check` because that is
where B1 already was, and `ops` depends on `check`; the facade re-exports
it.

## Face flux

`arris_check::flux::face_flux(&model, face, integrand) -> Result<f64,
FluxError>` is the one `∬ integrand(P, ∂P/∂u × ∂P/∂v) du dv` over a
face's region, by Green's theorem through its loops on the surface's own
`surface_grid`.
B2 and the per-shell volume use the flux of `P/3`, whose divergence is
one. The volume and moments in `ops::measure::mass_properties` use
the same integral with fields for each quantity. Area and surface properties
integrate the surface area element over the same trimmed regions.
`surface_loop_integral` aligns the pieces of a loop across L2's one-period
junctions, then joins gaps next to spline pcurves by straight segments in
the resulting chart. This closes gaps left by independent fits or by
shortening an existing fitted pcurve. Junctions between analytic pcurves
keep their stored trims. An analytic sewing, such as a pipe and elbow in
contact to tolerance, can accept distinct trim endpoints without
refitting either curve. A walk that winds by a nonzero number of periods
keeps its original boundary integral without joins. Planar section caps
integrate the moments `∬ u` and `∬ v` in the plane's own chart. The
quadrature splits panels at grid crossings and at samples that land on a
grid line, including along a trim that follows the line. A line or NURBS
pcurve contributes zero when its `v` is constant or its `u` is constant
and equals the inner integral's origin. These pieces bypass quadrature
(ADR-0105).

## Lumps

`arris_check::lumps(&model, body) -> Result<Vec<Lump>, LumpError>` is
B1's nesting as a value (ADR-0006): each outer shell of a solid with the
voids whose innermost container it is, in the order the body stores the
outer shells — what the STEP writer writes a solid entity per and the
corpus counts as `solids`. It runs B1's own code over the body and nothing
else, so it is `Ok` exactly where B1 passes and decides, and otherwise
names B1's first fault or its undecided rows; a body of one shell is one
lump and casts no ray. Lumps are derived, never stored on the body.

## Axial meridian of a spindle torus

For a spindle face and a plane along its axis, S5 and B1 can sample the
two meridian arcs on the regular band even though the public surface
intersector refuses this pair (ADR-0092).
