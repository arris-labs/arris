# ADR-0109 — An exterior trim touch places no image

- Status: accepted (2026-11-29)
- Implementation: `becd9d67`
- Amended by: [ADR-0110](0110-an-exterior-trim-touch-decides-its-block.md)
- Extends: ADR-0004 (placement of images in the coincident face arrangement)
- Follows: ADR-0030 (metering), ADR-0088 and ADR-0090 (touching lumps)

## Context

A cone and a box meet at one point on the boundaries of their coplanar
top faces. With the seam on the far side of the contact, the midpoint
of the unsplit circular rim lands on the box's trim. The coincident
edge–edge hit records an exterior touch, where neither edge enters the
other face beside the point and the normals agree. The winding number
at that point admits the whole rim into the rectangle. Both directions
of the resulting image walk a circle outside the rectangle, leaving
the clockwise cycle without an outer. The same incidence causes all six
pinned BenchCAD bucket refusals.

## Decision

Decide a common block first, by the existing curve and pave rules. For
an image candidate whose midpoint projects into the receiving face's
polygon band, consult exterior trim hits of the same face pair involving
the source edge. Charge one meter step for each such hit examined. If
the midpoint is within the hit's linear tolerance, the block is outside
for image placement. No crossing lies between the block's paves, and
the recorded exterior touch establishes the side beside the sample.
For the remaining boundary samples, use winding in the written chart.

The exterior touch contributes no pave. An interior trim tangency or a
touch with opposing face normals makes a section vertex and uses the
ordinary pave rules.

## Consequences

The cone-and-box reduction fuses into two genus-zero lumps of one solid.
Both operands' faces, edges and vertices keep their ids. Body and shell
provenance records their contributions to the result. The native
read-back passes Full with zero unchecked rows. The Open CASCADE
oracle's measures and probe classes agree, and it imprints the point on
both edges. The regression also checks replay determinism and
interruption in image placement by budget and caller poll.
[Reduction](../../tests/fixtures/boolean/benchcad-bucket-rim-midpoint/fixture.json)

## Alternatives considered

Paving both edges at every exterior tangency would add vertices to
otherwise unchanged trims. A second midpoint sample would need rules
for moving away from the contact and for the sample remaining in the
band. The edge–edge hit already supplies the local trim verdict.
