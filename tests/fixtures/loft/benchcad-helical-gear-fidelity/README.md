# BenchCAD helical gear loft fidelity

## Pinned prefix witnesses

The [drawing-order controls](../benchcad-gear-loft-validation.md) preserve
the first loft of each BenchCAD program. The witness runs those original
CadQuery prefixes and checks their program and normalized STEP data hashes
against the pinned reports. The source solid has two plane caps and 196
polynomial B-spline sides in each case.

| Prefix | Starting vertex indices | Winding | Side degrees in `(u, v)` | Middle `v` |
| --- | --- | --- | --- | --- |
| [009003](../benchcad-helical-gear-009003) | `[0, 169]` | forward in both sections | `(1, 1)` | |
| [004294](../benchcad-helical-gear-004294) | `[0, 169, 0]` | forward in all sections | `(1, 2)` | 0.5 |

The witness matches both ends of all 196 cap-to-cap rails to the drawn
vertices in world coordinates using the Open CASCADE face tolerance.
Each rail is the common isoparametric boundary of the two neighboring
sides. The sampled 3D edges agree with these boundaries within
(5.33 × 10⁻¹⁵) length units. Testing every cyclic start in both
windings leaves one correspondence for each section.

For 004294, bisection on the height of each side at both rail boundaries
and at 37% across the side recovers `v = 0.5` on all 196 sides. The
middle rail evaluation matches the drawn vertices within (1.13 × 10⁻¹⁴)
length units, and the interior evaluation matches the corresponding
interior point on the drawn middle edge within (9.57 × 10⁻¹⁵).
For example, the first rail passes through
`(14.141, 0, -3.227)`, `(14.553, -14.21, -2.697)` and
`(14.141, -28.42, -3.227)`.

## Controlled Arris rebuilds

The builder rotates the vertices before calling `Sketch.loft` and uses
the original XZ placements. Each case produces one solid with 198 faces
and zero Full violations or unchecked rows. The comparison also reads the
matched cases' STEP exports with Open CASCADE and compares all rail and
side samples in world coordinates. The [saved comparison](prefix-comparison.json)
includes raw measures, bounds, geometry samples and native body digests.
The maximum separation across the sampled matched surfaces is
3.67 × 10⁻¹⁵ for 009003 and 1.07 × 10⁻¹⁴ for 004294.

| Prefix and control | Volume | Arris area | Relative volume delta vs. frozen | Relative area delta vs. adaptive |
| --- | ---: | ---: | ---: | ---: |
| 009003 drawing-order chord | 6465.843518416672 | 2832.791435749535 | −0.1021205 | +0.0081421 |
| 009003 matched | 7201.237371730000 | 2809.726611384844 | −3.79e-16 | +3.24e-16 |
| 004294 drawing order, chord or explicit 0.5 | 21050.18598681599 | 6977.588690680099 | −0.0884731 | +0.124606 |
| 004294 matched, chord or explicit 0.5 | 23093.323693720005 | 6108.137633371839 | +4.73e-16 | +7.44e-16 |
| 004294 matched, explicit 0.45 | 23093.70331512606 | 6111.246446143427 | +1.64e-5 | +5.09e-4 |

The two 004294 chord sums are equal after rephasing since the first and
last outlines coincide in XZ and the height intervals are equal. The
drawing-order chords also happen to give 0.5. Setting 0.5 explicitly
therefore isolates the correspondence change. The 0.45 control isolates
the parameter change while retaining the recovered correspondence.

## Area integration

| Geometry and area method | 009003 | 004294 |
| --- | ---: | ---: |
| CadQuery prefix, frozen Gym default integration | 2809.727238637701 | 6107.92155572115 |
| Arris STEP, same default Open CASCADE integration | 2809.7272386377003 | 6107.921555721153 |
| CadQuery prefix, adaptive Open CASCADE at `1e-12` | 2809.7266113848427 | 6108.137633371834 |
| Arris STEP, adaptive Open CASCADE at `1e-12` | 2809.7266113848436 | 6108.137633371839 |

The standard and adaptive Open CASCADE calculations use the same
geometry. Their differences reproduce on both kernels' bodies. In the
frozen Gym comparison, rephased Arris differs on area by (2.23 × 10⁻⁷)
and (3.54 × 10⁻⁵) respectively, beyond the (10⁻⁹) limit. The matched
cases satisfy the geometry gate with the adaptive CadQuery areas. The
volume, normalized centroid and six padded bounds still use the frozen
references. The 93-program Gym replay keeps its frozen oracle rows.

## Replay

The CadQuery environment is CPython 3.12.3, CadQuery 2.3.0 and
`cadquery-ocp` 7.9.3.0 with the Gym oracle worker from
`fe5a8446823e3e9d144b012dd5b1fc7a4d59708e`. Its source SHA-256 is
`059b2479f7b46421b448a6ab26d61afa74edc752170298b26d705451d14839e1`.
The Arris interpreter is CPython 3.12.13 with the release wheel from
Arris `4aae6a2319729837f8a6ffb7db47100a2d67ac61`, SHA-256
`37727e1dd2c4710bed8c0150455308f329780783e0123b23d94227ea2ccffeca`.

Run from the Arris checkout with those environments installed. Set the
paths to the two interpreters and the pinned Gym worker as needed.

```sh
capture=target/benchcad-helical-step1
script=tests/fixtures/loft/benchcad-helical-gear-fidelity/prefix_witness.py
oracle_python=../arris-gym/tools/oracle/.venv/bin/python
oracle_worker=../arris-gym/tools/oracle/worker.py
arris_python=target/transverse-bore-step3/gym/.venv/bin/python
"$oracle_python" -E -s "$script" extract "$capture" --oracle-worker "$oracle_worker"
"$arris_python" -E -s "$script" rebuild "$capture"
"$oracle_python" -E -s "$script" compare "$capture" --oracle-worker "$oracle_worker"
```

The capture contains `*-cadquery.step`, `*-oracle.json` with every rail
and side sample, Arris `*.step` and `*.body` files for all seven cases,
the `*-arris.json` checker and measure records, and `comparison.json`.

## Correspondence regression

[ADR-0139](../../../../docs/adr/0139-pair-parallel-polygon-loft-sections-before-interpolation.md)
defines the bounded rule used by [the replay builder](polygon_loft.py).
It finds both pinned correspondences from the placed polygons. The gaps
between the best and second-best mean distances are `0.00576386` for
009003 and `0.00286532` for both pairs in 004294. The model's linear
tolerance is `1e-7`. In 004294 both pole chords have equal length, so the
explicit middle parameter is `0.5`.

[The controls](oracle-controls.json) retain Open CASCADE's measurements
and rail samples. The asymmetric triple separates the pole chord from
height-based and Arris default parameters. Its anchored starts give middle
`v = 0.34297762356626493`, including after remapping later starts, reversing
the middle outline and applying an oblique rigid pose. Moving the first
start changes the repeated pole and gives `v = 0.34351089262133233`. The
square-to-diamond bodies have score gaps of `0`, `3.58e-9` and `1.83e-6`.
The first two produce a typed ambiguity listing the same two pairings.
The third recovers the oracle's pairing. Building the first two with the
oracle's recorded pairings also passes Full. The control bounds use the
tight query, since their intermediate poles extend beyond the surfaces.
The largest difference between corresponding oracle and Arris STEP rail
samples across the controls is `5.41e-15` length units.

The Python regression runs Full on each prefix before and after native
read-back in a diagnostic process. Five fresh workers per prefix then
build and measure the same body after native read-back and Full, with 30
seconds and 512 MiB per worker. The provenance audit checks one loft role
per output body, shell, face, edge and vertex in both models. Geometry
and provenance digests agree across the diagnostic and timed workers.
The geometry gate uses the adaptive areas above and the original volumes,
centroids and padded bounds. Gym's comparator reports both prefixes as
`unclassified` against the frozen areas. Full also passes before and
after native read-back on all control bodies.

| Prefix | Timed workers | Minimum time (s) | Maximum time (s) | Minimum deadline margin (s) |
| --- | ---: | ---: | ---: | ---: |
| 009003 | 5 | 16.63 | 17.94 | 12.06 |
| 004294 | 5 | 22.89 | 23.82 | 6.18 |

Run the correspondence regression from the Arris checkout with the
CadQuery interpreter and Gym oracle worker above. Set `gym_python` to the
interpreter with the Arris release wheel and Gym
`fe5a8446823e3e9d144b012dd5b1fc7a4d59708e` installed. The captured run used
CPython 3.12.13 and the wheel from Arris
`54a6338c3ed0f20f9eb8d1cfd528d7e8ee5c6472`, SHA-256
`873ed468a11286b205d2b02ef430032e8f0a557d9e1d6547005b47a402880591`.

```sh
capture=target/benchcad-helical-step2
dir=tests/fixtures/loft/benchcad-helical-gear-fidelity
script=$dir/prefix_regression.py
"$oracle_python" -E -s "$script" oracle "$capture" --oracle-worker "$oracle_worker"
cmp "$capture/oracle-controls.json" "$dir/oracle-controls.json"
"$gym_python" -E -s "$script" check "$capture"
"$oracle_python" -E -s "$script" compare "$capture"
```

The capture contains the controls' oracle and Arris STEP bodies, Arris
native bodies with provenance, `prefix-full.json`, `prefix-workers.json`,
`control-results.json` and `control-rail-deviations.json` from Open
CASCADE's Arris STEP read-back.
