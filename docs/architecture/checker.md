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

S5 applies the [shell intersection invariant](../DATA-MODEL.md#invariants)
to each pair of faces.

### Bounds and separation

The checker can decide a pair apart when their boxes are disjoint. Each
face box encloses its edges' curve boxes and its surface over its loops,
grown by the tolerances.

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

### Analytic pairs

Analytic pairs are tested over their exact conics, over the curves a ruled
pair's tracer fits in the overlap of the two faces' boxes (ADR-0018) — two
blend cylinders on skew axes, a corner's sphere against a blend cylinder
off its centre, two cylinders a boolean left meeting in a loop — or over
the section a torus's tracer walks in its own parameter plane and fits
whole, that overlap ignored (ADR-0019): a pin through the tube of a ring, a
bend of pipe tangent to the straight one it runs into along a tube circle,
a torus and a torus interlocked. For a plane through a spindle torus's
axis, the checker samples the two circular arcs clipped at the poles and
adds midpoints between their trim crossings. Analytic pairs the checker
cannot resolve remain unchecked.

### NURBS and mixed pairs

A `Nurbs` face against an analytic one is decided over the section traced
in the `Nurbs` surface's (u, v), whole (ADR-0061): a line of it the other
surface runs along — a walked blend against the face it is tangent to along
a contact, or against the table stripe it shares its end arc with — is
divided out and returned exact, a crossing on an edge of its domain is
traced from a cell cut at the edge, and a touch of an edge it does not
cross is a point, or that edge's line over the stretch rounding cannot sign
(a walked blend's contact against the table stripe's cylinder at a concave
junction, where they agree to fourth order). At a convex junction the
cylinder carried on enters the blend beside that corner, a branch the
tracer refuses, and the pair is unchecked.

Two `Nurbs` faces are decided over their marched section (ADR-0068), with
singular-point descent restricted to the surfaces' open parameter intervals
and wrapped across closed directions; a pair with a `Nurbs` face in it is
held to the rule at the traced branches' own points, isolines and singular
points, never the fits of them. A pair the intersector refuses is still
decided apart when the same quartering of the two patches separates them
(see [B1](../DATA-MODEL.md#invariants)).

On an unresolved turn in a plane–NURBS trace, S5 can bound the
residual section when the faces share one vertex and the plane has
one four-line trim. It encloses every rational span of the open spline.
Its end spans extend to cover every trim loop, including line endpoints,
positive-weight pcurve pole hulls and checker polygon vertices. Each
candidate is tested against the plane equation, the plane's trim
halfspaces and the shared vertex's own tolerance. Unsupported trims or
an incomplete enclosure leave the proof undecided.
[ADR-0142](../adr/0142-enclose-a-refused-plane-section-at-a-shared-vertex.md)
gives the input limits and outward arithmetic.

When a cylinder–NURBS trace returns `TubeCircle`, S5 can bound its
contact against a shared circular edge. It covers the spline trim with
outward rational Bézier spans and intersects their axial ranges with
the cylinder's trim enclosure. Every surviving cylinder point must
reach the finite shared arc within the edge's own tolerance. The
bound includes the arc's angular ends and its 3D fit to the cylinder
chart. Incomplete bounds leave the pair unchecked. See
[ADR-0145](../adr/0145-enclose-a-refused-cylinder-section-at-a-shared-arc.md).

Two walked stripes that meet at a seam supply an exact
isocurve to the section. S5 tests that isocurve against both trims using
the shared-edge tolerance. The [posed bore rim replay](../../tests/fixtures/blend/split-side-dec11-fillet-2-12/README.md)
retains two stripes and one shared arc. A synthetic pair of supports
has both a shared isocurve and a second branch. S5 reports the branch
when both trims include it. Shortening either trim to exclude the
branch leaves only the shared isocurve and passes Full. The covered
and unpruned tests agree in all three cases.

Two open NURBS supports can have a flush patch outside their retained
trims. When the marcher reports `Unsupported`, S5 can retrace a pair
that shares an edge. It intersects each support's domain with a
rectangle enclosing its trim, then uses knot insertion wherever that
intersection shortens the domain. Both charts must stay open. S5 tests
the complete new section using the original surfaces and both trims.
A retained flush patch or an incomplete trace keeps the retry undecided.
[ADR-0146](../adr/0146-retrace-open-nurbs-supports-over-their-trims.md)
gives the input limits and evidence.

### Unchecked pairs and coincident supports

What neither decides — the tracers' and the marcher's refusals, poses of
measure zero (`SectionFault`), among them the neighbours of a shared edge
flush over an area or crowded with singular points — is **unchecked**:
listed by `Report::unchecked`, never passed and never a violation.

For coincident analytic supports, the S5 and B1 interior overlap witness
samples a deterministic grid over each face's polygon bounds in its
chart, with `max(2, check_samples)` samples per direction. A sample
inside one face witnesses overlap when its surface point projects within
the linear tolerance and into the interior of the other face. Uniform
body scale uses the same witness for its face clearance check (ADR-0119).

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
