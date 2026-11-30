# ADR-0116 — Preserve the cap crossing beside a tangent end

- Status: accepted (2026-11-30)
- Extends: [ADR-0004](0004-booleans-by-general-fuse-over-coedges.md)
- Measurement: [ADR-0015](0015-a-fixture-may-declare-the-oracle-wrong.md)

## Context

A cylindrical boss extends beyond the bar's cap, crosses its side and
touches the adjacent end plane. The cap–cylinder section has a short
circular block from the side crossing to the contact at the cylinder
seam. Both ends pave straight cap trims, and the midpoint lies within the
end trim's boundary band. Discarding the block leaves the side–cylinder
ruling dangling in the wall chart. Retaining it closes the arrangement
but can leave a cap piece that fails L4.

## Decision

Recover the circular block when the section paves connect the
side–cylinder ruling to the written cylinder seam at the end plane's
contact. The cap, side and end are orthogonal planes with straight
adjacent trims. The cap has one loop of straight pcurves. The circle
touches the end trim at the seam to
coordinate rounding, and the short block winds inside the cap. Match
the side crossing and the written seam in the wall chart and retain the
exact block in the pave model. An exterior seam does not supply that
block. The exact arrangement also supplies `common` and `cut`.
After placing both pcurves, measure their image residuals over the short
range at the model's check parameters, including coordinate rounding.
The seam match establishes chart placement. The larger residual and the
two incident face tolerances set the edge's floor and raise both endpoints.
A floor above the model ceiling returns `OpError::Tolerance` for the
face that exceeds it.

For the fuse, use the cap's chart clearance to decide whether to use
the end trim in place of the short circle. Let `d` be the circle's
maximum retreat from the end trim and `w` the distance along that trim
from the seam to the corner. At `x` along the tangent the retreat is at
most `d (x / w)^2`. The cap wedge has area at most `dw/3` and
perimeter at least `2w`, so twice its area divided by its perimeter
is at most `d/3`. Include coordinate rounding in the bound. When the
bound fits in the parametric clearance, the corner replaces only the
upper vertex of the crossing ruling. The short end trim gains a
cylinder pcurve between the original crossing and seam parameters. Its
tolerance covers the maximum normal retreat and the interpolation
residual along the tangent. The ruling keeps its exact cylinder
pcurve and its planar chart changes only over one displacement at the
upper endpoint. Its written direction orders that ray at the corner.
Use the measured incidence floors and the ordinary maximum tolerance,
clockwise walk, shell pairing and checker.

## Evidence

The original block runs from `6.2826853071587525` to `2π`.
Its wedge has area about `2.0833e-11`, perimeter `1.000125e-3` and
twice their ratio about `4.1661e-8`. Its end-trim gap is about
`1.25000008e-7`. At default chart clearance `1e-7`, the fuse keeps
the long circle on the cap and the short straight trim with twin uses
on the end and cylinder. The side and cylinder share the original
crossing ruling up to the cap corner. At `4.0e-8` the same inputs
keep the cap wedge and its circular twin; at `4.2e-8` the end trim
supplies the twin. The outside control moves the seam beyond the side,
where the interior short block no longer exists.
The two interior cases check both placed images and endpoint floors.
A focused test shifts the ruling's cylinder chart after recognition and
checks the measured floor and the named refusal on opposite sides of
the tolerance ceiling.
[Original](../../tests/fixtures/boolean/fuse-tangent-boss-past-bar-cap/fixture.json) ·
[Resolved clearance](../../tests/fixtures/boolean/fuse-tangent-boss-past-bar-cap-clearance/fixture.json) ·
[Outside](../../tests/fixtures/boolean/fuse-tangent-boss-past-bar-cap-outside/fixture.json)

Open CASCADE divides the end plane along the contact ruling and short
bottom rim. Its ten-face result has 14 vertices and 22 edges. Arris
keeps that end as one face, giving 13 vertices, 20 edges and nine faces.
Both have one genus-zero shell. The volume, area, centroid and probes
match the original Open CASCADE record at their original limits.
The direct oracle's `Iyy` and `Izz` fall below the exact values by
`4.89e-8` and `5.20e-8`. The Arris result and Open CASCADE's reading of the Arris STEP recover
the exact moments (ADR-0015).
The lint recognizes this declared inertia discrepancy at the
fixture's tensor tolerance, the same largest-component scale used
by the executable comparison. The ordinary closed-form convention
check stays at `1e-6`.

For a raw moment of degree `(i,j,k)`, integrate the bar and full
cylinder and subtract their intersection. At ordinate `y`, set
`a = sqrt(1 - (y + 0.9995)^2)`. The disk's x-moment is
`((1+a)^(i+1) − (1−a)^(i+1))/(i+1)`. Multiply by `y^j` and
integrate over the disk's full interval for the cylinder and over
`y ≥ −1` for the intersection. The `z^k` moments factor over
`[0,1.5]` and `[0,1]` respectively. Shift the second moments to
the centroid. The area uses the same disk segment and its arc, the
bar side's chord times height, and the exposed cylinder above the cap.
This gives volume `19.14059265363146`, area `47.42177821081106`,
`Iyy = 32.692733402857385` and `Izz = 34.57585410562542`.

The saved common rigid poses from chunks 107, 311 and 592 exercise
both sides of the bar and gaps of approximately `1.00445e-7`,
`2.31478e-7` and `2.20721e-7`. The fuses build at Full after native
read-back, with audited provenance, deterministic bytes and rollback
on budget or caller interruption.

## Alternatives considered

Moving the whole side crossing to the bar corner exceeds the pinned
volume and area comparisons. With the original gap it removes a
strip around `1.25e-7` wide over the full crossing height. The local
endpoint continuation preserves that side region below the corner.
