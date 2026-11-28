# ADR-0104 — Cylinder supports order a fitted rim crossing

- Status: accepted (2026-11-28)
- Amends: ADR-0004, the directions at a node of the face arrangement
- Follows: ADR-0016, the pave found through the section curve

## Context

A circular cylinder wall meets its rim at an interior pave where a
transverse cylinder is tangent to the rim plane. The crossing section
stays inside the wall on both sides of the pave. A positional fit of the
section pcurve can send both endpoint tangents outside the wall by about
`1e-7` radians. The clockwise walk then reaches a boundary stub and
returns `SplitFault::Turn` before it can count a cycle's turns.

## Decision

Use the supports to order the two rays when two pieces of one circular
rim and two consecutive blocks of one fitted cylinder crossing share
one node in the written chart. The rim's pcurve is a line at constant
`v`. The other cylinder's axis is parallel to that plane to rounding,
and the magnitude of its signed distance to the plane equals its radius
to rounding. Evaluate the distance by projecting the difference of the
frame origins before subtracting the rim's axial coordinate. The bound
combines relative rounding of those terms and projected half-ULPs of the
stored origins, as in ADR-0102. The rim point must lie within the larger
incident face tolerance of the tangent ruling, measured transverse to the
ruling in the rim plane. The ruling's distance from the rim centre
must be smaller than the rim radius to the same rounding bound in that
transverse direction, so it crosses the rim circle in two distinct
points.

At the ruling, the other cylinder's normal is parallel to the receiving
axis. For its cylinder equation `g(P) = (|P − axis(P)|² − r²)/2`, the
first derivative of `g(S(u, v(u))) = 0` gives `v′ = 0`. The receiving
wall's `S_uu` lies in the rim plane, so the second derivative gives
`|v″| = |S_u × axis_direction|² / r`. The crossing bends toward the
other cylinder's axis. The squared cross product is the squared
half-chord of the rim along the ruling. Its bend must point into the
receiving trim. Use the resulting signed curvature with the ray's
written sense of traversal. This constant work per node runs in the
existing metered face pass.

A subsequent operation can inherit this cusp as a single boundary
loop. When a face has one positively wound loop and the new pave
pass supplies no sections or images and touches none of its edges,
take the piece's boundary from its stored coedges. The pcurve polygon
supplies the interior point, so derivatives of the fitted edges are
unneeded at the cusp. Faces with changed boundaries, sections, images,
or multiple loops follow the arrangement and its subdivision checks.

## Consequences

The existing angle and curvature order walks ordinary regions around
the tangent rim. The two rim pieces and the two generated sections share
one vertex fan. The ruling inside the cap has material across it and
leaves an ordinary cap interior. Section curves, pcurves and tolerances
retain their positions and parameters. The two walls remain the sources
of the generated sections and the two rim pieces retain their operand
edge origin. The walk passes the subdivision checks in ADR-0004.

The [reduction and prefix audit](../../tests/fixtures/boolean/cad-recode-dangling-section-unions/README.md)
records the ordinary shell, cap membership and oracle measurements.
The reduction exercises an exact tangent, clearance, overlap and a
common rigid pose. A follow-on cut above the tangent rim preserves both
receiving wall pieces by id. The same cut works after an analytic STEP
round trip with healing off. Common and plane split also build.

## Alternatives considered

- Widening the angular tolerance would tie unrelated crossing rays of
  otherwise well-resolved sections. The positional fit supplies no bound
  on direction from the model's angular tolerance.
- Moving the section or its pcurves would change the boundary presented
  to the checker, the classifier and STEP. The analytic supports give
  the tangent and curvature needed for the order at the shared node.
