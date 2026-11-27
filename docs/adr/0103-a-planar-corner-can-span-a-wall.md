# ADR-0103 — A planar corner can span a wall

- Status: accepted (2026-11-28)
- Amends: ADR-0095's planar same-side image rule
- Follows: ADR-0004 for edge images and ADR-0090 for shared-edge sectors

## Context

In a rectangular through-cut of an oblique prism, one tool edge runs
from cap to cap on the prism's wall. Both tool trims head into the prism.
The plane–plane sections along the edge use the operand edge, and the
same-side rule omits its image. Without that division the wall's sample
can land on the tool edge. The overlap query and cut then return a
plane–line `Unsupported`. Open CASCADE cuts two solids with one opposed
pair of coedges in each shell along the ruling.

## Decision

In the direct coincident edge–face pass, consider a straight edge with
exactly two planar incident faces, each using the edge once. The same
coedge directions used by ADR-0095 must point into the receiving wall's
material. Each direction must also have a negative component along the
opposite face's effective outward normal, which certifies a convex
corner. All four angles must clear the model's angular tolerance.

Place a block of this edge as an image when its line lies in all three
planes to coordinate rounding and its midpoint is inside the receiving
trim. Check the direction and both ends of the block. The line and each
plane's signed distance are affine in the edge parameter. Evaluate the
line relative to the plane's origin before adding the displacement along
the line. Allow rounding at the scale of these local terms and project
the half-ULPs of the stored origins onto the plane normal. The
cylindrical trim test in ADR-0102 uses the same local distance bound.

Both ends must already be distinct section vertices that pave or end a
receiving wall edge and join crossing sections of each of the two corner
faces against the receiving operand. The test scans the existing boundary
paves and sections under the operation's meter. A crossing section first
stored against a third operand counts through its shared use for the
receiving operand's pair (ADR-0050). Each pair use examined consumes one
step.

Common blocks still take precedence. A one-sided corner missing either
boundary attachment keeps ADR-0095's image rule. An offset larger than
rounding in the coincidence band cannot certify this split.

## Consequences

The image divides the wall before the overlap and boolean selection
tables run. A through-cut can retain four coedges on the source block.
The material-sector pairing of ADR-0090 gives each lump its own edge and
endpoint copies, all recorded in provenance from the tool edge. If the
two sectors reconnect elsewhere in one lump, `NonManifold` names that
edge. The existing result and error types carry both outcomes.

The [prefix audit](../../tests/fixtures/boolean/cad-recode-edge-vertex-contact/README.md#resolved-prefix-167)
holds the split to the oracle incidence, volume, area, centroid, tight
bounds and per-solid probes. The reduction exercises a rigid motion,
the coincidence band, the ordinary clearance and overlap paths, and
analytic STEP with healing off.
