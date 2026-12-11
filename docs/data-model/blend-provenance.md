# Blend provenance

[Data model](../DATA-MODEL.md#provenance)

## Stripes, chains and corners

A blend writes its record against the blended edge, with no `Role` of
its own (ADR-0007): the blend face, its two contact edges, its two end
arcs and the four vertices where the arcs meet the contacts are
`Generated` from the edge; each of the edge's two faces, each face
across an end and each corner edge the trim shortens is `Modified` into
its new self; the edge and the two corner vertices it consumes are
`Deleted`; the shell and the body are `Modified` one-to-one, and every
other entity of the body is kept by id. A corner edge a mixed corner
lengthens (ADR-0038) is `Modified` as a shortened one is; at a fan
(ADR-0043) each section and each crossing vertex is `Generated` from the
edge too, and each extra edge crossed is `Modified`. Two blends that share a face
modify it once, into the face rewritten by both. At a miter the two
blends' ends are one edge and two vertices, `Generated` from both edges
they join, so `generated_pair` finds them; the corner's third edge,
shortened, is `Modified`; no face across takes an arc. At a miter of unequal
dihedrals (ADR-0044) the miter curve ends at `m`, a vertex `Generated` from
both edges, and the trim arc from `m` to the third edge is `Generated` from
the wider blend's edge; the narrower blend's far face, which takes the arc,
is `Modified` with the third edge. A chamfer's record
is a fillet's with its end segments in place of the arcs, and two
chamfers at a corner meet in a line recorded as a miter's ellipse is. At a
tangent vertex of a chain the two stripes meet in a junction arc (a chord
for chamfers) recorded the same way: it and its two vertices are
`Generated` from both edges, the third edge, shortened, is `Modified` and
the vertex is `Deleted` — at a vertex of four edges both tangent edges are
`Modified` (ADR-0039), at a split rim's seam vertex its seam (both seams
where both faces turn), and at a vertex of two edges nothing is cut
(ADR-0041); every edge of the chain keeps its own blend face. An
open arc's blend face, its contact arcs and its trimmed ends are
`Generated` from the arc. A
closed edge's blend has no ends: its torus or cone face, its two contact
circles, its seam and the seam's two vertices are `Generated` from the
edge; the edge's two faces and the cylinder's seam, shortened to the
contact, are `Modified`; the edge and its one vertex are `Deleted`. At a
corner of three blends each side of the corner face — a great circle of
the sphere, a side of the triangle — is its blend's end arc, `Generated`
from that blend's edge, and each corner point from the two edges whose
contacts cross there; the sphere or the triangle face, and a sphere's
pole, a degenerate edge, are `Generated` from all three edges; no corner
edge is cut and the vertex is `Deleted`. `audit` holds on every
result. A second blend on a blended body is rooted at an edge the first
kept or modified, so the records composed with `then` name each blend
face from the role its edge came from (`blend/second-fillet`: both blend
faces from the extrude's `Rise`s, the side face both trimmed still from
its `Side`).

## Split wing-root fillets

[Split wing-root construction](../architecture/blends.md#split-wing-root-fillets)

A convex fillet across a tangent cap split (ADR-0132) records its one
cylinder and all of its boundary edges and vertices as `Generated`
from both selected edges, so `generated_pair` retrieves them. The
slivers, their arcs and the consumed vertices and edges are `Deleted`.
The retained sides, caps and cone, and their shortened trim edges,
are `Modified`. At a concave wall end on a coplanar cap partition,
the partition is `Modified` into its shortened cap edge and the
tail kept between cap and wall.
When a concave contact crosses a coplanar rim, the original cap face is
`Modified` into the pieces beside the two walls. The rim arcs retained
outside the crossings are `Modified` from their operand edges. The three
contact segments and the crossing vertices are `Generated` from the
selected root (ADR-0132).

## Cusps, vanishing ends and walked junctions

The ends a blend can have besides the arcs above record the same way. A
cusp with one edge blended (ADR-0042, an overhang tip's included, ADR-0079)
deletes the cusp vertex and `Generated`-from-`e` its two trim vertices and
the cut between them; the next edge and the third edge, shortened, and the
walls are `Modified`. A cusp of two blended edges `e` and `n` is their
mutual trim (ADR-0084): each stripe's face, contacts and far end are
`Generated` from its own edge; the section edge and the two trim vertices
(`T*` on the shared face, `S` on the spine) are `Generated` from both `e`
and `n`, after each edge's own records, so `generated_pair(e, n)` is exactly
those three; `e`, `n` and the cusp vertex are `Deleted`, the spine (cut at
`S`), the walls and the shared face `Modified`, and no face is added. A
vanishing end that stops short of its vertex (ADR-0074) leaves the edge's
remnant from the vertex to the stripe's last arc as a new edge on the same
curve with the edge's tolerance, `Modified` from the edge, and the old
vertex is kept. A concave end across a flush fan (ADR-0082) has its two trim vertices
and its arc `Generated` from the edge, its two corner edges and the two
pieces they lead to `Modified`, and the vertex and the middle pieces kept; the second corner edge's kept part from the
vertex to its trim is a new edge, `Modified` from that corner edge. A walked
junction that slides onto a seam (ADR-0083) leaves the chain vertex and
its piece of the chain edge `Deleted`; the arc (chord) and its two
vertices are `Generated` from both edges, and each seam and the two faces `Modified`.

## Run-overs

A fillet that runs over an edge (a run-over, ADR-0071) `Modified`-splits
that edge at the two crossings:
its outer pieces stay on the face the contact left, its stretch between
the crossings bounds the rolled face and the face across; the face the
contact left and the closed-form blend are `Modified` into their cut
pieces, the face across is untouched, and the rolled face and the two
crossing vertices are `Generated` from the blended edge.
