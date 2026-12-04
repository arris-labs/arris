# ADR-0128 — A subdivided shell opening can leave several rim patches

- Status: accepted (2026-12-04)
- Amends [ADR-0049](0049-shell-the-offset-of-every-face-but-the-openings.md) §§3 and 7

## Context

Opening all three coplanar top faces of a fused box should produce the
same cup as opening the top of an equivalent single box. The two
seams divide the top border into four surviving rim patches. The
middle face contributes a patch along each long wall.

## Decision

Keep the stock's wall subdivisions. On an edge shared by selected
openings, cancel the overlapping interval of the original edge and its
skin copy. If the rewrite retains the same edge on both skins, the
whole edge cancels. Otherwise the two copies must be on the same curve
with an overlapping interval wider than the larger of the edge and
model linear tolerances. An overlap within that tolerance or disjoint
intervals give `OffsetReason::Vanishes`. Use each surviving end piece
once as an edge shared by the rims.

Splice each opening's loops at the surviving seam ends. Resolve the
ranges of retained edges, rewritten edges and shared rim pieces when
winding the loops. On a plane, each positive-winding loop bounds a
patch and each hole belongs to the innermost patch containing it.
Meter the rim work in the caller's transaction and check the assembled
shell at Full. A coplanar neighbour left fixed still follows the
tangent-chain and opening rules in ADR-0049 §5.

Each surviving patch is `Modified` from its selected face. An opening
with no surviving patch is `Deleted`. Shared seam pieces on the
original edge are `Modified` from it and pieces extending beyond it
are `Generated` from it. The original seam edge is `Deleted` when
it is absent from the result and has no modified pieces.

## Evidence

The [fused-box fixture](../../tests/fixtures/shell/fused-box/README.md)
uses an independent Open CASCADE reference because the ordinary
thick-solid recipe returns an empty compound on the subdivided input.
The reference subtracts a 16 × 6 cavity through the top of an
equivalent 18 × 8 × 6 box. The fixture records volume 384, area 820,
centroid (4, 0, −0.625) and genus zero for both results. It records
Arris's 32 vertices, 56 edges and 26 faces alongside the reference's
16 vertices, 24 edges and 11 faces. Both results have one solid and
one shell.
