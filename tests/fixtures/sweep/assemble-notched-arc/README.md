# Assemble notched arc

The [CAD-Recode reduction][reduction] extrudes a notched circular segment
five units in XY. The circle has centre `(27.5, 17.5)` and radius
`√72.5`. The notch is a trapezoid 15 units high with widths 2 and 3.
The minimal polygon has four chords for the arc. One crosses the sloped
line near `(30.9741, 10.3884)`. Both endpoints of the slope are inside
the disc, with a minimum radial clearance of `0.238220504`. Convexity
keeps the entire slope inside the disc.

The [fresh Open CASCADE 8.0.1 record](expected.json) agrees with the
[consumer oracle][consumer-oracle]. The analytic prism has volume
`339.3646827287006`, area `374.65796470781663`, eight faces and one solid.
The three probes lie in the material, in the notch and on the notch's
upper boundary.

The Arris prism passes Full, round-trips through analytic STEP, agrees
with the oracle and meshes closed at the fixture's chord of `0.001`.
The analytic and all-NURBS oracle STEP reads also pass Full in Arris
and mesh closed at that chord. The coarse first pass of the visualization
mesher reports a crossing on a cap.

## CAD-Recode prefix audit

The baseline used arris-gym `90051d8c7f3f08ebb36f6a6a1c92ac60a042d84e`,
the Arris `301a6247c48e62e74998057acb037fb7f697d8e9` release wheel
(SHA-256 `a10df385f8759fd8af461262fa331a3c6f9ef686f1bdafd2a611552d1d4684cf`),
and CAD-Recode validation revision `17d554bbc50a23de6cf6a742a3e0ed867f000153`.
Every full program hash matches the pinned arris-gym oracle row. Each
program and each prefix returns `OpProfileError` for loop 0 on that wheel.
The first failing kernel call is an extrusion of the assembled profile.

The spans use one-based line numbers and zero-based UTF-8 byte columns
with exclusive ends. For a prefix, keep complete lines before the
indicated span, then write `r = ` followed by the sketch expression in
the **Prefix sketch** span and `.finalize().extrude(D)` with the signed
distance `D` shown. End that new line with LF. The receiver includes the
region that fails. It stops before the later circle in `380` and `751`
and before any outer union. The isolated prefixes extract the argument
of the failing `face` call and use its original workplane and the same
signed distance.

| Stem | First refusing source extrusion | Prefix sketch | Depth | First refusing region | Segments and types | Line endpoint clearances |
|---|---|---|---:|---|---|---:|
| `226` | `3:2–347` | `3:2–323` | -57 | 3, added face | 0 arc, 3 line | 0.608999033, 0.238220504 |
| `252` | `3:2–324` | `3:2–300` | -47 | 2, subtractive face | 1 line, 3 arc | 10.758122342, 0.432167744 |
| `353` | `4:2–210` | `4:2–186` | -50 | 1, assembled | 3 line, 5 arc | 21.638940449, 0.187680983 |
| `380` | `4:2–353` | `4:2–294` | -47 | 1, assembled | 2 line, 11 arc | 0.795191316, 0.798607430 |
| `570` | `3:2–134` | `3:2–110` | -21 | 1, assembled | 1 line, 3 arc | 2.812366936, 1.798344992 |
| `656` | `3:149–561` | `3:149–537` | -23 | 2, added face | 0 arc, 3 line | 1.719966803, 0.211785618 |
| `751` | `3:2–209` | `3:2–157` | -22 | 1, assembled | 1 line, 6 arc | 0.680802473, 5.255407073 |

The last column measures the radius minus the radial distance of each
line endpoint, in source direction. Open CASCADE's trimmed edge–edge
minimum agrees with the smaller of those two values in all seven cases.
The exact pairs are disjoint. For `252` the Arris fold extrudes the
subtractive profile from `x = 71` by `-141` before the cut. Its first
failure occurs before the boolean.

The prefixes all build on CadQuery 2.3.0 / Open CASCADE 7.9.3.0 via
arris-gym's `tools/oracle_run.py` `run_many`. The recorded counts are
of CadQuery's result after cleanup.

| Stem | Full program SHA-256 | Prefix SHA-256 | Oracle solids / faces | Oracle volume |
|---|---|---|---:|---:|
| `226` | `177aeeff06dfb16aa949ed640cacab278bcdd331519a8e18932197c343c0e4f5` | `26f310f69a4862403e823093ff3780082f3f55b3db3cb5755ea96467ff5657de` | 3 / 19 | 42892.387892119565 |
| `252` | `2a131ea1e8290d76cc70faf3b2aa575ff492a2dd0b053641a5ba25c55c9e7543` | `b3394a1d78e122993d89087339d5c40be6aae5b578f14fab4e24efd93885736b` | 1 / 14 | 188737.646626974776 |
| `353` | `d9ae62c5af246ad86cb17d10b3a638aab1478e502b3875b7cc9d16779463a6c7` | `cd4aa2ea970eb564e18512e70dd6713982cc6e0b0e2dcc5deb1ea886fdb99c2b` | 1 / 11 | 185545.881670356757 |
| `380` | `ab67e1a7621aa0ed7dd60e4a40d27629d67f90989dd614f6e1a84242a6c407d1` | `d929994f5866b5a9f6d0a2965c868eeddeb06d6f839f9a73c517e27ac6da4e33` | 1 / 16 | 50963.977131601569 |
| `570` | `b86e3441d97597ed69b2d3ed8a583e35119699deea6ee561fe871699970d4d8e` | `eb3ae349d709a1eb38729640e501f9d206c7c4a88871f6c48aae7ad18fb0bea8` | 1 / 6 | 112548.250212707586 |
| `656` | `c2fe9facb57c8d0187f2d811e96947e452f8d6b9ad6dad60908e9a006698e052` | `bd792cb64f625d3d96661a004da0c4f7b982ede39b72669754a0cc776ac24d74` | 2 / 21 | 30005.325661742929 |
| `751` | `d21fb08c049be67e05ecad9f0effcda2907876a514d22746312f513c96bcdf1e` | `a4f709aad0142844a3eca8cf0931821fecc6d14b259766bfe0b72a2522152ac8` | 1 / 9 | 26089.775738959204 |

| Stem | Isolated sketch | Isolated prefix SHA-256 | Oracle solids / faces | Oracle volume |
|---|---|---|---:|---:|
| `226` | `3:196–322` | `734a1ba9c82f6e02c4e10b1f5340bf4c210424e961609cfe114c23416a0e0f55` | 1 / 8 | 3868.757383107187 |
| `252` | `3:183–290` | `53237f18a64e7f71105c5c692a546e6be718d765f57461e70d0899eb9c304783` | 1 / 6 | 45040.353373025224 |
| `656` | `3:420–536` | `8e17af26a33c7d16a50f70493b0ebec10afc45ce16b8294ce3faf53b6fb96fd6` | 1 / 7 | 869.719840111765 |

### Consecutive line and arc in the candidate replay

The first candidate with the full-disc clearance check reached a further
line–arc candidate in the `570` and `656` prefixes and downstream in
`353` at source span `4:217–348`. For each pair, parameterize the line
with `t = 0` at the shared vertex and `t = 1` at the far end. The arc
passes through the shared vertex and the other circle root is on the
arc's angular interval. The root lies past the finite line in every case.

| Stem | Segments and types | Shared vertex | Far end | Second root `t` | Gap along the line |
|---|---|---|---|---:|---:|
| `570` | 2 line, 3 arc | `(-48, 14)` | `(45, 14)` | `77203/75671` | `1.882834904` |
| `656` | 0 arc, 4 line | `(13, -23)` | `(13, -19)` | `11/10` | `0.4` |
| `353` | 2 arc, 3 line | `(28, 19)` | `(10, 19)` | `793/774` | `0.441860465` |

Adapted from CAD-Recode validation by Danila Rukhovich, Elona Dupont,
Dimitrios Mallis, Kseniya Cherenkova, Anis Kacem and Djamila Aouada.
[CC-BY-NC-4.0](https://creativecommons.org/licenses/by-nc/4.0/).

[reduction]: https://github.com/arris-labs/arris-gym/tree/90051d8c7f3f08ebb36f6a6a1c92ac60a042d84e/tests/fixtures/regression/cq-sketch-assemble-notched-arc
[consumer-oracle]: https://github.com/arris-labs/arris-gym/blob/90051d8c7f3f08ebb36f6a6a1c92ac60a042d84e/tests/fixtures/regression/cq-sketch-assemble-notched-arc/oracle.json

## Notched arc release-wheel replay

The pre-fix seven-row replay on the retainer plate wheel has table digest
`490b190e2ef572ff8756196d73d1bae017b1484832a33a70b5360581467bf782`.
All seven oracle statuses are `ok`.

The reviewed Arris release wheel at `af306aec7d43acdc9b7dc276b6598f4149152996`
(SHA-256 `d8f478bd159d635d696f6472fd9716a641eee730dbaf862bf9fa5af279bfec90`)
replayed arris-gym `90051d8c7f3f08ebb36f6a6a1c92ac60a042d84e`.
The [stem 226 reduction][reduction] passed five of five
Full-checked sandbox runs at its stored tolerance. The seven folded
prefixes and three isolated sketches in the [prefix audit](#cad-recode-prefix-audit)
all agreed with their fresh Open CASCADE records. The full slice had
seven Arris `ok` and seven oracle `ok` rows, with zero checker failures,
internal errors or crashes.

| Stem | Folded prefix | Isolated sketch | Full program against pinned oracle |
|---|---|---|---|
| `226` | Agrees | Agrees | Agrees |
| `252` | Agrees | Agrees | Agrees |
| `353` | Agrees | | Agrees, including the downstream sketch |
| `380` | Agrees | | Checker-clean, `unclassified` at the second union |
| `570` | Agrees | | Agrees |
| `656` | Agrees | Agrees | Agrees |
| `751` | Agrees | | Agrees |

| Replay | Fidelity table digest | Oracle rows digest |
|---|---|---|
| Prefixes | `2982076535c19fac60802c2ca21b2fce74f522a677671e434aaa2892a81e062f` | `bf8a15b8fdd8a280d18d4f8308282985de359af1e7062769c82d59d07800522c` |
| Full programs | `c4d07bf6cb6984d96024de2576ca4f37729a8ad6823384ae0c62e19a30cd6d5e` | `78272ac25ae535744afbd4dfb46d9fc728597f452f14e85498803cc9cdd1885b` |

The pinned `380` row differs in volume, area and centroid. An adaptive
remeasurement of the same Open CASCADE result agrees with Arris at the
existing tolerances. The frozen row retains its `unclassified` verdict.
The [oracle measurement finding](../../../../docs/BACKLOG.md#cad-recode-380-oracle-mass-properties-at-the-second-union) records the discrepancy
and replay.
