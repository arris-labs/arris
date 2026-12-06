# ADR-0136 — Share the axial join of two cylinder trims

- Status: accepted (2026-12-06)
- Extends [ADR-0135](0135-share-a-cylinder-seam-with-a-tangent-planar-corner.md)
- Preserves [ADR-0055](0055-interference-is-distances-contact-and-commons-volume.md)
  and [ADR-0090](0090-a-shared-contact-is-copied-per-shell.md)

## Context

The two cylindrical walls in CAD-Recode stem 394 meet on an axial edge.
A rectangle's extruded corner follows a bounded part of the same ruling.
Both planes cross both cylinders there. The image of the planar corner
repeats the written cylindrical trim and ties its arrangement entry in
direction and curvature. The common and the cut both need the arrangement,
and the interference query uses that same common on its scratch model.

## Decision

The axial edge between two outward circular cylinder faces can share a
common block with a convex planar corner. Each cylinder uses the edge
once and its written axial pcurve follows the spatial ruling to rounding.
Both plane normals are transverse to both cylinder normals at the ruling.
The planar trims follow their own supporting planes to rounding.

The two straight blocks have two distinct, corresponding canonical
paves. Their supports agree to rounding and their endpoints agree
within both edge tolerances. The correspondence allows opposite
parameter directions. A seam resolved separately from a crossing keeps
its own block. The ordinary common-block representative is chosen by
operand order. It retains each source edge in provenance and each face's
own pcurve. Image placement skips the repeated trim in the four incident
faces and still places independent images on any face that requires them.

## Consequences

The query and common use the same volume and containment calculation as
before. The cut applies the ordinary material-sector pairing when four
surviving uses meet at the block, and copies the shared edge and vertices
when the pairs close into separate lumps. The arrangement, selection,
shell assembly and checker still decide the result.

The [stem 394 fixture](../../tests/fixtures/boolean/cad-recode-sketch-contact-394/README.md)
tests both operand orders, a periodic chart translation, offsets to
either side of the join, and sub-tolerance displacements inside and
outside the rounding band with unequal edge tolerances. The cut tests
the two shells' disjoint contact ids before and after native read-back
and traces both copies to their source edges and vertices.

## Alternatives considered

Omitting the repeated image would leave the written trims with unrelated
edge identities. The selection would then lack the single edge whose
four uses let shell assembly find the two material sectors. Making the
decision from endpoint paves alone would also identify nearby parallel
supports that lie within the model's tolerance.
