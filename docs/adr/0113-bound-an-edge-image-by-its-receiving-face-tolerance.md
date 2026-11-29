# ADR-0113 — Bound an edge image by its receiving face tolerance

- Status: accepted (2026-11-30)
- Extends: [ADR-0004](0004-booleans-by-general-fuse-over-coedges.md)

## Context

The drill seam in the exact tangent I-beam cut supplies an edge on
both the bore wall and the stock's front face. Its pcurve on the front
plane fits to rounding. When the stock carries twice the drill's
positional tolerance, the source tolerance and pcurve residual alone leave
the edge below its new incident face. The checker reports E5 and F2.

## Decision

Set the tolerance of a boolean edge image to the maximum of the source
edge tolerance, the receiving face tolerance and the measured pcurve
residual. Apply the model's maximum tolerance check to this value.
The image supplies an endpoint floor to the pave model for section
vertices and to result assembly for inherited vertices. Assembly uses
the largest floor when multiple images of the same block contribute and
rebuilds entities affected by tolerance growth.

## Evidence

The drill's seam block `e21#1` contributes an image on stock face `f18`
with a tolerance of `2e-7`. The output edge from that seam is shared by
the new bore wall and a piece of the front face. The reversed ordering
keeps the drill's `2e-7` tolerance on the image. Both cuts pass Full,
match Open CASCADE and preserve native model bytes when a budget or a
caller poll interrupts the cut at piece selection.
[Reduction and trace](../../tests/fixtures/regression/benchcad-i-beams.md#three-tool-cuts-and-tolerance-variants).
