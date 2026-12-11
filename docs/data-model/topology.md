# Topology representation

[Data model](../DATA-MODEL.md#topology)

## Entities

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

## Orientation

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

## Seams and closed faces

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

## Euler operators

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

## Assembly and kept ids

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
and its provenance records nothing ([provenance](../DATA-MODEL.md#provenance)). Structural sharing and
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

## Adjacency and iteration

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
order** ([split order](provenance.md#naming-stability-and-split-order)), the order the operation added them.
