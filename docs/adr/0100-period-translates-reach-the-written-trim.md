# ADR-0100 — Period translates reach the written trim

- Status: accepted (2026-11-27)
- Amends: [ADR-0004](0004-booleans-by-general-fuse-over-coedges.md)

## Context

The periodic surface projection returns a parameter in the fundamental
interval. The pcurves can be continuous in a translate of that interval.
On the major-arc wall in [CAD-Recode stem 229](../../tests/fixtures/boolean/sketch-left-edge-cut-229/fixture.json),
the ray from a tool piece hits the cylinder at `u = 5.2866037405` and
the written trim spans `[-7.3068930959, -1.5121151282]`. The hit needs
`−2τ` to reach it. The one-period search drops the hit, labels that piece
outside and leaves a one-use edge in the cut. Open CASCADE builds one
lump with the cut's two-coedge edge incidence.

## Decision

In each periodic direction, a query coordinate `t` can reach a trim
interval `[a, b]` at band `d` only if `a − d ≤ t + kp ≤ b + d`,
where `p` is the surface period and `k` is an integer. Solve the two
inequalities for `k` to get the inclusive integer bounds, rounding the
floating-point bounds outward. Before rounding, each axis contributes
at most `floor((b − a + 2d) / p) + 1` candidates. The bounds jump
directly to that range even when the trim is far from the query. A
non-periodic direction contributes a single zero shift.

`FaceDomain::side` tests the product of the two axes' candidate shifts
with the existing polygon index and boundary band.
Use `u` as the outer axis and try each axis in increasing absolute
shift, positive before negative at equal distance. The first inside
answer wins. If there is none, return the first boundary answer or
outside. `FaceDomain::winds_around` uses the same bounds with zero
padding and tests for nonzero winding.

## Consequences

Boolean selection, ray queries and Full membership checks use the
face's written trim across seams and across both periodic axes.
The shift returned to the boolean is expressed in the same chart as
the pcurves it splits. The boundary band and the per-entity tolerance
tests still supply their respective geometric decisions.

## Alternatives considered

`shift_nearest` can move a projection towards the trim box but cannot
select a unique answer when two translates reach it, for example on the
two copies of a cylinder's seam. `shift_into_range` returns the first
translated coordinate in one interval, while the polygon index must
check every candidate that could improve the side or supply the first
shift in the defined order.
