# ADR-0147 — Count a tangent ruling on a cylinder trim

- Status: accepted (2026-12-16)
- First use: STEP hinge plate and end tube
- Follows: ADR-0055 §6 (dimension of an empty common)

## Context

The plate and tube share a 23.24 mm tangent line. Splitting the outer
cylinder into two faces puts this line on a trim used once per face.
Neither face extends across the line. An interior contact used for
boolean selection requires material on both sides in the chart or
across a periodic seam. This leaves an empty common with no recorded
curve despite the positive length of the shared edge.

## Decision

While paving a touching line for the scratch common, keep a separate
dimension witness for a block between distinct paves. Require a plane
and circular cylinder tangent to coordinate rounding. On the cylinder,
require a single use with an axial linear pcurve and a straight spatial
edge. The spatial line and ruling must agree in direction and support
to rounding. Project both paves onto that edge and clamp within its
tolerance. Require distinct edge parameters, corresponding endpoint
distances within the edge tolerance and a midpoint outside the vertex
tolerance balls. Affine interpolation bounds the distance over the
whole block, including a reversed edge.

The midpoint must project within the plane tolerance strictly inside
the planar loops. Continuity then gives a positive subinterval in the
plate even with holes. Only that subinterval is needed. The hinge
plate rectangle contains the entire block by its corner coordinates.

## Consequences

The witness counts only for an empty common. It leaves interior
contacts, boolean selection, face contact, volume, refusals and the
deterministic distance witness unchanged. Other supports and curved
trims gain no new rule.

## Alternatives considered

Counting a single edge use as a seam would assert that one face covers
both sides of the ruling. Accepting a pair of near endpoints alone
would also admit distinct lines or a span removed by a hole.
