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
stored circle and tool plane, and measures the distance from the tangent
point to the trimmed rim edge before calling the public cut. Both
operands pass Full. Each result passes Full before and after native
read-back with zero violations and unchecked rows. The exact case
traces the retained wall to the tool's far face and checks that an
untouched outer side keeps its identity. A set cancellation token or a
zero budget interrupts that cut with byte-identical native model state.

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

## Release-wheel replay

Arris `257bea94f7065689b75c356af7e410b71e8e1bd3` built
`arris-0.14.0.dev0-cp310-abi3-manylinux_2_34_x86_64.whl` with
`maturin build --release --locked` using maturin 1.15.0 and Rust 1.99.0.
The wheel SHA-256 is
`ad3bb0fdefd5bd027b816073815dd1497595ed8103b3bad99f512e956c796da9`.
The locked Gym environment at
`abecaa23b8fc61ddcabf0a8d40d081c1c1f07e87` used Python 3.12.13.
The pinned regression passed, including its repeated worker runs.
A separate sandbox run of the exact source preserved the frozen program
SHA-256 without the test's per-run comments.

The locked oracle runner used Python 3.12.3, CadQuery 2.3.0 and Open
CASCADE 7.9.3.0. All three live control rows reproduced the pinned
program and STEP digests, volume, area, centroid, bounds and face counts.
The exact run uses the frozen oracle record.

The [candidate report](candidate.json) records the source and body
SHA-256 values, both Full checks, the padded bounds, the integral
measures and the signed deltas from the oracle and the direct cut test.
The four sandbox results match the table's topology and probes.
Each passes Full after native read-back with zero violations and zero
unchecked rows. The in-process Gym builds have the same Full reports
and measures as the read-back bodies. Three in-process body digests
differ from the respective sandbox digests. Reading both forms and
writing body JSON gives identical text for each extent.

| Extent | Absolute relative volume delta | Absolute relative area delta | Largest absolute centroid delta | Largest absolute padded-side delta |
| ---: | ---: | ---: | ---: | ---: |
| 2.49 | `9.43e-16` | `3.65e-15` | `5.77e-15` | `2.00e-7` |
| 2.50 | `2.24e-15` | `1.01e-14` | `1.12e-14` | `2.00e-7` |
| 2.51 | `2.24e-15` | `1.01e-14` | `1.05e-14` | `2.00e-7` |
| 3.00 | `2.48e-15` | `1.01e-14` | `1.11e-14` | `2.00e-7` |

The direct Python tangency slice passed all 27 tests. Its four keyway
builds have the same topology, volume, area and padded bounds as the
sandbox results. Their largest absolute centroid difference is
`3.82e-17`.

## C16 continuity

The same wheel ran the [42-row C16 slice] with locked Gym
`fe5a8446823e3e9d144b012dd5b1fc7a4d59708e` on Python 3.12.13 and
BenchCAD `5919f578ab09ec283603a082fab07c7639ab56eb`. Every build
returned `ok`, keeping 33 `agree` and nine `unclassified` verdicts.
All 42 passed Full after native read-back with zero violations and
zero unchecked rows. The native report matches the prior rounded-rim
replay byte for byte, including the independent acceptance checks for
the shaft collars, I-beam and sprocket.

| Replay identity | SHA-256 |
| --- | --- |
| Slice | `05ef942843acdc1a147d6266d0ebaad05089fc4cd94f53da007268bed9745c5c` |
| Frozen oracle archive | `dbe87e0dc897e0d2eaf505a34a26f5503a4f2b1c24a4d5abefff78fc58961a8d` |
| Frozen fidelity archive | `1ecd08b9e7134af41ee5ec0e62b4dbfa22c81867f494f372810de3ccdefc6620` |
| Replayed oracle table | `7b9ffcd9f558301422ffa0feb98c8b54b52e8dbdda4bb767baa240bea7ce646e` |
| Candidate fidelity table | `a62c0699c319ee9be5ef401f4e585dc6f0aa8b74270a1a75344ffd2ecdcc0fec` |
| Full native report | `3552910ea84b961d0a46cca050368e8e8b78f4f5c51ee03de17695148978283c` |

The retirement replay rebuilt the locked release wheel from Arris
`602e0e07cbb985111b744af2867ea992238950db`, with SHA-256
`d1bf00c1e3a7896e17ac1f12da5903508c18cbe55949a02ba35301b19eff1663`.
Its four-case candidate report and 42-case C16 native report match the
original replay byte for byte.

[Gym reduction]: https://github.com/arris-labs/arris-gym/tree/abecaa23b8fc61ddcabf0a8d40d081c1c1f07e87/tests/fixtures/regression/cq-keyway-tangent-to-bore-chamfer-rim
[Python test]: ../../../../crates/arris-py/tests/test_tangency.py
[42-row C16 slice]: ../../blend/benchcad-sprocket-point-contact/README.md#pinned-42-row-replay
