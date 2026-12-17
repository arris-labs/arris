# Blends

[Architecture](../ARCHITECTURE.md#operations)

## Closed-form fillet stripes and rim contacts

A straight contact of a convex fillet on a plane can cross an elliptical
trim twice between samples, even on a loop holding both ends. After
end trimming, the midpoint between two retained transverse hits must
clear every loop's chord, junction and tolerance bands before its outside
classification warrants `BlendTooLarge` with the stripe edge and the
elliptical trim. A tangent hit alone supplies no crossing. The
[measured limits](../evidence/split-rim-fillet/README.md#retained-contact-and-stripe)
exercise both sides of the tangency on four split rims.
[ADR-0149](../adr/0149-check-planar-fillet-contacts-at-elliptical-trims.md)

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

## Chamfer stripes and single-stripe ends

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
`VertexBlend`.

## Miters and corners

Two blends meeting at a vertex whose third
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
([ADR-0120](../adr/0120-solve-straight-blend-contacts-with-their-common-normal.md)).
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

## Tangent chains, end trims and cusps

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

## Split wing-root fillets

[Split wing-root provenance](../data-model/blend-provenance.md#split-wing-root-fillets)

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

## Walked stripe construction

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

An open walked chamfer of an elliptical plane–cylinder rim checks the
retained 3D wall contact for a fold before fitting its pcurve. At the
rim's axial extremum, the equal chord starts to reverse the contact's
angular direction at `d = R / tan(tilt)`, where `tilt` is the acute angle
between the rim-plane normal and cylinder axis. At or above that limit
the meridian through the ellipse's major axis can cross the contact twice
at the same point. Two transverse hits strictly inside the retained range,
within the contact tolerance of each other, trigger a midpoint test.
If the curve point at the mean parameter lies farther than that
tolerance from both hits, the call returns `BlendTooLarge` with the
rim edge and wall. A return cut away by an end trim is outside this test.
The [Dec 11 bore chamfer replay](../evidence/split-side-dec11-blends/README.md#chamfer-096-witnesses)
measures a retained return and a separate interior crossing with the
wall.

An open walked fillet checks its cylindrical contacts and the planar
contacts paired with them against their support faces' loop polygons
after end trimming. An open walked chamfer checks each contact this way.
A loop can carry the contact's end on one coedge and cross its interior
on another. A crossing of a loop away from both ends rules out the
contact. For a loop that holds an end, crossings of the sampled
polylines locate intervals in the contact's parameter range. At each
interval midpoint, the face's domain classifies a point evaluated on
the fitted contact pcurve, using periodic translates and entity
tolerances. An exterior point beyond those tolerances gives
`BlendTooLarge` with the stripe's edge and the support face
([ADR-0062](../adr/0062-a-blend-with-no-closed-form-is-a-walked-stripe.md)).
The same bore can bound both supports. The
[split rim replay](../evidence/split-side-dec11-blends/README.md#fillet-372-witnesses)
measures the planar contact reaching the bore before the cylindrical
contact, with a retained interval outside each support at the nominal
radius.
