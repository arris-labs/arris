# Inward shell below a chamfered opening

Measure depth (d) from the opening at (z=3). A horizontal section of the
stock or cavity has sides (a-2max(q-d,0)) and (b-2max(q-d,0)).
The stock uses ((a,b,q)=(10,8,3.9)) over depths 0 to 6. The one-unit
inward offset uses ((8,6,2.9+sqrt{2})) over depths (sqrt{2}-0.1)
to 5. The cavity closes at its upper ridge, 2 units long and wholly
below the opening. The reference recipe cuts the polyhedron with that ridge,
four corners at the chamfer break, and four at the floor from the stock.

The volume subtracts the cavity's section-area integral from the stock's.
Weighting both integrals by (3-d) gives the first moment in (z).
The boundary area adds the stock and cavity cap areas and integrates the
section perimeters with a factor of (sqrt{2}) in the chamfer and 1
along the vertical walls. The cavity's ridge has zero area. These measures
agree with the reference STEP and the [pinned Gym fixture](https://github.com/arris-labs/arris-gym/tree/e9ce4dfe73aad5340cfc3040398122243e4f1750/tests/fixtures/regression/shell-vanishing-rim).

The regression baseline is `OffsetReason::Vanishes` on `+e17` after the
stock and its single selected opening pass their checks. The ordinary
thick-solid oracle returns the stock at thickness 1 and builds the
open mouth at thickness 0.05 in `shell/chamfer-rim-open`.

The Arris result has 22 vertices, 37 edges, 19 faces, 19 loops and two
shells in one solid of genus zero. The selected cap keeps its original
face id. Native body read-back preserves the cap and void provenance and
passes Full in the original pose and in two rotated and translated poses.

The `0.14.0.dev0` wheel built at Arris revision
`26d436db76168ee5fac9581c3d9de044d4326194` passed all five executions
of this pinned Gym program with `--runxfail`. The raw Python `Model.shell`
test checks the retained cap and the generation of the void shell and
its faces. Native body read-back preserves the measured solid and passes
Full with zero unchecked rows. The [fused-box replay](../fused-box/README.md#candidate-replay)
records the checks shared across both fixtures.

A downstream cut on the native-reloaded body uses a box from
(−0.25, −0.05, 1) to (0.25, 0.05, 4), opening the cap into the void.
The cut removes (0.05 × (√2 − 0.075)) cubic units. The measured
volume is 198.32729031579, with one shell of genus zero and zero Full
violations or unchecked rows.
