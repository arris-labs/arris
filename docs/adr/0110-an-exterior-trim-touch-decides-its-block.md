# ADR-0110 — An exterior trim touch decides its source block

- Status: accepted (2026-11-30)
- Implementation: `cfe85c97`
- Amends: [ADR-0109](0109-an-exterior-trim-touch-places-no-image.md)

## Context

Turning the cone's seam shifts the unsplit circular rim's midpoint
along the box edge while leaving the exact contact fixed. The rim
departs from the box's trim quadratically along its tangent. Its
midpoint can stay in the receiving polygon's boundary band beyond
one linear tolerance from the hit. Winding at such a midpoint can
place the entire rim as an image and leave a hole outside every region.

## Decision

When the image midpoint is in the receiving polygon's boundary band,
take an exterior trim hit of the same face pair and source edge as
the outside verdict if the hit's recorded source parameter belongs
to the block's closed range. For a periodic edge allow a whole-period
translate into the range. Charge one meter step per matching hit
examined. Common blocks take precedence and other boundary samples
use winding, as in ADR-0109.

An exterior trim hit establishes that the edge stays outside beside
the hit. A crossing that changes sides contributes a pave, so the
hit's verdict applies along its block. Paves let a different block
of the same source edge use its own verdict.

## Consequences

The [offset rim fixture](../../tests/fixtures/boolean/benchcad-bucket-rim-offset/fixture.json)
has a midpoint displacement of about 50 or 150 nanounits and an
incident edge tolerance of 100 nanounits. Both seam placements produce
two genus-zero lumps after fused native read-back and match the Open
CASCADE union. A cut keeps the cone's trims and a common reports an
empty result.

## Alternatives considered

Enlarging the midpoint-to-hit tolerance would still depend on the
rim curvature and the direction of departure. Range membership uses
the contact and paves already computed for the edge.
