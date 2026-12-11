# 01 — Architecture

Arris is a library. It owns a *model* — an arena of geometry and topology —
and a set of *operations* that append to it and return handles. Most
operations have the shape `op(&mut Model, inputs…, &Control) ->
Result<(Body, Provenance), OpError>`. Queries read the model through
these handles. The caller owns the model. This document holds the crate
layout, the arena and handle model, the operation and error contract,
where the checker runs, the threading and wasm rules, and how a
consumer's kernel facade maps onto the API. The
entities and geometry themselves are in [data-model](DATA-MODEL.md).

## Crates and the layer rule

One Cargo workspace, `crates/arris-*`, plus the facade crate `arris` that
re-exports the public API. Lower crates never name types from upper ones.

| Crate | Owns | Normal deps | Layer |
|---|---|---|---|
| `arris-math` | `Point3`/`Vec3`/`UnitVec3` (over `nalgebra`, ADR-0001), `Frame`, `Frame2`, `Axis`, `Isometry`, `Interval`, `Aabb` (with `distance`, the gap between two boxes), the periodic-parameter toolkit (`wrap_angle`, `wrap_into`, `shift_nearest`, …), exact orientation predicates (over `robust`), polynomial and interval-guarded Newton root finding, `roots::golden_section` (the cached-probe minimiser), `DisjointSets` (union-find, the lower root wins), `real::next_down`, `Interval::samples`, `Precision` and `Tolerance`, `Control` (a poll and a budget of steps), the `Meter` that counts against it, `Stop` and `Interrupted` (ADR-0030) | `nalgebra`, `robust`, `libm`, `serde` (feature) | 0 — representation |
| `arris-geom` | `Surface`, `Curve`, `Curve2` (analytic + NURBS): evaluation, derivatives, point projection, curve/curve, curve/surface and surface/surface intersection (`trace_quadrics`, the exact section of two quadrics by the rulings of one, and `trace_torus`, the exact section of a torus in its own parameter plane, its walk over a NURBS surface's Bézier patches against an analytic surface, and the marched section of two NURBS surfaces between seeds certified by Bernstein isolation, with the NURBS curve arms beside it — all fitted by the intersector), bounding boxes over a parameter range, the critical feet and pairs of the distance (`Curve::feet`, `Surface::feet`, `extrema_curve_curve`, `extrema_curve_surface`, `extrema_surface_surface`), pcurves and the NURBS fit behind them; the (u, v) toolkit `region2` and `integrate` shared by the checker, tessellation, mass properties and classification; `Profile`, the planar sketch of lines, arcs and elliptic arcs a sweep takes, validated and oriented by `Profile::edges`; `Path`, `FrameLaw` and `FrameField`, the G1 chain a sweep follows and the frames along it; `LoopNurbs`, `match_sections` and `interpolate_skin`, the loft sections matched into one knot vector and the surface through them; `GeomError` | `arris-math`, `thiserror`, `serde` (feature) | 0 — representation |
| `arris-topo` | `Model` (the arena), typed ids, `Shape`/`Body`/`Face`/… handles, orientation, entities, pcurves, per-entity tolerances, Euler operators including the assembly seam (`Assembly::of_body`, `effective_uses`, `AssemblySlots`), the Euler line (`euler::EulerLine`), adjacency and iteration, `Provenance` and its audit | `arris-geom`, `arris-math`, `thiserror`, `serde` (feature) | 0 — representation |
| `arris-check` | The invariant checker: `check(&Model, Body, Level) -> Report` and the `Violation` list of data-model §Invariants; the shared face domain (`domain::FaceDomain`), point classifier (`classify::Classifier`, `classify_point`), face-box hierarchy (`tree::FaceTree`: `near`, `nearest`) and region flux (`flux::face_flux`) every `Full` row, the boolean and tessellation read a face through | `arris-math`, `arris-geom`, `arris-topo`, `serde` (feature, forwarded to `arris-topo`) | 1 |
| `arris-ops` | Primitives, extrude and revolve of a `Profile`, `planar_face` (a `Profile` as a one-face sheet), transform, uniform solid scale, mirror, booleans, the blends, each returning `Provenance`; the queries `measure` (mass and surface properties) and `query` (projection onto a plane, a face's outward frame, `ray_fire`, `distance`, `interference`, `interference_many`, `classify_points`, `tight_bounds`), `section` (a solid's planar section as a sheet) | `arris-math`, `arris-geom`, `arris-topo`, `arris-check`, `thiserror`, `rayon` (feature) | 2 — algorithms |
| `arris-mesh` | `TriMesh`, `Polyline`, the constrained Delaunay triangulation in (u, v) (`cdt`, ADR-0003), tessellation of faces and edges with shared edge discretisation; re-exports `arris-math`'s `Aabb` and `Interval`, which its signatures use | `arris-math`, `arris-geom`, `arris-topo`, `arris-check`, `thiserror`, `rayon` (feature) | 2 — algorithms |
| `arris-io` | STEP AP214 Part 21 writer and reader (`step::write`, `step::read`, ADR-0025) over the Part 21 parser (`step::part21`), the native format (`native`), body bytes (`body`, ADR-0029), STL and OBJ mesh writers (`stl`, `obj`, ADR-0013) | `arris-math`, `arris-geom`, `arris-topo`, `arris-check`, `arris-mesh`, `thiserror`, `serde`, `serde_json`, `postcard` (the last three behind the `serde` feature) | 2 — algorithms |
| `arris-debug` | Text dump, the hand-built sample bodies (`sample`), PNG render (own software rasteriser over `image`), Rerun stream (feature), the fixture loader and corpus lint, the corpus runner (`corpus`), the part fixtures' runner and lint (`part`), the battery run on every part's solid (`battery`), the refusal histogram and ADR-0026's table (`histogram`), a fetched part surveyed (`survey`), a STEP file seen solid by solid (`step_file`) and the oracle seam (`oracle`), the fillet column by part (`census`), the script-corpus refusal histogram (the `script_corpus` example), the seeded property-test runner and strategies (`prop`, `prop::recipe` among them), the differential over both kernels (`differential`), the benchmark timer (`bench`) | `arris-ops`, `arris-mesh`, `arris-io`, `arris-check`, `arris-topo`, `arris-geom`, `arris-math`, `image`, `serde`, `serde_json`, `sha2`, `thiserror`, `proptest` (not on `wasm32`), `rerun` (feature) | 3 — dev-facing |
| `arris` | Facade: re-exports | `math` through `io`; `debug` as a dev-dependency only | 4 |
| `arris-py` | The Python binding (PyPI `arris`, ADR-0034): a thin 1:1 layer over the facade (`Model`'s methods filed by concern in `model/`, one `#[pymethods]` block per file through pyo3's `multiple-pymethods`, registered at link time by `inventory`) with the pure-Python modelling layer `arris.build` above it (ADR-0067), `publish = false`, a `cdylib` + `rlib`, empty on `wasm32` | `arris`, `pyo3` (not on `wasm32`; `inventory` through it) | 5 — binding |

`math`, `geom` and `topo` are the representation: they change rarely and a
change there is a design delta named in a plan. Everything from `check` up
is an algorithm crate that can be rewritten without touching its
neighbours. `ops` and `mesh` are siblings: neither depends on the other.
`io` depends on `mesh` — STL and OBJ each write one or several
`TriMesh`es, and every format a consumer looks for lives under the one
name `io` (ADR-0013) — but not on `ops`, which no format needs. Mass
properties live in
`ops::measure` because they integrate over the B-Rep, not over a mesh; a
consumer that wants mesh-based inertia integrates `arris-mesh`'s output
itself.

The rule is enforced, not remembered: `tools/check-layers.sh` walks the
declared edges of `cargo metadata` with a layer number per crate — its
place in the chain `math` ← `geom` ← `topo` ← `check` ←
`ops`/`mesh` ← `io` ← `debug` ← `arris` ← `arris-py`, finer than the table's tiers — and
fails on any edge that does not go strictly downward; dev-dependencies
are exempt so a lower crate's tests may use `arris-debug`, which is itself a
dev-dependency of the facade and never reaches a consumer. CI runs the
script and its self-test (a scratch copy with a forbidden edge must fail);
the pre-commit hook runs the script.

Every crate has `#![forbid(unsafe_code)]` and `#![warn(missing_docs)]`.
Feature flags are few and named the same in every crate that has them:
`serde` (on by default in `topo` and `io`; off by default in `math` and
`geom`, where `topo`'s feature turns both on because `Precision` and the
geometry are part of the native format; `check` carries the same feature
forwarded to `arris-topo/serde` and nothing of its own, the one path `io`
has there without depending on `topo`'s own default features), `parallel`
(`rayon` inside `ops` and `mesh`; never enabled on
`wasm32`), `paranoid` (`ops`: run the checker after every operation in
release builds too, §The checker), `rerun` (`debug` only). The seven
kernel dependencies from `arris-math` through `arris-io` are declared
with `default-features = false` in `[workspace.dependencies]`. A plain
path or version dependency on `topo`, `io` or `arris` enables that
crate's defaults. A consumer can opt out with `default-features = false`
and forward features explicitly, as `arris`'s own `serde` feature and
`cargo check -p arris --no-default-features` do (`arris-ops`, `-mesh`
and `-io` reach no serde type at all with it off — `cargo tree -p arris
--no-default-features -e normal` has neither `serde` nor `serde_json`;
CI asserts the second). The facade forwards `serde`, `parallel` and
`paranoid`.

## The model, the arena and handles

`Model` is the arena. It holds every vertex, edge, face, shell, body,
curve, surface and pcurve ever created in it, each behind a typed
generational id (`VertexId`, `EdgeId`, `FaceId`, `ShellId`, `BodyId`,
`CurveId`, `SurfaceId`, `Curve2Id`): a `u32` slot index and a `u32`
generation. New slots are allocated in creation order. A freed slot is
reused at its bumped generation, lowest free index first. Id order is
deterministic on every platform. An accessor (`model.face(id)`) returns
`NotFound` for an index past the arena, a freed slot or a stale
generation. Geometry is inserted by value (`add_curve`,
`add_surface`, `add_curve2`) and never deduplicated: two faces share a
`SurfaceId` because the operation that split them handed both the same
id, not because the arena matched two equal surfaces.

**An id names no model.** It is a slot and a generation and nothing else, so
a Rust caller who gives one model another's id gets whatever entity sits in
that slot, or `NotFound`. The Python binding closes that for its callers
without a kernel change: its `Model` owns the arena behind a lock and a
serial, and every handle it returns carries that serial, so a handle from
another model raises `ForeignHandleError` before the id reaches the kernel
and a freed one surfaces the kernel's `NotFound` as `StaleHandleError`
(`crates/arris-py`, ADR-0034 §6).

**Entities are immutable.** An operation never edits an entity in place; it
appends new ones and returns a handle to a new body that references the
untouched old entities by id. Two bodies that share a face share its id,
its geometry and its tolerance — structural sharing is the default, not an
optimisation. This is what makes provenance cheap (an untouched entity keeps
its id; a modified one has a new id and a record), undo free (an older body
handle is still valid), and background evaluation safe (a clone of the model
sees the same entities).

**The arena is chunked and the chunks are shared.** Storage is a list of
fixed-size chunks (`arris_topo::CHUNK_SIZE` slots) behind `Arc`, one list
per entity and geometry kind. `Model::clone` copies the lists of `Arc`s and
the sets of free slots. An append copies the chunk it writes when shared,
whether it extends the tail or fills a free slot. The derived adjacency
indices share a separate `Arc` and copy as a whole on the first write to
them. Two clones continue sharing every chunk they both leave untouched.

**A handle is an id plus an orientation.** `Shape { id: EntityId,
orientation: Orientation }` is the uniform handle used by provenance,
iteration and errors. `Body`, `Shell`, `Face`, `Edge` and `Vertex`
pair a kind-specific id with the orientation and convert to `Shape`.
Orientation composes down the hierarchy (data-model §Orientation).

**A Python handle also carries its model.** Equality and hashing use the
model and typed id. Python provenance lookups check ownership and use
that same identity. Handles returned by a lookup carry their recorded
orientation. [ADR-0034](adr/0034-the-python-binding.md) ·
[ADR-0126](adr/0126-python-provenance-lookups-use-entity-identity.md)

**Transactions roll back appends on error.** An append in
`Model::transaction(|m| …)` can extend an arena or fill a freed slot.
The transaction marks each arena's length and free set at entry. On
`Err` it drops newly appended tail slots, empties reused slots at their
entry generations and rolls back newly added adjacency entries.
Transactions nest, and an inner `Err` undoes only the inner appends.

**Bodies move between models by import.** `Model::import(&mut self, &other,
body) -> Result<(Body, IdMap), TopoError>` deep-copies a body's closure —
sorted id order per kind, geometry first — inside a transaction and
returns the new handle with the id map; a reference in the other model
that does not resolve is `NotFound` and nothing is appended. This is how
independent evaluations on clones are merged, how a consumer holds several
documents, and how provenance across models is translated
(`Provenance::mapped`).

**Compaction.** `Model::retain(&mut self, keep: &[Body]) -> Result<usize,
NotFound>` frees every entity and geometry value not reachable from `keep`
— the slot's value dropped, its generation bumped so every handle to it
stops resolving instead of aliasing — rebuilds the adjacency indices, and
returns the count. A freed slot keeps its place and is filled by a later
append, lowest index first, at the bumped generation (ids `v3g1`, then
`v3g2`…), so a long-lived model does not grow without bound and ids stay
deterministic; a transaction that fails after filling freed slots empties
them again, and one that fails after a `retain` does not undo it. It is
the consumer's way to retain only a set of bodies. `Model::discard(body, keep)`
frees the portion of one body's closure that is unreachable from `keep`.
Boolean operations use it to free scratch topology. **Slots are never
renumbered** (ADR-0010): every entity
reachable from `keep` keeps its id, so a consumer's stored ids — a
selection, an undo entry, a name derived from provenance — survive a
compaction untouched. The generation is a wrapping `u32`, so a freed
handle fails to resolve while the slot is empty or its generation
differs. Importing into a fresh model creates a dense copy and returns
its `IdMap`. The native format preserves freed slots and their
generations.

## Operations

Most operations in `arris-ops` take a mutable model and return a body
with its provenance.

```rust
pub fn cut(m: &mut Model, target: Body, tool: Body, control: &Control) -> Result<(Body, Provenance), OpError>;
```

- Inputs are handles into `m`. The operation reads them, appends, and
  returns a new handle plus the provenance record (data-model
  §Provenance) that says which output entity came from which input entity
  and how. `split` returns two bodies and their shared provenance.
  `section` returns an optional sheet with its provenance and measurements.
- The operation never mutates its inputs, never panics on geometry, never
  contains a numeric literal that stands for a tolerance, and never iterates
  a hash map where the order can reach a geometric decision or an id.
- Parameters that are geometry (`Axis`, `Frame`, `Profile`) are plain
  values from `arris-math`/`arris-geom`, not handles: a primitive is built
  from numbers, and only the result lives in the model. `arris_math::Axis
  { origin, direction }` is a point and a unit direction, normalised by
  `Axis::new` (`Axis::z_at` for the common case); `primitive_cylinder(m,
  axis, radius, height, control)` places its frame by `Frame::from_z` of
  it, so it seams where the oracle's cylinder does. `primitive_box(m,
  min, max, control)` takes two corners. Both build through the Euler operators
  (data-model §Euler operators) and return every entity `Generated`
  from a `Role`.
- Same input, same output, same ids, on every platform. The tests assert
  this by dumping twice and diffing.
- Shape-producing operations in `arris-ops` take a trailing `&Control`
  (ADR-0030), as do metered queries and readers. It carries a poll
  the consumer answers from whatever its platform has and an optional
  budget of steps.
  `Control::NONE` runs to the end. A stop is `Interrupted` in the
  operation's own error type, carrying the cause (`Stop::Poll` or
  `Stop::Budget`) and the steps taken, and the model is as it was, ids
  included. Steps include tracer iterations, fit refinements, boolean
  pairs and face splits, blend corners, CDT insertions and reader
  entities. STEP assembly export also takes a control and meters
  occurrences and bodies. The public `check` function takes no control.
  The clearance search used by uniform scale charges the operation's
  meter.

`ops::build(m, builder, &BuildKeys, control)` finishes a `Builder` the consumer
filled itself — through the Euler operators or `Builder::assemble` —
into a `Solid`, and records every entity `Generated` from
`Role::Consumer` of the key `BuildKeys` gives its slot (data-model
§Provenance, ADR-0028). It checks the consumer's topology at
`Level::Full` in every build profile and refuses a body that fails.
`offset_faces` and `shell` also check their results at `Full` in every
build (§The checker). The other operations that create from nothing
take no key. Their roles already name each part, and
`Provenance::rerooted` puts the consumer's key in their place.

`ops::unify_same_domain(m: &mut Model, body: Body, control: &Control<'_>)`
returns `Result<(Body, Provenance), OpError>`. It removes certified dividers
between circular cylinder faces in one shell and joins consecutive arcs
at the exposed rim junctions. A body with no admitted pair returns with
its original handle and empty provenance. The rewrite preserves source
entities, meters trim sampling, and checks the result at Full inside the
transaction with no unchecked rows. Excess tolerance growth, check failure
or interruption restores the model and its next ids
([ADR-0141](adr/0141-unify-same-domain-circular-cylinder-trims.md)).
Python exposes it as `Model.unify_same_domain(body, *, cancel=None, budget=None)`.

`ops::transform(m, body, motion: &Isometry, control)` moves a body rigidly. Every
curve and surface is appended transformed and every pcurve id is reused as
it stands — a rigid motion carries the parametrisation with it, so
parameter space does not move — and every vertex, edge, face, shell and
the body itself is appended new in the body's own iteration order through
`Builder::assemble`, each `Modified` one-to-one from the entity it moved.
The body's kind is kept and the topology is copied, so the moved
body is an operand a boolean can take beside the original. It reaches
exactly as far as `assemble` does — shells that share nothing, each one
edge-connected, carried shell by shell in the body's stored order, each
`Modified` from the one it moved — and it is how the property tests put
their operands in random poses. It is `arris_topo::builder::Assembly::
of_body(m, body, &mut remap) -> Result<(Assembly, BodyIndex), NotFound>`
(data-model §Euler operators) plus a `GeometryRemap` that moves a point,
a curve and a surface by the motion: the walk over the body's closure, the
`Assembly` it describes and the `BodyIndex` provenance is built from are
shared with a boolean's own assembly, so `transform`'s own work is the
remap alone. `GeometryRemap` has two provided hooks beside the three
it must answer: `pcurve(model, p, surface)` (the pcurve to give a copied
use; the original surface it lay on) and `face(model, surface) ->
FaceRemap { toggle_use, reverse_loops }`; `of_body` applies them, toggling
the face's use and copying its stored loops backwards with each coedge use
toggled where told to. Their defaults are the identity, which is all a
rigid motion needs.

`Model.transform` and `arris.build.Solid.moved` take any finite, nonzero
axis direction for a rotation about the world origin, followed by the
requested translation. A positive rescaling that preserves the axis
direction specifies the same rotation. Differences in floating-point
rounding during normalisation can affect the mapped coordinates,
especially far from the world origin. The binding normalises the axis
before building the `Isometry`
([ADR-0125](adr/0125-normalise-rigid-motion-axes-in-the-python-binding.md)).

`ops::scale_body(m, body, factor: f64, control)` copies a solid about the
world origin by a positive finite factor and returns
`Result<(Body, Provenance), OpError>`. Factor one still copies the
topology and preserves its tolerances. The operation preserves analytic
support kinds, shell order and effective face orientation, and records
one-to-one `Modified` provenance using the
same forward handles as the rigid copies. It remaps the
`KeepGeometry` assembly and uses the same finish as `transform` and
`mirror`. It checks the image at `Level::Fast` in every build before
committing. When a face's proportional tolerance falls below the floor
or is at most the rounding allowance, a metered search tests its analytic
face pairs for new coincident interior overlap (§The checker). A stop or
refusal leaves the model and its next ids unchanged.
`Model.scale_body(body, factor, *, cancel=None, budget=None)` returns
the new body and its provenance.
[Chart maps and tolerance law](adr/0119-uniform-body-scale.md)

`ops::mirror(m, body, plane: &Reflection, control)` is `transform`'s
sibling over the same seam (ADR-0031): the image of a body in a plane,
frames kept right-handed. Every curve and surface is appended as its
`mirrored` image — a quadric's `u` is reflected (`u ↦ 2π − u`), a plane's
and a NURBS surface's parameters are kept and their normal turns, a curve
keeps its parameter — a pcurve is reused where the surface's parameters
are kept and `Curve2::reflected` where they are not, and the `face` hook
answers `toggle_use` for a plane or NURBS face and `reverse_loops` for a
quadric one, so every image's effective loop is the reverse of the mirror
image of the original's. Provenance is `Modified` one-to-one. The image
has its own topology, even with the plane through the body.

A **query** has a different shape: it takes `&Model`, makes no body and
records no provenance, because there is nothing for a later operation to
name. `ops::measure::mass_properties(&Model, Body, &Control) ->
Result<MassProperties, OpError>` is the first — volume, area, centroid
and the inertia tensor about the centroid at unit density, in the
physical convention, with `MassProperties::inertia_about(point)` for any
other point. Volume and moments use the same flux integration as the
checker's B2 row. Area integrates the surface area element over the
trimmed faces. Both use quadrature in each face's (u, v) through
`geom::integrate`, and the corpus holds them to the oracle's within each
fixture's tolerance. The volume and first moments are integrated about
the centre of the body's vertex bounding box, and the second moments
about the centroid itself. Both choices help for a body far from the
origin. Translation by the parallel-axis theorem would pay for its distance in
cancellation, and faces whose pcurves of one section are fitted apart
close only to the fit, so every gap leaks flux in proportion to its
distance from the point the integral is taken about. A body that is not a `Solid`
is `OpError::Degenerate` with `InputReason::NotSolid`; an invalid one
`InvalidInput`, as an operation's input is.

`ops::measure::surface_properties(&Model, Body, &Control) ->
Result<SurfaceProperties, OpError>` is the same integral over the faces
alone: area, centroid and the inertia tensor about the centroid at unit
area density (`SurfaceProperties::inertia_about(point)` as above), for any
body, a sheet's faces included, with a face used by two shells counted once
per use. `face_surface_properties(&Model, Face, &Control)` is the one
face's, trimmed by its loops and independent of the use's orientation.
The body's area sums the face areas. Its centroid is their area-weighted
mean, and the face tensors sum once expressed about that centroid.
A body or face with no area is `InputReason::NotPositive`, naming it.

`ops::query::project_to_plane(&Model, &[Shape], &Frame) ->
Result<Vec<Projection>, OpError>` answers a consumer's sketch: each
vertex or edge named, in the order given, projected orthogonally onto the
plane in its frame's `(x, y)` — a vertex to a `Point2`, an edge to
`geom::project_to_plane` of its curve with the edge's range **carried
through the projected curve's own parameter** (data-model §Pcurves), so
`curve.point(range.lerp(s))` is the projected edge at
`edge.range().lerp(s)` and the piece covers the edge and no more. The
projection is the edge's own curve in its own direction; a `Reversed`
handle does not reverse it. It refuses, as `Degenerate` naming the
shape, a face, shell or body (`QueryReason::NotProjectable` — which edges a
view shows is the caller's to decide), a degenerate edge
(`QueryReason::DegenerateEdge`), and a curve seen edge-on
(`QueryReason::ProjectionCollapses`).

`ops::query::face_frame(&Model, Face) -> Result<Frame, OpError>` and
`ops::query::frame_at(&Model, Face, Point2) -> Result<Frame, OpError>`
answer the outward-oriented frame a facade needs at a face: `face_frame`
is a planar face's own surface frame, `Z` its outward normal — negated
together with `X` (`Y` kept, so the flip stays right-handed) when the
handle's use is `Reversed` — refused, naming the face, for a curved
surface (`QueryReason::NotPlanar`), since only a plane has one frame for its
whole domain. `frame_at` is any face's frame at a `(u, v)` its own domain
contains (`check::domain::FaceDomain`): `Z` is `Surface::normal` there
composed with the use as `face_frame`'s is. The origin is the surface
point, `X` follows the surface's `∂P/∂u` and `Y = Z × X`. On a reversed
plane this keeps `X` and flips `Y`, while `face_frame` keeps `Y` and flips
`X`. It refuses, naming the face, a `(u, v)` outside the
domain (`QueryReason::OutOfDomain`) and a singular one — a sphere's pole, a
cone's apex — where the surface has no normal (`QueryReason::Singular`).

`ops::query::ray_fire(&Model, Body, &Ray, RayHits) -> Result<Vec<RayHit>,
OpError>` is the picking query (ADR-0053): where a half-line meets a body,
the first hit or every one. A `Ray` is an origin and a direction of any
length but zero; a `RayHit` is `shape` (the most specific entity the hit is
within the tolerance of: a vertex, else an edge, else the face, as
`Classification::On` names it, so a ray through an edge is one hit naming
the edge), `t` (the distance along the unit direction, never negative; an
origin on the boundary is a hit at `t = 0`), `uv`, `point`, the outward
`normal` composed with the face's use as `frame_at`'s is — of the
lowest-id face for an edge or a vertex — and `tangent` for a graze, which
is a hit and never a crossing. The faces are reached through
`arris_check::tree::FaceTree::entries`, nearest box first, and a line
meets every face kind, a NURBS one by `intersect_curve_surface`'s Bézier
arm; `First` stops at the first box that cannot beat the nearest hit.
Hits on a shared edge or vertex at one place merge into one. A ray lying
in a face is refused, naming it (`QueryReason::RayInFace`: the surface
reports the line `Coincident` and the line runs through the face's domain,
decided between its crossings of the face's edges), and a direction of no
length is `QueryReason::ZeroDirection`; a hit at a pole or an apex has no
normal and is `QueryReason::Singular`.

`ops::query::distance(&Model, Operand, Operand, &Control) -> Result<Distance,
OpError>` is the minimum distance (ADR-0054). An `Operand` is a point or a
`Shape` (a vertex, an edge, a face or a solid body; a shell or a non-solid
body is `QueryReason::NotMeasurable`). The operands are point sets: a
point inside a solid, or an operand with a vertex inside one, is at
distance 0 with `contained` set. `Distance`
carries `distance`, a `Foot` on each operand (`point`, the most specific
entity it lies on, as a ray hit names it, and its `FootParam`: an edge's `t`
or a face's `(u, v)`), `unique` and `contained`. A point or vertex against an
entity is the critical feet of the point on the carrier (`Curve::feet`,
`Surface::feet`) that lie inside the entity's trim, and the same question
of the entity's boundary, face to edges and edge to end vertices; a
continuum adds a candidate only through its representative. A body is
walked through `FaceTree::nearest`, nearest box first, stopping at the first
box farther than the best distance. A body against an edge, a face or
another body is the same walk over pairs: each part of the second operand
(its faces, or the one entity) against the faces of the first within the
best distance plus the linear tolerance, each pair by the recursion below. A
pair no formula covers is held back and refuses (`Unsupported`, naming both
faces) only if its box distance is still within that bound when the walk
ends. A vertex of one operand that `classify_point` finds inside the other
solid gives `contained`; where no vertex does (a ball wholly inside), the
closest point of an operand at a positive distance is classified instead.
Two entities (an edge or a face each)
are the same recursion on boundaries: the stationary pairs of their
carriers (`extrema_curve_curve`, `extrema_curve_surface`,
`extrema_surface_surface`) that lie inside both trims, an edge's ends
against the other entity and the boundary of each against the other; two
faces add a contact test, one point of each section that lies inside both
trims (a loop or a touching point). Of several closest pairs within the
linear tolerance the lowest by (vertex, edge, face), entity id, parameter is
returned, and `unique` says whether it was alone. The control is polled once
per entity.

`ops::query::interference(&Model, Body, Body, &Control) ->
Result<Interference, OpError>` says how two solids meet (ADR-0055): `Apart`
with `distance`'s answer (farther than the linear tolerance), `Touching`
with the contact's dimension (`Contact::Point`, `Curve` or `Face`) and a
point of it, or `Overlapping` with the shared volume and whether either
solid lies wholly inside the other. It asks `distance` first, so the verdict
agrees with it on every pose; at distance zero it builds the pave model and
the `Common` selection on a scratch clone of the model (a list of chunk
pointers, so the clone costs nothing against the common), measures the
result and drops the clone: the model is never written. An empty common is a
point or curve contact, a zero-thickness one a face contact; containment is
read from the selection's piece classification. The refusals are
`distance`'s and `common`'s. `interference_many(&Model, &[Body], &Control) ->
Result<Vec<Clash>, OpError>` tests the body boxes pair by pair and returns a
`Clash` (`operands`, `verdict`) for every pair that is not apart, in
ascending pair order, the control polled per pair.

`ops::query::classify_points(&Model, Body, &[Point3], &Control) ->
Result<Vec<Option<Classification>>, OpError>` classifies a batch of points
against a solid with one `Classifier`, in order on one thread, so the answers
do not depend on the thread count. Each is what `classify_point` gives; `None`
is a point no ray decided, never a failure of the batch. A non-finite point
fails the call before any is classified, a body that is not a solid is refused
as `NotSolid`, and the meter ticks once per point. The classifier's `on` pass
tries only the faces whose boxes hold the point (`FaceTree::near`, in `FaceId`
order, so the first match is the same as `classify_linear`'s); a face's box
holds its edges and surface and its vertices, each grown by its tolerance.
The binding returns one byte per point (`0` outside, `1` inside, `2` on,
`3` undecided), and the corpus's probe stage runs through the same batch.

`ops::query::tight_bounds(&Model, EntityId, &Control) ->
Result<Option<Aabb>, OpError>` gives the tight box of a vertex, edge, face,
shell or body (ADR-0093). It joins the boxes of the closure's vertices
and edge ranges with each face's lifted trims and interior extrema. A
NURBS face whose control hull fits in the closure's boundary box requires
no subdivision when its pcurves stay inside its domain. Elsewhere the query
uses certified pcurve chords to decide when trim winding can classify a
stationary point or a patch. The meter counts closure entities, preparation
of knot pieces, period copies, and edge, trim and face splits. An entity
with an unbounded edge range or loop has no box (`None`); an edge or face
whose box the query cannot certify within the linear tolerance is
`QueryReason::BoundsUncertified`, naming it.

Python's `Model.bounds` uses this certificate with a separate per-face
budget for a closed biquadratic skin with four spans around the seam,
one open span along the loft and bounded isoparametric line trims.
It joins the certified box with the padded boundary boxes and adds the
face tolerance. If certification fails and the lifted chart leaves the
closed knot range, it bounds the whole support and padded boundary,
then applies the face tolerance (ADR-0130).

`ops::boolean::interferences(&Model, a, b, &Control) -> Result<Interferences,
OpError>` is another query: the boolean decomposition of ADR-0004 as
a value, computed without building anything. It is the two-operand case
of `interferences_many(&Model, &[Body], &Control)`. The decomposition is
indexed by operand (`Interferences::operands`, `FacePair::operands`,
`EdgeImage::operand` and `on`), one build over every pair of operands
(ADR-0050). The pave model selects face pairs and edge–face candidates
by their overlapping boxes. Its intersector maps unsupported geometry
to `OpError::Unsupported` with the entities, for example when a NURBS
face is flush with another over an area. Splitting and selection can
also return `Unsupported` for unresolved contacts and trim
arrangements (§Errors).
Two NURBS faces are paved over their marched section (ADR-0068). The
curve–surface hits guide paves at the face edges, including crossings
of either seam. The pave model places pcurves from `pcurve_on` on
each face and adjusts their ends where they meet the trim. For pairs
with a NURBS surface, S5 and B1 sample traced branches directly and
also test exact isolines and singular points.
The `boolean/` corpus covers sweep × sweep, loft × loft and sweep ×
walked-blend fixtures against Open CASCADE.
A NURBS face against an analytic one is paved like any other. The
section is traced in the NURBS face's own (u, v) and its pcurve there
is `pcurve_on`'s projection. A cone, an elliptic cylinder, a
sphere and a torus face are paved like any other, each with its corpus
(`boolean/frustum-*`, `boolean/chamfered-boss-slot-cut`,
`boolean/elliptic-*`, `boolean/ball-*`, `boolean/ring-*`,
`boolean/filleted-*`), so a body `ops::revolve`, `ops::fillet` or
`ops::chamfer` returned is a body a boolean takes — the closure ADR-0020
asks for. A whole sphere face, closed on its two degenerate edges, and a
whole torus face, periodic both ways between its two seams, needed
nothing of the pave model but one conversion: the slack a section
edge's pcurve is allowed past the face's (u, v) box is the 3D tolerance
converted *where the pcurve is* and in the direction held
(`check::domain::bands`), not once at the block's midpoint — a section
loop round a pole crosses the seam where a tolerance is a far wider `u`
than it is at the loop's far side (`boolean/ball-polar-drill-cut`). A
pair meeting in curves of both kinds is read as both: its crossing
curves are its sections and its touching curves its contacts, whatever
else the `Meets` holds — a pipe's bend and the straight run it joins,
tangent along the tube circle and crossing in a quartic beside it
(`boolean/pipe-elbow-fuse`).
Every face pair is
intersected in one region for the whole boolean — the overlap of the
operands' boxes grown by its own diagonal — so pairs on the same two
surfaces get the same traced curve (ADR-0018). It holds every face
pair whose boxes overlap with its `SurfaceIntersection` — its crossing
curves the *section curves* and its touching curves the *contact curves*.
Crossing points mark where traced branches end. Isolated touches stay
in the pair as evidence for selection and for testing surviving regions
(ADR-0089). An apex or pole can already be an operand vertex. The pave
model also holds every point where an edge of one operand pierces a face of the other, kept when the
parameter is in the edge's range and the (u, v) is on the face
(`region2::point_side` on the face's loops, a `Boundary` verdict
resolved to the edge or vertex of the face within its own tolerance,
the edge's own end vertex when the hit is within its ball; an edge that
lies in the face, which pierces it nowhere, is hit at an end vertex on
the face that no other hit there names, where a section curve of the face
and a face holding the vertex runs through it and no edge of that face
ending there runs along the curve — the outer seam's ends of a cap whose
rim a wall inside touches a hair off the seam, the seam within the
tolerance of that wall and the rim only touching it, so the section
circle is paved there); those hits
merged into section vertices by *closure*, not by arrival — every
candidate point (the hits, the edge–edge crossings, the section
crossings and singular vertices below, the operand vertices they name)
is a ball of the tolerance of the entities that made it, two candidates
are the same point when their balls meet, `|p − q| ≤ tp + tq`, or they
name one operand vertex, and a section vertex is a connected component
of that relation, so three points 1.7e-7 and 2.4e-7 apart at 1e-7 are
one vertex in whatever order they were found; a component is numbered
by its first member in the order the candidates are made and carries
that member's source, its point is its first operand vertex's, else its
first member's on an operand edge — a hit's or a crossing's, the edge
being cut there exactly — else its first member's, and its tolerance is
the largest of the entities
merged plus the spread of the points about it (data-model
§Tolerances); a component holding two vertices of one operand would
collapse what lies between them and is `OpError::Tolerance`; the
*section crossings* — two section curves of one
crossing pair intersected with each other (`intersect_curves`), a
crossing on both faces being a section vertex by the same merge, since
two curves of one pair meet where the surfaces are tangent to each
other, the two ellipses of equal cylinders with crossing axes at `±R`
along the axes' common perpendicular, and no edge of either operand is
there to make a hit — for a traced pair, whose fitted branches meet
only at its singular points and end there exactly, the crossings are
those points on both faces, with the branches that end at each, and no
two fitted curves are intersected; a *touch* — a hit where the edge meets the surface
without crossing it — makes no vertex of its own, but one whose
component holds a vertex made by the hits and crossings joins it, since the edge passes
through that vertex (a seam ruling or a rim circle through the crossing
of two ellipses, tangent to the other wall there because the walls are),
one at an end vertex of its own edge is a vertex as a hit at a vertex
is, since that vertex is a node of the face's loops the section runs
through (a hole's rim touching a plane at its seam vertex, the plane's
section across the plate paved there), and one that lands on none is *resolved through the section curves*
(ADR-0016): the edge is intersected with every section curve of the
touched face and a face of its own, and each crossing on the face is a
hit like any other, with its vertex and its pave — because the
intersector's touch is a verdict on depth, the edge within the tolerance
of the surface, and a chord `h` deep is `2√(2Rh)` long, so beside a
point where the two surfaces are tangent to each other a seam `6e-8`
inside the other wall is one touch whose two crossings are `7e-4`
apart, both ellipses cut it, and neither would find a pave there; the
edge against the section curve is two curves of one surface crossing at
an angle, exact where the edge against the surface is a square root of
rounding, so the intersector's verdict is left as it is and a designed
tangency in any pose stays one touch. Where the edge and the section
curve are themselves one touch by depth — two conics of one surface
crossing twice at a shallow angle, a small circle through a sphere's
pole 2e-4 of a radian off the seam and back across it 1.8e-4 on, within
9e-9 of it between — their common points are taken along the line
their two planes meet in (`conic_crossings`), a quadratic whose double
root is decided by its own rounding and never by a tolerance. Where the
edge truly touches a section curve — a section circle tangent inside a
cap's rim, where a cylinder stands inside a wider one and touches its
wall — the touch is a vertex of both when the curve runs inside both
faces on either side of it, decided by stepping along the curve from
the touch, at distances growing fourfold from the tolerance, to the
first point the faces' polygons put off their boundary; the crescent
the cap keeps is then one loop through that vertex twice. A touch where
the curve runs outside a face splits nothing;
an operand face's *singular vertex* — a cone's apex, a sphere's pole,
held by a degenerate edge that has no curve and is hit by nothing — that a
section curve of one of the face's pairs runs through, within
`pcurve_on`'s own band and on the other face, is a section vertex over
that operand vertex: the one a seam ending there made by piercing the
other face, or one of its own (`VertexSource::Singular`) where the seam
only touches it, so no block has the point inside it; a section that
passes beside the point, nearer than the face's (u, v) polygons resolve,
is refused by name (`BooleanReason::BesideSingularity`, ADR-0021);
the paves each vertex puts on the edge that hit or touched it — none
where the vertex holds one of that edge's own ends — and on the face's
edge a hit landed on, at the hit's projection, which that edge's own
hits do not pave where it only touches the other operand's face (a cap's
rim tangent inside a wall whose seam crosses the cap beside the touch);
on
every section curve it projects onto within its tolerance — at the
parameter of its own section crossing on a curve that crossing names,
so two section curves end on the point where they cross whatever the
vertex's point is; an open
section curve at each of its ends a vertex lies on, both ends of a
traced branch that leaves a singular point and comes back to it; and the
section edges — the blocks between consecutive paves whose midpoint is
inside both faces, or, where one face's polygons put the midpoint on its
boundary, whose end off that boundary is inside it and past which the
curve goes on inside it, since a block crosses no boundary between its
paves (a section circle tangent inside a rim hugs it from the touch to
the other operand's seam) — a block on both faces' boundaries or one
whose curve never leaves the band is ordinarily dropped. After ordinary
paving, the builder can recover an exact short cap arc for a pair of
operands with one tangent contact and no cut ruling already installed.
The arc joins the near side crossing to the tangent point on the
adjoining straight end trim. Its midpoint must wind inside the cap's
single loop (ADR-0116). At a tangency on the written seam, the long cap
block connects the far crossing to that same pave.
At an interior tangency, the ordinary cap blocks connect the far
crossing to a separate seam pave and the seam to the tangent point.
The short arc's wall pcurve is placed from the written near ruling and
must meet the long cap block at its written tangent point to rounding.
The supporting circle of each circular trim on the cap must clear the
disk bounding the corner wedge by the trim edge's tolerance and
rounding. The disk takes the corner as its center and the diagonal
of the wedge's bounding rectangle as its radius (ADR-0123).
The section tolerance covers both incident face tolerances and
the residual sampled on each pcurve over the restored block. It sets
a floor for both endpoint tolerances. If either pcurve would require
more than `Precision::max_tolerance`, `Tolerance` names its face.
A closed curve with no pave gets one at the start of its domain when
it is interior to both faces. A periodic curve's last block wraps to
its first pave one period on. For a traced loop that period is its own
length. Each section edge carries a pcurve on each face, translated
by whole periods into the domain the face's loops use and ending on
its vertex's own (u, v) on the face — where an edge of the face is
paved at the vertex or ends on an operand vertex it holds, that
edge's pcurve there, else
the vertex point's — wherever it lies further from it than half the
band L2 holds a junction to, the end control points of a clamped
spline moved: a vertex whose members lie further apart than a face's
tolerance has its edges' pcurves ending that far apart, which no exact
curve can close, so the section edge's pcurve moves and never the
operand's; its tolerance the larger of the faces' raised to the
pcurves' residual, the move included, with rounding at the positions'
scale above it so a motion of the body keeps it; a traced loop's stays at its
faces' — the fit's quarter of the tolerance leaves the pcurves room
under their half (data-model §Tolerances); and a pave on a degenerate
edge for every section edge that ends on its vertex, at the `u` the
section arrives with, since the vertex is a whole line of (u, v) and the
face's arrangement needs a node where the section meets it (ADR-0021);
an arrival past the face's (u, v) box — the section crossing the seam
inside the vertex's ball, nearer the pole than its tolerance — is no
length there, and the pcurve ends on the box's edge instead, the seam's
own corner, where the degenerate edge already meets it. A `Coincident` pair — two faces on one
surface, the flush case — is decided by the same arrangement (ADR-0004):
the two faces' edges are intersected with one another and every
crossing is a section vertex — at an end vertex of either edge when that
end lies within the tolerance of the other edge and so does its own
edge from the crossing to it: two edges on one surface crossing at a
shallow angle stay that near over a stretch longer than the tolerance,
the intersector's point may lie anywhere along it, and where an earlier
operation made the vertex at that crossing it is that vertex, not a
second one a hair past its tolerance. Two edges that touch there
without crossing are a section vertex too where either runs inside the
other face beside the touch, decided as a section curve's touch of a
rim is — a boss's rim tangent inside a bar's end edge, the bar's face
pinched to that point between them; a touch from outside both faces
splits nothing, unless the two faces lie on opposite sides of their
plane (a frustum's cap and the box standing on it), where the solids
touch at that point. The contact paves both boundaries, and a fuse
keeps a vertex at the contact in each lump. Every edge of either face
is paved by every section vertex on it but its own ends — a vertex holding one of
the edge's end vertices, a crossing merged into it even a hair past
that end's tolerance, paves nothing there, which would leave a sliver
block; and each piece of each edge between its
paves is matched to the piece of that face's edge it coincides with
as a *common block* when an edge of that face is `Coincident` with its
curve and the two pieces overlap (the same piece then, with the same
ends, or `Fault::CommonBlock`, a kernel bug: the vertices the edges
share paved them differently), placed on the other face as an *image*
with a pcurve there when it lies inside that face by its polygons, and
dropped when it lies outside. Common blocks use the curves' verdict,
so fitted pcurves of the same curve can straddle the polygon band.
An image carries the maximum of the source edge tolerance, the receiving
face tolerance and the pcurve residual. The same maximum sets a floor
for the block's endpoint tolerances (ADR-0113).
For an image midpoint in the receiving polygon's boundary band, an
exterior trim hit places the block outside when its parameter on the
source edge belongs to that block, including an equivalent period
translate. Neither trim enters the other beside the hit, and the paves
delimit each stretch between crossings. The remaining boundary
midpoints use winding in the written chart (ADR-0109, ADR-0110).
A block of a section curve that coincides with a piece of an operand
edge uses that edge. The surfaces establish whether an edge runs along
the curve. An edge of one face whose other face in its own operand lies on
a surface `Coincident` with the pair's other face is on the pair's
section to its own tolerance, and along the branch its midpoint lies on
— a restoring fuse's section and the cut's section edge are two fits of
one traced section over different regions, which no closed form
compares, and each is held to the exact branch. The same holds of the
edge running along a section curve a touch is resolved through, and of
two edges of a coincident pair whose other faces lie on one surface. Only
without such a face is it `curves_coincide`, the verdict without the
points, so a rim circle in the plane of the ellipse its own cap plane
cuts from the other wall — two short cylinders crossing steeply — needs
no closed form for where the two conics would meet.
Beside that whole-curve verdict is a block's own: a block every point of
which the model checks lies within the tolerance of a piece of an
operand edge of either face between the same two vertices is that
piece, asked before the block's midpoint is asked to lie inside both
faces — along an edge of one it lies on that face's boundary — and the
piece is placed on the pair's other face as an image where the section
edge would have been. When it lies within the tolerance of an edge of
the other face as well, wherever that edge is paved, it is on both
boundaries and is neither a section edge nor an image: each edge keeps
its own piece. That happens where two boxes touch along an edge and one
is turned a tolerance about the edge's middle, and the two edges' crossing
is hit at points scattered along them by more than a tolerance. It is the seam's last stretch beside a pole where
the small circle crosses it twice, or a rim circle a fraction of a
tolerance from the ellipse a turned face cuts from the wall; built as a
section edge, the block would bound a sliver of zero area on the edge's
face. A circular rim tangent to the section line of two planes meets
that line at a point (ADR-0115). Matching paves and proximity over
a short arc leave the line block to the usual inside and boundary
decisions. An edge that lies in a face of the other operand
(`Interferences::coincident`) is paved and placed the same way whether
or not a face of its own is coincident with that face: a seam on the
ruling two parallel walls cross along splits the other wall as an image,
since no coincident neighbour is there to place it. A cylinder lying on
a plane by its seam only touches the plane, so the seam bounds nothing
there. A straight edge also bounds nothing inside the other plane's face
when both incident trims leave that plane strictly on the same side
(ADR-0095 and ADR-0102). The directions come from the coedges on
planes and on circular cylinders with straight axial pcurves. At both ends
of a cylindrical ruling, the spatial edge and its pcurve image must be in
the plane to rounding or on the side the trim enters. The distance is
evaluated relative to the plane's origin. Its bound accounts for local
arithmetic and the projected rounding of the stored origins. An inward
convex planar corner can still divide a target wall when an exact
straight edge block spans its interior. Both ends must pave or end the wall's boundary
edges and join the crossing sections of both faces of the corner,
including shared section uses for pairs with the target operand
([ADR-0103](adr/0103-a-planar-corner-can-span-a-wall.md)). The pave places
the source block as an image. After a cut, the usual material-sector pairing
copies the edge and endpoints per shell of distinct lumps, or returns
`NonManifold` naming the source edge if the sectors reconnect in one lump.
A piece running along the face's own boundary, a pipe's cap
circle on the bend it joins, keeps the common block held by the
coincident caps. Two transverse planar faces can also share a common
block. Their straight edge pieces must have the same two canonical paves,
the same line to rounding, bounded endpoints within the edge tolerances,
and the same affine trace in the receiving chart. Each edge must bound a
convex material sector whose trim enters the other sector. The common
block supplies one boundary use in place of the repeated edge image and
retains both source edges for provenance. Selection still decides which
faces survive. [ADR-0131](adr/0131-share-a-bounded-block-between-transverse-planar-trims.md)

A straight polygon corner can share a common block with the axial seam
of an outward circular cylinder. The corner's convex material sector
lies on the axis side of its tangent plane. The other trim crosses the
wall along the ruling. The two line blocks have the same canonical paves,
agree to rounding along their supports and match within both edge
tolerances at their endpoints. Both written seam pcurves follow the ruling.
A seam already resolved as separate from the crossing stays separate.
The common block is registered before either edge can be imaged on
the other operand's face. It retains both chart uses of the seam and
both source edges for provenance. [ADR-0135](adr/0135-share-a-cylinder-seam-with-a-tangent-planar-corner.md)

The same bounded-block correspondence applies to an axial edge joining
two outward circular cylinder faces. Each face has one axial pcurve
following the ruling to rounding, and both planes of the convex corner
cross each cylinder there. The join uses incidence within the cylinder
operand, including when retained bodies share the edge. The block
supplies the written trim on each incident face, with independent
images still placed wherever they bound a piece. A cut with four
surviving uses of the block follows the ordinary material-sector
pairing. When the pairs close into distinct lumps, each shell has its
own edge and endpoints on the ruling and two opposite uses of its copy.
Both source edges record the two copies in provenance, and each
original endpoint on the cylinder join maps to one vertex in each shell.
If the pairs reconnect within one lump, the cut returns `NonManifold`
naming the contact.
[ADR-0090](adr/0090-a-shared-contact-is-copied-per-shell.md)
[ADR-0136](adr/0136-share-the-axial-join-of-two-cylinder-trims.md)

Two straight edges joining a plane and a circular cylinder can also
share a common block. The cylinders face in opposite directions relative
to their axes, and all four cross-operand face pairs cross along the
same ruling. Each incident face carries one straight written pcurve
following its spatial edge to rounding. The bounded-line comparison
and ordinary common-block representative preserve both source edges.
The query and common select over the shared block, and a cut whose
material sectors reconnect in one lump returns `NonManifold`.
[ADR-0137](adr/0137-share-the-ruling-of-two-plane-cylinder-joins.md)

A section vertex nothing ends at — two traced
branches crossing on the faces' boundary and leaving both — paves no
edge of a coincident face. A contact curve — a plane and a cylinder, or
two parallel cylinders, touching along a ruling; a ball in a bore of its
radius, along a circle — is recorded separately from sections in the
pave model. It is paved by the *touches*, the hits of either face's
edges on the other face that lie on it (every curve in a face tangent to
the other surface is tangent to it there, so these are where the curve
leaves one face inside the other). Where two coincident caps' rims touch
from outside at a contact's end, a rim hit on the opposite wall and a
seam hit on the opposite cap make no section vertex (ADR-0088). Each
block between consecutive touches whose midpoint is inside both faces is a
*contact*. The midpoint counts as inside a face when it lies on a seam of
that face, since the face lies on both sides of it. The curvature rule
decides a piece whose interior point lands on a seam the same way as one
on a contact. On a closed curve the last block wraps round to the
first touch, and a closed curve no edge reaches is one block
(`boolean/ball-in-bore-cut`, refused as `BooleanReason::TangentContact`). Every list is in a deterministic order and `Display` prints the
whole model, which is what the `inspect` skill reads when a boolean is
wrong. The property tests build their
operands through `arris_debug::prop::body` — a box and a cylinder whose
axis passes through the box, both under one random motion — and, for
the identities whose outcome has to be known in advance, its
`piercing_pair`: the cylinder clears every edge of the box, so `fuse`,
`common` and `box − cylinder` are one shell each and `cylinder − box` is
exactly two, two lumps of one solid that hold the identities like the
rest. The other pairs — the wall crossing an edge, a corner sliced off —
stay in `overlapping_pair`, where `cut` is held to the identity whatever
number of lumps it makes. Two cylinders come from `parallel_pair` — axes
apart between the two tangent distances, some with a seam on a ruling or
flush caps — and `crossing_pair` — equal radii crossing at 30° to 90°,
each through the other, some with a seam through a crossing vertex, its
`common` held to `16R³/(3 sin ψ)` and either `cut` to
`V(target) − V(common)` and two touching lumps. `bar_cut` is the split-order
property's operand (ADR-0009): a box cut by one or two slabs that cross it, drawn together
with a second set of slabs and a resized, re-posed box, so the same
recipe is built twice under a parameter edit that never changes which
entities bound which piece. `standing` draws three to five boxes and
cylinders on one plane, half on whole numbers so bases, tops and walls
come out flush, a wall tangent to another among them: `fuse_many` is held to
the chain of `fuse`s on it (a chain refused `TangentContact` at a step a
later solid covers is allowed), and a box split by a plane and fused back to
`interference` with the whole (`coplanar_prop`). The chained-fuse
property is ignored pending its regression fixtures. The split-and-fuse
property runs and requires at least half the draws to reach `interference`.

`prop::tangent` draws three families whose walls touch along a line, each
in a random pose with a closed form for every boolean: a cylinder tangent
inside a larger one, a bar with a boss tangent to each end, and a column
tangent to a bore along four lines (`tangency_prop`). Each boolean builds
`Full`-green to the closed form or is refused by a modelled reason, never
`Internal`.

`ops::split(m, body, plane: &Frame, control)` cuts a solid by a plane and
keeps both sides (ADR-0051): `Split { positive, negative, provenance }`,
`positive` on the side the frame's `z` points to, either side possibly
several lumps. It is one decomposition with two selections, not a `cut` and
a `common` run apart: the plane enters as a scratch box in the plane's
frame, its near face the plane `Frame` itself, its other faces past the
body's box so they pair with nothing, and runs through the booleans'
decomposition unchanged, so every plane-against-body case the booleans
settle (flush with a face, through an edge or a vertex, along a seam,
through an apex or a pole) is the split's and so are their refusals
(`TangentContact`, `BesideSingularity`). The common's pieces make the
positive body and the cut's the negative, each self-contained: its own
section edges, section vertices and cap faces, one copy per side with
opposite orientation, while every entity the plane does not touch keeps
its id on its side. `Model::discard(body, keep)` frees the scratch box
afterwards, so no entity of the plane is left in the model and its ids
appear in no record: a cap is `Generated` from `Role::Split(SplitPart::Cap(
PlaneSide))`. A plane that misses the body, or only touches it along a face,
an edge or a vertex (or lies within the tolerance of a face, so that a side
would be a sliver), is `SplitReason::NoCrossing`.

`ops::section(m, body, plane: &Frame, control)` is the split's positive cap
made a sheet (ADR-0056): `Option<Section { sheet, area, centroid,
provenance }>`, `None` for a plane that crosses nothing. It is an operation
on `&mut Model`, not a member of `ops::query`, because it adds a body. It
runs the split's decomposition (the plane box, `pave::build` once, the
Common) on a scratch clone of the model, keeps the Common's faces made from
the box's near face whose interior point classifies `Inside` the body (a
region flush with a body face is not section: where the normals agree the
Common keeps the near face's copy of it), gathers them into a `Sheet` of one
open shell per face through `Builder::assemble_sheet`, reversed to face the
frame's `z`, and imports the sheet alone. The body and every entity of the
model are untouched; the sheet's faces are `Generated` from the body, its
edges from the body faces they lie on, and its vertices from the
lowest-dimensional source entities that contain them.

`ops::fuse(m, a, b, control)`, `ops::common(m, a, b, control)` and
`ops::cut(m, target, tool, control)` are three selections over that
decomposition (ADR-0004), one algorithm and one table. The same table
applies to `ops::cut_many(m, target, &tools, control)` and
`ops::fuse_many(m, &bodies, control)` over N operands in one build
(ADR-0050): `cut` and `fuse` are their one-tool and two-body cases. A
piece of operand `k` is classified against every other operand whose box
holds its interior point (a point outside a box is outside the operand,
with no ray cast) and kept by the operand's row of the table: a fuse keeps
what is inside no other operand, a cut the target outside every tool and a
tool inside the target and outside every other tool, reversed. Tools meet
one another as they meet the target, their sections those of the one
decomposition; where a section curve of two operands' faces crosses a
face of a third off every edge — two overlapping holes' circles on a
plate's top — the build makes a **triple point**, found once, as the curve
of the two lower operands' pair against the highest operand's face, kept
when it lies on all three faces and merged with the other section vertices
by the same tolerance components, so a triple point on an edge is that
edge's hit; it paves the three section curves through it
(`VertexSource::TriplePoint`). The coincident row between two tools of a
cut reads the fuse's row, the tools being taken away as their union, and
keeps the piece once, from the earlier operand. A piece flush with faces
of two other operands or more at once — two pockets overlapping on a
plate's top, a pocket repeated by value — is read on the face's two sides:
ahead of it (the side its normal points to) it is outside its own operand
and inside each flush operand whose normal opposes, behind it the reverse,
every other operand as classified; it is a boundary of the result exactly
when the result holds one side and not the other, and is kept once, from
the lowest flush operand, facing out of the material, standing for every
flush face. Where a later pair's section block is an edge an earlier pair
already made on a face both hold — two tools' walls cutting one face along
one curve — the block is that edge (`SectionEdge::shared`), given its
pcurve on the later pair's other face, and generated from all three faces.
When both faces already have a pcurve on the edge, a straight block
between the same two distinct paves in either order reuses both incidences
if the analytic lines agree to rounding at the scale of their source surfaces,
their bounded ends agree within the larger of the stored edge and
incoming face tolerances, and their affine pcurves agree throughout both
written charts. This test covers planes and circular cylinders and
compares the endpoints after placement in the written chart. It caps the
face tolerance at the model's parametric tolerance before converting to
chart bands and requires less than half a period of difference on each
periodic axis to keep opposite seam uses distinct. The first curve owns
the edge and the later curve references it in its block order, retaining
the source pair for image placement and piece selection (ADR-0118).
In a binary fuse a section and a seam image can enter the same bridge
wall from two externally tangent cylindrical walls in separate shells
of one operand. When the old radial normals oppose, the bridge crosses
both walls, the bounded lines and written bridge traces agree, and the
flush rims already share the canonical paves, the seam block represents
the ruling. The section's old wall uses the seam parameter in its own
chart. The bridge receives the image once, the old seam keeps its two
written uses until selection, and all three wall sources reach the
result's provenance.
[ADR-0133](adr/0133-share-a-cylinder-bridge-ruling-with-an-inherited-seam.md)

An image of a tool's edge piece that is a common block of another tool's
piece imaged on the same face is held once, as that piece. An image is
placed on a face once, whichever pair of faces meets it (two coplanar faces
of one operand share an edge inside one face of the other), and a section
block along an edge already imaged there, of any operand, is that edge. A contact
between two tools is read against every other operand along its length,
so two tools touching inside a cut's target are `TangentContact`. The
boolean subdivides a face in its own (u, v). The pieces of its loops
between consecutive paves and the section edges on it make a
planar arrangement — half-edges ordered around each node by their
tangent angle in (u, v), a tie within the angular tolerance by the signed
curvature, a tie of both `BooleanReason::TangentContact` — unless the two
are section edges or images running between the same two nodes along one
curve, which is one section or image entered twice and the invariant fault (`Fault::Invariant`)
— whose regions are walked by taking the next half-edge clockwise from the direction one
arrived from; a cycle turning once counter-clockwise bounds a piece, one
turning clockwise is a hole, assigned by winding to the innermost piece
around it. A cusp, where the walk leaves back the way it arrived within
the angular tolerance, as a blend leaving a line tangent to it does, turns
by ±π as the node's order decided it by curvature: `+π` round a spike when
the leaving curve bends right of the arriving one walked back, never by
rounding. The tangent and the curvature at a node are the edge's 3D
curve's, carried into (u, v) through the surface's first and second
derivatives there, and the pcurve's own where the surface is singular or
the 3D curve is fitted. The rational spline for a cone–plane parabola or
hyperbola carries the derivatives of the conic selected by the
intersector. In the owning cone chart, the spatial endpoint's projection
supplies the chart position for those derivatives. The written pcurve
supplies the trim and the period image
([ADR-0134](adr/0134-an-exact-conic-orders-a-section-in-the-cone-chart.md)).
A fitted pcurve is held to its curve in position. A section ellipse
fitted on a cylinder leaves the point
where it touches the face's rim about 1e-7 rad off the rim's direction,
which the angular tolerance reads as a crossing
(`boolean/fuse-end-disc-tangent-to-wall`). At a pave on a circular
cylinder rim, two fitted section blocks of the same crossing can meet
from inside the wall. When the other cylindrical support is tangent
to the rim plane to rounding and the pave lies on its ruling within
the face tolerances, the supports give the crossing's tangent and
signed curvature for the walk (ADR-0104).
At a convex planar corner, a circular image can cross one straight trim
within the corner's merge tolerance and touch the other trim farther
along the same block, including at its far endpoint. The coplanar
supports establish the crossing and tangency to rounding. When the ray
at the original pave points outside the corner and the circle bends
back into it, the touched trim supplies the angle and the rim supplies
the signed curvature at the shared node. Both views of the ray use
that direction. If both pieces end at tangency and the two-coedge
region has no interior sample, a junction outside the L2 band or a
width bound below L4 clearance yields `Unsupported` naming the cap and rim
(ADR-0114).
At an interior pave of a cylinder ruling, one fitted section can meet
the two pieces of the same straight boundary edge. When that ruling
lies in the plane of a torus's extremal circle and the pave is at a
resolved crossing of the circle, the supports give a tangent along
the ruling and a signed curvature into the trim (ADR-0107). Both views
of the section ray use this direction in the clockwise walk. A fitted
edge between a cylinder and a torus uses the same order when imaged
on a cylinder with the same support to rounding. The source shell
supplies the torus, and a common block can replace a piece of the
ruling in the same chart (ADR-0108).
A transverse cylinder also supplies the direction of a fitted section
at the receiving cylinder's ruling. The ruling is tangent to the
opposite support to coordinate rounding. When the written pave is
within the larger incident face tolerance of the ruling's closest point
to the opposite axis, the support derivatives determine the bend into
the trim (ADR-0111).
A plane that crosses a circular cylinder along two rulings can have a
section within the band of the cylinder's axial seam. When the seam
agrees with its written pcurves and its gap to the plane is resolved to
rounding, the crossing keeps its own paves and block. A neighboring face
whose shared trim meets the seam's bounds must be planar or circular
cylindrical. The same gap distinguishes the seam's hits on those faces
before the face arrangement is walked (ADR-0112). After assembly, a
retained strip between the seam and an axial section must clear L4 in
the stored loop order. A failure returns
`Internal(Fault::Split(SplitFault::NoInterior))` with the operand
cylinder face and rolls back the operation.
An inward circular bore can be tangent to a plane at a ruling beside
its written seam. Before collecting hits, the pave builder checks that
the cylinder axis lies on the plane's material side, that the support
tangency holds to rounding, and that both written seam uses agree with
the spatial ruling. When both endpoints clear the plane on its material
side by more than projected and line evaluation rounding, the entire
seam misses the plane. The hit pass omits the tolerance-only seam
coincidence before it can generate endpoint hits or an edge image.
The cap–plane section paves at the rim touch. A seam coincident to
rounding retains its ordinary incidence
([ADR-0122](adr/0122-keep-a-tangent-bore-seam-out-of-the-column-wall.md)).
A fuse that would retain a narrow circular cap wedge can represent it
with the adjoining straight end trim when the rounded bound on
`2 × area / perimeter` fits within L4's chart clearance. The end trim
pcurve interpolates between the short circle's endpoints in the cylinder
chart. Only the cap end of the neighboring crossing ruling continues to
the written planar corner. Its local pcurve supplies the order at that
corner (ADR-0116).
At a tangent point in the interior of the cylinder chart, the end trim
meets the long cap circle in that chart and the separate seam keeps
its ordinary section paves (ADR-0123).
A face with one positively wound loop and no sections, images, or
touched edges uses its stored coedge order and finds a sample in that
loop's interior. This preserves a fitted cusp in an operand when the
new operation leaves its face untouched (ADR-0104).
Each piece is classified at `region2::interior_point`
carried to 3D by `classify_point` against the other operand, and the
table decides. The ray tests its hits against each face's written trim
through `FaceDomain`. A periodic hit can reach that trim by several whole
periods, as on the major-arc wall of an extruded sketch (ADR-0100).
A ray crosses a NURBS face as it crosses an analytic one
(data-model §Curves, a line against a `Nurbs` surface); were a piece's
ray to reach a pair the table has no form for, it would be
`OpError::Unsupported` naming the piece's face and the first NURBS face
of the other operand, never an internal fault
(ADR-0026 §5):

| Piece of | `fuse` | `common` | `cut` |
|---|---|---|---|
| A (the target) | kept when outside B | kept when inside B | kept when outside the tool |
| B (the tool) | kept when outside A | kept when inside A | kept when inside the target, reversed |
| a coincident face | once, from A, when the normals agree | once, from A, when they agree | once, from A, when they oppose |

The coincident row is read at a piece classified `On` a face of the
other operand that its own face is coincident with: the two effective
normals at the piece's interior point agree or oppose, and the piece is
kept from A alone, in A's orientation, `Modified` from A's face and
`Generated` from B's, or dropped by both. The images of each face's
edges split the other face along the shared region's boundary, so the
piece is exactly the overlap. A common block uses the representative edge piece,
A's, and every use of B's piece is rewritten to it with a pcurve fitted
to A's curve in that use's translate of the domain (a seam's two uses
get two). In an n-ary fuse, two operands may both match an edge piece
on a third operand. Provenance maps each source to the representative's
result edges, including any copies at a contact. A piece classified `On` a
face its own face is tangent to has its interior point on the ruling
and lies to one side of the other operand everywhere else, as does one
classified `On` a seam of that face or a vertex of it on the contact
curve, where the contact ends at a rim; which side is
the *curvature rule*. With `n` the other face's effective outward normal
at the contact, each surface leaves the shared tangent plane across the
contact curve as `κ s² / 2` along `n`, `κ` its normal curvature across
the curve (`Surface::normal_curvature`, the second fundamental form over
the first) signed against `n`; the other body lies on the side of its
surface away from `n`, so a piece is inside it exactly when its own `κ`
is below the other's. The two surfaces agree along the curve to second
order, so any direction across it decides the same, and each surface is
read along its own normal crossed with the curve's tangent. For a plane
and a cylinder it is the plane outside the cylinder's surface and the
cylinder on its axis's side of the plane; two parallel cylinders touching
are `−1/R₁` against `+1/R₂` outside and two distinct radii inside, never
equal, since equal radii touching inside share their axis and are
`Coincident`. Equal curvatures, compared exactly, are a touch of higher
order the rule cannot decide, `OpError::Unsupported` naming the pair.

A binary fuse can also decide an unsplit circular cap whose interior
sample is `On` an ordinary rim of the other cylinder. The plane must
be tangent to the outward wall to coordinate rounding, with the
cylinder axis on the cap's material side. One end of the bounded
ruling must match the rim's tangent hit inside the cap. The other
must meet a crossing section of the two walls at a section vertex on
the cap's own rim. The cap lies outside the cylinder and survives whole.
The wall next to the ruling lies inside the cap's solid, and the
crossing sections keep their existing incidences
([ADR-0124](adr/0124-a-tangent-ruling-can-end-on-an-ordinary-rim.md)).

Before any face is split, the curvature rule and the table decide each contact
between operands at the midpoint of each span. Intersections with a third
operand's faces subdivide the contact before this test. Except where the
cut represents the contact as a ruling, a contact whose
two pieces would both survive is a slit: two result faces touching along
a curve interior to both. Once the kept pieces are
grouped into shells and the shells into lumps, the slit is looked up by the
lumps of the pair's two faces' kept pieces: in two different lumps, the
lumps touch and the result is built — a `fuse` of two solids that touch
along a line is one `Solid` of two touching lumps, each with its own edges
and vertices (ADR-0088); in one lump, or when a face has pieces in a lump
the other's are in, the operation is `Degenerate` with
`BooleanReason::TangentContact` naming the pair — a hole wall tangent to a
side face or a ball in a bore of its radius whose cavity touches the wall.
The lump's boundary would touch itself (ADR-0004).
The [through-cut fixture](../tests/fixtures/boolean/tangent-sketch-cut-from-bottom/README.md)
records four coedges on one ruling in a single Open CASCADE shell. S2
requires exactly two coedges per non-degenerate edge in a solid shell.

In a one-tool cut an interior contact can split both walls along an
exact ruling of an outward circular tool wall tangent from inside to a
planar target face ([ADR-0101](adr/0101-a-bounded-tangent-ruling-can-separate-cut-lumps.md)).
The cylinder axis must be parallel to the plane at the radius to
rounding, including the rounding of each stored frame origin along the
plane normal. Both ruling ends must be existing crossing-section
vertices of the cylinder that also pave or end target wall edges. When the
ruling coincides with a written cylinder seam, its seam block is
imaged on the plane. The two material sectors are bounded by opposite
plane and cylinder coedges that point into their pieces along the same
tangent ray. The cut groups each pair into a shell and builds where the
pairs belong to separate lumps. Each shell carries its own edge and
vertices at the contact. If the two sectors reconnect into one lump,
`TangentContact` names the source faces. A cut with several tools
decides tangent contacts by the surviving face pieces.

If two shells from one operand contribute faces to the same result lump,
the checker tests those output trims for inherited touches. It subdivides
a contact curve at its intersections with the face trims. For an isolated
point, it checks both trims, including any seam or pole at the contact.
A touch away from shared topology returns the same refusal naming the
two operand faces. A joining piece that covers
the contact can fuse the shells. When the operands touch only at a point
or along a ruling, a `cut` keeps the target whole and a `common` returns
`Empty`. Open CASCADE can imprint that contact on the target, as the
`boolean/tangent-outside-cut` and hinge cut fixtures record.

Moving the tangent through-cut 0.25 inboard leaves a genus-one through-hole.
Moving it 0.25 outboard opens a genus-zero notch. Each result has one lump
(`boolean/tangent-sketch-cut-from-bottom-offsets`).

A piece `On` an edge or a vertex, or on a face its own is neither
coincident nor tangent with, lies within the tolerance of the
other operand at its interior point — a sliver between a seam and two
section curves beside the point where they cross is within it
throughout — and is decided by the *transversal rule* at a section edge
it has instead: at the edge's midpoint, the direction into the piece is
its surface's normal crossed with the edge's tangent as the piece's loop
walks it, and the piece is inside the other operand exactly when that
direction is against the other face's effective outward normal. The
piece crosses no face of the other operand inside itself, so every such
edge decides the same, and the one read is the one whose two surfaces
are furthest from tangent; nothing in it measures a distance, so no
tolerance decides it. When the reported entity belongs to a face with
an isolated touch and these rules leave the side open, selection tries
other points on the same trimmed piece against that operand. Candidates
stay on the original surface in the piece's seam translate and clear its
loops at the classifier's parameter band plus their chord deviation.
The first clear verdict enters the ordinary selection table. A sample
that remains undecided after the bounded retry returns the named
`OpError::Unsupported` (ADR-0089). The survivors are
grouped into shells by shared edges — none is
`Degenerate` with `BooleanReason::Empty`, or with `InputReason::ZeroThickness` when
what was dropped lay on the other operand (two solids sharing only a
face). At an edge piece with more than two uses, the face normal crossed
with the oriented edge tangent gives the direction into each piece at
the edge's midpoint. In cyclic order about the forward tangent, a
reversed use enters material and the next forward use leaves it. Shell
grouping connects the pairs across material. Ties within the model's
angular tolerance and consecutive uses with the same orientation return
`InputReason::NonManifold` naming the edge (ADR-0090). Each shell gets
its own copy of a shared edge piece and its endpoints, or of a shared
vertex at a point contact. The first shell can keep existing ids.
Provenance records every copy from each source.
An edge still used more than twice in a shell returns `NonManifold`.
The same refusal names a vertex where the corners of a shell form more
than one fan, as when a wall is pinched at a singular point of a section.
Several shells are ordered into lumps, each outer shell then its voids
(ADR-0006). The boolean assembles them once into a clone of the model and
reads `arris_check::lumps` of that body, using B1's order. Shells in the
same lump that still reach a shared edge or vertex return `NonManifold`.
When pieces of two operand shells contribute to one result lump, the
rebuilt boundaries decide whether separate copies of the operand contact
survive. A bridge that covers the contact joins the lumps. Surviving
copies of an exposed edge or vertex contact in one lump return
`NonManifold` naming the source entities. A bridge under a pin tangent
to the four walls of a square hole leaves the contacts exposed. The
inherited-contact check names the coincident rim and seam vertices.
The floor joins the pin and walls into one shell, with four uses at
each ruling on the exact boundary.
[Joined pin fixture](../tests/fixtures/regression/cad-recode-sketch-contact-317/README.md#first-refusing-decision)

A retained tangent ruling within one lump calls for `TangentContact`
(ADR-0088). The exposed
cylinder bridge regression still builds with the left wall's seam
touching the right wall's interior. Full misses the contact.
[Fixture evidence](../tests/fixtures/boolean/fuse-cylinder-bridge-over-tangent-pair/README.md#controls)

The boolean also checks each shell for new pairs of coincident vertices
under V4. An unchanged pair inherited from one operand shell can survive.
A new pair returns `NonManifold` naming its source entities (ADR-0090).
A split target, a disjoint `fuse` and a cavity are each one solid. Two
pieces in one lump whose output trims retain an isolated
touch away from shared topology return `BooleanReason::TangentContact`
naming the source faces. Two lumps that retain an isolated touch can
build with their own edges and vertices (ADR-0089). For a ring torus
touching the centre of a box face, the tracer gives a `MeetPoint` in
all three poses in `boolean/torus-box-point-fuse`. At the torus's seam
vertex the two tangent edge hits meet at that existing vertex alone.
Along the equator seam away from the vertex, the one tangent hit adds
no pave. Off both seams the face pair supplies the point without an
edge hit. The three poses preserve both operands' face trims. The shells are
assembled through `Builder::assemble` with every untouched entity of a kept-by-id operand
`Keep` (for an operand copied because it shares entities, the copy's, so
not the caller's ids: below): a face whose loops changed at all, even
only by a split edge or a re-tolerated vertex, is a new face `Modified`
from the old; the tool of a `cut` keeps nothing, every entity of it `Deleted` and each
surviving piece `Generated` from its parent (data-model §Provenance).
A `fuse` and a `common` have no tool: both operands are kept by id, so
an untouched face of either keeps it, and the result's body is `Modified`
from both operands' where a `cut`'s is `Modified` from the target's
alone; a result shell is `Modified` from the operand shells its pieces
came from, and a cavity made of a cut tool's pieces alone is `Generated`
from the tool's shell. Tolerances follow data-model §Tolerances' growth rule and a
piece keeps its parent's.

Operands may share entities: a body split and fused back keeps the faces
the split left untouched, by id, so it shares them, their edges and their
vertices with the body it was split from. The pave model reads every
entity as one operand's, so `boolean/shared.rs` replaces an operand that
shares any vertex, edge, face or shell with an earlier operand by its copy
(`transform`'s `copy_body` on the same geometry) inside the boolean's
transaction, and writes the result's record and a refusal's entities back
against the caller's ids (data-model §Provenance, ADR-0087). An untouched
entity of the copied operand that the result keeps is therefore a new id,
`Modified` from the caller's: the one exception to "an untouched entity
keeps its id". Once the boolean succeeds the copy's entities the result
does not reach are discarded (`Model::discard`). Operands that share
nothing are read as given. `interferences` and `interferences_many` read
every operand as given.

The keep-by-id assembly and the provenance writer above are
`arris-ops`'s own `rebuild` module (ADR-0004), not the boolean's: a
`Policy` per operand (`Reuse`, an untouched entity kept by id and a piece
`Modified` from its parent; `Regenerate`, every entity `Deleted` and a
surviving piece `Generated` from it, the tool of a `cut`) turns the
pieces a boolean has already decided on into an
`Assembly` and, once `Builder::assemble` returns it, writes the generic
half of their provenance — every operand entity kept, modified or
deleted, the shell reconciliation, a coincident piece's stand-in — from
the same `AssemblySlots` `transform` reads its own outputs through. The
boolean layers its own two relations on top — a section vertex's or
edge's `Generated` from the face pair that made it, meaningless without
`Interferences` — inline, over the `Provenance` the writer returns.
`rebuild` owns the piece vocabulary a producer speaks to it (`VRef`,
`ERef`, `SubEdge`, `PieceUse`) and takes a boolean's section geometry as
new vertices and sections (`NewVertex`, `NewSection`), so it names nothing
of the boolean's: the dependency runs boolean → rebuild only.
`boolean()` is `rebuild`'s first caller; a blend is its second, through
`rebuild::rewrite`: one operand, its faces kept by id unless their loops
change, its edges and vertices kept unless a new edge is a piece of one
or a face's new loops no longer reach them, the blend faces added after
each shell's own, and the same generic provenance — kept unrecorded, a
piece or a replacement `Modified`, the rest of what is gone `Deleted`,
each shell and the body `Modified` — over which the blend adds its
`Generated` records. A `Rewrite` is filled through its index-returning
methods (`vertex`, `edge`, `face`), and an edge use is built by
`StoredUse::new` (a new pcurve) or `StoredUse::of` (an operand's use
carried over), with `rebuild::along` turning a direction flag into an
`Orientation`.

A body is read for such an edit through `body_view::BodyView` (crate-private
in `arris-ops`, the seam shell and offset share with the blend): each face's
effective orientation and shell, every edge's uses and every vertex's edges
in the body's own order, with `outward`, `convex` and `tangent_at` asked
of them.

`ops::fillet(m, body, edges: &[Edge], radius, control)` blends the listed edges
with a rolling ball, one stripe per edge built in closed form from the
edge's two faces (ADR-0007). The table: two planes blend to a cylinder
of the radius on the line where the faces' offset planes meet — its
frame's `X` at one contact ruling and `Z` along the edge, so the contacts
sit at `u = 0` and `u = π − φ` for normals `φ` apart and `v` is the
edge's own parameter — with the contact on each plane the line at
`r tan(φ/2)` from the edge, a `Line` pcurve there and a ruling on the
cylinder. A plane against a cylinder along a ruling blends to a cylinder
too: the ball's centre is on the plane's offset by `r` and on the
cylinder coaxial with the face at `R − r` or `R + r` — the ball inside
the face's cylinder or outside it — the one of their two lines on the
edge's side of the axis, and its contact with the face is the ruling
through that centre, a `Line` pcurve at fixed `u` in the translate of
the face's own loop; the contacts sit at `u = 0` and at the angle
between them about the blend's axis, no longer `π − φ`. That pair has no
chamfer in the table, and no miter: its contact on the cylinder misses
the other blend's on the third edge, so a corner with a ruling blend is
`VertexBlend`. Two
cylinders with parallel axes along a ruling blend by the same ball found
in the cross-section: each face is a *trace* (a line or a circle in the
plane square to the edge), the traces offset by `r` toward the ball cross
at its centre — for two circles the root on the edge's side of the line
through the axes — and the fillet is the cylinder of radius `r` about the
line through it, both contacts rulings with `Line` pcurves; the chamfer is
the plane through the two rulings at chord `d`. A face across cuts either
as for a plane against a cylinder (ADR-0037); a corner with another blend
is `VertexBlend`, and axes that cross or are skew stay `Unsupported`. A plane against a cylinder along a circle — a hole's rim,
a boss's base — is a closed edge and blends with no ends: a torus
coaxial with the cylinder, its centre circle at `R + sσr` for `s` `−1`
on a convex edge and `σ` the side of the axis the cylinder's outward
normal points to, minor radius `r`, one quarter of its tube between the
contacts; it chamfers to the 45° cone through the same two circles at
`distance`. Each contact uses the rim circle's frame and range, with
its radius and axial height read from the meridian construction.
The planar contact takes its axial height from the cap support
(ADR-0108). The blend's frame has the cylinder's `Z` and its `X` at the
edge's vertex, so its `u` seam
— a tube circle of the torus, a ruling of the cone — runs between the
two contacts' vertices in the half-plane of the cylinder's own seam,
which is shortened to the contact on the cylinder; that vertex must
carry no other edge, else `VertexBlend`. Two such rims on one face
(`blend/crowd.rs`) are read first, on the face's meridian from edge to
contact — the radius on a plane, the height on a cylinder or a cone — and
bands that overlap or meet, the contacts swapped or one, are `TooLarge`
naming both edges and the face, before anything is built. A plane against a cone along a
circle coaxial with it — a frustum's rim, a conical boss's base — is the
same construction read in the half-plane bounded by the axis (ADR-0036).
Each face's meridian is a line there. The ball's centre is where the two
lines offset by `r` toward the ball cross, and each contact is the foot
of the centre on its meridian, a parallel of its face; the fillet is the
torus of the centre's distance from the axis and minor radius `r`, the
chamfer the cone through the two circles at `distance` along each
meridian, at the chord's angle to the axis. The plane against a cylinder
is the case of one meridian square to the axis and one parallel to it, and
a cone against a coaxial cylinder or cone — a turned part's shoulder — is
the case of neither a plane's: the same two lines, the torus coaxial with
both, or a chamfer cone through the two contacts. A sphere centred on the
axis or a coaxial torus is a circle meridian — the sphere's great circle,
the torus's tube circle — against a plane, a cylinder, a cone or another
of them along a parallel (a dome on a cylinder, a toroidal bead on a
disc, a torus ring cut square to its axis): its offset is the concentric
circle `r` toward the ball, the centre the crossing of the two offsets
nearest the edge, its contact the foot along the radius, a line at
constant `v` on the sphere or the torus; a chamfer's contact on it is at
the chord `distance` from the edge, as Open CASCADE measures it. A sphere
or a torus whose axis is not the edge's (a torus's meridian circle, a
sphere's tilted circle) is `Unsupported` naming the pair, and so is a
chamfer whose chord lands square to the axis or along it, which a circle
meridian can make and no fixture holds yet. Each curved face's seam
is shortened to its own contact as the cylinder's is (a vertex with a seam
of each, and no other edge, is the closed edge's), and a contact at the
axis or past the cone's apex, an offset circle shrunk to nothing or two
offsets that do not cross is `BlendTooLarge`. An open arc of such a circle —
a rim split where a file put its vertices, a D-shaped notch — blends to
the same torus or cone over the arc's own range (ADR-0035), with the
blend's `X` at the arc's start vertex and no seam: its loop is a
rectangle in (u, v). Each end is a corner of three edges trimmed by the
face across. A plane through the cylinder's axis meets the torus in the
tube circle at the vertex's angle and the cone in its ruling, exact on
the plane and a line at constant `u` on the blend; the corner's radial
line on the plane and ruling on the cylinder are shortened to the
contacts, and the face across takes the section between them. A plane
parallel to the axis and off it, or a cylinder about a parallel axis off
it (a second boss), is met by each contact circle at its own angle, in
closed form in the circle's plane — the crossing on the vertex's side —
so each contact keeps its own range; the end is the section of the
blend's exact surface with that face, traced by `trace_section` and
fitted between the two trim points by `fit_branch` (`blend/traced.rs`,
ADR-0037), its pcurves fitted from it, and the face across takes it as
an edge. A cone's end on a plane off the axis (a hyperbola) is a pair the
tracers do not take and stays `Unsupported`, as does any other face
across, naming the blend's surface and that face; an arc that meets
another blended edge anywhere but at a junction (below) is `VertexBlend`.
A torus is held to its
regular band (ADR-0080), a horn or a spindle torus included; a stripe whose
arc of the tube runs onto the axis, a contact that reaches the axis, a contact or an end
section that leaves its face, or a seam or a corner edge that the trim
misses or consumes is `BlendTooLarge`. A failed corner trim names the
blended edge and the corner edge.
`ops::chamfer(m, body, edges, distance, control)` is the same
operation cut flat: two planes chamfer to the plane through the lines at
`distance` from the edge along each face — its frame's origin on one
contact, `X` across to the other and `Y` along the edge — and every end
segment and corner line is the chord between two points of the
construction, exact on every plane it lies on, never the intersector's.
Convex or concave is read from the
dihedral, and the contact curves come from the construction, never from
the intersector. Each end is trimmed by the face across the corner — at a
vertex of three edges, the plane the corner's other two edges share:
the section is a circle when that plane is perpendicular to the edge
and an ellipse when oblique, exact on the plane and a `Line` or a
fitted `Nurbs` on the cylinder by the oblique-section rule, at the arc's
own tolerance. A cylinder or a cone across — a rib running into a boss —
is pierced by each contact line at the root nearest the vertex, in closed
form; a fillet's cylinder meets it in a quartic, traced along the rulings
by `trace_section` and fitted between the two trim points on the blend's
band (`blend/traced.rs`, ADR-0037), and a chamfer's plane in the conic
the intersector writes exactly, the stretch between the two points on the
chamfer's band; that face's pcurve is placed in its loop's translate at
the corner edge. The corner vertex goes, the corner's other two edges are
shortened on their own curves to the arc's ends, and the face across
takes the arc in its loop. At a *mixed* corner — its two edges of unlike
convexity, a blend running into a step — the trim on the edge of the
blend's own convexity lies past the vertex, and that edge is lengthened
along its own analytic curve to it instead (`blend/mixed.rs`,
ADR-0038): one edge, `Modified`, its pcurves derived again over the new
range, the stretch checked inside the face it runs down; the face across
grows by the region the arc bounds. A contact that instead leaves its face
through a convex edge that is not the corner's own, an outer edge or a
hole's rim, is a *run-over* (`blend/run_over.rs`, `blend/rolled.rs`,
ADR-0071): between the two crossings the ball rolls on that edge, and the
**rolled face** is skinned through the sections in the stripe's planes
from the contact on the blend's other face to the edge, a fitted
`Nurbs`; the closed-form blend ends at the section through each crossing,
tangent across, the ring's torus open at the rolled face and the open
edge's cylinder two faces. The edge is split at the crossings, and where
it is a hole's rim the hole's loop joins the face's outer loop. Only a
convex line or circle crossed exactly twice away from a corner end is
accepted; any other is `BlendTooLarge` naming the blended edge and the
edge it crosses. The face across an end may be several
pieces (ADR-0043): at a vertex of more than three edges whose extra edges
are all sharp and of the blend's sense, and the faces between the two corner
edges a fan walked through the vertex's star, the end is one arc per piece,
each the section a lone face across would give, with a vertex where the
blend's surface crosses each extra edge, which is cut there; the vertex is
`Deleted`. Where both corner edges lead to the one face and other edges
also stand at the vertex (a box set on another's top edge), the end is that
face's single arc, the vertex stays with the edges it does not reach, and
the face's loop splits in two. A **concave** blend whose face across was left in
flush pieces by a fuse (a *flush fan*, ADR-0082: planar pieces with parallel
normals, convex corner edges, tangent extras) ends on the first piece as for
a lone face: its arc is the lone section, the first piece takes the region
the arc and the corner edges bound, the second corner edge is cut at the
section and its part to the vertex becomes an edge between the first and
last pieces, and the vertex stays with the extras and any middle piece
untouched. Pieces on a curved surface, or a convex blend there, stay
`VertexBlend`. Two blends meeting at a vertex whose third
edge stays sharp meet in a miter: the two equal-radius cylinders' axes
cross at the ball's one centre, and the miter is the ellipse of the
plane through it bisecting the axes — minor radius `r` toward the shared
face, major radius `r / sin(ψ/2)` for the edges `ψ` apart — from the
point where the two contacts on the shared face cross to the point on
the third edge where the other two contacts meet it, written from the
construction and fitted as a `Nurbs` pcurve on each cylinder; the third
edge is shortened to that point, no arc enters any face, and the miter
edge belongs to both blend faces. The two far contacts meet the third
edge at one point exactly when the two edges' dihedrals are equal (a box
corner, any right-angled prism). Where they differ (a slanted prism's
vertical edge and its cap edge) the corner is two pieces (ADR-0044): the
miter curve runs from the point where the contacts cross on the shared face
to `m`, where it meets the narrower blend's far contact, and a trim arc
then runs from `m` to the wider blend's far contact on the third edge — the
section of the wider blend with the narrower blend's far face, a circle or
line, exact on the plane and fitted on a cylinder. The wider blend is the
one whose far contact reaches farther along the third edge (a pair's
property, not an edge's), the far face takes the arc in its loop, and the
third edge ends at the arc's end; equal dihedrals are the case of an empty
arc. Two chamfers at such a corner meet in the line between the same two
points, and unequal angles with the third edge give the same two pieces
with a chord for the arc. For two straight contacts, the line solve
projects cross products of the origin displacement onto the directions'
common normal. The normal's length tests angular parallelism and the two
solved points must meet within the incident linear tolerance. The same
solve serves the three-stripe corners and the contact-to-spine crossing
at a stripe end
([ADR-0120](adr/0120-solve-straight-blend-contacts-with-their-common-normal.md)).
Three blended edges at
a vertex of three planes, every blend convex or every one concave, meet
in a corner, and no corner edge is cut: each face's two contacts cross at
one point, the corner's three points, and each blend ends on the
corner face between the points on its two faces. Three fillets' axes meet
at the ball's one centre, and the corner is the sphere of the radius
about it, tangent to each cylinder along the great circle through the
centre square to its axis — no equal-dihedral condition, as a miter
needs. The sphere's frame has `Z` toward the point of a face square to
the other two, so the side between those two is the equator and the other
two sides meridians, every pcurve on the sphere a line; the meridians
meet at the pole, that point, crossed by a degenerate edge as a
revolve's sphere closes at its axis. A fillet corner with no face square
to the other two would put a side on a tilted great circle with a fitted
pcurve and stays refused, a backlog line. Three chamfers meet in the triangle of the three
points, each side a chord in one chamfer's plane, at any such corner.
The selection follows chains (ADR-0035): at a *tangent vertex* — three
edges, the two faces of the third tangent there, the next edge open, not
itself a tangent dihedral, sharing exactly one face with the blended one,
convex where it is convex and concave where it is concave, and running on
within a right angle — or a vertex of four edges where both of the
blended edge's faces turn (ADR-0039): the next edge sharing no face with
it, and each of the two others tangent there and between one face of each
— or a vertex where the blended edge runs on with nothing turning
(ADR-0041): the next edge sharing both its faces, the vertex carrying no
other edge (the second vertex of a rim split in arcs), only a seam of one
of those faces (the first), or a seam of each where both turn (a cylinder
against a cone) — the blend runs on into the next edge with the same
kind and size, and on from there until a vertex that is not one, so naming
one edge of a chain or all of them gives one result with the same ids.
Two faces are *tangent* for a blend — at a vertex the walk reads, along
the blended edge itself, and at a corner edge — where their outward
normals agree to the angular precision, or where the blend's radius or
distance times the sine between them is within the faces' tolerance
(the default where theirs is smaller): a ball touching one face then
touches the other within the tolerance the blend is built to, so the two
stripes' contacts meet as one ball's would (ADR-0040). A file writes a
tangency to a few `1e-10`, which the angular precision alone reads as a
sharp edge. At a *kink* — a chain end's vertex of three edges whose corner
edge is tangent within the vertex's tolerance though not its faces' — the
walk makes the end as the build would, and runs on through the vertex
only where that end's contacts miss the face across (ADR-0075); an end
across that is pierced stays an end. Across the kink the two runs' end
balls stand `2r·sin(θ/2)` apart along the edges: the contacts on the
shared face end where they cross, the far ones meet on the corner edge,
and the junction is the arc of the balls' mean from the one point to the
other, its pcurve on each blend pinned to that blend's own contacts. The
arc and its two vertices take half the gap as tolerance, which the
vertex's bounds; past it, the chain is `TangentChain`. A kink too slight
for its contacts to cross (CTC-05's `v115`, `7e-6` rad) ends them where
they are, a walked contact that leaves a NURBS face's domain before the
vertex ending where it leaves, and pins the contacts on the shared face to
the junction's point, their edges and the vertices they end at taking the
shift as tolerance. Where a tangent vertex's third edge leans and the
shared face is no plane or the edge no line, the shared ball is found along
the edge by secant steps (ADR-0072 as amended).
Each edge keeps its own stripe and its own blend face. At a tangent vertex
the two stripes are one ball's, and they meet in a *junction*, recorded as
a miter is: the ball's great circle square to the edges' common direction
for fillets, the chord of the same two points for chamfers, from the point
`q` where the two contacts on the shared face meet to the point `p` where
the other two meet on the third edge — a line at constant `v` on a
stripe's cylinder and at constant `u` on a ring's torus or cone, every
pcurve exact; the third edge is shortened to `p`, the vertex goes, and no
face across takes an arc. At a vertex of four edges the runs share no
face, and `q` lies on the second tangent edge instead: each contact meets
the other run's contact across the tangent edge between their faces, and
both tangent edges are cut, `Modified`, at their points (ADR-0039 §2).
Where the runs share both faces (ADR-0041 §2) each contact meets the other
run's on its own face, `q` on one face and `p` on the other; nothing is cut
at a vertex of two edges, and at the seam's vertex the seam is shortened to
`p`, as a closed edge's is; where both faces turn, each seam is cut at the
contact on its own face. Every vertex of a rim split in arcs is one of
these two, since a seam ends on the rim, so the rim blends as the ring it
is, one face per arc.
A chain that reaches a pair outside the table is
refused naming that pair and the edge the walk reached. The edges are
blended in the body's iteration order, whatever order they are listed in, so the result
and its ids are the same for any order of one set; disjoint blends share
nothing but the faces across their ends, where a corner edge between two
of them is cut at both its ends in one edge. A contact line or an end arc that
would leave its face through an edge that is not the corner's own, or a
corner edge shorter than the trim — decided in the face's own (u, v)
through `FaceDomain::side` at `check_samples` interior parameters, and
by the curve's polyline crossing no loop of the face that neither of its
ends lies on (a hole smaller than the samples' spacing), a
contact inside its face and an end arc inside the face across where the
blend and both corner edges share a convexity — a convex blend between two
convex corner edges — and outside it where they differ, a convex blend at
concave corner edges (a rib's root on its plate) or a concave blend at
convex ones (a pocket's rim), the arc lying in the hole the footprint
leaves or the corner gained, and outside it at a mixed corner; a trim
past the vertex anywhere but on a mixed corner's edge of the blend's
convexity, on a fitted curve, or along a stretch that leaves its face —
the same at a face across of any kind the end takes (a plane, a cylinder
or a cone, ADR-0037) and at a ring's open arc end — is
`BlendReason::TooLarge` naming the edge and the face or edge the blend
runs out of. An end at a cusp — a vertex of three edges where the
next edge leaves the way the blended one does, the two walls tangent
along the third edge, the spine, both edges of one sense so that both
walls lie on one side of the face they share (a crescent's sliver of
material, or its pocket), or a convex blended edge at an overhang tip —
is cut by the next wall (ADR-0042, ADR-0079): the
contact on the shared face is trimmed where it crosses the next edge,
in closed form, and the contact on the blended edge's wall where it
meets the spine, at the vertex's own angle on a ring and where the two
lines cross on a stripe, the next edge and the spine shortened to those
points, and the cut between them is the stripe's section with the next
wall, traced and fitted as an end on a curved face across is, its
stretch ending at the node where a fillet touches that wall on the spine
— a branch that starts and ends at the node reaches it at either end.
At an overhang tip the cut extends the next wall outside its old face
domain; at a same-sense cusp it lies inside. The stripe stays one exact
face, including the portion Open CASCADE splits off as a fitted cap.
A cusp whose next edge is blended too is the two stripes' mutual trim
(ADR-0084 §4′), joined before `build::vertex_joins` refuses a cusp and
apart from a tangent chain's junction, a miter and a corner of three:
each stripe runs on toward the cusp and the other is the cutter, ADR-0042's
cut by the next wall with the other stripe in that wall's place. The
contacts on the shared plane `T` end at `T*`, where they cross (over the
walls' offsets' meeting `Q`), the contacts on the walls at `S`, on the
spine one size from `T`, both closed forms; the section of the two exact
surfaces runs between them, traced and fitted (`blend::mutual`), its
branch ending at the tangency at both trim points. It is assembled once
as a miter's edge is, shared by both stripes; the spine is cut at `S`
and the cusp vertex goes; no face is added. Two open circular arcs of one
sense filleted under a plane build so, and so does an arc with a straight
edge (a plane wall normal to the plane, the line's stripe a cylinder); a
chamfer of both is the same join of the chamfer faces (cones, a plane for a
line), their section the intersector's closed form for a plane and a cone,
traced for two cones; any other cusp of two blended edges (two lines, mixed
senses) is still refused. The join holds for a size under the gap the two
stripes' contacts cross within and under the section's reach to the spine
(a crescent or pocket: `r < min(big − small, h)`; a spandrel:
`r < min(a/4, h)`); past it the cusp is `BlendTooLarge` naming both edges.
Two fillet cases inside that domain are open: a spindle torus on the big
arc, whose plane-against-torus pair `Full` leaves undecided, and some rigid
poses refused `Unsupported` for want of a closed form (`docs/BACKLOG.md`). A
tangent dihedral, or an end at a vertex where a corner edge's two faces
are tangent but which is neither a tangent vertex nor such a cusp — a
concave blended edge at an overhang tip (Open CASCADE refuses the pillar's but
builds FTC-06's with fitted caps, ADR-0079); a cusp whose next edge is
blended too where the mutual trim above does not take it; the next edge turning back with no cusp, or itself a tangent
dihedral — is `BlendReason::TangentChain`; a
vertex of
other than three edges (but the chain junctions of two and four above), a miter
of blends not both convex or both concave, a miter with a ruling
plane–cylinder blend, or a corner of three blended
edges whose faces are not all planes, whose blends are mixed, or — three
fillets — none of whose faces is square to the other two, is
`BlendReason::VertexBlend` naming the vertex; a surface pair
outside the table — two cylinders, a torus against a cylinder off its axis
or a plane through its axis, a plane against a cone that is not a coaxial
circle (an oblique plane's ellipse, a plane through the apex along a
ruling), a NURBS face — or a face across an end the closed forms and the
tracers do not take, is
`OpError::Unsupported` naming the kinds and the faces; an empty list,
an edge listed twice and an edge of another body are `BlendReason::NoEdges`,
`RepeatedEdge` and `EdgeNotInBody`. A blend that meets a third face while
its contacts stay inside their faces is not detected by the operation:
S5 catches it in the corpus. Provenance is rooted at the edge with no new
`Role` (data-model §Provenance).

At a convex straight wing root split by a circular cap rim tangent to the
edge, two selected edges can share one inclined plane and have separate
coplanar slivers on the cap. The fillet keeps one cylinder and takes both
slivers. Its cap contact extends beyond the wing walls to the cone rim,
with a separate contact edge on each retained cap partition. Each end
has a fitted cone section from the cap to a transverse wing wall, followed
by an exact wall arc to the inclined contact. The incidences, the monotone
section band and the retained trims bound the supported case (ADR-0132).
A concave stripe ending at a smooth cap partition collinear with the wing
wall rim uses the ordinary wall arc and keeps the partition's tail between
the cap and the extended wall.
An unsplit concave root outside the hub circle can have its contact cross
one or two circular cap partition edges between the walls. The same
cylinder contacts the neighboring cap between the crossings and the two
retained original cap pieces beside the walls (ADR-0132).

A **walked stripe** (ADR-0062, `blend/walked.rs` and `walked_blend.rs`)
blends a fillet's edge the table does not hold: a NURBS face against an
analytic one or another NURBS face, or two analytic faces whose edge is no
closed form — cylinders on skew axes, a B-spline edge. `stripe` and `ring` refuse such an edge as
`Unsupported`; the dispatch (`build::classify`, `make_stripes`) then walks
it. The ball's centre runs on the section of the two faces' offsets by the
radius (a NURBS face's fitted over the band the ball sweeps, an analytic
one's exact), traced by `trace_section` — two fits marched (ADR-0068) — or,
where the pair has a closed form, the intersector's own curve; every sample is snapped by Newton onto
the two exact distances, so the contacts are the exact feet. The surface is
`fit_skin` of the ball's arcs along the spine, `u` across from the contact on
the edge's first face to the one on the second, `v` along the edge's own
direction; the contacts are its isocurves `u = 0` and `u = 1`, whose
pcurves on the blend are exact lines. An open edge's `Stripe` has
`Section::Walked`, and each end the face across cuts is the section of the
surface with that face traced and fitted (`walked_end`, then the
closed-form ends' own `finish_end`): a plane, cylinder or cone across. A
closed edge is a `Ring` with `across` set: the loop is the stripe's with the
two ends one seam, the ball's arc at the edge's vertex. Both contact
edges and their pcurves use the fitted surface's exact along-stripe
domain. The seam's two pcurves lie at those domain endpoints and use
the seam arc's own parameter range. The faces' own seams are cut to the
contacts as the table's ring does. At a tangent vertex
of its chain a walked stripe meets the next stripe, table or walked, as the
table's do (`junction`): on the ball's arc in the vertex's normal plane,
its surface's isocurve at the end `v`. Where the tangent edge `w` is a
line that leans out of that plane, the two runs' balls there differ, and
the junction is one ball off the vertex on `w`'s offset (ADR-0072): the
centre `c* = w_r ∩ offset(P, r)` lies on both spines, both runs end at
`c*`, the walked skin refitted along its spine to end there, and `w` is cut
at `p = c* − r·n`. Where `w` is not a line (a face turning tangent along a
curve that plane crosses, an annulus into a torus), or `c*` lies past the
spine's reach, the vertex is `VertexBlend`. Where the vertex is on a seam of
an end face, the junction is the ball on the spine whose contact on that face
lies on the seam (`seam_ball`): both runs end there, the seam is cut at its
contact and the vertex is consumed; no root within the reach is
`BlendTooLarge` (ADR-0083). At a *vanishing end*, where
the edge's faces turn tangent within its tolerance, the stripe narrows to a
pole at the vertex where the ball there touches both faces at it (ADR-0062
§5). Where they only run within that tolerance of tangent, it stops short
on its narrowest exact arc, at a new vertex on the edge whose tolerance
holds the arc, and the edge's remnant runs on from there to the vertex
(ADR-0074). A walked stripe at a miter or a corner, a face across that is
NURBS, a cusp or a fan, and a vanishing end whose new vertex would pass
`max_tolerance` are refused by name (`VertexBlend`, `Unsupported`,
`TangentChain`), as is a contact that misses its face across beside a
corner edge tangent within the vertex's tolerance. A radius past a principal radius is `BlendTooLarge`.

A **walked chamfer** (`blend/walked_chamfer.rs`) is the same assembly with no
ball: the stripe's `Path` is a `Chord`, whose contact on each face is the root
of the edge's normal plane and the sphere of radius `d` about the edge's
point on that face (Newton from the face's foot of the point), carried past
the edge's ends as the edge's curve goes on. The surface is `fit_skin` of
the chords, degree one across, so it is the ruled surface between the two
contact curves and `u = 0`, `u = 1` are the contacts. `Section::Walked` has no
`centres` for it, and its junction with the next stripe of a chain is the
chord from `q` to `p`, as the table's chamfers.

An open walked fillet checks its cylindrical contacts against the
support's loop polygons after end trimming. An open walked chamfer
checks each contact this way. A loop can carry the contact's end on one
coedge and cross its interior on another. Crossings of the sampled
polylines locate intervals in the contact's parameter range. At each
interval midpoint, the face's domain classifies a point evaluated on
the fitted contact pcurve, using its periodic translates and entity
tolerances. An exterior point beyond those tolerances gives
`BlendTooLarge` with the stripe's edge and the support face
([ADR-0062](adr/0062-a-blend-with-no-closed-form-is-a-walked-stripe.md)).

`ops::offset_faces(m, body, faces: &[Face], distance, control)` moves the
chosen faces of a solid along their outward normals by a signed distance —
positive adds material — and returns the result with its provenance
(ADR-0048). It works as `blend` does, over `body_view` and
`rebuild::rewrite`, by phase in `offset/`. The chosen faces are closed over
tangent edges (`chain`), so a filleted edge's blend and the face beyond it
move with the one chosen, as a consumer's press-pull selects its chain; an
edge between two moved faces that are tangent is carried along their shared
normal, a line shifted and a circle re-radiused and moved along its axis,
and any other such curve is `NoExactOffset`. Each moved face lies on
`Surface::offset` of its own surface, the same kind (a plane's plane, a
coaxial cylinder or cone, a concentric sphere, a torus of the same major
radius). Each vertex is then the point nearest its old one on every surface
around it once moved (Gauss–Newton on signed distances, a seam adding the
plane it lies in), and each edge the branch of the section of its two new
surfaces, from the intersectors every quadric pair already has, that passes
through both new ends, running the old edge's way: the join is sharp, a
moved and a fixed face meeting where the moved face's offset meets the fixed
face's own surface. Topology is kept, so what would change it is refused by
name, the model untouched: a face with no exact offset, a surface driven
through zero, an edge or face that vanishes or turns inside out, a vertex
that splits, a dragged face that no longer meets a fixed neighbour
(`Gap`). Moving a torus face with a pole returns `SurfaceCollapses` and
names the face (ADR-0092). The result is checked at `Level::Full` in
every profile (§Checker), a crossing far from what moved being
`SelfIntersects`.

`ops::shell(m, body, openings: &[Face], thickness, side: ShellSide, control)`
hollows a solid to a wall of constant thickness (ADR-0049), by phase in
`shell/` over `offset/`: `offset::pieces` is the offset's phases up to the
rewrite (the chain, the moves, the vertices, the edges, the new faces),
which `offset_faces` rewrites in place and `shell` assembles into a second
skin, so no phase is copied. `thickness` is positive and `ShellSide` says
which way: `Inward` keeps the body's faces as the outside and puts the skin,
reversed, inside them; `Outward` makes the body's faces the cavity,
reversed, and grows the skin outside them. The skin is the offset of every
face but the openings, each on the offset of its own surface and joined
sharp, so what the offset refuses reaches the caller as `Reason::Offset`
naming the entity unless an inward shell with one opening can certify a
sealed cavity after `Vanishes` (ADR-0127). The result goes through `Builder::assemble`, not
`rewrite`, since it adds faces and a shell (`shell/assemble.rs`): the body's
faces, the skin, and an opening's rim faces on that opening's own surface
bounded by the body's loops and the skin's. Where two openings share an edge,
or one meets itself across its seam, the rims cancel the overlapping range
of the old and skin edges (`shell/rim.rs`). Both rims use the surviving end
pieces. On a subdivided plane the remaining loops are grouped by winding,
so each opening can leave several rim patches on its own surface (ADR-0128). With no
openings the skin closes on itself and the body has
two shells, the void inside the outer (`ShellNesting`). On a single convex
planar shell with straight edges, `shell/sealed.rs` can construct the cavity
as the intersection of the shifted wall half-spaces and the opening's fixed
half-space. When the cavity has positive volume and clears the opening, the
result keeps all exterior faces and adds the reversed cavity shell.
`Reason::Shell`
holds what only the shell can get wrong: `NoWalls` (every face an
opening), `RepeatedOpening`, `OpeningNotInBody` and `OpeningDragged` (an
opening tangent to a wall, which the wall's move would drag). The result is
checked at `Level::Full` in every profile, as the offset's is.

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
included (§Operations). The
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

### Errors

`OpError` is a `thiserror` enum. Errors carry the entities involved
when available, along with details such as which sketch segment failed
or how many steps an interruption allowed.

| Variant | When | Carries |
|---|---|---|
| `InvalidInput` | an input body fails the checker (checked in debug builds before the operation starts, and in release when the `paranoid` feature is on) | `Body`, the `Report` |
| `Unsupported` | the exhaustive dispatch reached a surface or curve pair the kernel has no formula for yet — a boolean's face pair of a NURBS face flush with another, a tangent contact or an `On` piece whose side the classification rules and isolated-touch retry leave undecided, a blend's face pair outside its table or the face across a blend's end | the two `GeomKind`s with their entities |
| `Degenerate` | the requested result has no valid representation: a parameter that makes no geometry (`InputReason::NonFinite`, `InputReason::NotPositive` naming it — a non-finite or non-positive scale factor, a zero radius, a box whose `min` is not below its `max`, a revolve angle at or below zero, a zero extrude direction; `SweepReason::AngleAboveTurn` past `2π`), a zero-thickness intersection or an extrude of zero length (`InputReason::ZeroThickness`), a revolve whose axis is off the profile's plane (`SweepReason::AxisNotInProfilePlane`), whose profile crosses its axis (`SweepReason::ProfileCrossesAxis`) or lies within the tolerance of it everywhere (`InputReason::ZeroThickness`), or whose arc touches the axis in its interior (`SweepReason::ArcTouchesAxis` naming the loop and segment), or whose profile has an elliptic segment (`SweepReason::EllipticRevolve` naming the loop and segment, ADR-0014); a sweep whose profile's plane holds the path's start tangent (`SweepReason::ProfileAlongPath`), whose profile reaches a curved span's radius of curvature (`SweepReason::SweepFolds` naming the span and the arc length, ADR-0063) or whose closed path's rotation-minimising frame comes back turned (`SweepReason::FrameDoesNotClose { angle }`); a boolean that selects no material (`BooleanReason::Empty`: a target inside its tool, a `common` of disjoint operands or operands that touch only at a point); a `cut_many` with no tool or a `fuse_many` of fewer than two bodies (`BooleanReason::NoTools`) and a body twice among a boolean's operands (`BooleanReason::RepeatedOperand`, naming it, ADR-0050 §8); a shell or lump whose boundary would touch itself at a shared edge or vertex, an edge contact whose radial order is ambiguous, a shell that would touch itself at a vertex whose faces close into more than one fan — a wall pinched at a singular point of a section — or a full revolve touching its axis at a vertex with no segment along it (`InputReason::NonManifold`, naming the shared edges or vertices, none for a sweep); faces of one lump retaining a tangent curve, including a bounded ruling whose material sectors reconnect, or an isolated touch away from shared topology (`BooleanReason::TangentContact`, ADR-0088, ADR-0089 and ADR-0101); a section passing a face's apex or pole without running through it, nearer than the face's (u, v) polygons resolve (`BooleanReason::BesideSingularity`, naming the two faces and the vertex, ADR-0021); a blend asked for no edges (`BlendReason::NoEdges`), for an edge twice (`BlendReason::RepeatedEdge`) or for an edge of another body (`BlendReason::EdgeNotInBody`), one that leaves its face, outruns a corner edge or a seam, or around a closed edge would need a contact reaching the axis or an arc of the tube running onto it (`BlendReason::TooLarge`), one at a tangent dihedral or ending on a tangent corner edge (`BlendReason::TangentChain`), or one at a corner the closed forms do not cover (`BlendReason::VertexBlend`, ADR-0007); an offset of no faces, of a face twice or of another body's face (`OffsetReason::NoFaces`, `RepeatedFace`, `FaceNotInBody`), one that makes an edge or face vanish or turn inside out (`Vanishes`) or splits a vertex into an edge (`VertexSplits`), moves a face with no exact offset of its kind (`NoExactOffset`) or drives a surface through zero (`SurfaceCollapses`), pulls a dragged face clear of a fixed neighbour (`Gap`), or builds a body whose faces run into each other (`SelfIntersects`, found by the checker's global level), ADR-0048 §3, §6, §7; a solid operation or query given another body kind (`InputReason::NotSolid`); a projection handed a face, shell or body (`QueryReason::NotProjectable`), a degenerate edge (`QueryReason::DegenerateEdge`), or a curve that projects to a point or a segment (`QueryReason::ProjectionCollapses`); a `tight_bounds` whose edge or face box cannot be certified within the linear tolerance (`QueryReason::BoundsUncertified`); `face_frame` on a curved face (`QueryReason::NotPlanar`); `frame_at` at a `(u, v)` outside the face's domain (`QueryReason::OutOfDomain`) or at a singular one with no normal (`QueryReason::Singular`); a `ray_fire` with a direction of no length (`QueryReason::ZeroDirection`, naming the body) or a ray lying in a face (`QueryReason::RayInFace`, naming the face, ADR-0053 §4); a `distance` handed a shell or a body that is not a solid (`QueryReason::NotMeasurable`, naming it, ADR-0054) | the entities (none for a primitive or a sweep) and a `Reason`, grouped by the operation that raises it: `Input` (`NonFinite`, `NotPositive`, `ZeroThickness`, `NonManifold`, `NotSolid`, `UnrepresentableScale`), `Sweep`, `Boolean`, `Blend`, `Offset`, `Shell`, `Query` and `Split`, each its own enum. `Reason::name()` is the leaf's stable name (`BlendTooLarge`), which the refusal histograms key on; `Display` is the leaf's own message |
| `Profile` | `Profile::edges` refused a sketch used by a sweep or `planar_face` (data-model §Profiles). `SelfIntersecting` names a retained polygon candidate. A candidate cleared by the same-loop line and circular arc test may be retained if hole containment still cannot be certified (ADR-0097 through ADR-0099) | the `ProfileError`, identifying the written loop and any offending segments |
| `Path` | a sweep's path is not one: `Path::frames` refused it — no segments (`Empty`), a value not finite (`NotFinite`), a segment with no usable geometry (`Degenerate`), a NURBS segment starting away from the one before (`Gap`), a joint that is not G1 (`Corner`, its arc length and angle), a fixed binormal along the tangent (`BinormalAlongTangent`), a NURBS segment's frames needing a step below the floor at a cusp or jump (`FrameStep`). Like an invalid profile it has no entities to name | the `PathError`, naming the segment |
| `Loft` | a loft's sections cannot be matched or joined: too few (`TooFewSections`), unequal loop counts (`LoopCount`), an invalid profile (`Profile`), a loop no rational quadratic holds (`Loop`), two consecutive sections equal (`Coincident`), too many for a smooth loft (`TooManySections`), a segment's surface that cannot be interpolated (`Smooth`), ADR-0065 §5. An invalid explicit parameter list raises `SectionParameters(LoftParameterError)` for a wrong count, nonfinite value, wrong endpoint, non-increasing pair or ill-conditioned spacing (ADR-0129) | the `LoftError`, with section indices, values or counts for the fault |
| `Degenerate` (`SplitReason::NoCrossing`) | a split's plane misses the body or only touches it along a face, an edge or a vertex, so one side would be empty; the body is named | the body |
| `Degenerate` (`InputReason::UnrepresentableScale`) | a scaled solid overflows, loses a feature, produces an unrepresentable trim, fails the Fast check or gains coincident analytic face interiors at the model's precision (ADR-0119) | the affected source entities. Python exposes them on `OpDegenerateError` with `reason == "UnrepresentableScale"` |
| `Tolerance` | the result would need an entity tolerance above `Precision::max_tolerance` | the entity, the tolerance it wanted. For uniform scale this is the source entity and the required image tolerance |
| `NotFound` | an id does not resolve in this model (wrong model, or compacted away) | the `AnyId` that failed to resolve itself, never an entity that merely holds it |
| `Unkeyed` | `build` was handed a live slot of its builder that its `BuildKeys` gives no key: the record would have an output with no origin | the `BuildSlot` (a vertex, edge or face slot, or a shell index) |
| `Rejected` | `build` refuses the consumer's topology as a solid: `Builder::finish` refused it (`Rejection::Builder`), a slot is an entity `assemble` kept from another body (`Rejection::Kept`), or the finished body fails the checker at `Full`, in every build profile (`Rejection::Checker`). The input's fault | a `Rejection` — the `BuildError`, the `BuildSlot` or the `Report` |
| `Interrupted` | the consumer's `Control` stopped the operation: its poll answered true (`Stop::Poll`) or its budget of steps ran out (`Stop::Budget`), ADR-0030 | the `Interrupted` value: the cause and the steps taken |
| `Internal` | a kernel bug the operation caught: the checker rejected its own output, the builder refused a step of its fixed sequence, a frame could not be placed from inputs it had validated, a point it had to classify could not be, a geometry query failed on validated input for a reason other than a missing closed form, a section edge crossed a seam the seam's own hit should have paved, a piece of a coincident face pair's edge matched no piece of the edge it lies along, the (u, v) arrangement of a face was not the subdivision the pave model promised (`SplitFault`: a dangling section edge, a cycle not turning once, a hole inside no piece, a piece with no interior point, a pave at an edge's end), the shells a boolean kept did not nest into lumps, an operation's own fixed sequence broke an invariant it should have kept — an internal lookup by index or key, never a model id, found nothing (`Fault::Invariant { what }`), a sweep's own later step needed an entity its earlier step did not make for a segment (`Fault::Unmade { segment }`), a surface had no normal at a point on a face an operation needed one at, every partial derivative degenerate where the checker's own tolerances should have ruled that out (`Fault::NoNormal { face }`), or a profile edge's curve was not one of the kinds `Profile::edges` makes (`Fault::ProfileCurve(GeomError)`) | a `Fault` — the `Report`, the `BuildError`, the `FrameError`, the `ClassifyError`, the `GeomError`, the two faces of the seam crossing, the edge and face of the unmatched common block, the `SplitFault` naming the face, the `LumpError`, or one of the four bookkeeping variants above |

A planar corner imaged across a wall by ADR-0103 can put four retained
coedges on a source edge. `NonManifold` names that tool edge when the
paired material sectors belong to one lump.

The STEP reader's failures are its own and never an `OpError`: a file
that is not Part 21 is `ReadError::Parse(Part21Error)`, naming the line,
the column and the instance, and fails the whole file; past parsing,
every solid is `Ok` or a `Refusal` naming the `#id` where it stopped —
the geometry outside the subset (`Offset`, `Composite`, `CurveBounded`,
`DegenerateTorus`, `SelfIntersectingTorus`, `Unsupported`, `Degenerate`),
the file's units (`NoLengthUnit`) or references (`Malformed`), its
topology (`Topology`, `Pcurve`, `OpenLoop`), a gap past the cap (`Gap`)
or a body the checker rejects (`Invalid`, carrying the `Report`).
`Refusal::kind` is the fieldless `RefusalKind` a histogram counts, and
`RefusalKind::ALL` lists every kind, held to the enum by an exhaustive
`index`.

The ordinary output guard panics in debug builds and returns
`Internal(Fault::Checker)` in release builds with `paranoid`. The full
checks in `build`, `offset_faces` and `shell` and the image check in
`scale_body` have their own error rules (§The checker). A request for a
solid whose intersection is only a face returns `Degenerate` with a
reason. Transactions roll back appends when
their closure returns an error. An `Interrupted` from the consumer's
poll or budget leaves the model and ids as they were. The interruption
carries its cause and step count in `OpError`, `GeomError`, `MeshError`,
`ReadError` and `BodyError`.

## The checker

`arris-check` is its own crate so that no algorithm crate can skip it by
accident. It depends on `arris-math`, `arris-geom` and `arris-topo`.
`arris_check::check(&model, body, Level) -> Report` (`topo` sits below the
checker, so it is a free function over the model, not a method) returns
every violation with the entity that violates it; `Report::is_ok()` is
what every test asserts and what every operation asserts on its own
output. A body handle that does not resolve is one M1 line; a reference
that does not resolve is reported under M1 and skipped by every other
row; adjacency is read off the body's own entities, so every row stands
without the arena's indices and M2 alone speaks for them. Every report also carries the body's Euler–Poincaré line,
`Report::euler()`, which is a line and not a violation. The invariants are
listed in data-model §Invariants; each has a `Violation` variant, a test
that constructs it and sees it reported, and a level:

- `Level::Fast` — combinatorial and local geometric checks (ids resolve,
  loops close, orientations compose, tolerances are ordered, pcurves match
  their 3D curves at sample points, a torus face's pcurves on the regular band up to its poles). Linear in the body. This is what runs
  after every operation. Booleans separately sweep each result shell for
  new pairs of coincident vertices (V4, ADR-0090).
- `Level::Full` — adds the global checks: an edge does not cross itself,
  the loops of a face do not cross, meetings of faces in a shell stay
  on shared topology, shells nest or touch (ADR-0088), and a solid
  encloses positive volume. Runs on demand, in the fixture corpus
  and in `/close-cycle`.

L4 checks loop winding and nesting. A planar loop of four bounded straight
pcurves qualifies as a rectangle when its written endpoints meet exactly
and visit the four corners of an axis-aligned rectangle in order. L4
requires the shorter side to exceed the chart clearance and uses the
winding to sign the product of the sides. Other loops use the sampled
polygon's mean width. The Boolean's seam-strip query shares this decision
(ADR-0112 and ADR-0140).

L5 sweeps the face's loop polygons and resolves candidates between
internally tangent circular trims on a plane against the two supporting
circles and their shared trim vertex. The circle comparison is bounded
by arithmetic rounding. The vertex's tolerance bounds the junction's
location and the contact region's depth behind the inner circle's
tangent line (ADR-0096).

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

`arris_check::lumps(&model, body) -> Result<Vec<Lump>, LumpError>` is
B1's nesting as a value (ADR-0006): each outer shell of a solid with the
voids whose innermost container it is, in the order the body stores the
outer shells — what the STEP writer writes a solid entity per and the
corpus counts as `solids`. It runs B1's own code over the body and nothing
else, so it is `Ok` exactly where B1 passes and decides, and otherwise
names B1's first fault or its undecided rows; a body of one shell is one
lump and casts no ray. Lumps are derived, never stored on the body.

A `Full` row the kernel cannot decide — for example, a shell for which
every containment ray was abandoned — is listed by `Report::unchecked()`
and printed with a `?` after its row number. `is_ok()` checks the reported
violations. A caller that requires a decision for every row also checks
`unchecked()`. For a spindle face and a plane along its axis, S5 and B1
can sample the two meridian arcs on the regular band even though the
public surface intersector refuses this pair (ADR-0092).

**The ordinary output guard runs `Level::Fast` in debug builds before
returning `Ok` and panics with the report if it fails.** An ordinary
output guard failure is a kernel bug (`.agents/rules/kernel.md`). A test
that needs an invalid body constructs it through `arris-topo`'s raw
insert, which the checker does not guard, and says so by
name. `ops::build` checks the consumer's topology at `Level::Full` in
every build and returns `OpError::Rejected` on failure.
`ops::offset_faces` and `ops::shell` also run `Level::Full` in every
build. A push can build a body that is well formed edge by edge and
crosses itself far from the face it moved. The full check includes the
Fast rows and returns `OffsetReason::SelfIntersects` for a global
violation, naming the entities from the report and leaving the model
untouched (ADR-0048 §7, ADR-0049 §6). A local violation is still `Internal`.

`ops::scale_body` runs the Fast rows in every build and maps a failed
image check back to source entities in `UnrepresentableScale`. The
clearance search uses the S5 and B1 witness for coincident regions, a
deterministic grid of chart interior samples projected into the other
face. It tests analytic pairs within and across shells, using the larger
face tolerance of the pair. An image overlap absent from the source
names both source faces in the same refusal (ADR-0119).

In release builds the ordinary input and output guards run with the
`paranoid` feature. A failed output check returns `OpError::Internal`.
The operations above that require `Level::Full` run it in every build.
Consumers can also call `arris_check::check` directly.

The checker never repairs. Healing is a stage of the STEP read, recorded
on what it returns (`ReadBody::healing`, ADR-0058), not an operation on a
body already in the model.

## Geometry dispatch

`Surface` and `Curve` are exhaustive enums (`SEED.md` §9).
Geometry dispatch matches the participating variants. Adding a variant
requires an explicit case in the affected dispatches. A pair without a
closed form is traced exactly and fitted (below), and a pair nothing
decides — a NURBS surface flush with another over an area — is a
`GeomError::Unsupported` arm
naming both kinds (`OpError::Unsupported` once an operation wraps it with
the entities) — never a wildcard falling back to a generic marcher where
a closed form exists. The results are
enums too: `SurfaceIntersection::{Empty, Coincident, Meets { curves,
points }}` for a surface pair — each curve and isolated point of a
`Meets` a `Crossing` or a `Touch`, the two kinds together in one result
(ADR-0018) —
`CurveSurfaceIntersection::{Points, Coincident}` for a curve against a
surface and `CurveIntersection::{Points, Coincident}` for two curves, so
a caller matches the case rather than counting curves or points. A pair
may be supported in part: two cylinders meet by closed form when their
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
tube circles. The checker handles a spindle's axial meridian
(§The checker). In general position a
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
pcurves fitted over its own projection (ADR-0021). A circle or an ellipse — the edge
an operand face already carries — is decided against every analytic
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
`Unsupported`, the tracer's points saying where one pair's meet. A
NURBS surface against an analytic one is traced in the NURBS surface's own
(u, v), as a torus is; two NURBS surfaces take the marcher (`march`: seeds
certified by `bernstein_n`, the walk in both surfaces' (u, v), ADR-0068),
with the NURBS curve arms in `spline_nurbs`; analytic pairs never route
through it. A walked skin's corner saddle, its arc knot and its tangent
arc are decided at `Full` (ADR-0061).

## Tessellation

`arris_mesh::tessellate(&Model, Body, chord, &Control) -> Result<TriMesh,
MeshError>` turns a body into a triangle mesh with a `FaceRange` per
face and an `EdgeRange` per edge, both in the body's iteration order
(data-model §Adjacency and iteration). The chord tolerance is the
consumer's request — a number like a render's resolution, not a model
tolerance — validated finite and positive (`MeshError::Chord`); in debug
builds the body passes the checker at `Level::Fast` first, as every
operation's input does (`MeshError::InvalidInput`), which is why `mesh`
depends on `check`. The mesh guarantees (ADR-0003):

- Positions are `f64` and exact evaluations of the geometry: a topo
  vertex's point, an edge's curve at a sampled parameter, a surface at
  an interior grid point. Nothing is welded or snapped.
- A topo vertex is one mesh vertex and an edge's samples are one index
  run, so a mesh of a `Solid` is closed by construction. Every edge starts
  with `n` uniform segments, the largest count from its
  curve's `chord_segments` at the chord and, per coedge, the count that
  keeps each step's (u, v) travel under its surface's
  `chord_steps_along` the pcurve's own (u, v) box, so the base count is
  a function of the edge and the chord (ADR-0052). At an internal circular
  contact on a plane, a sample of the inner trim that reaches outside
  an outer chord causes an extra sample on the outer trim. Both faces
  using that edge receive the extra sample (ADR-0096). Its `EdgeRange` is
  the polyline from its start vertex to its end vertex along its curve's
  parameter. A sample inside an end vertex's own tolerance of that
  vertex is skipped: the vertex stands for it (ADR-0077).
- A face's loops are the *same* parameters through each coedge's
  pcurve, triangulated in (u, v) by the constrained Delaunay
  triangulation of `arris_mesh::cdt` and mapped back to the shared
  indices. A seam edge is discretised once and its indices appear in the
  wall's triangles twice, once from each copy of the pcurve; a
  degenerate edge's (u, v) segment maps to one index and the triangles
  that collapse are dropped. A vertex a face's loops pass twice at one
  (u, v) — a crescent's pinch, or a hole meeting its outer loop — is
  one point of the triangulation, at the (u, v) the face first gave it
  (ADR-0003, amendment).
- Triangles are counter-clockwise seen from outside, by the face use's
  effective orientation against the surface normal.
- Same body, same chord, same mesh on every platform, with the
  `parallel` feature on or off.
- `tessellate_faces` meshes a subset of a body's faces. The sampling
  reads coedges and circular contacts outside the subset as well, so
  each edge's polyline and each face's triangles are those of the whole
  body's mesh, bit for bit. A face kept by an operation keeps its mesh
  when its edge sampling requirements stay the same (ADR-0052 and
  ADR-0096). A face the body lacks is
  `MeshError::NotInBody`.
- `TriMesh::weld` joins such meshes: the samples of an edge in two parts
  become one index run, compared bit for bit, never snapped; a difference
  is `MeshError::WeldMismatch` naming the edge. A partition of a body's
  faces, meshed apart and welded in any order, is the one-call mesh's edge
  polylines and per-face triangles, and closed for a solid. Contact copies
  in touching lumps have distinct edge ids, so welding retains separate
  indices for the coincident positions and each lump stays closed
  (ADR-0090). The corpus runner holds every fixture to the one-call mesh.
- A face whose surface curves in both directions — a sphere, a torus, a
  NURBS surface — carries interior points on a uniform (u, v) lattice at
  its `chord_steps` spacing, those its loops wind around; a ruled
  direction has an infinite step, so a plane and a cylinder take none
  and their loops' own samples bound the chord. A cone face whose radii
  span more than `RING_RATIO` (2) takes rings: lines of constant `v` at
  radii halving down from its widest, each sampled at its own radius's
  `u` step, so a chain sampled for a narrow radius never leaves a
  Delaunay circle room to cut across a wider one (ADR-0052); a cone
  reaching its apex takes none, since a ring sparser than the apex's row
  of samples would open its fan. The rings and the
  lattice are scaled by the surface's mean speeds before the
  triangulation, so Delaunay's criterion measures distance on the
  surface and not in the parameters (ADR-0003), and a ruled direction is
  then flattened to a thin ribbon — an eighth of a chord step of the
  curved parameter — so the criterion is left to the parameter the chord
  bound is written in (ADR-0005). No triangle of a face on a cylinder
  travels more than one chord step of the turn, whatever the shear of its
  region: the wall of a hole drilled at an angle is a strip oblique to
  the ruling, and in an isometric domain Delaunay would join its boundary
  across the hole rather than column by column.
- A face whose loops are not the simple nested polygons the checker
  promises is `MeshError::Face` with the `CdtError` naming the segments;
  a corner block that does not fit the mesh it is offered to, and a face
  no point of which has a surface normal, are `MeshError::Corners`.
- The interior lattice is capped by its total point count, not per
  direction: a face whose curvature varies enormously over its domain — a
  torus with a minor radius far smaller than its major one, at a fine
  chord — that would need more than `MAX_INTERIOR_POINTS` points is
  `MeshError::GridTooLarge { face, points }` naming how many it would
  need, never an allocation the machine cannot make. `MeshError::Internal`
  is tessellation's own bookkeeping breaking on already-validated input —
  never a property of the body or the chord, and never the CDT's own
  fault, so never a `MeshError::Face`.
- `MeshError::Interrupted` is the caller's poll or budget (ADR-0030). A
  step is an edge, a face (in the domain pass and in the loop pass), an
  interior lattice or ring point, and a CDT insertion or recovered segment
  (`cdt::triangulate_metered`). The parallel face pass splits a meter per
  face and charges them in face order, so a budget stops at the same step
  with `parallel` on or off. The model is only read, so nothing is undone.

`arris_mesh::tessellate_with(&Model, Body, &MeshRequest, &Control)` is the same
mesh with the **corner block** beside it when `MeshRequest::corners`
asks for one: the render buffer, and `tessellate(m, body, chord, control)` is
`tessellate_with` of `MeshRequest::new(chord)` (ADR-0012). Asked for,
`TriMesh::corners()` is `Some(&Corners)` and every position, triangle
and range above is unchanged. A *face-local vertex* is one input point
of one face's triangulation — a loop sample or an interior lattice point
— shared within its face by every triangle that uses it and shared
across faces by none:

- `Corners::positions` gives the shared `TriMesh` position each one
  stands on, `normals` the **outward** unit normal there — the surface's
  own, flipped where the face is used `Reversed`, never averaged with a
  neighbouring face's — and `uvs` the surface's *own* parameters, never
  normalised. `Corners::triangles` is parallel to `TriMesh::triangles`
  and `Corners::faces` to `TriMesh::faces`, one `CornerFace` per face
  with its vertex run and the tightest `uv_box` over it, so a consumer
  that wants `[0, 1]` normalises by that box itself.
- A sharp edge keeps both faces' normals, a seam's two copies differ by
  exactly one period in the parameter they straddle, and a pole or apex
  carries one face-local vertex per triangle of its fan. Where the
  parametrisation is singular the normal is the limit approached along
  the parameter the surface still moves in, from inside the face's own
  (u, v) box. The first-order term of `∂P/∂u × ∂P/∂v` gives `±Z` for
  every corner at a sphere's pole and one normal per corner's own `u`
  at a cone's apex (ADR-0012). At a torus pole the degenerate edge marks
  the fan, and each corner takes the outer-sheet limit
  `cos(v*) radial(u) + sin(v*) Z` in the face use's orientation
  (ADR-0092). For a horn, the double root at `π` makes this limit radial.
- The corpus runner asks for the block on every fixture and holds every
  face-local vertex to both invariants — `surface.point(u, v)` is the
  position it stands on within the face's tolerance, and its normal is
  the outward one there — so the whole corpus covers it, at no
  measurable cost to the run.

Positions and corner data use `f64` (ADR-0011). The consumer casts
`TriMesh::positions` at its own boundary and can average corner
normals across tangent edges for smooth shading. `ops::measure`
integrates mass properties over the B-Rep.

## Threading and wasm

- Every public type is `Send + Sync`. There is no global mutable state, no
  thread-local cache, no interior mutability in the representation crates.
- Operations take `&mut Model`: one operation at a time per model. That is
  the contract, not a limitation to be worked around with locks. Parallelism
  *inside* an operation is `rayon` behind the `parallel` feature and must
  give identical output with the feature off — the tests run both ways.
  Today that is `arris-mesh`'s faces after the sequential edge pass, and
  `arris-ops`'s two read-only passes over a boolean: the intersection of
  every candidate face pair, and the splitting of every face in its own
  (u, v). Both builds consume results in item order, so geometry,
  ids and the choice of ordinary error are identical. The parallel
  build evaluates every item before settling the outcomes. The
  sequential build settles each outcome as it goes and stops at
  the first error. Parallelism *across* operations is
  clone-evaluate-import, above.
- A running operation is stopped through the `&Control` it was handed and
  nothing else: no clock, no thread, no callback beyond the poll, so wasm
  has it. The poll is `&(dyn Fn() -> bool + Sync)` — `Sync` because the
  parallel passes poll from several threads — and reads whatever the
  consumer has (an atomic, a `SharedArrayBuffer`, its own clock for a
  timeout). A parallel pass gives each
  item the budget left at the start of the pass and charges the items'
  steps in sequential order. A sequential pass gives each item the
  budget left when it starts that item. With a budget alone both
  builds stop on the same item at the same step count. With a poll,
  the schedule can affect where cancellation occurs and the reported
  step count. A stop still rolls back the operation.
- `wasm32-unknown-unknown` builds every crate with default features; CI
  checks it. `arris-py` is empty there and gates its pyo3 dependency.
  The kernel works on caller-supplied values, strings and buffers.
  Its native `parallel` feature uses worker threads. Development
  tools in `arris-debug` handle files and invoke the oracle.
- Every transcendental (`sin`, `atan2`, `exp`, `powf`, …) goes through
  `arris_math::real`, free functions over the pure Rust `libm` crate, pinned
  exactly, and `nalgebra` runs on its `libm-force` feature; `clippy.toml`
  bans the `std` methods in every crate, tests, benches and fuzz targets
  included (ADR-0064). `std`'s own math is the platform's (glibc natively,
  wasi-libc or Rust's `libm` port on wasm) can differ in the last place,
  which can change serialized geometry or a decision that assigns ids.
  The **determinism corpus**
  (`crates/arris/tests/determinism.rs`) builds a gear outline of 40 lines
  and 200 arcs extruded and recipes from the operation families, including
  the uniform-scale image of an oblique cylinder trim. It holds each
  body's SHA-256 over its native-format bytes to `digests.json`. CI's
  `wasm` job runs it on `wasm32-wasip1` under Node, and native and wasm
  match byte for byte.
- `f64` everywhere inside, the tessellation boundary included (ADR-0011):
  `TriMesh` positions are `f64` and there is no `f32` accessor, because
  the mesh is measured against the oracle as well as drawn, and a
  renderer's cast belongs where it knows its buffer layout and its local
  origin. The corner block beside it is `f64` for the same reason
  (ADR-0012): the corpus checks it on every fixture.

## Formats and tools

- **STEP AP214** (`arris_io::step::write(&model, &[bodies]) -> Result<
  String, StepError>`): the writer came first because the
  oracle reads Arris's output through it. One product whose shape
  representation lists a solid entity per lump of each solid body
  (`arris_check::lumps`, ADR-0006): a `MANIFOLD_SOLID_BREP` over its
  `CLOSED_SHELL`, or for a lump with voids a `BREP_WITH_VOIDS` adding an
  `ORIENTED_CLOSED_SHELL` of orientation false per void, whose
  `CLOSED_SHELL` holds the void's faces turned — the reversed shell the
  reference tree's writer emits and its reader turns back into a hole;
  per face an `ADVANCED_FACE` whose `same_sense` is the shell's use
  of it, a `FACE_OUTER_BOUND` for the loop of positive winding and
  `FACE_BOUND`s for the rest, each with the same flag as `same_sense`
  (the stored loop is counter-clockwise about the surface normal, STEP's
  bound about the face's effective one); per edge an `EDGE_CURVE` over a
  `SURFACE_CURVE` — a `SEAM_CURVE` when both uses are in one loop — holding
  the 3D curve and one `PCURVE` per use, so a reader takes the model's own
  trimming; the analytic surfaces and curves on `AXIS2_PLACEMENT_3D`
  (origin, `Z`, `X`, as `gp_Ax3` reads them) and the `B_SPLINE_*` entities,
  rational ones as complex entities, so the writer is exhaustive over the
  geometry enums. An edge on a periodic NURBS — a traced section loop —
  is written on its own piece of the curve, clamped over the edge's range
  (`NurbsCurve::segment`): an `EDGE_CURVE` carries no range and a reader
  finds it from the vertices, which on a closed curve put the block that
  wraps past the knots' end on the other side of them. Radians, and the length unit `WriteOptions::length_unit`
  names (millimetres by default): the file declares it as its `LENGTH_UNIT`
  and converts no coordinate. A read with the same
  `ReadOptions::length_unit` skips length rescaling. The
  uncertainty is `default_tolerance`, in that unit; the time stamp is empty and every real is the
  shortest round-trip decimal, so two writes are byte-identical. What
  STEP cannot hold: a degenerate edge's coedge is left out of its loop (as
  Open CASCADE's writer does; a loop of nothing else is
  `StepError::Unsupported`), and a left-handed pcurve conic is written on
  the direct placement STEP has, losing the traversal sense (the reader
  reprojects, and ignores plane pcurves anyway). A sheet is written as a
  `SHELL_BASED_SURFACE_MODEL` (ADR-0057). Wire and general bodies return
  `StepError::Unsupported`. A solid whose shells fail the lump nesting
  check returns `StepError::Lumps`.
  `arris_io::step::write_products(&model, &[bodies], &ProductTree,
  &Control)` writes an assembly (ADR-0033): one `PRODUCT` per distinct
  product, however many occurrences share it (`Some(product)`), each
  placement a `NEXT_ASSEMBLY_USAGE_OCCURRENCE` with its
  `CONTEXT_DEPENDENT_SHAPE_REPRESENTATION` and
  `ITEM_DEFINED_TRANSFORMATION`, names as product names and colours as
  `STYLED_ITEM`s (a face's an `OVER_RIDING_STYLED_ITEM`). The bodies are
  their products' own geometry and the writer never moves them; a tree it
  cannot write is `StepError::Tree`, and it ticks per occurrence and per
  body (`StepError::Interrupted`). `write` is the one-product case, byte
  for byte.
- **Part 21** (`arris_io::step::part21::parse(&str) -> Result<Exchange,
  Part21Error>`): the exchange structure below any
  schema, the first layer of the reader (ADR-0025 §3). It keeps the
  header's entities (`FILE_DESCRIPTION`, `FILE_NAME`, `FILE_SCHEMA`
  required) and every instance of every `DATA` section in a `BTreeMap` by
  id, simple or complex (the partial entities in the order written), with
  its parameters as written — integers, reals in every spelling the grammar
  allows, strings with their encodings decoded, enumerations, binaries,
  typed parameters, references, lists, `$` and `*` — resolving nothing.
  The first place the text leaves the grammar is a `Part21Error` naming
  its line, its column in characters and the instance it was in: a
  duplicate id, a malformed token, an unterminated string or comment, a
  missing header entity, and the edition-3 `ANCHOR`, `REFERENCE` and
  `SIGNATURE` sections and value instances, which are not read. It never
  panics, runs in time linear in the text, bounds nesting at 64, and the
  corpus runner parses every file the writer makes before the oracle
  reads it, each instance kept once.
- **The STEP reader** (`arris_io::step::read(&mut Model, &str,
  &ReadOptions, &Control) -> Result<Read, ReadError>`, ADR-0025): the AP203/214/242
  B-Rep subset onto the variants Arris has, never a new one. Layered under
  `step/reader/`: `assembly` flattens the product structure
  (`SHAPE_DEFINITION_REPRESENTATION`, `NEXT_ASSEMBLY_USAGE_OCCURRENCE`,
  `CONTEXT_DEPENDENT_SHAPE_REPRESENTATION`, a relationship with an
  `ITEM_DEFINED_TRANSFORMATION`, `MAPPED_ITEM`) to every path from a root
  to a solid, each path one *instance* with its placements composed and
  numbered in the order of their ids; `products` builds the `ProductTree`
  from the same walk — an `Occurrence` per site, with its product's name,
  its placement in its parent in `ReadOptions::length_unit` (or the
  `Refusal` of it), its `solids` as indices into `Read::solids` and its
  children, so the tree and the bodies agree on what instance *k* is —
  and `colours` resolves a `STYLED_ITEM` through its style chain to the
  plain RGB of an occurrence's solids or of a face
  (`ProductTree::faces`), skipping any other colour model rather than
  refusing for it (ADR-0033); `units` reads each representation
  context's length unit (`SI_UNIT` with its prefix, or a
  `CONVERSION_BASED_UNIT`) and plane-angle unit and converts to
  `ReadOptions::length_unit` — millimetres by default, the unit the writer
  declares — as an exact ratio where one is representable, the placement's
  motion riding the conversion so geometry is read in place; the file's
  `UNCERTAINTY_MEASURE_WITH_UNIT` is kept beside the result
  (`ReadSolid::uncertainty`), never used as a tolerance; `geometry` maps
  each curve and surface exactly (ADR-0025 §1): the analytic ones as
  themselves, a `SURFACE_OF_LINEAR_EXTRUSION` or `SURFACE_OF_REVOLUTION`
  that is a plane or a quadric as that quadric, every B-spline subtype, a
  parabola, a hyperbola, a polyline and every other swept surface as an
  exact `Nurbs` (data-model §NURBS), a trimmed curve or surface as its
  basis, and a normal's sense kept beside the variant as a `reversed`
  flag the topology turns `same_sense` by; `topology` reads one
  `MANIFOLD_SOLID_BREP` or `BREP_WITH_VOIDS` through
  `Builder::assemble`, edge ranges found by projecting the vertices onto
  the curve, an edge used twice in a loop a seam, every pcurve rebuilt
  by `pcurve_on` and never read, each loop's pcurves walked to be
  continuous and placed in the surface's own period, a degenerate edge
  the file left out rebuilt along the singular row a loop's walk jumps
  on (`Surface::singularities`), a `VERTEX_LOOP` joined to its face's
  other bound by the exact iso-line, and each entity's tolerance measured
  from its own gaps and capped at `READ_GAP_FRACTION` of the part's size
  (data-model §Tolerances). Healing is a stage of the read
  (`ReadOptions::heal`, `Heal::GapsAndOrientation` by default, ADR-0058):
  a gap past that read cap is grown to, up to `HEAL_GAP_FRACTION` of the
  part's size whatever the model's `max_tolerance`, and every vertex and
  edge grown past the read cap is named in `ReadBody::healing`
  (`Healing::grown`, each `Grown` the entity, its file `#id` and its
  gap); a face whose bounds walk every edge it shares (two at least) the
  way its neighbour does, beside neighbours that agree, has its walk
  turned back before any pcurve is fitted and is named in
  `Healing::turned`; `Heal::Off` is the read before healing, bit for
  bit. The body is checked at `Level::Fast` in
  every build, since a violation there is the file's and not the
  kernel's. Every solid comes back as a `ReadSolid` carrying its
  `FileEntity` and either a `ReadBody` — the body, its provenance, each
  entity `Generated` from its file entity (`Role::File`, data-model
  §Provenance), and its healing record — or a `Refusal`; a refused solid leaves nothing in the
  model and hides no other. A parse error or interruption fails the
  entire read (§Errors). Deterministic: the same text reads to the same ids. What
  it does not read: layers, PMI, materials, properties, and the
  edition-3 sections; a faceted B-rep stands where a solid would and is
  counted as refused. A `SHELL_BASED_SURFACE_MODEL` or
  `FACE_BASED_SURFACE_MODEL` reads into a `Sheet` body in the same list
  (ADR-0057). Arris and Open CASCADE's analytic retainer cap exports
  retain their circular supports at import. The caps pass a separate
  Full check under ADR-0096. The all-NURBS conversion reports L5.
- **Cancellation of the readers** (ADR-0030): `step::read` runs in one
  `Model::transaction`, ticking per solid placement and, inside a solid,
  per file edge, face and pcurve fitted; a stop is
  `ReadError::Interrupted` for the whole call — the solids already read
  are dropped, since a refusal is a solid's and an interrupt is the
  caller's. A stop that an attempt-and-fall-back site inside a solid
  swallowed still wins: the solid reads the first stop from its meter
  (`Meter::stopped`) and returns it in place of whatever came after.
  `body::read` and `body::from_json` tick per stage and per vertex, edge
  and face of the tolerance check, and return `BodyError::Interrupted`
  with the model as it was.
- **Native format** (`arris_io::native::{to_json, from_json, to_bytes,
  from_bytes}`): `serde` of the model under a version header, JSON for
  diffs and `postcard` bytes for storage; data-model §Native format.
- **Body bytes** (`arris_io::body::{write, to_json, read, from_json}`,
  ADR-0029): one body and its `Provenance` under an eight-byte magic and
  `BODY_VERSION`, `postcard` for storage and JSON for diffs, both
  deterministic; data-model §Native format. A write imports the body into
  a fresh model under the writer's `Precision`, so the bytes are the same
  whatever holes the writer's model had. A read migrates every earlier
  version, refuses a newer one and a tolerance the reading model's
  precision cannot hold, imports inside a transaction and checks at
  `Level::Full` in every build profile; the record comes back with the
  map from the writer's ids to the caller's, and what it names outside
  the body is foreign. A version's files are frozen under
  `crates/arris-io/tests/body/v<N>/` and read in the suite forever.
- **STL** (`arris_io::stl::{write_ascii, write_binary}`, ADR-0013): one
  or several `TriMesh`es in — one per body, as `step::write` takes
  several bodies of one `Model` — `MeshWriteError` the only failure —
  binary's `u32` triangle count, summed over every mesh. STL has no
  shared vertex index, so several meshes become one file by writing every
  mesh's facets in argument order under a single `solid`/`endsolid`
  (ASCII) or a single header and triangle count (binary); no
  renumbering needed. A facet's normal is the
  triangle's own winding, never the corner block's — never the point of
  asking `RWStl` to compute normals a flat facet does not have a use
  for; ASCII writes every real as the shortest round-trip decimal so two
  writes are byte-identical, binary writes IEEE 754 little-endian `f32`,
  the one narrowing the kernel ships (`.agents/rules/kernel.md`),
  computed in `f64` and cast only at the writer. `tools/oracle/mesh.py`
  reads both forms back through Open CASCADE's `RWStl` — an independent
  reader of the bytes, not a fixture comparison — and
  `arris_debug::oracle::compare_stl` is the Rust seam to it, held to the
  meshes' own summed triangle count and area and to
  `measure::mass_properties`'s volume within the corpus's own
  `mesh_volume_rel`.
- **OBJ** (`arris_io::obj::write`, ADR-0013): the same one-or-several
  `TriMesh`es in. `v` and `f` always, one `g` per `FaceRange`
  partitioning the triangles by face id in iteration order; `vt` and `vn`
  only when a mesh carries a `Corners` block, one of each per face-local
  vertex, `f` then `v/vt/vn` — the same index for `vt` and `vn`, since a
  face-local vertex has exactly one of each and OBJ has no way to name
  one without the other. Unlike STL, OBJ's `v`/`vt`/`vn` indices are
  shared across the whole file, so several meshes are written one after
  another, each mesh's own `f` indices offset by the running total of
  the meshes before it. Every real is the shortest
  round-trip decimal, `f64` throughout, so two writes of the same meshes
  are byte-identical. The writer returns `Result<String, MeshWriteError>`.
- **Text dump** (`arris-debug::dump_text`): the deterministic, diffable
  rendering of a body that fixtures store and tests compare. Not a format:
  it has no reader.
- **The docs-refs lint** (`crates/arris/tests/docs_refs.rs`): a plan file
  is deleted on retirement (`.agents/rules/docs-lifecycle.md`), so a
  citation of `docs/plans/<slug>` or `plans/<slug>` — the commit-message
  form `(plans/<slug> step N)` included — left behind under `crates/`,
  `tools/`, `.githooks/` or the root `Cargo.toml` after that outlives the
  file it points at. Proven the way `corpus_lint.rs` proves its own
  rules: against a scratch tree with a citation deliberately left
  dangling next to one that still resolves, not just by running clean
  against the real tree.
- **The gate's tiers** (ADR-0032): `.config/nextest.toml` names the `fast`
  profile (the default minus `real_*` and the slow set, every single test
  of ~30 s or more that is not a property shard, as `tools/test-timings.sh
  --slow-set` prints it; `tools/profile-test.sh` holds the difference to
  that set) and `full`
  (the default, named). `tools/gate.sh` turns a path set into the filterset,
  case counts (16 at the hook, ADR-0066) and whether `cargo doc` is due,
  and `tools/gate-test.sh` asserts it, each `arris-ops` arm against the
  tree (a `loft` change selects the `loft` area, `along.rs` the `sweep`
  area, the rest of `sweep/` the whole corpus; a `blend/` change selects the
  `blend` area and the rows of every fixture outside `blend/`, `real/` and
  `regression/` whose `fixture.json` has a fillet or chamfer, and any caller
  of `blend` outside it widens that to the whole corpus). Workflows, the
  nextest config, regression fixtures and the oracle's files are placed
  too: a workflow or the config runs no nextest, only its tool test; a
  regression fixture runs the lint and the tests that read its slug; an
  oracle file runs the packages and binaries that call it. By default
  the pre-commit hook defers the test half when the parent passed or
  its verification is in flight. A queued run is covered by the next
  one over its range. A failed or missing verdict runs the test half
  inline over the changes since the last verified commit.
  `ARRIS_VERIFY=inline` waits for an in-flight verdict and runs the test
  half before committing (ADR-0078, ADR-0085).
  For changes to code or test behavior, `/retire-plan` runs the full
  profile at 256 cases and records the verdict. `/close-cycle` and
  `/release` can reuse that verdict through `tools/gate-reuse.sh` while
  no code path differs. For a tooling-only change limited to shell
  scripts under `tools/`, workflow YAML and prose, `/retire-plan` runs
  the affected checks and exercises changed routing. Full CI runs 1000
  cases. A pull
  request runs the cheap jobs and `pr-fast`, which uses the base
  revision's `tools/pr-check.sh` on the PR head to check its commits and
  run the tests its changes reach. A passing local `pr-check` verifies
  the topic tip for the push hook if it has no passing verdict. The
  `full-ci` label adds the full suite (ADR-0091). `tools/stop-gate.sh`
  stops a stuck hook or test run in the current checkout.
- **`tools/ci-reuse.sh`**: whether a push needs the suite again (ADR-0069).
  Finds the nearest green `main` commit, holds the diff to an allow-list of
  version-only and prose changes and prints `skip=true|false`; fails
  closed. `--self-test` runs it over scratch repositories.
- **`tools/test-timings.sh`**: the suite's wall clock, per test binary and
  whole, at whatever `ARRIS_PROPTEST_CASES` is set to; `--profile` times one
  nextest profile and lists its slowest tests; `--slow-set` prints the
  names the `fast` profile holds out of the hook, at the hook's case
  counts, with a 5/6 margin for a name already in it. Sharding the boolean
  properties and moving the suite onto `cargo nextest` took
  `cargo nextest run --workspace` from 445.68 s to 70.92 s at 256 cases and
  from 1656.26 s to 254.13 s at 1000, measured with this script on a
  16-core machine — 6.3×, within a tenth of the floor that machine's total
  work over its cores allows. Not a benchmark harness: it times binaries,
  not operations.
- **The corpus benchmark** (`crates/arris/benches/corpus.rs`, `harness =
  false`, ADR-0024 §4): for every fixture under `boolean/`, `sweep/` and
  `blend/` whose recipe builds, the build and the tessellation at its
  `mesh_chord`, timed apart by `arris_debug::bench`. For every `real/`
  part that does not wait, the reader's read of its file, and the checker
  at `Fast` alone on each solid read. The reader runs that check in every
  build, so the read less the check is the reader without it. A part
  shrunk to a file another part already has is skipped. The timer takes a
  warm-up and five timed runs, their median and median absolute
  deviation, and writes a JSON `Report`. `--save` writes a report,
  `--compare` prints each case's ratio against a saved one, flagging
  those past `bench::RATIO_FLAG` (3×), and `--table` writes that
  comparison as markdown. A `*-holes-cut-many` fixture adds two cases, its
  `cut_many` and the chain of one-tool `cut`s that makes the same solid,
  timed apart (the 10×10 grid: 0.94 s against 21.5 s, 23×). Time is never a gate. `tools/bench-compare.sh`
  runs it against `target/bench/baseline.json` (`--bless` sets it) or a
  report named, and the nightly runs the same script against the last
  night's report. On the reference machine it is 514 cases (build 8.40 s, mesh
  6.90 s, read 25.68 s; measured 2026-10-07).
- **The reader's cost** in a release build (the benchmark's read cases,
  ADR-0025 §Consequences). The committed tier's files read in
  0.3 ms to 0.29 s each, 14 of 16 solid instances read. Two files are
  slower: CTC-05 in 2.08 s, the fits of a solid refused for a gap, and
  FTC-07 in 22.6 s, its fitted pcurves on B-spline faces. The checker at
  `Fast` is 2.4% (FTC-07) to 83% of a read, 36% to 83% on every other
  part it checks: 0.98 s of the 25.68 s, where it was 0.074 s of 20.99 s
  when this was first measured; the rise is not yet attributed.
- **The real-part corpus** (ADR-0026). Its committed tier is the
  `part` fixtures under `real/`, run by `cargo test`
  (`tests/fixtures/README.md` §Part fixtures). Its fetched tier is
  `tools/real-parts.sh`: NIST's archives fetched into
  `target/real-parts/`, every file held to `tools/real-parts.sha256`,
  and each surveyed in its own process under a timeout
  (`arris_debug::survey`: Arris's read held to Open CASCADE's through
  the oracle's cache, then the battery). A failure is a panic, a
  checker-rejected `Ok`, an `Ok` outside the oracle's measures or a
  battery stage that is a kernel fault. It writes `histogram.md`,
  `failures.md` and `both.md`, the histogram over both tiers, and
  `fillet-by-part.md`, the fillet column by part (`arris_debug::census`:
  for each solid whose fillet stage Arris refuses, its first refusal at
  the battery's radius and what every blendable edge alone meets;
  `--example real_parts -- --census-committed` for the committed tier),
  and exits
  1 on a failure no line of `tools/real-parts.waits` excludes by a
  fixture still under `regression/`. `cargo run -p arris-debug
  --example real_parts -- --committed` prints the committed tier's
  histogram from its fixtures, which record the cycle of each refusal
  (`arris_debug::histogram`). `--example battery -- --write|--record`
  derives a part's battery operands and records each stage's class.
- **The script corpus** (`crates/arris-py/corpus/`, ADR-0067). 15 hobby
  parts and 3 CAE parts written as Python scripts on the raw binding (`part.py`),
  each calling operations as `run.stage("<name>", ...)`. Layout per part:
  `<slug>/part.py` (the script), `<slug>/oracle.json` (the same part as an
  oracle recipe with `checkpoints`), `<slug>/expected.json` (written by
  `expected.py` from Open CASCADE), and `<slug>/outcome.json` (what each
  stage did: `"ok"`, typed refusal, or `"not reached"`). A stage Open
  CASCADE cannot build records `{"refused": why}` in `expected.json`. A
  fault (`OpInternalError`, `ModelPoisonedError`, non-Arris exception, or
  checker failure) fails the test until shrunk to a
  `tests/fixtures/regression/` fixture and listed in
  `crates/arris-py/corpus/waits`. Run by
  `pytest crates/arris-py/tests/test_script_corpus.py` (each reached stage
  held to `Full` check, checkpoints, and byte-deterministic STEP round
  trip; CAE parts assert face tags survive cuts and reach the mesh).
  `tools/script-corpus.sh` runs `arris-debug`'s example `script_corpus` and
  writes `target/script-corpus/histogram.md`. Four parts (enclosure,
  spur-gear-blank, cantilever, duct-obstacle) also have `<slug>/build.py`,
  the same part on `arris.build`; the harness runs it against the same
  `oracle.json`, `expected.json` and `outcome.json`, and
  `corpus/README.md` records the line counts of both.
- **The fuzz targets** (`fuzz/`, ADR-0024 §5): a crate outside the
  workspace (`exclude = ["fuzz"]`), unpublished, on nightly under
  `cargo fuzz` with `libfuzzer-sys` and `arbitrary`, none of them
  workspace dependencies. There are five targets. `intersect_surfaces`,
  `intersect_curve_surface` and `intersect_curves` each decode analytic
  operands in a pose from bytes, including NURBS curves given by their
  control points and the fitted curves of a section of two decoded
  surfaces. A number is folded into its range, so a mutation still
  decodes, and one in range decodes as itself, so `fuzz/seed.rs` writes
  every `tests/fixtures/geom/` pair as a seed. Each target asserts no
  panic, every hit on both operands within the tolerance (a surface
  pair's curves inside the region asked for), and the same answer twice.
  `step_read` runs `step::read` on any text into two fresh models,
  seeded from Arris's and Open CASCADE's STEP of every solid fixture's
  result, and asserts no panic, the same answer twice and a parse error
  placed inside the text. `body_read` runs `body::read` on any bytes and
  `body::from_json` on any that are UTF-8, seeded from the guard's files
  and read into a model that already holds a body, and asserts no panic,
  the same answer twice, a checker-green body on every read, and the
  model unchanged on every refusal. They run without ASan
  (`-s none`), which finds nothing in `forbid(unsafe_code)` crates and
  costs twentyfold. `fuzz/show.rs`
  decodes a crash.
- **`nightly.yml`** (ADR-0024 §3), on a schedule and on
  `workflow_dispatch`, with `ARRIS_ORACLE_CACHE=off` throughout. Its
  `seed` job draws one seed per run, `sha256` of the UTC date, printed as
  `ARRIS_PROPTEST_SEED=…`; a dispatch may replay a given one. On that
  seed it runs every property on a budget (ADR-0086): a shard runs chunks of
  8 cases until `ARRIS_PROPTEST_BUDGET` (3600 s) would be passed, with 5000
  cases, five times CI's, as the ceiling, and a failure prints the
  `ARRIS_PROPTEST_CHUNK` that replays its chunk alone. The properties run
  in 12 jobs packed by nextest filterset first-fit-decreasing on their
  measured times (each job's figure is in a comment of its matrix entry),
  two `-rest` jobs taking what the others do not name, under the `nightly`
  nextest profile (a 2 h cap per test, 4 h for the differential, a
  `global-timeout` that still writes JUnit). Each property and differential
  job's JUnit goes to `tools/nightly-triage.sh`, which prints every failure
  by signature: one listed in `tools/nightly-known.txt` under its open
  finding leaves the job green, a new one is red. It also runs the
  differential at 1000 recipes with the
  corpus's ignored tests, the corpus benchmark against the last night's
  report, each fuzz target for 30 minutes from a corpus kept in the
  Actions cache, and `tools/real-parts.sh` with the NIST archives cached
  by the manifest's hash, its histogram and failure list uploaded. A
  new signature fails its triage job. Fuzz failures fail their target's
  job. The `real-parts` job applies its own waits.
  The differential job's separate run of ignored corpus tests also has
  its own verdict.
- **The oracle** (`tools/oracle/`, Python 3.12, Open CASCADE through the
  `cadquery-ocp` wheels in a `uv` environment): `expected.py` builds each
  fixture's recipe in OCCT and writes `expected.json`; `compare.py` reads
  an Arris STEP file and compares it against that within the fixture's
  tolerances; `selftest.py` proves the oracle against closed forms and its
  own STEP. A second fixture kind, `geometry` (`tests/fixtures/geom/`),
  has no solid: named analytic surfaces and curves that the oracle
  evaluates, projects onto and intersects, and that
  `crates/arris-geom/tests/oracle.rs` compares Arris against — the
  parametrisation's ground truth. A third, `query` (`tests/fixtures/query/`,
  ADR-0053), is a solid recipe and the questions asked of its result
  (`arris_debug::query`), answered by the oracle, one kind for every query
  of the query cycle. It is run, never linked; no crate
  depends on it. The fixture format is `tests/fixtures/README.md`; its
  role is roadmap §Fixtures.
- **`arris-debug`** is dev-facing: the text dump (`dump_text`), the
  sample bodies built by hand through the raw insert with explicit
  pcurves (`sample::{cuboid, cuboid_nurbs, unit_box, cylinder, sphere,
  torus, patch}` — what the checker's tests start from, since they
  cannot use `arris-ops`; `sphere` is the body with a seam and two
  degenerate pole edges, `torus` the genus-1 one with two seams and no
  pole, and `patch` a rectangular sheet of any surface kind, the
  tessellation's property tests' operand) and through the Euler
  operators (`sample::frame`, the genus-1 twin of `boolean/frame-cut`), the rasteriser (`render_png`), the shaded labelled rasteriser (`render_labelled`, colouring triangles by provenance or role; `tools/showcase.sh` drives it for the README), and the samplers
  that feed it a curve or a surface without a body (`polyline_of`,
  `wireframe_of`), the Rerun stream, the fixture loader and corpus lint
  (`fixtures`; a solid fixture the runner compares under `primitive/`,
  `transform/`, `boolean/`, `sweep/`, `provenance/`, `blend/`, `offset/` or `shell/` without its
  committed dump per variant fails the lint, so an ignored fixture there does; a
  failure waiting for its fix sits under `regression/`, and fails the lint
  once it has a dump), the corpus runner (`corpus::run`, a module tree of `mod`, `stages`,
  `read_back`, `inputs` and `step/` by op family, where `build_step` is one
  dispatch over `fixtures::Step` — whose `Step::TAGS` a test holds against
  every `op ==` branch of the oracle's `recipe.py` — the fixture test of
  roadmap §Fixtures, one function per `corpus::Stage`, the six that read
  no file — checker, counts, measure, mesh, probes, provenance — run
  together by `corpus::run` before the STEP round trip and the dump — a `profile` step built into a `geom::Profile` kept
  beside the bodies for the sweep steps that name it, no body and no
  accounting of its own; a `scale_body` step finds its source by `of` and
  applies its positive finite `factor` about the world origin, using
  `gp_Trsf.SetScale` in the Open CASCADE oracle; a `fillet` or `chamfer` step's edges named by a point each,
  the edge `classify_point` answers `On(Edge)` for when no second edge of
  the body passes within the fixture's `probe` of the point, a
  `CorpusError::EdgePoint` otherwise; a `step` step's solid read by
  `arris_io::step::read` from the file beside the recipe, held to the
  recipe's SHA-256 of it and named by its `#id` — and, where an assembly
  places it more than once, by the placement whose centroid is nearest a
  point — the reader's refusal of it `CorpusError::Refused` (ADR-0026);
  a `part` fixture's file read whole by `part::run`, every solid held to
  the outcome the fixture records, each read one matched to the oracle's
  healed reading of its `#id` by centroid and put through the checker,
  counts where healing changed no topology, mass properties, mesh and
  dump (`tests/fixtures/README.md` §Part fixtures);
  checker, counts — a solid per lump — and genus,
  the oracle's reading
  of the STEP, the mass properties against the oracle's within the
  fixture's tolerances, the mesh closed and within `mesh_volume_rel`,
  every probe held to the recorded oracle class at the recipe's probe
  tolerance, or to the independently proven class for a pinned oracle
  disagreement (ADR-0015), provenance accounting, the dump;
  `ARRIS_BLESS=1` writing `dump.txt` (`dump.<variant>.txt` for another
  variant); a result the
  oracle recorded no solid for must fail with `OpError::Degenerate`, and
  one the recipe marks `analytic.expect_error` with that typed refusal,
  the run ending there with the oracle's numbers kept as the record of
  what Open CASCADE builds; one whose recipe states a convention Arris
  does not follow, `analytic.counts_differ`, held to the recipe's own
  counts with the oracle's kept as the record; one whose recipe states
  the oracle's measurements wrong, `analytic.measure_differs`, held to
  its closed forms of volume, area, centroid and inertia in the measure
  stage, the mesh check and `compare.py` alike — ADR-0015)
  over the
  oracle seam (`oracle::compare`: STEP under `target/inspect/`, which the runner
  names `<area>-<slug>-<variant>`, plus a digest of the directory for a
  scratch copy of a fixture, so two runs of a recipe never write one file;
  then `compare.py` through `uv`, a missing environment a loud error;
  `oracle::scratch_fixture`: a test's own recipe written under
  `target/inspect/<name>/` with its `expected.json` from `expected.py`
  — through `oracle::expected_batch`, which answers many such
  directories in one `expected.py` process, a recipe the oracle refuses
  an answer of its own and the rest still built —
  for a body the corpus does not hold — the revolves closing at a cone's
  apex or a sphere's pole, and the STEP tests' own bodies — held to the
  oracle's reading of its STEP all the same; every settled answer —
  a `MATCH`, a scratch `expected.json`, an STL reading — kept in
  `oracle::cache` under `target/oracle-cache/` by a key over every input
  the script reads and the oracle's own sources, so an unchanged call
  starts no Python, and `ARRIS_ORACLE_CACHE=off`, which CI sets, bypasses
  it — ADR-0024), and
  the seeded property-test runner and strategies (`prop`,
  with every analytic surface and curve in a random pose and random
  clamped NURBS curves and surfaces under `prop::geom`; sketches under
  `prop::profile` — `star`, a polygon with arcs and holes in either
  orientation; `rectilinear`, a staircase of segments parallel and
  perpendicular to an axis beside it or, half the time, reaching it —
  sides along the axis and notches cut in from it — and `general`, a
  convex polygon beside an axis or, one time in three, with a side along
  it, the chords beside that side closing at a cone's apex or a sphere's
  pole, whose segments sweep cones both ways, spheres and tori,
  the last two each given as a `Sweep` with the axis, a revolve angle and an extrude
  length; `prop::sweep`, Pappus's
  theorems as the oracle a sweep's volume and area are held to, taken
  in the profile's plane by `region_integral` and a quadrature over its
  boundary, an independent path from `measure`'s flux; and
  `prop::recipe`, whole corpus recipes — two to four boxes, cylinders and
  swept sketches, a box or cylinder edge blended, one face offset or the
  whole hollowed by `shell` first, each placed near
  the others under a shared pose and chained by one to three booleans,
  probed at every operand's centre and just in and out of its faces —
  which `corpus::build` builds without a directory or an oracle answer,
  and which the differential runs through both kernels — `differential::run`,
  ADR-0024 §2: `ARRIS_DIFF_CASES` recipes drawn from the property seed
  under `target/inspect/differential/`, answered by one
  `expected_batch`, judged on every core against `corpus::stages` with
  no dump and no STEP round trip, and sorted into `Agree`, `BothRefuse`,
  `KnownOracleDisagreement` after the independently proven class and all
  ordinary stages pass for a pinned probe (ADR-0015),
  `ArrisRefuses` counted per refusal name (`differential::refusal`: a
  `Degenerate`'s or an `Unsupported`'s), `OracleRefuses`, and the four
  that fail the run — `Disagree { stage }` (measurements held to the
  first-order bound of a boundary known to `t_arris + t_occ`, counts net
  of vertices that only split an edge), `CheckerViolation` (the checker
  at `Full`, an input it rejects, or the debug build's guard caught as a
  panic on the test side), `Internal` (a caught kernel fault, named by
  it) and `Panic` — unless a named exclusion
  (`differential::EXCLUSIONS`, each citing the `regression/` fixtures it
  waits on, which the corpus lint holds present) covers the symptom, when
  it is counted `Excluded` under its name; the property tests over the
  same booleans hold the same list (`exclusion_of_panic`,
  `exclusion_of_error`); each failing case shrunk through its
  `ValueTree` for at most `ARRIS_DIFF_SHRINK` candidates, the oracle run
  per candidate through its cache, and printed as a `fixture.json`;
  `crates/arris/tests/differential.rs` runs it and prints the
  histogram; `prop::recipe::multi_tool_recipe` draws one multi-tool `cut`
  or `fuse` of two to four tools in one call, a separate draw so the
  general one's seeded stream is unchanged, and the differential runs it
  against Open CASCADE's multi-tool boolean as well; `prop::recipe::split_recipe`
  draws one or two operands cut by a plane through a point near the first,
  either side kept, a third separate draw the differential holds to Open
  CASCADE's splitter). `prop` runs a
  property whole through `check`, or split across `k` shards through
  `prop_shards!`, which writes one `#[test]` per shard over a body given
  once so libtest's pool runs them at once instead of one property holding
  one thread. A shard draws from `shard_seed(base, i) = sha256(base ‖ i)`,
  which does not take `k`: raising a property's shard count shortens every
  existing shard's stream to a prefix of what it was rather than re-rolling
  the corpus, and `cases_per_shard` rounds up, so `k` shards run at least
  the configured cases and never fewer. A property whose case costs
  minutes carries a cost `c` (`/ c` after its shard list) and runs the
  configured cases over `c`, at least one a shard (ADR-0024's 2026-10-21
  amendment). A failure names its shard and
  prints the base seed and total that reproduce the whole run. It is a
  dev-dependency of the workspace's crates and never of a consumer. For
  the crates below it (`math`, `geom`, `topo`) that dev-dependency is a
  cycle, so their property tests are integration tests under
  `crates/<crate>/tests/`, where the crate is linked once and its types
  unify; a `#[cfg(test)]` module would see two copies), and `testing`
  (dev-only, not built for wasm32 since it takes `prop`'s
  `TestCaseError`: the helpers that used to be copied across test files —
  a relative-tolerance and period-aware numeric comparison (`close`,
  `close_param`), the provenance accounting a generated body's record
  owes (`entities_of`, `recorded_parts`, data-model §Provenance), and
  central differences against a curve's or surface's own analytic
  derivatives (`central_differences_curve`, `central_differences_surface`)
  — now imported once by `ops`, `geom`, `mesh` and `io`'s tests instead of held
  per file).

- **The Python wheel** (`crates/arris-py`, PyPI `arris`, ADR-0034): the
  binding is built by `maturin` into one `abi3` wheel (Python 3.10 and up)
  per platform and an sdist, with the version read from the workspace.
  It ships hand-written stubs (`_arris.pyi`, `__init__.pyi`,
  `_numpy.pyi`, `py.typed`) and every public class, function and `Model`
  method carries a runnable example in its doc comment. CI's `python` job
  builds it with `maturin develop`, runs the pytest — the oracle's numbers
  for corpus fixtures scripted in Python, every docstring example, and
  `mypy.stubtest` against the stubs, so a stub that drifts fails — at the
  oldest supported Python. `wheels.yml` runs pytest on Python 3.13 against
  each installed wheel and merges the wheels and the sdist into the
  artifact `twine check` accepts. The hook only compiles the crate; the Python suite
  never runs there. The wheel carries no rasteriser and no numpy
  dependency: a `Mesh` crosses as little-endian `f64` and `u32` bytes, with
  `to_numpy()` importing numpy only when called. `release.yml` publishes it
  from the same `v*` tag, behind its own `pypi` environment. Prebuilt wheels
  cover Linux x86_64 and aarch64 (manylinux2014), macOS arm64 and x86_64
  (11.0 and up), and Windows x86_64. `.github/workflows/wheels.yml` builds
  each one and installs it from its file into a clean environment on its
  own platform, where it passes the pytest. The same workflow runs the
  determinism corpus natively on macOS, Windows and Linux aarch64, against
  the same digests as Linux x86_64. A pyo3 upgrade re-runs ADR-0034's
  `forbid(unsafe_code)` check, and the commit names its result (ADR-0034,
  Consequences).

- **The modelling layer** (`crates/arris-py/python/arris/build`, ADR-0067):
  pure Python over `arris._arris`, shipped in the same wheel and typed
  inline (`mypy --strict` and the docstring examples run in CI's `python`
  job). A `Solid` is a frozen value holding its model, body, provenance
  chain, per-operation records and tags; every operation returns a new one,
  and a kernel refusal reaches the caller as the binding's typed exception.
  Without `model=` a constructor uses `default_model()`, which grows with
  the script and ends with the process. A `Selection` is a frozen set in
  ascending handle-index order, so it is deterministic by the kernel's
  ids; it is picked by provenance, role and tag first, then by geometry
  from the binding's `point`, `curve`, `surface` and `bounds` queries, with
  tolerances read from `Model.tolerance` and `Model.angular_tolerance`;
  there is no index, and `one()` raises `SelectionError`. A tag follows
  each operation's `modified`, then `generated`, records. A through tool
  spans the solid's bounds along the plane's normal plus a named margin.

## How a consumer's kernel facade maps on

The first consumer programs against a facade trait of its own and can swap
the backend behind it, on its own schedule (ADR-0017). Its surface maps onto
Arris method for method, and nothing in the facade needs Arris types above
it. What a method covers is a separate question, answered case by case: a
blend between faces outside ADR-0007's table is refused where the old
backend may build it, and the STEP reader refuses by name what it does
not map (ADR-0025 §2). The consumer's run of its suite on both
backends is what measures this — and, beside the real-part corpus's
refusal histogram, what picks the cycle after the reader's.

| Facade needs | Arris provides |
|---|---|
| Primitives (box, cylinder) | `ops::primitive_box`, `ops::primitive_cylinder` |
| A part's extent in world coordinates | `ops::query::tight_bounds` gives the tight box of its body (ADR-0093). Python's `Model.bounds` gives the tolerance envelope, with bounded refinement for eligible faces and edges, including transverse bores and cuts through rounded rims after native read-back. Uncertified refinements return the conservative envelope (ADR-0130). |
| Extrude / revolve of a sketched profile with holes | `ops::extrude`, `ops::revolve` over `Profile` (lines, arcs and elliptic arcs; a revolve refuses an elliptic segment, ADR-0014) |
| Boolean union / intersect / cut | `ops::fuse`, `ops::common`, `ops::cut` |
| Cut or fuse many tools at once (a pattern of holes or bosses) | `ops::cut_many`, `ops::fuse_many` (ADR-0050): one decomposition over the body and every tool, provenance naming each tool; tools that overlap one another and the triple points where three operands' sections cross included, tools flush with one another and with the target, a tool repeated by value; tools touching along a ruling or shared edge can fuse as touching lumps (ADR-0088, ADR-0090); a ruling contact or shared edge within one lump is refused (`TangentContact`, `NonManifold`) |
| Transform (geometry only, topology and index order preserved) | `ops::transform` — new ids, provenance `Modified` one-to-one in iteration order |
| Positive uniform solid scale about the world origin | `ops::scale_body` in Rust and `Model.scale_body` in Python copy the solid with one-to-one `Modified` provenance (ADR-0119) |
| Mirror a body in a plane | `ops::mirror` — new ids, provenance `Modified` one-to-one, the image a solid with its material inside (ADR-0031) |
| Fillet / chamfer of named edges, one call for all edges | `ops::fillet`, `ops::chamfer` (ADR-0007) |
| Press-pull: chosen faces moved along their normals, neighbours extended or trimmed | `ops::offset_faces` (ADR-0048) — each moved face `Modified` from itself, the whole body's offset when every face moves |
| Hollow a solid to a wall of constant thickness, inward or outward, with openings or a closed void | `ops::shell` (ADR-0049, ADR-0127, ADR-0128) — wall faces are `Modified` into themselves. Each surviving skin face is `Generated` from its source wall. Openings map to their rim patches or, for a sealed cavity, the retained cap. The body generates the void shell. |
| Split a body by a plane, both sides kept | `ops::split` (ADR-0051) — a `Split` of two bodies from one decomposition, the cut faces `Generated` from `Role::Split(SplitPart::Cap(PlaneSide))`, every untouched entity keeping its id on its side |
| The section of a solid by a plane, as a sheet to fill or hatch | `ops::section` (ADR-0056) — a `Section { sheet, area, centroid, provenance }` or `None` for a plane that crosses nothing, the sheet's faces `Generated` from the body, its edges from the body faces they lie on, and its vertices from the lowest-dimensional source entities that contain them |
| Tessellation into a render mesh with per-face and per-edge ranges | `arris_mesh::tessellate` → `TriMesh` with `FaceRange`/`EdgeRange` keyed by `FaceId`/`EdgeId`; `arris_mesh::tessellate_with` of a `MeshRequest::with_corners` adds the render buffer beside it — face-local vertices with outward normals and the surface's own (u, v), which a renderer uploads as they stand (ADR-0012) |
| A face's outward-oriented frame | `ops::query::face_frame(&model, face)` for a plane (stable across re-evaluation, since a primitive's frame or a sweep's profile plane is), `ops::query::frame_at(&model, face, uv)` for any face at a `(u, v)` its domain contains |
| Mass properties (volume, area, centroid, inertia) | `ops::measure::mass_properties` → `MassProperties` (integrated over the B-Rep, the tensor about the centroid), for a solid; `ops::measure::surface_properties` → `SurfaceProperties` (area, centroid, inertia at unit area density) over the faces of any body, a sheet's included, and `ops::measure::face_surface_properties` → the same of one face (see §Operations for combining face properties) |
| A profile as a flat sheet (a face to fill, hatch or sweep from) | `ops::planar_face(&mut model, &profile, &control)` → a one-face `Sheet` (holes included, its front along the plane's normal), each entity `Generated` under `Role::PlanarFace`, naming the sketch's vertex or segment it came from |
| A sheet body as an operand | `transform` and `mirror` take a sheet and return one of its kind (a mirror turns its fronts); tessellation, the body bytes, the native format and the checker take it at `Full`. `fuse`, `cut`, `common`, `split`, the blends, `shell`, `offset_faces`, `section` and `mass_properties` refuse it as `InputReason::NotSolid`, naming it (`crates/arris/tests/sheet_operands.rs`). `scale_body` uses that same refusal for sheet operands (ADR-0119) |
| STEP export of several bodies, or of an assembly | `io::step::write(&model, &[bodies])` (a sheet body as a `SHELL_BASED_SURFACE_MODEL`, ADR-0057 §6); `io::step::write_products(&model, &[bodies], &tree, &control)` for products, placements, names and colours (ADR-0033) |
| STEP import | `io::step::read(&mut model, &text, &ReadOptions { length_unit, heal }, &control)` → one `ReadSolid` per solid or surface model (`SHELL_BASED_SURFACE_MODEL`, `FACE_BASED_SURFACE_MODEL`: a `Sheet` body, ADR-0057) and placement, and `Read::products` the product tree over them (names, placements, colours): a checker-clean body with provenance naming its file entity (`Role::File`), or a typed `Refusal` whose `RefusalKind` a histogram counts (`RefusalKind::ALL`); a parse error or interruption fails the read (ADR-0025, ADR-0030) |
| A render mesh as STL or OBJ of several bodies, beside STEP | `io::stl::write_ascii`/`write_binary(&meshes, name)`, `io::obj::write(&meshes)` — one `TriMesh` per body, `vt`/`vn` written when a mesh carries the corner block (ADR-0012, ADR-0013) |
| Projecting an edge or vertex onto a sketch plane | `ops::query::project_to_plane(&model, &[shapes], &plane)` → a `Projection` per shape: a vertex's `Point2`, an edge's `Curve2` (a line stays a line, a circle becomes a circle or an ellipse, an ellipse stays an ellipse, a NURBS a `Curve2::Nurbs`) with the edge's range carried into that curve's own parameter, so the piece is the edge's and no more (data-model §Pcurves) |
| Persistent topological names (origin-based) | Emitted by the consumer from `Provenance`: an output face is named after the input face it was `Modified` from, `Split(k)` when one input yields several outputs, and after the tool face when `Generated`; edges and vertices derive from their faces exactly as today. No centroid matching. Arris ships no name grammar (ADR-0009): the words are the application's. What the kernel guarantees is the **split order** — an origin's outputs in `generated_from` and `modified_from` are the pieces in an order that holds under every parameter edit keeping which entities bound which piece (a face's by the origins bounding each piece, an edge's along its curve; data-model §Provenance), so `Split(k)` means the same piece after the edit. A feature that builds topology itself roots its chains at its own keys through `ops::build`, and re-roots a primitive's, sweep's or file's record at them with `Provenance::rerooted` (`Role::Consumer`, ADR-0028) |
| Memoising shapes by content, dropping unreferenced ones | Memoisation stays in the consumer (it is about features, not geometry); dropping is `Model::retain`, which frees slots without moving a surviving id (§The model, ADR-0010) |
| Units | Arris is unit-agnostic. The consumer sets `Precision` for its unit (metres: `default_tolerance` at the micrometre scale) when it creates the `Model`. STEP is the one format that carries a unit: the reader converts to `ReadOptions::length_unit` (millimetres by default), and the writer declares the `WriteOptions::length_unit` the model is in and converts nothing (`write_with`, `write_products_with`; `write` and `write_products` write millimetres). A fixture says which unit it is in the same way, through its recipe's `precision`: the corpus's `probe-*-m` fixtures are the consumer's probe shapes in metres at that tolerance |

What the facade has today that Arris will not have: a tolerance nudge
(there is none; a degenerate boolean is `OpError::Degenerate`), and a
"which surface came from which" matcher (provenance replaces it).

## Open questions

Collected from this document; each closes with an ADR.

None. The three this document carried were the facade line, closed
together: ADR-0009 (Arris owns no name grammar, and the split order is a
contract), ADR-0010 (compaction keeps slots sparse) and ADR-0011 (the
tessellation boundary is `f64`). `docs/DATA-MODEL.md` carries none
either: its last, the quadric intersection curves, is ADR-0018.

