# 01 — Architecture

Arris is a library. It owns a *model* — an arena of geometry and topology —
and a set of *operations* that append to it and return handles. Most
operations have the shape `op(&mut Model, inputs…, &Control) ->
Result<(Body, Provenance), OpError>`. Queries read the model through
these handles. The caller owns the model. This document holds the crate
layout, the arena and handle model, the operation and error contract,
where the checker runs, the threading and wasm rules, and how a
consumer's kernel facade maps onto the API. Follow the links under each
heading for the relevant algorithms. The entities and geometry are in
[Data model](DATA-MODEL.md).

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

### Operation index

- `unify_same_domain`, `transform`, `scale_body` and `mirror`. [Body edits](architecture/body-edits.md)
- `offset_faces` and `shell`. [Face offsets](architecture/body-edits.md#face-offsets) · [Shelling](architecture/body-edits.md#shelling)
- `mass_properties`, `surface_properties`, projection, frames, ray hits, distance, interference, classification, bounds and exact world-space trim images for supported cylinders and bored plates. [Queries](architecture/queries.md)
- `interferences`, `fuse`, `common`, `cut`, `cut_many` and `fuse_many`. [Booleans](architecture/booleans.md) · [Selection table](architecture/booleans.md#piece-classification-and-selection-table)
- `split` and `section`. [Plane split](architecture/booleans.md#plane-split) · [Planar section](architecture/booleans.md#planar-section)
- `fillet` and `chamfer`. [Blends](architecture/blends.md)
- Fillet spines, fitted contacts and carried end trims. [Walked stripe construction](architecture/blends.md#walked-stripe-construction)
- `planar_face`, `revolve`, `extrude`, `sweep` and `loft`. [Sweeps and lofts](architecture/sweeps-and-lofts.md)
- Keep-by-id assembly and shared provenance writing. [Shared assembly and rewrite](architecture/body-edits.md#shared-assembly-and-rewrite)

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
listed under [Invariants](DATA-MODEL.md#invariants). For each
invariant there is a `Violation` variant, a test that constructs it and
sees it reported, and a level.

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

`Report::is_ok()` checks reported violations. A caller that requires a
decision for every row also checks `Report::unchecked()`. For example, a
shell for which every containment ray was abandoned yields an unchecked
row. Unchecked rows print with a `?` after the row number.

### Checker implementation

- [L4 clearance](architecture/checker.md#l4-loop-winding-and-clearance) · [L5 loop crossings](architecture/checker.md#l5-loop-crossings) · [S5 face pairs](architecture/checker.md#s5-face-pairs)
- Face domains, classification, flux and lumps. [Shared checker algorithms](architecture/checker.md#face-domains)

### Operation guards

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
closed form is traced exactly and fitted, and a pair nothing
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
a caller matches the case rather than counting curves or points.

See [Intersection algorithms](architecture/intersections.md) for analytic pairs, traced sections and NURBS.

## Tessellation

The mesh contract covers mesh construction, shared edge sampling, corner
data and outward normals. [Tessellation](architecture/tessellation.md).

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

- STEP AP214, Part 21, native format, body bytes, STL and OBJ. [Exchange formats](architecture/exchange.md)
- Gates, corpora, fuzzing, Nightly, oracle and debugging. [Testing and developer tools](architecture/testing-and-tools.md)
- Python wheel and modelling layer. [Python bindings and modelling layer](architecture/python.md)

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
| Mass properties (volume, area, centroid, inertia) | `ops::measure::mass_properties` → `MassProperties` (integrated over the B-Rep, the tensor about the centroid), for a solid; `ops::measure::surface_properties` → `SurfaceProperties` (area, centroid, inertia at unit area density) over the faces of any body, a sheet's included, and `ops::measure::face_surface_properties` → the same of one face (see [Surface properties](architecture/queries.md#surface-properties) for combining face properties) |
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
