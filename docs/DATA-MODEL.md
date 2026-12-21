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

Variants, domains, singular rows, transforms and projection.
[Surface representation](data-model/surfaces.md#variants-and-parametrisations)

### Curves

Variants, parameter ranges, extrema and chord sampling.
[Curve representation](data-model/curves.md#variants-parametrisations-and-derivatives) ·
[Intersection cases and sections](architecture/intersections.md#surface-intersection-results-and-exact-cases)

### Pcurves (`Curve2`)

A pcurve represents an edge on a face's (u, v) chart. The pcurve and
spatial curve share the edge's parameter and range (E4).
[Pcurve representation](data-model/pcurves.md#variants-and-chart-transforms) ·
[Exact construction](data-model/pcurves.md#exact-pcurves) ·
[Fits and singular points](data-model/pcurves.md#fitted-pcurves-and-singular-points)

### Exact world-space trim images

The cardinal cylinder and plate encodings recover exact directed world
intervals from spatial supports, curve ranges and pcurve coefficients.
The stored spatial rim supplies the exact center of a plate hole, and the
stored cap pcurve must agree with its forward projection. The query reports
regions and opposite uses by occurrence under
[ADR-0152](adr/0152-decode-cardinal-cylinder-trims.md) and
[ADR-0153](adr/0153-certify-cardinal-plate-trims.md).
[Query contract](architecture/queries.md#exact-world-space-trim-images)

### Profiles

Sketch loops and segments, loft sections and sweep paths.
[Profiles and paths](data-model/profiles.md#profile-loops-and-segments)

### NURBS

Curve, pcurve and surface representations, continuity and exact forms.
[NURBS representation](data-model/nurbs.md#knots-control-points-and-periodic-directions)

## Topology

### Entities

Vertices, edges, faces, shells and bodies. Loops and coedges live inside
their face. [Entity layout](data-model/topology.md#entities)

### Orientation

Effective orientation composes across each oriented use.
[Orientation](data-model/topology.md#orientation)

### Seams and closed faces

A face closed around a periodic direction uses one seam edge twice, in
opposite orientations.
[Seams and closed faces](data-model/topology.md#seams-and-closed-faces)

### Euler operators

Builders work on mutable slots and finish into the immutable arena.
[Euler operators](data-model/topology.md#euler-operators) ·
[Assembly and kept ids](data-model/topology.md#assembly-and-kept-ids)

### Adjacency and iteration

Derived indices track incidences and queries return deterministically
ordered handles. [Adjacency and iteration](data-model/topology.md#adjacency-and-iteration)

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
- **No literals.** A tolerance in an algorithm is the entity's, or a field
  of `Precision`, or a named constant in `arris-math` with a comment. `1e-6`
  in an algorithm is a bug (`.agents/rules/kernel.md`).

Exact predicates (`robust`) decide combinatorial questions — which side of a
2D segment a point lies on, whether a triangle is oriented — on the stored
coordinates; tolerances decide whether two things are *the same*. The two
never mix: a predicate is never softened by a tolerance, and a tolerance
comparison never pretends to be exact.

[Precision fields](data-model/tolerances.md#precision-fields) ·
[Growth and scale](data-model/tolerances.md#boolean-edge-images-growth-and-uniform-scale) ·
[STEP and healing](data-model/tolerances.md#step-read-tolerance-and-healing) ·
[Boolean contact cases](data-model/tolerances.md#straight-edges-coincident-trim-touch-and-tangent-rulings)

## Invariants

The list `arris-check` enforces. Each item is a `Violation` variant carrying
the entity (and, where relevant, the parameter or the second entity) and has
a test that constructs the violation through the raw insert API and sees it
reported. The level says when it runs ([checker levels](ARCHITECTURE.md#the-checker)). The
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
| S5 | The faces of a shell intersect only along their shared edges and vertices: their surfaces' intersection is empty, or every point of it that is interior to both faces is within the tolerance of an edge or vertex they share; two coincident surfaces must not carry faces whose interiors overlap. Surfaces meeting in isolated points (the points of a `Meets`: a touch, or a crossing through an apex) are held to the same rule point by point, and every curve is held to it whether it crosses or touches — a point inside both faces that is not within tolerance of a vertex both faces reach, or of an edge they share, is a violation; the vertex clause covers two cones closing on one apex, or a blend sphere touching a plane at the corner of its contact lines, which share a vertex but no edge. An unresolved pair is listed by `Report::unchecked`. [Face-pair tests](architecture/checker.md#s5-face-pairs) | Full |
| B1 | A `Solid` body has at least one shell, and its shells nest into lumps (ADR-0006): every shell enclosing positive volume is an outer shell and every one enclosing negative volume — its effective normals turned into the void — a void, a shell enclosing none being neither; no face of one shell crosses or overlaps a face of another, by S5's test with nothing shared but a touch admitted — a curve or a point where the surfaces are tangent and do not cross (`MeetKind::Touch`, and for a `Nurbs` pair a tangent isoline or an isolated singular point), so lumps may touch (ADR-0088). For containment, the checker considers the first sixty-four candidate points of one shell, starting with vertices and then trying face interiors. The first point that clears the other shell's boundary and yields a ray parity decides containment. Each void's innermost container is an outer shell. An outer shell has either a void as its innermost container or no container. `arris_check::lumps` returns the lumps this proves — each outer shell with the voids whose innermost container it is. A face pair the intersector cannot resolve is **unchecked** unless a fallback proves separation. When one face is NURBS, the fallback quarters the two faces' (u, v) boxes wherever their clipped boxes overlap, down to a 256th of each face across and with a budget of 20 000 boxes. A shell no ray could be classified against is also unchecked. A ray meets every analytic surface by closed form and a `Nurbs` one through its Bézier patches, and one whose hit lands at a cone's apex, a sphere's pole or a torus pole lands on that face's degenerate edge, a boundary, and is abandoned for the next direction — so a shell can still be placed by a subsequent ray (ADR-0008, ADR-0019) | Full |
| B2 | A `Solid` body encloses finite positive volume. Each shell integrates `∬ p · (r_u × r_v) / 3` over its faces, with `p` relative to the center of the shell's vertex box, and sums the fluxes with the effective face-use signs. The reported volume is the sum over shells | Full |
| B3 | A `Wire` body has no shells. Each vertex receives at most two incidences from the ends of its `free_edges`. A closed edge contributes both ends at the same vertex | Fast |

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

Every operation returns a `Provenance` rooted at an input entity or role
(ADR-0002).

- `Generated` records a new entity of a different kind or role built from
  its origin. `Modified` records each trimmed, split, moved or re-tolerated
  piece of the input of the same kind.
- `Deleted` records an input with no surviving image of its own kind.
  An untouched entity keeps its id. `Provenance::is_kept(input, &model,
  output_body)` queries this directly.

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

- [Record layout, roles and naming](data-model/provenance.md)
- [Boolean sections, cut tools and shared operands](data-model/boolean-provenance.md)
- [Blend stripes, corners and end trims](data-model/blend-provenance.md) ·
  [Split wing-root fillets](data-model/blend-provenance.md#split-wing-root-fillets)
- [Split, shell, offset and same-domain edits](data-model/body-edit-provenance.md)
- [Composition](data-model/provenance.md#record-queries-and-composition) ·
  [Foreign origins](data-model/provenance.md#mapping-records-and-foreign-origins) ·
  [Python lookup](data-model/provenance.md#python-provenance-lookup)

## Native format

Native files store the model and its arena slots. Body bytes carry one
body, its provenance and the id map, with migration for earlier versions.
[Whole model](data-model/native.md#whole-model) ·
[Body bytes](data-model/native.md#body-bytes) ·
[Text dump](data-model/native.md#text-dump)

## Open questions

None: the last, the quadric intersection curves, is decided by ADR-0018
([intersection cases](architecture/intersections.md#surface-intersection-results-and-exact-cases)).
