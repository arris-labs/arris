# ADR-0115 — A tangent rim meets a planar section at one point

- Status: accepted (2026-11-30)
- Extends: [ADR-0004](0004-booleans-by-general-fuse-over-coedges.md)

## Context

A cylindrical boss passes through the side of a bar and its wall
touches the adjoining end plane. The two boss caps meet that plane
along straight section curves. Each line has a short block from the
tangency to the bar's side when the nearby rim crossing shares a
section vertex with the corner ruling. The corresponding rim arc lies
within tolerance of the line and shares both paves. Substituting that
arc for the line block leaves a dangling image on the bar's end.

## Decision

For a straight section between two planar faces, read the support of
any circular boundary edge considered for a block overlap. The line
lies in the circle's plane to coordinate rounding when its direction
is perpendicular to the circle's normal and its origin is in the
circle's plane. If the perpendicular distance from the centre to the
line equals the radius to rounding, the line and circle have a point
of tangency. Skip that circle in the matching-pave substitution and
when testing whether the section follows both boundaries. The line
block remains subject to the ordinary inside and boundary tests.

The support test uses the stored line and circle at their coordinate
scale. The paves, entity tolerances and their growth keep their
existing rules. Other support combinations keep their block test.

## Evidence

The [original reduction](../../tests/fixtures/boolean/fuse-tangent-boss-near-bar-edge/fixture.json)
has one contact ruling at `(2, -0.9999, z)` on the bar end `f3`.
The short straight blocks of `f3/f6` and `f3/f8` each have a pave
at the tangency and at the corner edge `e5`. The two paves on `e5`
are at `t = 1` and `t = 1.5`. The inside test declines the two
line blocks. The end keeps one loop with six straight coedges.
The middle of the three `e5` pieces is shared with the cylinder.
Arris builds 12 vertices, 19 edges and 9 faces in one
genus-zero shell. Open CASCADE divides the end into two coplanar
faces using the tangent ruling at `(2, -0.9999, z)` and the two
short rim arcs as an imprint. It records 14 vertices, 22 edges and
10 faces. Both results agree on their measures and probes.

The [resolved clearance](../../tests/fixtures/boolean/fuse-tangent-boss-near-bar-edge-clearance/fixture.json)
leaves the corner ruling whole. Both kernels build nine faces, with
a hole in the side face where the boss crosses. The crossing is about
`5e-7` from the end plane, outside the `1e-7` incident
tolerance. The original crossing lies about `5e-9` away.
The [flush union](../../tests/fixtures/boolean/flush-union/fixture.json)
retains all four true shared straight edges as common blocks.
The original reduction also builds with the cylinder chart translated
by a whole period and with either operand carrying the larger
incident tolerance. The saved noncoplanar draws from Nightly chunks
359, 421, 123 and 223 build in their recorded rigid poses and agree
with their closed forms. All four 5000-case chunk replays pass
with the closed-end corner rule in ADR-0114. The public fuses pass Full
with zero unchecked rows after native read-back. A budget or a
caller poll at piece selection preserves the model's native bytes.

## Alternatives considered

Requiring whole-curve coincidence for all substitutions would remove
the block overlap used by a section beside a seam at a sphere's pole
or a rim next to an elliptical section. Tightening the distance test
would also change the incidence of true edges within their modelled
tolerances.
