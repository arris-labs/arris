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
triggered this refusal.

## Decision

Keep the polygon and its written segment indices as the candidate search.
Visit the candidates in the polygon sweep's pair order. For a pair from
a written `LineTo` and `ArcTo` in one loop, use the circle centre `C` and
radius `R` of the arc's pcurve. For each endpoint `P` of the finite line,
require `R − |P − C| > tol.linear + b`, with `b` a rounding allowance.
The distance to `C` is convex along the line, so its maximum occurs at
an endpoint. The entire line is therefore farther than `tol.linear`
from the full circle, which contains the trimmed arc.

Check both written line endpoints and the evaluated ends of the line's
pcurve. For each check, `b` is `RELATIVE_ROUNDING` times the sum of the
radius, the maximum absolute coordinate of each of `C`, `P` and the
line pcurve's origin, and the largest absolute line parameter at its
ends. The sum bounds the coordinate evaluation, subtraction, radial
distance and clearance arithmetic, and includes the circle frame's
radial rounding at scale `R`. Any end that fails the strict comparison
keeps the candidate. The first retained pair reports `SelfIntersecting`
with the two written segment indices in ascending order.

## Consequences

The minimum radial clearance of the seven traced pairs is `0.187680983`.
The certificate handles all seven first refusals. A pair may remain a
candidate when a line end is outside the disc or clearance falls within
the margin. The rule uses neither an arc parameter search nor a test for
intersections the polygons missed. Pairs between loops, elliptic segments,
other self-intersection pairs, and the area and orientation checks still
use the minimal polygons.

## Alternatives considered

- Increase the minimum arc sample count. The chords stay inscribed, so
  a line close enough to the arc can still cross a chord.
- Intersect the finite line with the circle and test every root against
  the arc's parameter interval. This would also cover lines that meet
  the full circle outside the arc. Every traced pair clears the simpler
  disc bound.
