# Provenance records

[Data model](../DATA-MODEL.md#provenance)

## Record layout and origins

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

## Generated origins

### Primitives and sketches

A `Generated` output is a new entity of a *different* kind or role
built from the origin — the wall of a hole from the tool's cylindrical
face, an intersection edge from a pair of faces (one record per face;
`generated_pair(a, b)` is their intersection), the side faces of a
sweep from the profile's segments, every entity of a primitive from its
role (`Role::Box(BoxPart::Face(Coord::Z, Side::Max))` is a box's top;
`BoxPart::Edge { along, sides }` and `BoxPart::Vertex([Side; 3])` name
the rest; `CylinderPart::{Wall, BottomCap, TopCap, BottomRim, TopRim,
Seam, BottomVertex, TopVertex}` a cylinder's; both have `Shell` and
`Body`). A sweep's entities are `Generated` from a `SweepPart` naming
the [part of the consumer's sketch](profiles.md#profile-loops-and-segments)
each came from, with the consumer's own indices: `StartCap` and `EndCap` from the profile face;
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
nothing in a full turn.

### Path sweeps and lofts

A sweep along a path names each entity by its span as well, `Role::Sweep(PathPart { span, part })` with span `k` the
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
walk (ADR-0065 §4).

### STEP and consumer builds

A solid a reader reads (ADR-0025) has every entity `Generated` from its own file entity, `Role::File(FileEntity {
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

## Record queries and composition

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

## Mapping records and foreign origins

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

## Naming stability and split order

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

## Python provenance lookup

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
[ADR-0126](../adr/0126-python-provenance-lookups-use-entity-identity.md)
