# ADR-0118 — Reuse an existing straight section in both face charts

- Status: accepted (2026-12-02)
- Extends [ADR-0050](0050-the-multi-tool-boolean-is-one-decomposition-over-n-operands.md)

## Context

Two overlapping cylindrical pockets meet along straight rulings in the
stock's end plane. The stock and first wall establish the section edge
of each ruling. The stock and second wall add their wall chart uses to
that edge under ADR-0050. When the wall pair reaches either ruling,
both wall uses already exist. Creating another edge presents two copies
of one curve to each wall's arrangement.

## Decision

Keep the first section edge in pave order when a later crossing block
finds both of its faces there and meets the following conditions.

- The blocks have the same two distinct canonical paves, in either
  order. Their straight supports agree to coordinate and direction
  rounding. Each pair of corresponding bounded endpoints agrees
  within the larger of the stored section tolerance and the incoming
  faces' tolerances. An affine difference with both ends in a tolerance
  ball lies inside it over the whole block.
- On each receiving plane or circular cylinder, compare the already
  written pcurve with the incoming pcurve after the ordinary placement
  and endpoint adjustment. Both must be affine. Check both endpoints
  in canonical pave correspondence with that face's tolerance capped
  at the model's parametric tolerance and converted to chart bands.
  The bands are constant on these surfaces, so this bounds the chart
  difference over the whole block. Placement resolves equivalent
  period translates in the face's written chart. The comparison also
  requires less than half a period of difference in a periodic
  direction, so a wide chart band preserves opposite seam uses.

The later curve references the edge in its block order. The face walk
receives the existing chart incidences once each. Pair-based selection
and image placement can still consult the wall pair, and each incident
face remains a generator in provenance. The edge keeps its existing
bounded geometry and tolerance. Section sharing that adds a new face
keeps ADR-0050's existing rule. Boundary images, common blocks and the
face walk's duplicate-curve invariant keep their own tests.

## Evidence

The [dovetail reduction](../../tests/fixtures/boolean/benchcad-dovetail-duplicate-curve/README.md)
retains two rulings, each with three face sources and two charts
reused by the wall pair. The opposite tool orders agree with the
Open CASCADE result and preserve those sources. The same holds in a
rigid pose, with the wall charts translated by whole periods, and
with either wall carrying the larger tolerance. The separated control
has no wall sections. The interior-overlap control retains both of its
distinct wall sections.

## Alternatives considered

The tangent rim in ADR-0115 gives a pair of different branches with
shared paves and proximity over a short arc. A midpoint sample or a
face-id check cannot certify the bounded chart trace. Fitted and
nonaffine curves require a separate certificate.

## Rounding scale for line supports

The perpendicular offset test includes the frame origins and cylinder
radii of both pairs' source surfaces, together with the computed line
origins. A line origin can be the small difference of lengths at the
source scale. The fixture rotates the three operands and translates one
ruling to the world origin, where the independently constructed supports
have a perpendicular residual of about `9.76e-17`. Scaling by the computed
line origins alone allows about `5.16e-31` in that pose. The same angle,
bounded-end and chart comparisons apply in either pose.
