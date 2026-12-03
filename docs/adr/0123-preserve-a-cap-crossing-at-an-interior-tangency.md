# ADR-0123 — Preserve a cap crossing at an interior tangency

- Status: accepted (2026-12-03)
- Extends [ADR-0116](0116-preserve-the-cap-crossing-beside-a-tangent-end.md)
- Measurement follows [ADR-0015](0015-a-fixture-may-declare-the-oracle-wrong.md)

## Context

A boss crosses a planar cap and side, and touches the adjoining end
plane along a ruling. The point where the tangent ruling meets the
cap can lie in the interior of the cylinder chart. The saved cap circle
has four paves. The tangent end trim and the near side trim both
claim the ends of the short arc between them. The generic block test
drops that arc when its midpoint lies in the cap's trim band, leaving
the side ruling and the long cap arc disconnected on the wall.

## Decision

Use the straight planar corner and exact circle certificate from
ADR-0116 with a distinct tangent pave and written seam pave. At the
tangent pave, the contact ruling must end on the straight end trim,
and the short circle must touch it to coordinate rounding. The near
crossing paves the straight side trim, and the short circle's midpoint
must wind inside the cap. The other cap blocks must connect the far
crossing to the written seam and that seam to the tangent pave.
The short circle, placed from the near ruling's written cylinder
pcurve, must meet the long circle at its written interior chart point
to coordinate rounding. A seam at the tangent pave still uses the
three-pave certificate.

The cap has one loop. Any circular trim in that loop must clear the
corner wedge by its own edge tolerance and rounding. The short arc
is monotone along both straight trims. The diagonal of the rectangle
from the corner to the crossing and tangent points bounds the wedge's
reach and certifies its separation from a remote rim.

The short arc carries the same pcurve residual and endpoint floors
as in ADR-0116. When the bound on the cap wedge fits in L4's chart
clearance, fuse uses the short end trim for the wall twin and moves
only the upper end of the near ruling to the corner. The end trim
ends at the tangent pave, where it joins the long circular cap block
on the wall. The separate seam keeps its ordinary section paves.

## Evidence

In the reduced bar with a radius-one boss, the short block runs from
`π` to `3.1422926536469595`, with the written seam at `0/2π`.
The retreat is about `2.45e-7`, giving a rounded mean-width bound
near `8.17e-8`. At chart clearance `8.0e-8` the fuse keeps the
circular twin. At `8.3e-8` the planar end trim supplies the wall
twin, including with the cylinder chart translated by a full period.
Increasing the inward offset from `0.0007` to `0.001` puts the
short block's midpoint outside the end trim's band and keeps the
circular twin at the default chart clearance.

Chunk 280 also shrinks to the same missing block with the first boss
extending past the cap. The first boss leaves a circular trim over
20 units from the second corner. The same second-fuse certificate
applies. Arris has 16 vertices, 25 edges, 11 faces and 11 loops.
Open CASCADE counts the first rim as a separate cap loop and reports
an Euler characteristic of one. Both results have one shell. The
first boss adds its full disk area times its height above the bar to
the preceding closed-form volume. Open CASCADE's STEP writes two
vertices at the first rim contact, leaving an open cap loop on import.

The posed and reduced fuses have 14 vertices, 21 edges, nine faces
and one genus-zero shell. Open CASCADE has 13 vertices and 20 edges
with the same faces and shell. It carries the long cap circle to the
near side crossing and follows the original side–end ruling. The
Arris result keeps the tangent vertex and a separate end trim.

The reduced bar spans `[-2, 2] × [-1, 1] × [-1, 1]`. The cylinder
has radius one, center `(-1, -0.9993)` and height two from `z=0`.
With `d = 0.0007`, its common disk segment has area
`A = π - acos(d) + d sqrt(1 - d²)` and common height one. The
volume is `16 + 2π - A = 20.710988980499025`. For area, subtract
the side chord and twice the common disk segment from the bar area,
then add the exposed cylinder wall and both full disks. The result
is `50.56217110447357`.

For moments of the common disk, use local coordinates `(u, v)` at
the cylinder center. At each `v ∈ [-d, 1]`, integrate powers of
`u` over `[-sqrt(1 - v²), sqrt(1 - v²)]` and use the exact axial
moments over `[0, 1]`. The full disk uses the same bounds in `u`,
with `v ∈ [-1, 1]` and `z ∈ [0, 2]`. Add the box and full
cylinder moments, subtract the common moments, and shift the second
moments to the centroid. The direct Open CASCADE boolean reports the
reduced volume and area low by `4.89e-8` and `2.45e-7`. Arris's
native and STEP results match the closed forms. The contained-chain
and reduced Open CASCADE exports read in Arris, where the rebuilt
long cap circle's pcurve crosses the end trim. At the original
tangency in the reduced cap, the rebuilt pcurve lies approximately
`2.41e-7` outside that trim.

[Posed chain](../../tests/fixtures/boolean/fuse-tangent-boss-second-union/fixture.json) ·
[Reduction](../../tests/fixtures/boolean/fuse-tangent-boss-second-union-reduced/fixture.json) ·
[Imprinted cap](../../tests/fixtures/boolean/fuse-tangent-boss-second-union-imprinted/fixture.json) ·
[Open CASCADE STEP regression](../../tests/fixtures/regression/fuse-tangent-boss-second-union-occt-step/fixture.json)
