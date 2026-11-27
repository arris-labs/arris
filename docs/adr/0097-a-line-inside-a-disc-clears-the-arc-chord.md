# ADR-0097 — A line inside a disc clears the arc chord

- Status: accepted (2026-11-27)
- Plan: `sketch-assemble-notched-arc` step 2

## Context

`Profile::edges` uses a polygon at the minimum segment counts to check
each sketch loop. The four chords of a notched circular segment include
one that crosses the sloped side of the notch. The side lies inside the
disc, so the actual arc and line have positive clearance. The
[notched arc fixture](../../tests/fixtures/sweep/assemble-notched-arc/README.md)
records the reduced solid and the seven CAD-Recode pairs that first
triggered this refusal. The replay reaches three further pairs where
consecutive segments share an ordinary joint. Each line's other meeting
with the full circle is beyond its far end.

## Decision

Keep the polygon and its written segment indices as the candidate search.
Visit the candidates in the polygon sweep's pair order. For a pair from
a written `LineTo` and `ArcTo` in one loop, use the circle centre `C` and
radius `R` of the arc's pcurve. The distance to `C` is convex along a
line segment, so its maximum occurs at an endpoint. If both ends clear
the circle on its inside by `tol.linear` plus a rounding allowance, the
whole segment clears it by `tol.linear`.

Check both written line endpoints and the evaluated ends of the line's
pcurve. For each endpoint `P`, the allowance is `RELATIVE_ROUNDING` times
the sum of the radius, the maximum absolute coordinate of each of `C`,
`P` and the line pcurve's origin, and the largest absolute line parameter
at its ends. The sum bounds the coordinate evaluation, subtraction,
radial distance and clearance arithmetic, and includes the circle
frame's radial rounding at scale `R`.

A pair of consecutive segments, including across the loop closure, may
share its stored vertex `J`. Evaluate each pcurve at its incident trim
end and require both evaluations to reach `J` to rounding. On each of
the written and evaluated lines, measure radial clearance at a point
`tol.linear / 2` along the line from `J`, and at the far end. The nearer
point must clear by the rounding allowance and the far point must clear
by `tol.linear` plus that allowance. The allowance uses the same scale
with both written endpoint coordinates included, covering the additional
line interpolation. Twice that allowance must fit in the remaining
half tolerance, accounting for the endpoint discrepancy and evaluation
of the inward point. Thus the first part of the line lies in the linear
tolerance ball about `J`. Convexity keeps the entire rest of the finite
line inside the full circle. A segment ending strictly inside the disc
has at most one circle hit, so the only possible contact is in the ball
about `J` for every arc parameter, including periodic equivalents.

Candidates that pass neither test are retained. The first retained pair
reports `SelfIntersecting` with the two written segment indices in
ascending order.

## Consequences

The minimum radial clearance of the seven first pairs is `0.187680983`.
The three consecutive pairs have far-end clearances of at least
`0.211785617`. A pair may remain a candidate when its line ends outside
the disc or its clearance falls within the relevant margin. Pairs
between loops, elliptic segments, other self-intersection pairs, and
the area and orientation checks use the minimal polygons.

## Alternatives considered

- Increase the minimum arc sample count. The chords stay inscribed, so
  a line close enough to the arc can still cross a chord.
- Intersect the finite line with the circle and test every root against
  the arc's parameter interval. This would also cover lines that meet
  the full circle outside the arc. For each traced pair the disc bound
  excludes the circle outside any ordinary joint.
