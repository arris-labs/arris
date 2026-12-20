# Booleans

[Architecture](../ARCHITECTURE.md#operations)

## Interference decomposition and support pairs

`ops::boolean::interferences(&Model, a, b, &Control) -> Result<Interferences,
OpError>` returns the boolean decomposition of ADR-0004 as
a value, computed without building anything. It is the two-operand case
of `interferences_many(&Model, &[Body], &Control)`. The decomposition is
indexed by operand (`Interferences::operands`, `FacePair::operands`,
`EdgeImage::operand` and `on`), one build over every pair of operands
(ADR-0050). The pave model selects face pairs and edge–face candidates
by their overlapping boxes. Its intersector maps unsupported geometry
to `OpError::Unsupported` with the entities, for example when a NURBS
face is flush with another over an area. Splitting and selection can
also return `Unsupported` for unresolved contacts and trim
arrangements ([Errors](../ARCHITECTURE.md#errors)).

### NURBS and analytic support pairs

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

## Paves, section edges and chart tolerances

Every face pair is intersected in one region for the whole boolean — the overlap of the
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
own corner, where the degenerate edge already meets it.

### Coincident faces and edge images

A `Coincident` pair — two faces on one surface, the flush case — is
decided by the same arrangement (ADR-0004):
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
([ADR-0103](../adr/0103-a-planar-corner-can-span-a-wall.md)). The pave places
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
faces survive. [ADR-0131](../adr/0131-share-a-bounded-block-between-transverse-planar-trims.md)

## Shared axial and plane-cylinder blocks

A straight polygon corner can share a common block with the axial seam
of an outward circular cylinder. The corner's convex material sector
lies on the axis side of its tangent plane. The other trim crosses the
wall along the ruling. The two line blocks have the same canonical paves,
agree to rounding along their supports and match within both edge
tolerances at their endpoints. Both written seam pcurves follow the ruling.
A seam already resolved as separate from the crossing stays separate.
The common block is registered before either edge can be imaged on
the other operand's face. It retains both chart uses of the seam and
both source edges for provenance. [ADR-0135](../adr/0135-share-a-cylinder-seam-with-a-tangent-planar-corner.md)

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
[ADR-0090](../adr/0090-a-shared-contact-is-copied-per-shell.md)
[ADR-0136](../adr/0136-share-the-axial-join-of-two-cylinder-trims.md)

Two straight edges joining a plane and a circular cylinder can also
share a common block. The cylinders face in opposite directions relative
to their axes, and all four cross-operand face pairs cross along the
same ruling. Each incident face carries one straight written pcurve
following its spatial edge to rounding. The bounded-line comparison
and ordinary common-block representative preserve both source edges.
The query and common select over the shared block, and a cut whose
material sectors reconnect in one lump returns `NonManifold`.
[ADR-0137](../adr/0137-share-the-ruling-of-two-plane-cylinder-joins.md)

## Contact curves and property tests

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
that face, since the face lies on both sides of it. A straight ruling
used once on a cylinder face can separately prove curve dimension
for the interference query when the planar trim contains an interior
interval. It adds no interior contact to the selection
([ADR-0147](../adr/0147-count-a-tangent-ruling-on-a-cylinder-trim.md)).
For a binary common, a planar piece sampled strictly inside the
straight edge between two outward cylinder faces can be classified
outside when both trims follow the same exterior tangent ruling
([ADR-0148](../adr/0148-classify-a-plane-at-a-split-ruling.md)).
The curvature rule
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

## Plane split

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

## Planar section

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

## Multi-operand selection and shared sections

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
[ADR-0133](../adr/0133-share-a-cylinder-bridge-ruling-with-an-inherited-seam.md)

## Face arrangements and half-edge order

An image of a tool's edge piece that is a common block of another tool's
piece imaged on the same face is held once, as that piece. An image is
placed on a face once, whichever pair of faces meets it (two coplanar faces
of one operand share an edge inside one face of the other), and a section
block along an edge already imaged there, of any operand, is that edge.
A NURBS edge imaged onto a coincident cylinder can lie beyond the fitter's
half-tolerance margin because the receiving support differs within the
coincidence tolerance. When the fit diverges and a radial distance
witness exceeds that margin, the operation returns `Unsupported`
naming the edge and receiving face.

A contact between two tools is read against every other operand along
its length, so two tools touching inside a cut's target are `TangentContact`. The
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
rounding. Two fitted polynomial pcurves between the same paves can
reverse their order at interior chart coordinates. If both are graphs
over one chart coordinate and both orders are witnessed outside the
trim and face tolerance, continuity proves an unpaved crossing. The
witness search uses at most the 21 interior samples of the default
checker lattice. An inconclusive search leaves the ordinary walk rules
in effect. When a witnessed crossing blocks the clockwise walk or lies
between a section and its trim in a closed cycle on a NURBS face, the
operation returns `Unsupported` naming the face and its trim. When the
clockwise predecessor is a boundary stub, the walk tests the incoming
trim first. At a node of degree three with a section twin, an inconclusive
incoming test allows one crossing test on the other outgoing half-edge.
The same shared-endpoint and one-sided trim conditions apply. An
inconclusive test leaves the turn fault. A linear
scan joins consecutive pieces of one edge for this test when their
pcurve and direction agree and the parameter intervals meet exactly in
walk order. The cycle gets one search regardless of the number of paves
([ADR-0150](../adr/0150-check-a-section-against-a-split-trim.md)).
The tangent and
curvature at a node are the edge's 3D curve's, carried into (u, v) through
the surface's first and second derivatives there, and the pcurve's own
where the surface is singular or the 3D curve is fitted. The rational
spline for a cone–plane parabola or
hyperbola carries the derivatives of the conic selected by the
intersector. In the owning cone chart, the spatial endpoint's projection
supplies the chart position for those derivatives. The written pcurve
supplies the trim and the period image
([ADR-0134](../adr/0134-an-exact-conic-orders-a-section-in-the-cone-chart.md)).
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
([ADR-0122](../adr/0122-keep-a-tangent-bore-seam-out-of-the-column-wall.md)).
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

## Piece classification and selection table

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
([ADR-0124](../adr/0124-a-tangent-ruling-can-end-on-an-ordinary-rim.md)).

## Tangent through-cuts and shell pairing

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
The [through-cut fixture](../../tests/fixtures/boolean/tangent-sketch-cut-from-bottom/README.md)
records four coedges on one ruling in a single Open CASCADE shell. S2
requires exactly two coedges per non-degenerate edge in a solid shell.

In a one-tool cut an interior contact can split both walls along an
exact ruling of an outward circular tool wall tangent from inside to a
planar target face ([ADR-0101](../adr/0101-a-bounded-tangent-ruling-can-separate-cut-lumps.md)).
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

## Boundary contacts and result assembly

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
[Joined pin fixture](../../tests/fixtures/regression/cad-recode-sketch-contact-317/README.md#first-refusing-decision)

A retained tangent ruling within one lump calls for `TangentContact`
(ADR-0088). The exposed
cylinder bridge regression still builds with the left wall's seam
touching the right wall's interior. Full misses the contact.
[Fixture evidence](../../tests/fixtures/boolean/fuse-cylinder-bridge-over-tangent-pair/README.md#controls)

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

## Operands with shared entities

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

[Shared assembly and rewrite](body-edits.md#shared-assembly-and-rewrite) builds the result from the selected pieces.
