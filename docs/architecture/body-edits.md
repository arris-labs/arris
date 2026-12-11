# Body edits

[Architecture](../ARCHITECTURE.md#operations)

## Same-domain cleanup

`ops::unify_same_domain(m: &mut Model, body: Body, control: &Control<'_>)`
returns `Result<(Body, Provenance), OpError>`. It removes certified dividers
between circular cylinder faces in one shell and joins consecutive arcs
at the exposed rim junctions. A body with no admitted pair returns with
its original handle and empty provenance. The rewrite preserves source
entities, meters trim sampling, and checks the result at Full inside the
transaction with no unchecked rows. Excess tolerance growth, check failure
or interruption restores the model and its next ids
([ADR-0141](../adr/0141-unify-same-domain-circular-cylinder-trims.md)).
Python exposes it as `Model.unify_same_domain(body, *, cancel=None, budget=None)`.

## Rigid transforms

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
([ADR-0125](../adr/0125-normalise-rigid-motion-axes-in-the-python-binding.md)).

## Uniform scale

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
face pairs for new coincident interior overlap ([The checker](../ARCHITECTURE.md#the-checker)). A stop or
refusal leaves the model and its next ids unchanged.
`Model.scale_body(body, factor, *, cancel=None, budget=None)` returns
the new body and its provenance.
[Chart maps and tolerance law](../adr/0119-uniform-body-scale.md)

## Mirroring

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

## Shared assembly and rewrite

The keep-by-id assembly and the provenance writer for
[booleans](booleans.md) are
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

## Shared operand view

Offsets, shelling and blends read the operand through `body_view::BodyView` (crate-private
in `arris-ops`, the seam shell and offset share with the blend): each face's
effective orientation and shell, every edge's uses and every vertex's edges
in the body's own order, with `outward`, `convex` and `tangent_at` asked
of them.

## Face offsets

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
every profile ([The checker](../ARCHITECTURE.md#the-checker)), a crossing far from what moved being
`SelfIntersects`.

## Shelling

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
