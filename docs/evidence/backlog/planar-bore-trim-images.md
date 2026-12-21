# Planar bore trim reproductions

## Problem

The arris-gym reconstruction grader needs to prove that a planar cap's
circular opening and the incident inward cylindrical wall share the same
world trim image. The full checker and shared incidence establish validity
within model precision. An exact boundary grade needs exact evidence.

## Reproducer on arris 0.14.0

```python
from arris.build import Solid

plate = Solid.box((-10, -10, -1), (10, 10, 1))
bore = Solid.cylinder((4.001, 0, -2), (0, 0, 1), 1, 4)
result = plate.cut(bore)
```

The fresh body readback passes `check(body, "full")` with no unchecked
rows. In `Model.write_body_json` version 1, follow the planar cap coedges
with circular pcurves to their shared rim edges. Both cap frames have
origin x = −10 mm and X along world +X. Each circular pcurve's center
has local x = `14.001000000000001` mm. Adding the two stored binary64
values as exact rationals gives `0x1.0010624dd2f1cp+2` mm. Each 3D rim and
the cylindrical support have center x = `0x1.0010624dd2f1bp+2` mm.
Both trims have radius 1 mm and the two rims are at z = ±1 mm. The same
discrepancy occurs in the two-bore and split-bore acceptance parts.

The arris-gym
[regression fixture](../../../../arris-gym/tests/fixtures/regression/arris-bore-cap-trim-center/)
captures the expected exact equality and the current undecided grade.
[ADR-0061](../../../../arris-gym/docs/adr/0061-grade-proven-reconstruction-boundary-agreement.md#plate-proof-deferred)
defers the family on this wheel.

## Earlier main replay

At `cf45d0c9`, moving the tool to `nextafter(4.001, +∞)` moves both
3D rims by one binary64 step while leaving both local cap centers
unchanged. The [shared comparison](../../ideas/exact-world-space-trim-evidence.md#evidence)
uses this pair to distinguish a rounded chart from a changed bore.

## Pinned plan-entry replay

The archive of the four Gym programs at
`2f0626a56a733decac4deaec9da37a16ab02f434` matched SHA-256
`b9dc5b53616288d2ae827c97958ad5fe1219431f129dcb5a8ce798535a1900f0`.
The release-mode extension from `7eb9d8bf59d8e01d6ec134f8e0aeccaffa27cb2c`
has the same Rust and Python sources as `581322cd` for this replay.
All four programs, the adjacent single cut, and a two-bore cut with the
right tool given first passed Full with no unchecked rows live and after
native read-back. The existing query returned `boundary` for every body
in both phases.

From the Arris checkout, extract the plates archive using the plan's
acceptance instructions. Use the Python environment with the baseline
wheel installed and pass the absolute fixture directory to the
[replay script](../planar-bore-trim-images/replay.py).

```sh
timeout 30 python docs/evidence/planar-bore-trim-images/replay.py "$D/tests/fixtures"
```

### Forward projection

`arris_geom::pcurve::plane::in_plane_curve` projects the stored spatial
curve without reparameterizing it. For these signed cardinal frames,
compute each local origin coordinate by subtracting the plane origin from
the corresponding world coordinate in binary64, then applying the
plane axis sign. Check the in-plane direction the same way, using a
signed coordinate selection with no subtraction. Compare radius directly.
The circle's local frame uses the projected spatial X axis and the sign
of the dot product between the spatial circle and plane Z axes. This
gives X = +U on both witness caps and Y = −V on the lower cap and +V on
the upper cap. Flipping the cap chart flips the local handedness while
retaining the spatial edge range. These checks matched all 24 exterior
line pcurves per body and all 2, 4, or 6 cap circle pcurves, respectively,
live and imported.

Native JSON import preserved a deliberate next-float change from
`0x1.c0083126e978ep+3` to `0x1.c0083126e978fp+3` in one right cap's
local center. Full still passed with no unchecked rows. The forward
projection rejects this change when recomputed from that cap's spatial rim.

Both split wall halves store the same spatial circle axes. The first
covers `[0, π]` with wall pcurve U origin zero and the second covers
`[π, 2π]` with wall pcurve U origin `−2π`. In their wall charts both
have ring heights 1 and 3 measured from z = −2. The two shared generators
have spatial range `[1, 3]` with local U values `0, π` on the first half
and `0, −π` on the second half. The unsplit wall has range `[0, 2π]` for
its rings and repeats one generator at `0` and `2π`. Decode the angular
chart as in ADR-0152. Pair opposing effective edge directions after
applying the reversed wall face occurrence. Keep complementary arcs
distinguished by their starting ray and directed half-turn.

### Occurrence and endpoint checks

Every spatial edge has two uses with opposing signs after composing the
body, shell, face and coedge orientations. Both phases give 15 paired
edges for each single bore, 18 for each unsplit two-bore plate and 21 for
the split plate. The exterior line ranges are `[0, 20]` for the eight
horizontal edges and `[0, 2]` for the four vertical edges. The generators
use `[1, 3]`. Exact rational evaluation of line endpoints, and cardinal
evaluation of the circle endpoints at `0`, `π` and `2π`, agrees with the
stored vertices. This check can use the native JSON edge's `geometry.Curve`
range and resolve both `start` and `end` into the vertex arena.

### Shared contract gap

All six bodies have planar exterior faces at x and y = ±10 whose
outward normals are ±X and ±Y. The shared `TrimRegionKind::Planar`
and Python `TrimPlanar` fields encode a horizontal plane with
`normal_z` equal to ±1. Complete evidence for the plates requires a
public representation for those vertical planar face occurrences.
