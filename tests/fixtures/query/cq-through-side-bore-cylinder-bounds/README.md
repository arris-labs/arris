# Transverse bore bounds

The [Gym reduction] of BenchCAD `piston_000251_s20260505` revolves a
rectangle in XY about Y to make a radius-6 blank from Y = 0 to 12. It
then drills a radius-2 bore along Z at Y = 5. The local recipe uses a
cylinder from Z = −8 to 8, so both cutter caps lie clear of the blank.

## Source and oracle

The [source integral] at Gym
`1d577e97620336a122099bce4d01f66d7b4abe82` uses
`part_measures([("+", Rod(1, (0, 0, 0), 6, 0, 12)), ("-", Rod(2, (0, 5, 0), 2, -8, 8))])`.
At fixed X, the removed cross-section has width
2√(4 − X²) in Y and 2√(36 − X²) in Z. Integrating their
product over X in [−2, 2] gives the removed volume. Its centroid is at
Y = 5 by symmetry. The area integral keeps the blank caps, removes the
two patches on the outer cylinder and adds the bore wall between
Z = ±√(36 − 4 cos² θ). The rim equations are
X = 2 cos θ, Y = 5 + 2 sin θ and Z = ±√(36 − X²).
Both caps retain the blank's radial extrema.

| Measure | Source integral | Frozen Gym Open CASCADE |
|---|---:|---:|
| Volume | 1208.4961250948534 | 1208.4972220714121 |
| Area | 799.6028445265863 | 799.6031900787004 |
| Centroid | [0, 6.123022240757512, 0] | [−1.6606345319312384e-6, 6.123021407202014, 1.4540958242550717e-14] |

The Gym reduction's frozen oracle used CadQuery 2.3.0 and OCP 7.9.3.0.
Its program SHA-256 is
`97d77ece0d6b3f6652560831a4f1f2b438e9a07076c5ac0a4d085365c3abbd2c`.
The local [query oracle](expected.json) records Open CASCADE 8.0.1's
bounds on the [recipe](fixture.json).

Select the 56 BenchCAD rows by verdict evidence path
`tests/fixtures/regression/cq-through-side-bore-cylinder-bounds` in the
[frozen fidelity table]. The sorted, newline-terminated list of stems
has SHA-256
`659c21afe286c747be5d322660cfc3a7420cc3b4327b5bb1dded20a2cb58a737`.
The fidelity and [oracle archive] SHA-256 hashes are respectively
`1ecd08b9e7134af41ee5ec0e62b4dbfa22c81867f494f372810de3ccdefc6620`
and `dbe87e0dc897e0d2eaf505a34a26f5503a4f2b1c24a4d5abefff78fc58961a8d`.
All 56 program hashes match between the tables and the source text
from BenchCAD `code_gen` at
`5919f578ab09ec283603a082fab07c7639ab56eb` (CC-BY-4.0).
All 56 frozen oracle statuses are `ok`.

## Stored geometry and bounds before refinement

The reduced solid passes Full with no violations or unchecked rows on
construction and after native read-back. It has four vertices, six
edges, four faces, six loops, one shell and genus one. Every entity
tolerance is 1e-7. The outer wall has a seam and a loop for each bore
rim. The bore wall uses both fitted rims and two uses of its seam. The
rims are degree-five periodic NURBS with 69 controls each. Their edge
ranges cover one turn, with the positive rim's range shifted by about
2.86e-15. All four rim pcurves are degree-five NURBS with 37 controls
each. The stored ranges and boxes agree before and after read-back.

The table rounds measured bounds to nine fractional digits. Padded
corners for the negative rim are the positive rim's reflected in Z.
The direct clipped curve certificate takes three meter steps per rim.
The table reports the minimum successful budget for the public
`Model.tight_bounds` query, including the closure work.

| Entity | Tight min .. max | Baseline padded min .. max | Public steps |
|---|---|---|---:|
| Lower cap circle | (−6, 0, −6) .. (6, 0, 6) | (−6.000000100, −0.000000100, −6.000000100) .. (6.000000100, 0.000000100, 6.000000100) | 2 |
| Upper cap circle | (−6, 12, −6) .. (6, 12, 6) | (−6.000000100, 11.999999900, −6.000000100) .. (6.000000100, 12.000000100, 6.000000100) | 2 |
| Outer seam | (6, 0, 0) .. (6, 12, 0) | (5.999999900, −0.000000100, −0.000000100) .. (6.000000100, 12.000000100, 0.000000100) | 3 |
| Bore seam | (2, 5, −5.656854249) .. (2, 5, 5.656854249) | (1.999999900, 4.999999900, −5.656854349) .. (2.000000100, 5.000000100, 5.656854349) | 3 |
| Positive rim | (−2, 3, 5.656854249) .. (2, 7, 6) | (−2.004825442, 2.995174558, 5.655140697) .. (2.004825442, 7.004825442, 6.001614069) | 5 |
| Negative rim | (−2, 3, −6) .. (2, 7, −5.656854249) | (−2.004825442, 2.995174558, −6.001614069) .. (2.004825442, 7.004825442, −5.655140697) | 5 |
| Lower cap | (−6, 0, −6) .. (6, 0, 6) | (−6.000000200, −0.000000200, −6.000000200) .. (6.000000200, 0.000000200, 6.000000200) | 3 |
| Upper cap | (−6, 12, −6) .. (6, 12, 6) | (−6.000000200, 11.999999800, −6.000000200) .. (6.000000200, 12.000000200, 6.000000200) | 3 |
| Outer wall | (−6, 0, −6) .. (6, 12, 6) | (−6.000000200, −0.000000200, −6.001614169) .. (6.000000200, 12.000000200, 6.001614169) | 16 |
| Bore wall | (−2, 3, −6.000000012) .. (2, 7, 6.000000012) | (−2.004825542, 2.995174458, −6.001614169) .. (2.004825542, 7.004825542, 6.001614169) | 76 |
| Body | (−6, 0, −6.000000012) .. (6, 12, 6.000000012) | (−6.000000200, −0.000000200, −6.001614169) .. (6.000000200, 12.000000200, 6.001614169) | 86 |

## Certified tolerance envelope

The Python reduction tests check both queries before and after native
read-back. Each rim keeps one unit of model tolerance, and each wall
adds its face tolerance to its padded rim and seam boxes. A second
control shifts the cylinder charts by whole turns and uses unequal
vertex, edge and face tolerances. The vertex balls set the positive
X and nearest Z sides of each rim. The bore wall also carries the
larger vertex pad on its positive X side. The Rust binding test
exhausts the work limits to compare the fallback with the original
conservative envelope.

The pinned Gym body worker accepts `piston_000251_s20260505` after
native read-back. The six sides of its padded box are
`[-26.2000002, -0.0000002, -26.200000200342] .. [26.2000002, 90.9700002, 26.200000200342]`.
The maximum oracle bounds delta is 2.00e-7. The Full recheck on its
native body has zero violations and zero unchecked rows. The
body SHA-256 is `98d7f03eff992225ca42cee4a4174017b0d3a3601fff23138e5c9dd2462b6976`.
The frozen oracle still differs on volume by 3.24e-6 relative and on
area by 1.99e-6 relative.

## Release-wheel replay

Arris `4aae6a2319729837f8a6ffb7db47100a2d67ac61` built the candidate
release wheel with `maturin build --release --locked`. The development
baseline used the same build command at
`a6f4ffc4a6c8a1080268106ecb2096f7c1f4ea79`. Both wheels ran with the
Gym runner from `fe5a8446823e3e9d144b012dd5b1fc7a4d59708e` and the
BenchCAD source and Gym oracle pins above.

From the locked Gym runner, replay the 56-row slice with the installed
candidate wheel.

```sh
python -E -s tools/cq_corpus.py --corpus benchcad --slice "$slice" \
  --replay-oracle-rows "$oracle" --out-dir "$out" --work-dir "$chunks" \
  --workers 4 --timeout 30
```

The runner verified all 56 source hashes and replayed the frozen oracle
rows exactly. All 56 workers returned `ok`. A separate sandbox pass with
each wheel retained the returned body for explicit Full after native
read-back. Each pass had zero violations and zero unchecked rows.
The candidate preserved each body's SHA-256, topology, volume, area,
centroid and inertia against the development baseline. The maximum
absolute delta across all six sides and 56 candidate boxes was
`2.0000000234e-7` against the frozen oracle, compared with
`0.011917997703` on the development baseline. The limit was `1e-6`.

The frozen Open CASCADE comparisons below use Gym's relative
volume and area deltas and its bounds-scaled centroid delta. Gym
reported all 56 outcomes as `unclassified`. The volume, area and
centroid deltas exceed Gym's fidelity limits on every row. One row,
`piston_015622_s20260505`, had one additional face.

| Delta against frozen Open CASCADE | Minimum | Maximum |
| --- | ---: | ---: |
| Volume, relative | 1.70348e-6 | 1.72715e-5 |
| Area, relative | 1.16810e-6 | 5.49405e-6 |
| Centroid, bounds-scaled | 1.91692e-7 | 2.09650e-6 |
| Face count | 0 | 1 |

The Gym reduction passed its existing measure limits with
`--runxfail` and passed Full before and after native read-back with
one shell and genus one. Both readings had volume
`1208.4961250894296`, area `799.6028445213069`, and centroid
`[-1.39435e-11, 6.123022240758062, 3.41744e-16]`. The padded body
box was `[-6.0000002, -0.0000002, -6.000000200193]` ..
`[6.0000002, 12.0000002, 6.000000200193]`. The native body SHA-256
was `82dd3f47d367f73d9fb1dee2aac66eb2283f0ae6d2e290958b5405be1492df81`.
The Python query suite passed 48 tests, and the Rust tight bounds suite
passed 14 tests with the oracle cache off.

The [42-row C16 replay](../../blend/benchcad-sprocket-point-contact/README.md#pinned-42-row-replay)
preserved 33 `agree` and nine `unclassified` outcomes. All 42 passed
Full after native read-back with zero violations and zero unchecked
rows, and every row passed the existing acceptance references,
including the independent references for the seven shaft collars, the
I-beam and the sprocket. The accepted non-bounds values and native
body hashes match the immediate development baseline exactly. Two
collars, 001810 and 016133, had smaller padded bounds deltas against
Open CASCADE, from `5.82e-4` and `6.46e-4` to `2.00e-7` each.

The [three Gym lofts](../../loft/gym-explicit-loft-validation.md#tight-bounds-release-wheel-replay)
and [15 BenchCAD gear workers](../../loft/benchcad-gear-loft-validation.md#tight-bounds-release-wheel-replay)
kept their recorded padded extents and native body hashes. Each
control passed Full before and after native read-back. The slowest
gear worker took 26.11 s against the 30 s limit.

| Replay identity | Digest |
| --- | --- |
| Candidate wheel SHA-256 | `37727e1dd2c4710bed8c0150455308f329780783e0123b23d94227ea2ccffeca` |
| Development wheel SHA-256 | `9b5be9b3dcca0babd7eb935c2f99ddd7d11d450331abcc401814556382398209` |
| Piston fidelity table | `be15830d898a6aacafb4e9fd79a16509949e72abebc0a10752589806ab858b3d` |
| Piston replayed oracle table | `17c964bbc0c169ee8ee5f9ba881424f989bcdd70431c11655e829d8e42edd794` |
| Piston candidate native reports SHA-256 | `a2bf9a0db90b468eb0011f1f344a547c33a399bfa2b74338bc3aef488a9148ad` |
| Piston development native reports SHA-256 | `1912490d7ccb289bfa62d6e28b3930fe8d867114662374d0a44ed1d871ae2348` |
| C16 fidelity table | `a62c0699c319ee9be5ef401f4e585dc6f0aa8b74270a1a75344ffd2ecdcc0fec` |
| C16 replayed oracle table | `7b9ffcd9f558301422ffa0feb98c8b54b52e8dbdda4bb767baa240bea7ce646e` |
| C16 native reports SHA-256 | `3552910ea84b961d0a46cca050368e8e8b78f4f5c51ee03de17695148978283c` |
| Gym loft diagnostics SHA-256 | `c643e45d4b093ea353e99361dc9f277280d8abb7abc89f60794cd05332f9a105` |
| Gym loft worker reports SHA-256 | `2ed36677efe98e2203693c5fcabe2728c45f7677bafd673887c2b93b725fb9b9` |
| BenchCAD gear diagnostics SHA-256 | `5a37e81a7fea96a2c65afa63661686724f3fcb4328620c3cc5ae4baa17f235bb` |
| BenchCAD gear worker reports SHA-256 | `6be3060190a78a970de1d1cc2b2300f202f79a51c510422f7f0919cf50fa6e92` |

For each loft digest, the report rows form a compact JSON array with
sorted keys and a trailing newline. Paths use fixture names and the
array omits worker durations and version metadata.

[Gym reduction]: https://github.com/arris-labs/arris-gym/tree/1d577e97620336a122099bce4d01f66d7b4abe82/tests/fixtures/regression/cq-through-side-bore-cylinder-bounds
[source integral]: https://github.com/arris-labs/arris-gym/blob/1d577e97620336a122099bce4d01f66d7b4abe82/tools/cq_closed_forms.py
[frozen fidelity table]: https://github.com/arris-labs/arris-gym/blob/1d577e97620336a122099bce4d01f66d7b4abe82/tests/fixtures/c2/benchcad/fidelity.json.gz
[oracle archive]: https://github.com/arris-labs/arris-gym/blob/1d577e97620336a122099bce4d01f66d7b4abe82/tests/fixtures/c2/benchcad/oracle.jsonl.gz
