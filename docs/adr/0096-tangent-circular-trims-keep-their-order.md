# ADR-0096 — Tangent circular trims keep their order

- Status: accepted (2026-11-27)
- Implementation: `beeac89a` and `0a0d5308`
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

## Contact locality bound from the retirement review

The radial bound alone can hide a crossing far along a trim. A planar
sheet with two circular loops shares a vertex at `(32, 0)` with
tolerance `1e-7`. Its outer radius is `32`, its inner radius is
`32 − 2⁻¹⁷`, and its centre distance is `2⁻¹⁷ + 2⁻⁴⁰`. The dyadic
values determine crossings at `|y| ≈ 0.015625`, even though the radial
penetration `2⁻⁴⁰` fits the rounding bound. Full reported neither of
the crossings because the two coedges satisfied the contact test.

Let `δ = d − (R − r)`. For `δ > 0`, the intersections of the two
circles lie on their radical line at `x = (R² − r² + d²)/(2d)`, in
coordinates along the centres from the outer centre. The line is
`δ(R + δ/2)/d` behind the inner circle's tangent line at `x = d + r`.
This factored form retains the small penetration and exposes the
amplification `R/d`. Both intersections have the same sagitta, so one
comparison suffices. At the inner endpoint the sagitta is
`r |u − e|² / 2`, using the directions above.

In addition to the radial bound and endpoint checks, require the inner
endpoint and both support intersections, when present, to lie within
the shared vertex's tolerance measured normal to that tangent line.
This limits the contact to a circular segment of thickness equal to the
vertex tolerance. The comparison needs no subdivision, sampling chord
or larger entity tolerance, and both L5 and tessellation use it.

The dyadic crossing has a sagitta of about `3.81e-6` and reports L5.
The tangent and inward dyadic controls pass. The positive retainer
rounding control has a sagitta of about `8.2e-9` and still passes. The
normal bound permits intersections inside the circular segment even
when they lie outside the vertex's tolerance ball. For example, with
`r = 32 − 2⁻¹¹` and `d = 2⁻¹¹ + 2⁻⁴⁰` the intersections lie at
`|y| ≈ 0.00195311` with a sagitta of `5.96e-8`, within the contact
bound. This is a rounded shared-vertex contact under L5. The positive
retainer control likewise has a root inside both trims and outside the
vertex ball. Keeping the contact preserves the pinned incidence and
the imported supports with `Heal::Off`. The sweep continues to select
which coedge pairs L5 examines.
