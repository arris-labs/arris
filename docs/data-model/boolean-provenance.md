# Boolean provenance

[Data model](../DATA-MODEL.md#provenance)

## Operand pieces, section edges and vertices

A boolean writes its record from the pieces as it makes them
(ADR-0004). An entity of an operand whose ids are reused is kept when
nothing at it changed; a face whose loops changed at all — a split edge,
a section edge, a re-tolerated vertex — is `Modified` into its
surviving pieces, a split edge `Modified` into its surviving sub-edges,
a vertex a section vertex re-tolerated `Modified` into the new one, and
whatever has no piece left is `Deleted`. Where the two operands share
an entity within tolerance the result holds it once, from the first
operand: a vertex of B merged into a section vertex that a vertex of A
stands for is `Modified` into A's, and a piece of an edge of B that
shares a common block with a piece of an edge of A is `Modified` into
A's piece. A piece of a face of A lying on a coincident
face of B and kept by the normals is `Modified` from A's face and
`Generated` from B's, B's face `Deleted`. A section vertex that is no
operand's vertex is `Generated` from the edge and the face of every hit
it merges, and from both edges of every crossing (from both faces of
the pair for a section crossing — two section curves of one pair
crossing each other — and for a closed section curve no hit paves); a section edge is
`Generated` from both faces of its owning pair and every face added by
section sharing. A later pair that reuses two existing chart incidences
can query the same edge from either of those faces (ADR-0118).
`generated_pair(wall, cap)` is the hole's rim. At a tangent cylinder rim,
the retained section edges come from both walls and the two rim pieces
are `Modified` from the source rim edge (ADR-0104). An omitted same-side
image leaves the origin of each surviving piece on its operand edge
(ADR-0095 and ADR-0102).
An exterior trim touch that places no image keeps the original edge and
its incident faces wherever no other intersection splits them
(ADR-0109, ADR-0110).

## Tangent rulings and cap contacts

A wall-spanning corner that separates cut lumps gives each lump a copy of
the tool edge and its ends, with provenance from that tool edge
(ADR-0103). On a bounded tangent ruling that separates cut lumps, the two
copies of a new ruling are `Generated` from both faces. When the ruling
reuses a tool seam, the two edge copies are `Generated` from the tool
seam. The endpoint origins follow the ordinary section pave rules
(ADR-0101).
When an ordinary rim ends a tangent ruling and certifies a whole cap
in a fuse, the ruling supplies no output topology. The crossing
section edges are generated from their two cylinder walls, and
the surviving pieces of the cap's rim are modified from its operand
edge. The lower contact vertex has the origins of the crossing pave
(ADR-0124).

## Cut tools, shells and result bodies

The tool of a `cut` keeps nothing: every entity of it
is `Deleted`, and a piece of it that survives — the hole's wall from the
tool's wall, the floor of a blind hole from the tool's cap, whole or not
— is a new entity `Generated` from the tool entity it is a piece of, so
no entity is shared between the tool body and the result. A result
shell — the surviving pieces that share edges, several of them being the
lumps and voids of ADR-0006 — is `Modified` from every shell of a
kept-by-id operand (the target of a `cut`, either operand of a `fuse` or
a `common`) a piece of it came from, and one made of a cut tool's pieces
alone, a cavity, is `Generated` from the tool's shell; a shell of a
kept-by-id operand no result shell came from is `Deleted`. The result's
body is `Modified` from the target's in `cut`, from both operands' in
`fuse` and `common`.

## Multiple operands

**A boolean of N operands** (`cut_many`, `fuse_many`) records one origin per
operand, in the caller's order: the target's (or each fuse operand's) pieces
`Modified`, each tool's entities `Deleted` and its surviving walls
`Generated` from that tool's faces; a section edge `Generated` from both
faces of its pair, and a triple point's vertex — where a section of two
operands crosses a face of a third — from the three faces. Split order runs
operands in the caller's order and then as above, so the ids are a function
of the tool order while the geometry (volume, area, counts) is not; an
entity no tool touched keeps its id (`is_kept`), except in an operand
copied because it shares entities with an earlier one (below). A tool that
misses the target is `Deleted` whole.

## Operands that share entities

**Operands that share entities** (one body split from the other and fused
back) are decomposed with the later one copied (architecture §Operations,
ADR-0087), and the record is written against the caller's ids: an origin in
the copy is its original; an entity of the copy the result keeps is
`Modified` from its original, which the result no longer holds by id — the
one case where an untouched entity does not keep its id. A shared entity is
one input: when the result keeps it by id (the earlier operand's,
untouched) it is kept with no record (`is_kept`), the copy's reading of it
dropped as the stand-in it was; otherwise the pieces of both readings are
its pieces, `Deleted` only when neither left one.
