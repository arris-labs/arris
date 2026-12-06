# ADR-0137 — Share the ruling of two plane–cylinder joins

- Status: accepted (2026-12-06)
- Extends [ADR-0136](0136-share-the-axial-join-of-two-cylinder-trims.md)
- Preserves [ADR-0055](0055-interference-is-distances-contact-and-commons-volume.md)
  and [ADR-0090](0090-a-shared-contact-is-copied-per-shell.md)

## Context

The stock and extended tool in CAD-Recode stem 71 each have a straight
edge between a plane and a circular cylinder. The stock cylinder faces
outward and the tool cylinder faces inward. Their overlapping blocks
carry the same ruling. The tool edge image duplicates the stock
cylinder's own trim, so its arrangement refuses before material
selection even though the common is a closed prism.

## Decision

Register a common block before placing edge images when each edge joins
one plane and one circular cylinder on its operand, with the cylinders
facing in opposite directions relative to their axes. Each face uses
its edge once with a straight pcurve. The cylindrical pcurves are axial,
and the planar pcurves and cylindrical rulings map to the spatial line
at both ends to coordinate rounding. The affine trims establish
correspondence throughout the bounded blocks.

The blocks share two distinct canonical paves, allowing reversed
parameter order. Use the existing bounded-line comparison. Directions
and support separation agree to rounding and corresponding endpoints
agree within both edge tolerances. The four cross-operand face pairs
each have a straight crossing on that same support. This last test
distinguishes the contact ruling from another crossing elsewhere on
the cylinders.

Use the ordinary representative in operand order and each incident
face's own chart. Both source edges contribute to provenance. The
common block suppresses the repeated images of the written trims, and
selection uses the remaining sections and images as usual.

## Consequences

The common selects the clipped tool, and the query measures that same
selection on its scratch clone. Its result has 15 faces, 39 edges and
26 vertices. In the cut, the four surviving uses are paired by material
sector. Both caps reconnect the pairs into one lump, so the existing
shell assembly reports `NonManifold` and names the contact edge.

The [stem 71 fixture](../../tests/fixtures/regression/cad-recode-sketch-contact-71/README.md)
pins both observations. The controls exchange operands, translate
both cylinder charts by periods, and displace the tool in both
directions with unequal edge tolerances. At four ulps of world
coordinate 18 the trims share the block. At 512 ulps they keep separate
supports, and the opening side retains the ordinary tangent refusal.

## Alternatives considered

Dropping the image alone would leave the trims with separate topology.
The cut would lose the shared edge used to identify the four coedges and
pair the material sectors. Identifying edges from their canonical paves
alone would merge nearby parallel supports whenever the paves fall
inside their linear tolerances.
