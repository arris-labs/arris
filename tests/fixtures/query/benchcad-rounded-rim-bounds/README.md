# Bounds of cuts through rounded rims

The two [Gym reductions] are pinned at
`abecaa23b8fc61ddcabf0a8d40d081c1c1f07e87`. The [oracle records](oracle.json)
hold the pinned closed-form measures and frozen Open CASCADE records.
The [Python query fixtures](../../../../crates/arris-py/tests/test_queries.py)
rebuild the cuts with the same placements and check both public queries
before and after native read-back.

## Independent extents

The cam reduction starts with an annulus of outer radius 12 and bore
radius 3.4, spanning Y from −17.28 to 0. Both rims on its Y = 0 cap have a
0.8 fillet. The trimmed cap still reaches X and Z = ±11.2 at Y = 0. The body
keeps the original X and Z = ±12 at the opposite end. The inner fillet's
radial sections grow from 3.4 at Y = −0.8 to 4.2 at Y = 0. Intersecting each
section with the two keyway side planes at X = ±1.55 puts the fillet trim's
positive Z ends at √(3.4² − 1.55²) and √(4.2² − 1.55²). The torus retains the
negative Z axis and the extreme X of each half. The keyway side faces
also extend to the rectangle's Z = 4.33 and the opposite cap. The pinned
volume, area and centroid integrate the annular sections less the part
of the rectangle outside the bore, including the changing radii and
exposed arcs through the fillet.

The spacer ring has outer radius 52.41, bore radius 41.925 and X from 0 to
1.57. The 0.42 rim fillets leave the full outer radius for X from 0.42 to
1.15. The slot on the positive Y side removes the strip |Z| < 1.25 up to
X = 1.285. The slot edges at Z = ±1.25 and the ends of the two circular
rims reach Y = √(52.41² − 1.25²) = 52.39509137314296. The filleted
surfaces retain Y = −52.41 and Z = ±52.41 at the outer cylinder joins.
The highest point on the slot floor's outer lip, at Z = 0, reaches only
Y = 51.99 + √(0.42² − (1.285 − 1.15)²) = 52.38771220750688. Above the
floor the outer radius recedes further. The [pinned section integral]
computes volume, area and centroid by integrating the surviving radial
columns and the slot's arc, two side walls and floor.

Let `p = √(3.4² − 1.55²)`, `q = √(4.2² − 1.55²)`, and
`s = √(52.41² − 1.25²)`. The query tests use these corners for the
stored entities identified by their supports and shared edges.

| Entity role | Exact minimum | Exact maximum |
| --- | --- | --- |
| Cam retained cap | (−11.2, 0, −11.2) | (11.2, 0, 11.2) |
| Cam keyway wall at X = ±1.55 | (±1.55, −17.28, p) | (±1.55, 0, 4.33) |
| Cam inner fillet on negative X | (−4.2, −0.8, −4.2) | (0, 0, q) |
| Cam inner fillet on positive X | (0, −0.8, −4.2) | (4.2, 0, q) |
| Cam keyway rim at X = ±1.55 | (±1.55, −0.8, p) | (±1.55, 0, q) |
| Ring outer cylinder | (0.42, −52.41, −52.41) | (1.15, s, 52.41) |
| Ring near outer fillet | (0, −52.41, −52.41) | (0.42, s, 52.41) |
| Ring far outer fillet | (1.15, −52.41, −52.41) | (1.57, s, 52.41) |
| Ring circular rim at X = a, a ∈ {0.42, 1.15} | (a, −52.41, −52.41) | (a, s, 52.41) |
| Ring full-radius slot edge at Z = ±1.25 | (0.42, s, ±1.25) | (1.15, s, ±1.25) |

## Baseline geometry and bounds

Arris `d6157cc26c67eded3cc95db36001b18510b62d05` was built with
`maturin build --release --locked`. The wheel SHA-256 was
`72bbea7f2faa3c9db3a0aada49f47af553f540afb719bc04838107852bb93924`.
Both reduced bodies have one shell and genus one and pass Full with
zero violations and unchecked rows before and after native read-back.
Every stored vertex, edge and face has tolerance `1e-7`. The measured
boxes and the smallest successful public tight-query budgets are the
same before and after read-back. The tables round Y to nine decimals.

| Cam reduction entity | Native index | Tight Y range | Padded Y range | Tight steps |
| --- | ---: | --- | --- | ---: |
| Retained cap | f2 | [0, 0] | [−0.000000200, 0.000000200] | 13 |
| Negative keyway wall | f8 | [−17.28, 0] | [−17.280000200, 0.000462882] | 11 |
| Negative inner fillet | f7 | [−0.8, 0] | [−1.172762969, 0.000462882] | 673 |
| Negative keyway rim | e23 | [−0.8, 0] | [−0.800000100, 0.000000100] | 3 |
| Positive keyway wall | f10 | [−17.28, 0] | [−17.280000200, 0.000000200] | 11 |
| Positive inner fillet | f6 | [−0.8, 0] | [−0.800000200, 0.000000200] | 665 |
| Positive keyway rim | e24 | [−0.8, 0] | [−0.800000100, 0.000000100] | 3 |
| Body | b0 | [−17.28, 0] | [−17.280000200, 0.000462882] | 1366 |

The cam's negative side plane and inner fillet set the loose upper Y.
They share a ranged quintic NURBS edge with 55 controls. Its planar
pcurve has 55 controls and its torus pcurve has 13. The remaining
pcurves of both faces are lines, and the lines on the torus are
isoparametric. The ranged 3D edge already stays within its tolerance
pad. The conservative boxes include the surfaces over the parameter
rectangles around their trim polygons, including their chord deviations.
The public tight query certifies the lifted pcurves directly and accounts
for the torus extrema within the trim.

| Spacer ring entity | Native index | Tight Y range | Padded Y range | Tight steps |
| --- | ---: | --- | --- | ---: |
| Outer cylinder | f2 | [−52.41, 52.395091373] | [−52.410000200, 52.395091573] | 9 |
| Near outer fillet | f5 | [−52.41, 52.395091374] | [−52.410000200, 52.395091574] | 65 |
| Far outer fillet | f7 | [−52.41, 52.395091374] | [−52.410000200, 52.410000100] | 35 |
| Circular outer rims | e4, e5 | [−52.41, 52.395091373] | [−52.410000100, 52.395091473] | 3 each |
| Full-radius slot edges | e14, e15 | [52.395091373, 52.395091373] | [52.395091273, 52.395091473] | 3 each |
| Body | b0 | [−52.41, 52.395091374] | [−52.410000200, 52.410000100] | 224 |

The far outer fillet alone sets the ring's loose upper Y. It has two
quintic pcurves with nine controls each and six isoparametric lines,
including the two uses of the seam. The conservative box reaches the
support's +Y extremum at the full-radius join. The tight query can
exclude that point by the trim while keeping the retained extrema.

| Reduction | Full topology V/E/F/L/S | Volume | Area | Centroid |
| --- | --- | ---: | ---: | --- |
| Cam | 16/25/11/13/1 | 7120.544246724333 | 2508.2419332325935 | [1.2434497875801753e-14, -8.655268681527913, -0.0298394770662255] |
| Spacer ring | 20/30/11/12/1 | 4800.181744016307 | 6952.748328475217 | [0.785973270800172, -0.32906755648961195, -2.5656070981320074e-15] |

## Certified tolerance envelope

The release-mode candidate wheel passed both locked Gym reductions
with `--runxfail`. Its padded body corners are the same before and
after native read-back. The table gives the upper Y that limited each
baseline box and the largest of the six absolute differences from the
closed-form body corners.

| Reduction | Padded upper Y | Maximum side difference |
| --- | ---: | ---: |
| Cam | 0.000000200 | 2.00 × 10⁻⁷ |
| Spacer ring | 52.39509157419024 | 2.01 × 10⁻⁷ |

The cam's negative keyway wall and both inner fillets reach the cap at
Y = 0 and receive two units of tolerance in their padded boxes. The
spacer ring's far torus excludes the support's positive Y stationary
point. Its padded maximum differs from that of the two padded circular
rims after the face allowance by about 1.05 × 10⁻⁹. The lifted trim
certificate accounts for this difference. The full-radius slot edges
still receive one unit of tolerance each.

The returned native body SHA-256 values match the baseline for both
reductions. Their topology, volume, area, centroid and inertia also
match the baseline, and their Full checks report zero violations and
unchecked rows before and after read-back. The candidate wheel SHA-256
was `aa6f5019eafdf45838af58ebdc5a29a9f42fd399ec7db61cb4dd30a61d7702c5`.

## Full BenchCAD development baseline

The locked Gym replay selected `cam_001007_s20260505` and
`spacer_ring_002522_s20260505` at BenchCAD `code_gen`
`5919f578ab09ec283603a082fab07c7639ab56eb` (CC-BY-4.0). Both source
SHA-256 values match the [frozen BenchCAD oracle rows]. The replay
returned two `ok` builds and two `unclassified` verdicts. The
[baseline report](baseline.json) records the returned native body
digests, padded boxes, full topology, integral measures, inertia and
frozen-oracle deltas. Both programs passed Full with zero violations
and unchecked rows before and after native read-back. The full cam's
negative keyway wall took 13 tight-query steps and its negative inner
fillet took 673. The spacer ring's source text matches its reduction,
and its far outer fillet took 35 steps.

The fidelity table digest from the replay is
`1dd7a4ad7ee12035caef1790f759b748df627e90ef72e78d5186e99f14972924`.
The oracle table digest is
`60377cffaccf46cae14fd48769620a0045fc4a7b0a0ee7eba7f758c959d325ab`.

[Gym reductions]: https://github.com/arris-labs/arris-gym/tree/abecaa23b8fc61ddcabf0a8d40d081c1c1f07e87/tests/fixtures/regression
[pinned section integral]: https://github.com/arris-labs/arris-gym/blob/abecaa23b8fc61ddcabf0a8d40d081c1c1f07e87/tools/cq_closed_forms.py
[frozen BenchCAD oracle rows]: https://github.com/arris-labs/arris-gym/blob/abecaa23b8fc61ddcabf0a8d40d081c1c1f07e87/tests/fixtures/c2/benchcad/oracle.jsonl.gz
