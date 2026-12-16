# ADR-0149 — Check planar fillet contacts at elliptical trims

- Status: accepted (2026-12-17)
- Extends ADR-0007 and ADR-0071

## Context

A planar fillet contact can leave its face and come back through the
same elliptical trim between two samples. Both ends can lie on that
loop. Four [split rims](../evidence/split-rim-fillet/README.md) show
this as both a loop crossing and a stripe crossing a bore.

## Decision

After the existing fit test accepts a convex round stripe on a plane,
look for two transverse intersections of its retained straight contact
with one elliptical edge. Use ADR-0071's spatial intersection, trim
both parameters including whole periods of the ellipse and exclude
contact ends within the larger of contact and edge tolerance.
Try the midpoint of each distinct pair and keep the earliest start
of a proved excursion. The plane has no periodic direction.

Require the contact pcurve there to be outside the face with all holes
included. Verify clearance from **every** polygon segment on **every**
loop. The plane chart is isometric. For each loop reserve

- the contact tolerance plus the actual distance between the line and
  the lift of the contact pcurve,
- twice the largest of the face, edge and endpoint tolerances there,
  once for the pcurve fit and once for the spatial boundary band,
- the polygon's maximum chord deviation plus the largest junction gap,
- rounding for contact evaluation and trim evaluation at their input
  scales, before subtraction. Each allows eight vector operations at
  the math library's relative rounding scale for affine evaluation,
  lift, projection and distance.

A linear chord misses a twice differentiable pcurve by at most
`max |P''| h² / 8` over a step of parameter length `h`. The bound on
the derivative is zero for a line and the larger radius for a conic.
Moving a chord endpoint to the adjacent trim moves every point of the
segment by at most the junction gap. Linear interpolation back to the
true trims thus misses the witness throughout, preserving winding.
A sampled second derivative on a spline cannot supply this proof.
Missing rings, spline pcurves or insufficient clearance give no new
refusal. A double root or an interval with no representable interior
also supplies no witness.

## Consequences

The fixed contact has an interior point off its support face.
Shortening it would disconnect the prescribed ends. A convex stripe
cannot transfer across a coplanar cap partition and ADR-0071 cannot
roll on the ellipse. Return `BlendTooLarge` with the stripe source
and the obstructing edge before rebuilding. Preserve the existing
transfer and run-over paths. Meter the edge traversal, intersections
and clearance scan. This decision covers paired crossings of a single
elliptical edge. It makes no general containment guarantee for other
trim combinations.

## Alternatives considered

More uniform samples still miss short intervals. Polygon crossings
alone can be chord artifacts. A checker exemption would keep a body
that intersects itself.
