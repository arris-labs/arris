# ADR-0153 — Certify cardinal plate trims

- Status: accepted (2026-12-21)
- Extends [ADR-0152](0152-decode-cardinal-cylinder-trims.md)

## Context

The [plate witnesses](../evidence/backlog/planar-bore-trim-images.md)
retain exact spatial rims on the bores. Adjacent spatial centers can have
the same binary64 image in a cap chart. Full accepts a one-ULP edit to
one of those images. The world trim query requires stronger evidence.

## Decision

Use the stored spatial circle as the authority for a cap hole. Require
its center to be on the cap plane, its normal to be parallel to the
oriented plane normal, and its radius, XY center and height to agree
exactly with the inward wall and the intersecting plane. Interpret the
circle range and both vertices as in ADR-0152. Spatial geometry and
interval comparisons use exact binary64 dyadics, identifying signed zeros.

For a signed cardinal plane frame, reproduce the forward encoding of
`arris_geom::pcurve::plane::in_plane_curve`. For each local axis, subtract
the plane origin coordinate from the corresponding spatial origin
coordinate in binary64, then apply the local axis sign. This one
subtraction rounds to nearest with ties to even. Require a finite result.
Project directions by coordinate selection and sign. For a circle,
project its ordered basis and require the same radius and parameter
range. The projected basis records the circle's winding relative to the
plane frame. Compare all stored projection coefficients exactly.
The subtraction exception applies only to projected origins.
All checks of coplanarity, spatial intervals and material use the
spatial values. The rounded chart center has no inverse authority.

A planar exterior loop has four bounded line uses along a signed
cardinal rectangle. Verify exact endpoints and vertex incidence,
nonzero sides, direction and orientation, and the forward line
projections. Vertical faces expose their oriented horizontal unit
normal and support origin in a vertical planar region. Horizontal
faces use the existing planar region. Only horizontal faces admit
circular holes. Each hole has one full turn or two joined half turns
on one circle with consistent traversal opposite to the outer loop.
Check each hole's strict containment within the rectangle by comparing
its center plus and minus radius on each spatial axis to the side
coordinates. For two holes, require squared center distance to exceed
the square of the sum of radii, using exact dyadic arithmetic and
refusing arithmetic outside the supported bound. Touching holes or
an outer boundary touch prevent certification.

An inward wall uses the rectangular periodic encoding of ADR-0152
with reversed face orientation and a counterclockwise stored chart
loop. Compose all occurrence orientations as in ADR-0152. Both heights may have nonzero
axial offsets. Decode a spatial rim range bounded by consecutive
half-turn columns, spanning one or two half turns, with endpoints
derived from the spatial basis. Add the wall pcurve's uniform angular
offset when mapping those columns into the wall chart. For a generator,
evaluate its spatial endpoints at both exact stored range bounds and
require the two decoded chart heights and shared angular column. Require a
single rectangular loop in the lifted chart, with the angular branch
and seam multiplicity witnessed by its four sides. Pair each occurrence
with its opposite by edge identity and directed world interval.

The decoded region describes each face occurrence, and coverage
across the shell belongs to the caller. A missing, ambiguous or
inconsistent use prevents complete evidence. General frames, arbitrary
profiles, blind bores and cavities are outside admitted plate coverage.
Native storage and the E4, E7, L2 and S2 checks retain their semantics.
