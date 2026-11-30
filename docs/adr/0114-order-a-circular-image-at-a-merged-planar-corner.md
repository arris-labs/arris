# ADR-0114 — Order a circular image at a merged planar corner

- Status: accepted (2026-11-30)
- Extends: [ADR-0004](0004-booleans-by-general-fuse-over-coedges.md)

## Context

A bar end is tangent to a boss whose caps are coplanar with the bar's
caps. A rim crossing on the side trim can merge into the bar corner.
The image keeps the rim's pave at the side crossing, and the tangent
at that parameter points outside the corner. The clockwise walk
follows the incoming boundary stub and fails the turn check.

## Decision

Read a convex planar corner with two straight boundary pieces and one
circular image leaving their shared node. The source is planar and the
circle lies on the receiving plane to rounding. Its pave is within the
largest incident edge tolerance of the written corner and lies on one
straight support to rounding. The circle's centre is one radius from
the other support to rounding. The position of tangency is ahead of
the corner within that trim piece, and the directed circular block
reaches it. A tangency pave may end both pieces. The written trim
distance and the circular sweep include their far endpoints to
coordinate and angle rounding. The ray at the pave points outside
the touched trim and its signed curvature bends into the corner.

Use the touched trim's angle and the image's signed curvature for the
angular order and the incoming twin's corner turn. The existing face
pass charges for the work. Assembly reads the paves, curve ranges and
pcurves for the boundary. The face walk applies its one-turn check and
the result's stored loops must pass the ordinary checker.

When the trim and the rim both end at the tangent node, they can
bound a two-coedge region. Over a circular sweep of length `s` in
radians, the distance from the tangent is at most `r s² / 2`.
Use this bound with the written support gap and coordinate rounding
to bound the loop's L4 mean width. If it falls within the chart
clearance and the region has no interior sample, report
`Unsupported` naming the planar cap and circular rim, as in piece
selection for a resolved sample in that rim's band.

## Evidence

The [original reduction](../../tests/fixtures/boolean/fuse-tangent-boss-coplanar-cap-corner/fixture.json)
matches Open CASCADE with 11 faces in one genus-zero shell. The
crossing at 91% of the `4e-8` incident tolerance and exact coincidence
also match. [Merged and exact controls](../../tests/fixtures/boolean/fuse-tangent-boss-coplanar-cap-corner-boundary/fixture.json)

At a gap of `5.00000125e-7` with incident tolerance `1e-7`,
the side crossing and the end tangency have distinct vertices. The
result retains the lower and upper cap pieces between the two trims
and the rim. Both kernels agree on volume, area, centroid, inertia
and probes. Open CASCADE writes an extra ruling at
`(−2, −0.999, z)` and splits the planar end wall there. Arris keeps
one end wall with both tangent vertices in its boundary.
[Separate-corner control](../../tests/fixtures/boolean/fuse-tangent-boss-coplanar-cap-corner-separate/fixture.json)

All positive cases pass Full with zero unchecked rows after native
read-back. The posed Nightly draw 617 builds both fuses, including after
native read-back of the first, and their volumes agree with the closed
forms. Budget and caller-poll stops at piece selection leave the model's
native bytes identical.

When the boss seam lies at the tangency, the short rim image and
the subdivided trim can both end there. In the posed coplanar
variant exposed by chunk 359 the angle comparison differs by about
`2.2e-16` rad and the reach comparison by about `5.3e-15` in the
written chart. Including the shared endpoint closes the cap walk.
The [short-seam reduction](../../tests/fixtures/regression/fuse-tangent-boss-coplanar-cap-corner-short-seam/fixture.json)
has a cap region with width at most `5.01e-9` against the
`1e-7` chart clearance. Public `fuse` returns the named refusal
and preserves native model bytes. Open CASCADE supplies the desired
union's measures and topology.

## Alternatives considered

The raw direction at the pave represents the crossing before it merges.
Widening the angular tolerance would also tie unrelated rays. Moving
the pave to the tangent would discard the side crossing and change
the rim block supplied to assembly.
