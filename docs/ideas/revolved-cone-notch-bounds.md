# Idea: Bounds of a revolved cone after rim notches

- Status: Open
- Raised: 2026-11-25
- Source: arris-gym, plans/bump-arris-0-12 step 5

## Problem

On the arris 0.12.0 wheel, two through notches remove the X extrema of
a frustum's upper rim, yet its reported bounds still reach the uncut
radius. The reduced program, independent measures and CadQuery report
are in `tests/fixtures/regression/cq-revolved-cone-notches-bounds/` in arris-gym.

The frustum about Y has radius 6 at Y = 0 and 10 at Y = 2. Cut two
radius-2 cylinders centred at X = ±10. At Y = 2 the two circles
intersect at X = ±9.8. The result reports X ≈ ±10.000000115.
The closed form gives volume 405.4881635120 and area 633.9220564552.
The wheel agrees with both within the fixture's tolerances.

The same bounds defect occurs on 40 BenchCAD bellows. The two-rim
circle-intersection calculation verifies each row in
`tests/fixtures/c2/benchcad/measure-replay.md` in arris-gym.

## Reproduce

From the arris-gym checkout, run
`uv run --locked pytest --runxfail tests/test_regression.py -k cq-revolved-cone-notches-bounds`.
The regression requires X = ±9.8 under the fixture comparison and
checks the other measures against the same construction.
