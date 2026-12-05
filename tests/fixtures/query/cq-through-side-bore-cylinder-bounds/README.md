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

[Gym reduction]: https://github.com/arris-labs/arris-gym/tree/1d577e97620336a122099bce4d01f66d7b4abe82/tests/fixtures/regression/cq-through-side-bore-cylinder-bounds
[source integral]: https://github.com/arris-labs/arris-gym/blob/1d577e97620336a122099bce4d01f66d7b4abe82/tools/cq_closed_forms.py
[frozen fidelity table]: https://github.com/arris-labs/arris-gym/blob/1d577e97620336a122099bce4d01f66d7b4abe82/tests/fixtures/c2/benchcad/fidelity.json.gz
[oracle archive]: https://github.com/arris-labs/arris-gym/blob/1d577e97620336a122099bce4d01f66d7b4abe82/tests/fixtures/c2/benchcad/oracle.jsonl.gz
