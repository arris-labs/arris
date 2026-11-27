# ADR-0098 — A line inside a disc may share the arc's end

- Status: accepted (2026-11-27)
- Amends: [ADR-0097](0097-a-line-inside-a-disc-clears-the-arc-chord.md)
- Plan: `sketch-assemble-notched-arc` step 2

## Context

The full-disc clearance test clears the first chord candidates in seven
CAD-Recode programs. The replay reaches three further pairs where
consecutive segments share an ordinary joint. Each line's other meeting
with the full circle is beyond its far end. The fixture records the
segments and roots. [Notched arc fixture](../../tests/fixtures/sweep/assemble-notched-arc/README.md#consecutive-line-and-arc-in-the-candidate-replay)

## Decision

A pair of consecutive segments, including across the loop closure, may
share its stored vertex `J`. Evaluate each pcurve at its incident trim
end and require both evaluations to reach `J` to rounding. On each of
the written and evaluated lines, measure radial clearance at a point
`tol.linear / 2` along the line from `J`, and at the far end. The nearer
point must clear by the rounding allowance and the far point must clear
by `tol.linear` plus that allowance. Use ADR-0097's scale with both
written endpoint coordinates included to cover the interpolation.
Twice that allowance must fit in the remaining half tolerance to account
for the endpoint discrepancy and evaluation of the inward point. The
first part of the line then lies in the linear tolerance ball about `J`.

The distance to the circle's centre is convex along the line. The two
clearance checks keep the rest of the finite line inside the full circle.
A segment ending strictly inside the disc has at most one circle hit,
so the only possible contact is in the ball about `J` for every arc
parameter, including periodic equivalents. An inconclusive bound keeps
the candidate in the polygon sweep's order. The first retained pair
reports `SelfIntersecting` with the written segment indices.

## Consequences

All three consecutive pairs have far-end clearances of at least
`0.211785617`. The regression uses the pair from `656` in both written
orientations and varies the finite line to leave the disc, end on the
circle or fall short on either side of the required margin.

## Alternatives considered

- Intersect the finite line with the full circle and test every root
  against the arc's parameter interval. That would also cover lines
  that meet the circle outside the arc. The disc bounds certify every
  pair in the replay.
