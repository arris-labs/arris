# ADR-0096 — Tangent circular trims keep their order

- Status: accepted (2026-11-27)
- Plan: `retainer-plate-arc-union` step 2
- Amends: ADR-0003 and ADR-0052 for mesh samples at an internal circular contact

## Context

Two nested circles can leave a shared vertex in the same direction.
Independently sampled chords can cross where the circular trims stay in
order. This occurs in the two planar caps of the retainer union even at
the checker's chord. In the pinned STEP the exported radii and centres
also reverse the order by about `2.13e-13` at the tangent. Open CASCADE
8's analytic export places its shared vertex `3.05e-5` along the rim from
the nominal tangent with a comparable radial discrepancy. The seam cusp
has a shorter trim and the same polygon failure.

## Decision

L5 uses the polygon sweep to find candidates and traces their segments
back to the coedges. For two distinct circular trims of a planar face,
let `R` and `r` be their outer and inner radii, and `d` their centre
distance. Require `R - r` and `d` to exceed the rounding allowance
`b = POLYNOMIAL_ROUNDING × R`, and `|d - (R - r)| ≤ b`.

Each trim must end at the same topological vertex and evaluate there
within its tolerance. The radial penetration of the supporting circles
is also bounded by that tolerance. For the inner endpoint `p`, let `u`
be its unit radial direction and `e` the direction from the outer centre
to the inner centre. The endpoint's radial retreat from the farthest
point of the inner circle is `d r |u - e|² / (d + r + |p - C|)`, where
`C` is the outer centre. Require this retreat to be at most `b`. The
factored difference of squared lengths avoids cancellation at the
tangent. Any intersections of the rounded supports are in this same
radial band, since an intersection has retreat `d + r - R`. These
conditions resolve a chord candidate as a contact of the trimmed
circles. The certificate takes constant work per candidate. L5 keeps its
existing verdict when this certificate and the vertex-ball test both fail.

Tessellation checks these contacts before emitting edge positions. For
each sample of the inner trim, locate the chord on the outer trim on
the same ray from the outer centre, using the outer trim's parameter
interval. If the point is outside that chord or its signed distance to
its line is within arithmetic rounding, insert the ray's point on the
outer trim. Inserting a point on the circular arc moves the inscribed
boundary outward, and shortens the parameter intervals. The 3D point
is evaluated on the edge, and every coedge uses the same new parameter.
The existing endpoint-ball rule still applies.

Process contacts by increasing outer edge radius in 3D. Every added
sample of a smaller edge is available when a larger edge reads it. The
scope is one pass over the pairs of incident circular trims at shared
vertices and one visit per inner sample per certified pair. Binary
search locates each chord, and each edge is capped at
`MAX_SEGMENTS_PER_PIECE` segments. The CDT reports a crossing if the
resulting polygons still cross. A subset includes the same sampling
dependencies from the body as the whole mesh, including indirect sources
on smaller edges. An edit that changes those dependencies can change a
retained face's shared edge samples.

## Consequences

The analytic retainer fuse and STEP reads pass Full. Both corpus results
mesh closed at their fixture chord. Classification reads the same face
polygons and tolerance as before. The seam cusp passes Full and meshes
closed. Its Open CASCADE read-back measure discrepancy has its own
regression, as does the retainer's all-NURBS STEP conversion.

## Alternatives considered

- Use a finer uniform chord. Nested trims can stay arbitrarily close
  compared with the chord deviation. At the tangent their separation
  shrinks quadratically, and the first misaligned chords can still cross.
- Compare chords against the model tolerance. That would accept shallow
  geometric crossings away from a vertex. The radial rounding bound is
  determined by the circle scale and requires an explicit trim junction.
