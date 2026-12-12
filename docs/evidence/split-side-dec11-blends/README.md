# Dec 11 split-side blend replay

The Dec 11 [Nightly JUnit](https://github.com/arris-labs/arris/actions/runs/48844036096/artifacts/16570617162)
pins the three positive-side draws at `af8a24ec`. The direct tests keep the
printed quaternions, tool construction and order, split chart and first
positive cap coedge. They also keep the preceding cut and fuse, and for
the chamfer the preceding fillet, so the historical entity IDs reproduce.
The independent recipes use the resulting cap chart and a point on the
same rim. No half or contact was simplified.

Both split halves pass Full live and after native read-back on the
historical and current replays. The three property chunks pass at the
start revision `983fbe84`. The exact calls at size `0.05` give the
following outcomes.

| Draw | Archived revision `af8a24ec` | Start revision `983fbe84` | Admitted control |
| --- | --- | --- | --- |
| [Fillet 3/72][fillet] | L5 on wall `f73` and cap `f76`. S5 on bore `f29` and stripe `f78`. | `BlendTooLarge(e46, f27)`. Model bytes unchanged. | Radii `0.025` and `0.0409`, Full live and after native read-back. |
| [Chamfer 0/96][chamfer] | E8 on `e114`, L5 on bore wall `f68` and S5 on `f68/f70`. | `BlendTooLarge(e47, f32)`. Model bytes unchanged. | Distances `0.022` and `0.0228`, Full live and after native read-back. |
| [Fillet 2/12][seam] | S5? on NURBS stripes `f66/f67`. | Full live and after native read-back. | Radius `0.05` itself passes. |

The historical chamfer retains `e114` on
`[5.639603906040283, 6.8965907385672]` at tolerance `1e-7`. All 22 E8
pairs are strictly inside this range. Evaluating the first reported pair
on the stored 3D curve gives a gap of `3.65936e-8` and a midpoint excursion
of `0.0160232` from the nearer hit. Across the other 21 pairs the largest
gap is `9.74498e-8` and the smallest midpoint excursion is
`1.84914e-7`. Bore `f68` and stripe `f70` share `e114`.
The original bore radius and tilt give an angular reversal at
`R / tan(tilt) = 0.02290631297138`. The [chamfer witnesses](#chamfer-096-witnesses)
give the meridian roots, the wall's loop crossing and the stripe's
separate intersection with the bore. The [witness replay](witnesses.rs)
evaluates the stored edge at the reported parameters.
[Output](historical-witnesses.txt)

The two fillet stripes in 2/12 share seam `e118`, with opposite coedge
orientations. The old section returns `DegenerateSection` with
`CrowdedSingularity`. Historical native read-back admits the result with
S5? on `f5/f6`. The live and read-back reports on the start revision
have zero violations and zero unchecked rows. The historical and current
models, native body files, dumps and provenance compare byte for byte.
The result-body SHA-256 is
`6040b6d8769959d35b504f507933f2234e281edaf592884369988a3bbabdcea6`.
The [2/12 witnesses](#fillet-212-witnesses) bound the meeting to the
retained arc and isolate the effect of the domain-constrained descent.

## Oracle results

The three recipes each carry an Open CASCADE
`expected.json` and an `occt.json` with exact BRepCheck, counts, probes,
centroid, in-memory changes and local residuals. The nominal 3/72 and
0/96 measurements describe rejected shapes. The 2/12 measures below
use the original world-axis recipe for Open CASCADE and NX, which each
store one stripe with six faces and 18 edges overall. The exact Arris
call stores two stripes with seven faces and 20 edges. The
[promoted fixture][seam] preserves the bore chart in the corpus recipe
and supplies a fresh native record. All admitted Arris results pass
the provenance audit.

| Draw and size | Arris Δ volume, Δ area | Open CASCADE Δ volume, Δ area | NX Δ volume, Δ area |
| --- | --- | --- | --- |
| 3/72, `0.025` | `−0.003464223302`, `−0.281685558836` | `−0.003812657519`, `−0.282025376796` | `−0.003464225058`, `−0.281685538728` |
| 0/96, `0.022` | `−0.000679888945`, `−0.007652912396` | `−0.000679932581`, `−0.007652855113` | `−0.001095607311`, `−0.010442945117` |
| 2/12, `0.05` | `−0.019738483997`, `−0.783637482138` | `−0.019737595523`, `−0.783635159733` | `−0.019738509173`, `−0.783637518708` |

NX v2506 build 9120 measures its native bodies at accuracy 1 before
export, with the input scaled by 100. Its chamfer uses symmetric offsets.
The NX exports at `0.022` and `0.05` miss the equal chord by up to
`0.019868` and `0.045166`, respectively, in 200 normal sections.
Open CASCADE accepts the control with chord errors up to `5.994e-6`.
Its nominal chamfer fails exact BRepCheck and the wall chord error
reaches `0.018626`.

The native fillet sampler requires one face bordering every stripe. It
finds four such faces for the 3/72 control and three for nominal 2/12.
The measurement-only reruns preserve the in-memory changes. The fitted
NX exports give sampled maximum ball residuals `2.893e-6` and
`6.725e-5`, respectively. The Open CASCADE in-memory fits give
`2.477e-6` and `7.456e-6`. The export samples include fitting error from
STEP transfer. The raw NX records preserve the failed sampling attempts
as well as the completed measurements.

[fillet]: ../../../tests/fixtures/blend/split-side-dec11-fillet-3-72
[chamfer]: ../../../tests/fixtures/blend/split-side-dec11-chamfer-0-96
[seam]: ../../../tests/fixtures/blend/split-side-dec11-fillet-2-12

## Reproduce the exact reports

Run in Bash from the repository root. Check the five pinned inputs
against the [input hashes](inputs.sha256)
with `sha256sum --check --strict`. Define `replay_dec11` in the same
Bash session before running any of the property replays below.

```sh
replay_dec11() {
  ARRIS_PROPTEST_SEED=8cf7e84e772af381bbdb0fbfa849bc4a11aa576b02ba494abe2a71c4cfafad12 \
  ARRIS_PROPTEST_CASES=5000 ARRIS_PROPTEST_CHUNK="$2" \
  cargo nextest run -p arris-ops --test split_prop \
    -E "test(=a_side_is_an_operand_of_every_operation::shard_$1)"
}
replay_dec11 3 72
replay_dec11 0 96
replay_dec11 2 12
```

The three historical tests fail their desired Full assertions.
At step 1 (`651e22d5`), including both ignored nominal tests gives two
expected failures and three passing controls and replays. The 3/72 and
0/96 nominal refusals, their limit controls and the 2/12 seam
assertions now pass as direct tests.

```sh
capture="$PWD/target/split-side-dec11-blends-step1"
testfile=crates/arris-ops/tests/split_prop.rs
evidence=docs/evidence/split-side-dec11-blends

ARRIS_SPLIT_DEC11_CAPTURE="$capture/current" \
  cargo nextest run -p arris-ops --test split_prop \
  -E 'test(/split_side_dec11_/)' --run-ignored all --no-fail-fast

git worktree add --detach "$capture/historical-tree" af8a24ec0ad475fdce94872a9ffc5d90c9468fbb
git show "651e22d5:$testfile" \
  | sed -n '/^\/\/\/ Dec 11 Nightly JUnit minimum/,$p' >> "$capture/historical-tree/$testfile"
ARRIS_SPLIT_DEC11_CAPTURE="$capture/historical" \
  tools/replay-in-worktree.sh "$capture/historical-tree" \
  cargo nextest run -p arris-ops --test split_prop \
  -E 'test(/split_side_dec11_/) - test(/_control$/)' --run-ignored all --no-fail-fast

cat "$evidence/witnesses.rs" >> "$capture/historical-tree/$testfile"
ARRIS_SPLIT_DEC11_CAPTURE="$capture" \
  tools/replay-in-worktree.sh "$capture/historical-tree" \
  cargo test -p arris-ops --test split_prop dec11_inspect_witnesses -- --nocapture \
  | awk '/^e114 range /,/^trace /' | diff -u "$evidence/historical-witnesses.txt" -

python3 "$evidence/capture_arris.py" "$capture" tests/fixtures
```

The optional capture retains full-precision arenas as `model.arris`,
single bodies as `positive.arris`, `negative.arris` and `result.arris`
where the operation builds, plus dumps, STEP files, checker reports and
provenance. The original entity IDs are present in `model.arris`.
Load it with `arris_io::native::from_bytes` before probing the historical
bodies that fail the checked native body import.

## Reproduce the oracle records

The [3/72 fixture][fillet], [0/96 fixture][chamfer] and [2/12 fixture][seam]
give the commands for the original records and promoted controls.
Each NX capture includes the scaled operand, original job and record
and the result STEP where available. Fresh exports carry their own
translator counter and timestamp.

## Fillet 3/72 witnesses

The historical wall contact `e143` crosses `e20` on `f73` at two
interior parameters. The cap contact `e144` crosses `e48` on `f76`
at two interior parameters. Each pair crosses transversely on its
stored pcurves away from every loop vertex. The largest gap on
the 3D edges is `3.819e-8`, within their `1e-7` tolerance.
Between the crossings, points on the original wall `f27` and cap
`f32` are outside their trims. Their radial clearances to the first
bore are `−0.013044471` and `−0.015188631`.

The historical bore `f29` and stripe `f78` share no edge or vertex.
At stripe `u = 0.9`, the first bore's cylinder equation changes sign
twice within the stripe trim. Both roots project inside the bore
trim and lie away from the boundary entities. The smaller of the two
UV trim gaps on the bore is `0.001223`. The two stripe UV gaps
are `0.100000`. The first point is
`(2.402496078, −1.792675530, −2.541390141)`. The test finds the roots
by evaluating the stored stripe directly against the bore equation.
Native read-back reports the same three violations with its own ids.

The exact rolling-ball centre `C` lies on the stock cylinder of
radius `R − r` and the plane displaced inward by `r`. For angular
direction `n(θ)` on the cylinder and inward plane normal `N`,
the wall and cap contacts are `C + r·n(θ)` and `C − r·N`.
Each contact is affine in the sine and cosine of `θ`. The
half-angle substitution makes the derivative of squared distance
to the first bore axis a quartic. Evaluating its stationary points
and bisecting the gap in radius gives the first bore limits
`0.040956484414` on the cap and `0.042129796174` on the wall.
The second bore has over `0.94` clearance around these witnesses.
The overrun lies within the retained range after end trimming.

The existing walked contact guard catches the nominal wall overrun
before assembly, giving `BlendTooLarge(e46, f27)`. At `0.041`, the
wall still clears the bore while the cap contact overruns it by
`7.3006122e-5`, giving `BlendTooLarge(e46, f32)`. At `0.0409`,
the cap still clears the bore by `9.4762725e-5`. The
[promoted fixture][fillet] records both passing controls and the
native NX measures. [Walked stripe construction](../../architecture/blends.md#walked-stripe-construction)

To check end trimming at `0.041`, repeat the historical 3/72 capture
in a separate directory with that radius. The live result fails L5 on
`f76` and S5 on `f29/f78`. In [the diagnostic](fillet-3-72.rs), keep
only the `(76, 32, 144, 48)` case, require clearance below
`−100 × tolerance` and stop after the loop. The stored cap contact
crosses `e48` at retained parameters `5.531429146194` and
`5.537717104702`. At their midpoint the original cap classifies the
point outside, with bore clearance `−0.000073006`.

Run in Bash from the repository root after capturing the historical
3/72 model. Append the diagnostic once to the historical test file.

```sh
capture="$PWD/target/split-side-dec11-blends-step1"
evidence=docs/evidence/split-side-dec11-blends
fixture=tests/fixtures/blend/split-side-dec11-fillet-3-72
cat "$evidence/fillet-3-72.rs" >> "$capture/historical-tree/crates/arris-ops/tests/split_prop.rs"
ARRIS_SPLIT_DEC11_CAPTURE="$capture" \
  tools/replay-in-worktree.sh "$capture/historical-tree" \
  cargo test -p arris-ops --test split_prop dec11_inspect_fillet_3_72 -- --nocapture \
  | awk '/^f73:/ { show=1 } /^test dec11_inspect_fillet_3_72/ { show=0 } show' \
  | diff -u "$evidence/fillet-3-72-witnesses.txt" -
tools/oracle/.venv/bin/python "$evidence/fillet_clearance.py" "$fixture" \
  | diff -u "$evidence/fillet-3-72-clearance.txt" -
ARRIS_SPLIT_DEC11_CAPTURE="$PWD/target/split-side-dec11-blends-step2/current" \
  cargo nextest run -p arris-ops --test split_prop -E 'test(/split_side_dec11_fillet_3_72/)'
```

## Chamfer 0/96 witnesses

The recorded E8 pairs lie inside the retained `e114` range. The first
pair locates the return near the ellipse's major axis. The other 21
pairs lie in two clusters, around `6.254–6.255` and `6.311–6.313`.
Each pair is within the edge's tolerance with an excursion beyond it,
including the smallest excursion of `1.84914e-7`. The major-axis return
alone proves the fold used by the guard. [Stored E8 pairs](historical-witnesses.txt)

In bore coordinates measured from the ellipse centre, the rim is
`(R cos θ, R sin θ, H cos θ)` with `H = R tan(tilt)` and the returning
meridian at `(R, 0, z)`. For a point on that generator to lie in the
rim's normal plane away from the axial extremum, its axial chord
component must equal `−R²/H`. The squared chord length is then
`2R²(1 − cos θ) + (R²/H)²`. At distance `0.05` the two returns lie at
`2π ± 2 asin(sqrt(d² − (R²/H)²) / (2R))`. Evaluating the stored contact
against that meridian finds both returns at `6.216049992490` and
`6.350320616353`, within `4.552e-9` of each other and with an
excursion of `0.01602326` between them. The third hit at `2π` is
the intervening crossing. The fitted hits satisfy the chord length
and normal plane within `1e-7`.

On `f68`, the stored `e114` pcurve crosses itself transversely at
`6.216049988007` and `6.350320626427`, with a 3D gap of `7.702e-9`
and `3.444` clearance from the nearest incident vertex. This accounts
for L5. S5 has a different witness. At stripe `v = 6.226361431380`
the signed bore equation changes sign across stripe `u = 0.146628686`.
The root `(-2.292445733, 0.729893274, 3.161140560)` is inside both
trims, with UV clearances of `3.292e-4` on the wall and `0.1466` on
the stripe. Both faces classify it away from `e114` and the other trim
entities. [Pcurve and interior witnesses](chamfer-0-96-witnesses.txt)

At distance `0.0231` the exact midpoint excursion from the returning
pair is `(d − R²/H)² / (2R²/H) = 8.189e-7`. At `0.0228` the
major-axis return equation has no two roots. The exact public replays
confirm the named refusal and admitted control at these sizes. The
fitted-contact unit test holds the same radius and tilt and changes
just the trimmed range. The fold guard refuses when both returns
are interior and clears the fold test when either one is trimmed
away, including with a looser section tolerance.

Run in Bash from the repository root after capturing the historical
0/96 model. Append the diagnostic once to the historical test file.

```sh
capture="$PWD/target/split-side-dec11-blends-step1"
evidence=docs/evidence/split-side-dec11-blends
cat "$evidence/chamfer-0-96.rs" >> "$capture/historical-tree/crates/arris-ops/tests/split_prop.rs"
ARRIS_SPLIT_DEC11_CAPTURE="$capture" \
  tools/replay-in-worktree.sh "$capture/historical-tree" \
  cargo test -p arris-ops --test split_prop dec11_inspect_chamfer_0_96 -- --nocapture \
  | rg '^(meridian|near-limit|f68)' | diff -u "$evidence/chamfer-0-96-witnesses.txt" -
```

The [promoted fixture][chamfer] regenerates the exact Arris reports,
the contact residuals and both oracle control comparisons.

## Fillet 2/12 witnesses

The exact radius-`0.05` call selects the positive cap's bore rim `e45` at
`(-9.335251449, -73.599446951, 58.225956177)`. It also blends the tangent
mate `e44`. The two stripes share only circle arc `e118` between `v72`
and `v73`, over `[0, 1.94096560275]` at tolerance `1e-7`. Their
coedges traverse it in opposite directions. The original trace refuses
with `CrowdedSingularity`. Applying just the
[domain-constrained descent change](https://github.com/arris-labs/arris/commit/767f6cce)
to the archived marcher returns one isocurve, zero branches and zero
points on the same saved model. The current direct test also checks the
isocurve against the retained arc in both directions. Its budget stop
interrupts the section, and the uninterrupted replay produces the
same geometry and provenance as the original capture.

The [independent enclosure](seam_bounds.py) uses the binary values of
the saved knot vectors, poles and weights. Rational de Boor extraction
covers all knot spans and extends the end spans over the pcurve pole
hulls and line endpoints. In particular, both seam pcurves extend a
little past their respective final or initial `v` knot. Each extracted
weight stays positive. The normal of the circle plane separates the
two supports outside bands of width `5e-9` in their seam `v`
coordinates, except for the far side of `f67` beginning at `v = 7`.
The two normal gaps are `1.6902e-8` and `1.7374e-8`. The far side
separates in world Z by `2.7548`. These bounds leave only pairs of
points within the two seam bands.

In each band, compare the rational quadratic at each extracted
`v` coefficient to the rational quadratic representation of the
retained circle arc, using its two equal-angle halves. The maximum
control-point gap bounds the contribution from differences in poles.
The reference pole diameter times the maximum relative weight error
divided by the minimum weight ratio bounds the contribution from
changes in the normalized weights. The positive `v` weights make
the final value at fixed `u` a convex combination of those curves.
The resulting distance bound is `3.1248e-8` including a `1e-10`
allowance for floating evaluation and construction of the circle
coefficients. The exact trace and the enclosure give the same seam
verdict. [Witness output](fillet-2-12-witnesses.txt)

The arc construction fits inside that allowance. With the saved
binary extent and frame, evaluate sine and cosine at each of the five
quarter-step angles by rational Taylor polynomials through degree 40
about zero. All angles are below two radians, so the remainder is at
most `2^41 / 41! < 7e-38`. The middle weights exceed `0.88`. Comparing
the resulting poles and weights to `ideal_arc` gives a maximum L1 pole
gap below `8e-15` and weight gap below `4e-17`, including that
remainder. With L1 diameter below `0.13`, the same normalized weight
bound adds less than `1e-17`. The rational span comparison itself
uses no floating operations on the extracted coefficients.

The checker control uses `z = 0` and `z = y(y − 1/4 − x/2)` on the
same supports throughout. The shared isocurve is `y = 0`, and the
second branch ranges from `y = 1/4` to `y = 3/4`. Shortening either
trim to `y ≤ 1/8` leaves the shared isocurve and excludes the branch.
With both original trims the checker reports exactly one S5 violation.
The covered and unpruned S5 predicates give the same verdicts and
both admitted controls have zero unchecked rows.

Run in Bash from the repository root after capturing the step 1
historical model. Append the diagnostic once.

```sh
old="$PWD/target/split-side-dec11-blends-step1"
capture="$PWD/target/split-side-dec11-blends-step4"
evidence=docs/evidence/split-side-dec11-blends
testfile=crates/arris-ops/tests/split_prop.rs
mkdir -p "$capture"

ARRIS_SPLIT_DEC11_CAPTURE="$capture/current" \
  cargo nextest run -p arris-ops --lib --test split_prop \
  -E 'test(/split_side_dec11_/)' --run-ignored all --no-fail-fast
for product in model.arris result.arris result.dump provenance.txt; do
  cmp "$old/historical/2-12/$product" "$capture/current/2-12/$product"
done

cat "$evidence/fillet-2-12.rs" >> "$old/historical-tree/$testfile"
export ARRIS_SPLIT_DEC11_CAPTURE="$old"
export ARRIS_SPLIT_DEC11_SEAM_GEOMETRY="$capture/seam-geometry.json"
tools/replay-in-worktree.sh "$old/historical-tree" \
  cargo test -p arris-ops --test split_prop dec11_export_seam_geometry -- --nocapture
{
  python3 "$evidence/seam_bounds.py" "$capture/seam-geometry.json"
  python3 "$evidence/capture_arris.py" "$capture" tests/fixtures --seam
} | diff -u "$evidence/fillet-2-12-witnesses.txt" -

(
  git show --format= 767f6cce -- crates/arris-geom/src/march/walk.rs > "$capture/domain-fix.patch"
  git -C "$old/historical-tree" apply "$capture/domain-fix.patch"
  trap 'git -C "$old/historical-tree" apply -R "$capture/domain-fix.patch"' EXIT
  ARRIS_SPLIT_DEC11_SEAM_GEOMETRY="$capture/seam-geometry-domain-fix.json" \
    tools/replay-in-worktree.sh "$old/historical-tree" \
    cargo test -p arris-ops --test split_prop dec11_export_seam_geometry -- --nocapture
  jq -er '.historical_trace | select(. == "branches 0 isocurves 1 points 0")' \
    "$capture/seam-geometry-domain-fix.json"
)

cargo nextest run -p arris-check \
  -E 'test(=full::s5::tests::s5_reports_an_interior_crossing_beside_a_shared_nurbs_isocurve)'
# Define replay_dec11 from "Reproduce the exact reports" before running it.
replay_dec11 2 12
```

## Acceptance replay

Retirement on `5d4683a9993491dfd98a808841ffa61809ff8f6e` passes the full
gate (3,477 tests, 147 skipped) and the parallel arris-ops suite
(1,124 tests, 22 skipped). The focused runs pass all 12 Dec 11 checks,
16 split-side tests, 14 Full checker tests, three rollback tests and
ten uncached corpus cases. Regenerated Open CASCADE records and
imported native NX records match the saved evidence. The two Gym
runs share a locked wheel with SHA-256
`a7698ec903ed2f50444101630132533efbe11df89cabf7b7db6cfe087e371b06`
and reproduce all five baseline hashes.

All twelve seeded property chunks pass with Full checks on both halves
and every admitted blend, live and after native read-back. The
read-back sweep keeps the original property verdicts and its existing
exception for internal blend errors. The direct calls enforce the exact
typed refusals, their obstructing faces and unchanged model bytes.

| Seed date | Shard/chunk | Result |
| --- | --- | --- |
| Dec 11 | 3/72, 0/96, 2/12 | 3 passes |
| Dec 1 | 0/102 | Pass |
| Dec 7 | 3/33 | Pass |
| Dec 8 | 1/13 | Pass |
| Dec 9 | 3/59, 1/58, 2/10 | 3 passes |
| Dec 10 | 0/91, 1/117, 3/5 | 3 passes |

The direct controls audit each generated stripe, its removed rim and
the modified supports. The chart replays identify the same rim using
a world-space point carried by the rigid motion. They use the original
pose and two draws of `pose_in(10.0)` from the byte seed `[11; 32]`.
For the alternate chart, every cylindrical face of the positive
operand has all its pcurves lifted by one full turn in `u`.
Its 3D surfaces, edges, ranges, tolerances and adjacency are identical.
The six pose/chart combinations cover nine sizes, for 30 builds
and 24 typed refusals. For each admitted call the test checks
topology, result centroid and in-memory volume and area changes
against the original placement.

The Full checker slice covers loose unequal face tolerances, work,
depth, cell and span exhaustion, the trimmed-away branch, and the
interior crossing beside a shared isocurve. It compares the covered
and unpruned predicates on the same supports. Public budget and poll
stops midway and at the final checkpoint preserve model bytes. Retry
matches the uninterrupted body and provenance.

The oracle replay regenerates the exact Open CASCADE validity, topology,
probes, centroids, measures and local residuals from the accepted
recipes and the original recipes. It also checks the strict hashes on
the archived NX inputs, replays the imported changes and compares the
regenerated records with the committed ones. Every admitted control
has valid Open CASCADE geometry and agrees on probes. All admitted
controls classify the positive centre inside and the negative centre
and old rim outside. Each row gives the absolute differences in
result-minus-operand measures. The fixture comparison tolerance is
`1e-7`.

| Exact draw and size | Arris faces / edges / vertices | Compared oracle | Δ volume gap | Δ area gap | Centroid gap |
| --- | --- | --- | --- | --- | --- |
| 3/72, `0.025` | 9 / 20 / 13 | Native NX | `1.755e-9` | `2.011e-8` | `2.432e-8` |
| 3/72, `0.0409` | 9 / 20 / 13 | Native NX | `6.077e-8` | `4.311e-8` | `2.248e-8` |
| 0/96, `0.022` | 7 / 15 / 10 | Open CASCADE | `4.364e-8` | `5.728e-8` | `2.403e-9` |
| 0/96, `0.0228` | 7 / 15 / 10 | Open CASCADE | `4.555e-8` | `5.519e-8` | `2.506e-9` |
| 2/12, `0.05` | 7 / 20 / 13 | Native NX, original recipe | `2.518e-8` | `3.657e-8` | `7.094e-9` |

For the ball law the native NX samples stay below `1.54e-14` on all
admitted fillets. The two Arris chamfers have STEP chord residuals
at most `7.444e-9` in 200 normal sections. NX's symmetric-offset
chamfer measures describe a different geometry. The [chamfer
fixture][chamfer] records that result and the invalid nominal Open
CASCADE shape. The [fillet fixtures][fillet] retain the failed native
sampling attempts and nominal trim refusal.

The first comparison used one locked CPython 3.12.3 wheel built from
`93666d984aac462b035265569dd05ba6c7e49957` in both fresh Gym
environments. That wheel has
SHA-256 `9b2a8fc4bff0af04a8951c6406be7a03c85c69a13e0e388f66ca14c3c4f61d69`.
Against the [Dec 9 snapshot](../../../tests/fixtures/blend/split-side-s5-contacts/README.md#continuity-replay),
the 42 BenchCAD verdicts match by stem and source hash, with 33
agreements and nine unclassified outcomes. All 42 native digests
and Full read-back rows match, and the independent sprocket comparison
accepts. All 968 CAD-Recode verdicts match by stem and source hash,
with 940 builds, 28 typed refusals and zero faults or timeouts.
The five output hashes in [the Gym replay](replay-gym.sh) match the
reviewed baseline.

### Run the acceptance

Run in Bash from the repository root. Set `inputs` to the directory
containing the pinned extracted JUnit and four consumer inputs, and
`gym_source` to the local Gym reference checkout. The Gym script uses
Python 3.12.3, `maturin` and the cached frozen corpus sources. Set
`ARRIS_REPLAY_MATURIN` to the absolute path to the locked maturin
executable when it is outside `PATH`.

```sh
evidence="$PWD/docs/evidence/split-side-dec11-blends"
replay="$PWD/target/split-side-dec11-blends-step5"
mkdir -p "$replay"
(cd "$inputs" && sha256sum --check --strict "$evidence/inputs.sha256")
bash "$evidence/replay-chunks.sh" "$replay/chunks"

ARRIS_SPLIT_DEC11_CAPTURE="$replay/current" \
  cargo nextest run -p arris-ops --lib --test split_prop \
  -E 'test(/split_side_dec11_/)' --run-ignored all --no-fail-fast
cargo nextest run -p arris-ops --test split_prop -E 'test(/split_side_/)'
cargo nextest run -p arris-check -E 'test(/full::/)'
cargo nextest run -p arris-ops --test cancel -E 'test(/split_side_/)'
ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus \
  -E 'test(/blend_split_side_|blend_split_cap_fillet_seam/)'

bash "$evidence/replay-gym.sh" "$inputs" "$gym_source" "$replay/gym"
```

The [exact replay](#reproduce-the-exact-reports) and the witness
replays for [fillet 3/72](#fillet-372-witnesses),
[chamfer 0/96](#chamfer-096-witnesses) and
[fillet 2/12](#fillet-212-witnesses) reproduce the historical solids
and independent geometric checks. With the new direct capture in
`"$replay/current"`, use the locked oracle Python.

```sh
export PYTHONPATH="$PWD/tools/oracle"
oracle=tools/oracle/.venv/bin/python
"$oracle" "$evidence/capture_arris.py" "$replay" tests/fixtures --seam
"$oracle" "$evidence/capture_arris.py" "$replay" tests/fixtures --chamfer-fold
old="$PWD/target/split-side-dec11-blends-step1/historical"
for product in model.arris result.arris result.dump provenance.txt; do
  cmp "$old/2-12/$product" "$replay/current/2-12/$product"
done
```
