# Keyway tangent to a chamfered bore rim

The [Gym reduction] starts with 20 × 20 × 10 stock centred at the origin
and drills a radius-2 through bore along Z. A 0.5 chamfer on the four outer
edges of the top face and on the bore rim leaves a radius-2.5 circle
centred at `(0, 0, 5)`. The through-tool spans `x = ±0.5` and
`0 ≤ y ≤ extent`. At `extent = 2.50`, its far plane touches the circle
at `(0, 2.5, 5)`. At 2.49 it crosses the circle at
`x = ±sqrt(2.5² − 2.49²)`, inside the tool width. At 2.51 and 3.00 it
clears the rim.

The [Python test] selects the five edges from the top face, checks the
stored circle and tool plane, and uses the public cut. Both operands pass
Full. Each result passes Full before and after native read-back with zero
violations and unchecked rows. The exact case traces the retained wall to
the tool's far face and checks that an untouched outer side keeps its
identity. A set cancellation token or a zero budget interrupts that cut
with byte-identical native model state.

| Extent | Arris vertices | Arris edges | Arris faces | Arris loops | Arris shells | Arris genus | Open CASCADE faces | Probes at `z = 4.9` |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 2.49 | 27 | 43 | 18 | 20 | 1 | 1 | 16 | In / In |
| 2.50 | 26 | 41 | 17 | 19 | 1 | 1 | 15 | Out / In |
| 2.51 | 25 | 40 | 17 | 19 | 1 | 1 | 15 | Out / Out |
| 3.00 | 25 | 40 | 17 | 19 | 1 | 1 | 15 | Out / Out |

The probes are `(0, 2.495, 4.9)` and `(0, 2.505, 4.9)` in that order.
The chamfer radius at their height is 2.4, so the far tool plane decides
whether each probe is inside the remaining stock. Open CASCADE's solid
classifier agrees on all eight probes. The six padded bounds agree with
the oracle's stock bounds within `1e-6`.

## Oracle records

[`oracle.json`](oracle.json) is the frozen Gym record for the exact
source. [`oracle-controls.json`](oracle-controls.json) holds the three
controls from Gym commit `abecaa23b8fc61ddcabf0a8d40d081c1c1f07e87`.
Each uses the same program with only the rectangle centre and extent
changed. The respective `.center(0.0, y)` literals are `1.245`,
`1.255` and `1.5`. The `.rect(1.0, extent)` literals are `2.49`,
`2.51` and `3.0`. Run the sources through Gym's
`python tools/oracle_run.py --workers 2 --timeout 60` with CadQuery
2.3.0 and Open CASCADE 7.9.3.0. The Python test reads the volume, area,
centroid and bounds from these records.

[Gym reduction]: https://github.com/arris-labs/arris-gym/tree/abecaa23b8fc61ddcabf0a8d40d081c1c1f07e87/tests/fixtures/regression/cq-keyway-tangent-to-bore-chamfer-rim
[Python test]: ../../../../crates/arris-py/tests/test_tangency.py
