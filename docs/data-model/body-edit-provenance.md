# Body-edit provenance

[Data model](../DATA-MODEL.md#provenance)

## Split bodies and caps

A split writes one record for both sides (ADR-0051), audited against the
body as the input and `positive` and `negative` as the outputs
(`audit_many`). The plane is no entity, so a cap face is `Generated` from
`Role::Split(SplitPart::Cap(side))` of its side, a section edge from the
body face it lies on and from that role, a section vertex from the edge it
splits and that role. The body's faces, edges, shell and body are
`Modified` into their pieces on each side, in split order (ADR-0009)
positive side first, and the input body is `Modified` into both bodies. The
sides share no entity: each owns its section edges and vertices and its
cap, so `retain` or a boolean on one never reaches the other, and an entity
the plane does not touch keeps its id on the side it lies on.

## Shells and inward cavities

A shell writes its record beside the offset's, since it adds what the
offset never does (ADR-0049). A wall face is kept and `Modified` into
itself, and each skin face, edge and vertex is `Generated` from its source.
Each opening is `Modified` into its surviving rim patches and `Deleted`
if none remains (ADR-0128). A shared edge leaves pieces between the rim
patches.
Pieces on the original edge are `Modified` from it. Pieces extending beyond
it on the skin are `Generated` from it. The original edge is `Deleted` if
it is absent from the result and no modified piece survives. The shell
holding the kept faces is `Modified`, a void's second shell is `Generated`
from the body, and the body `Modified`. A body of two shells so made is
one solid with a cavity ([invariant B1](../DATA-MODEL.md#invariants)).

When an inward cavity closes below the selected opening (ADR-0127), the
selected cap is kept and `Modified` into itself. Each cavity face is
`Generated` from the retained wall whose shifted support bounds that
face. An inner edge or vertex with a unique exterior parent on the same
set of source walls is `Generated` from that parent. New intersections
are `Generated` from all the source walls defining them.

## Offsets

An offset writes its record against the faces it moved and generates
nothing, since topology is kept (ADR-0048): a moved face — a chosen one or
one dragged along a tangent chain — is `Modified` from its old self on its
new surface, a fixed face whose loop changed `Modified` from itself, and a
recomputed edge or vertex `Modified` from the one it replaced, one to one.
Nothing is `Deleted`; an offset that would delete or split an entity is
refused. A new face takes a new id, so "from itself" reads as "its new
self".

## Same-domain unification

In same-domain unification, both input faces are `Modified` into the
joined face and both fragments of a rim into the joined edge. Changed
caps and re-tolerated neighbours also keep their source relations.
Interior dividers and orphaned junction vertices have no image and are
`Deleted` (ADR-0141).
