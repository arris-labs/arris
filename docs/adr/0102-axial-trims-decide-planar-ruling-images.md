# ADR-0102 — Axial trims decide planar ruling images

- Status: accepted (2026-11-28)
- Extends: ADR-0095, the two-trim test for a straight edge on a plane

## Context

In the fuse of a transverse prism and a plate, two circular walls meet
along a ruling that lies on the plate cap. The two plane–cylinder
sections along the ruling are operand boundary edges. The coincident
edge–face pass offered the ruling as an interior image on the plate.
The image ended inside the cap with no other edge to continue the walk.

## Decision

Extend the two-trim test of [ADR-0095](0095-planar-edge-images-read-the-two-trims.md)
to circular walls with straight axial pcurves. Each incident face must
use the edge once. An axial pcurve has constant `u`, which fixes the
surface normal and the direction along the cylinder axis for the entire
ruling. The natural normal crossed with the stored coedge tangent gives
the direction into the trim. Both signed angles from the receiving
plane must clear the angular tolerance on the same side.

For a cylindrical trim, check the spatial edge and the surface image of
its pcurve at both ends of the edge. Each follows a straight line, so
the signed distance to the plane is affine in the edge parameter. Each
end's signed distance is evaluated before adding the world-coordinate
origin. The bound combines local arithmetic and projected rounding of
the two stored origins, as in ADR-0103. Each end must lie in the plane
to coordinate rounding or in the half-space the trim enters. This
handles a ruling in the coincidence band when its trim heads farther
from the plane. A trim heading toward the plane can
cross it away from the ruling and needs the ordinary section and image
rules. Common blocks on the receiving boundary take precedence.

## Consequences

The ordinary selection table decides the walls. In the audited fuse,
both wall pieces along the cap lie inside the plate and are removed.
The plate cap has an ordinary interior there. The remnant of the ruling
beyond the plate keeps its source edge in provenance. The reduction and
the CAD-Recode prefix pass Full and analytic STEP read-back. The
[fixture audit](../../tests/fixtures/boolean/cad-recode-edge-vertex-contact/README.md#resolved-prefix-670)
records the oracle incidence and the near-cap control that still refuses.
