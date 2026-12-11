# Tilted-circle Venturi loft bounds

This binding regression uses the first three outer circles of the frozen
Matched Luna prediction for `venturi_tube_002867_s20260505`. The two-circle
prefix is the ruled control. The three-circle default retains Arris's
control-net chord placement. The explicit loft uses the middle station
recovered from the locked oracle. [Gym reduction and baseline][gym]

`frozen-prediction.py` preserves the decoded program bytes from Gym
`bdf739e772642c2f61211516a9930103efc15127`, including its final newline
state. The BenchCAD source is CC-BY-4.0 and the prediction is under OpenAI
API terms. Gym `dd7df8d1463d7de1773d2d70abee8090736f9c51` supplies the two
locked environments. `expected.json` records CadQuery 2.3.0 / OCP 7.9.3.0
worker results and `oracle.step.gz` and `two-circle-oracle.step.gz` preserve
their normalized STEP. `SHA256SUMS` pins the inputs and both STEP DATA
sections. [Frozen prediction][prediction]

## Sections and seam

The three-circle oracle's side is a single Bézier patch of degree 12
around the ring and degree 2 along the loft. Its first row is the seam.
Let `d0`, `d1` and `d2` be the three poles' signed distances from the middle
drawing plane, multiplied by their respective weights. Intersect the
seam with the plane by solving
`d0*(1-t)^2 + 2*d1*t*(1-t) + d2*t^2 = 0`. The unique interior root is
`0.17308586586176036` on the original oracle surface and
`0.1730858658608363` on the rounded STEP poles #41–#43. The STEP records
unit weights and the original's weights differ from one by at most
`2.23e-16`. The fixture retains Gym's published parameter
`0.17308586586083582` so it builds the pinned native body.

Sample 2,001 points per isocurve in its drawing frame. Each of the three
oracle sections starts at its positive drawing X and winds once toward
positive drawing Y. Plane and seam errors are at most `2.5e-16`, and the
largest radial errors are `1.441e-8`, `1.441e-8` and `1.029e-8`, in section
order. Arris's side is quadratic in both directions and uses four rational
quarter circles. Its sections have the same phase and winding with a
maximum geometric error of `2.8e-16`. The default lands the middle section
at `0.1666422218579795` and the explicit loft lands it at the supplied
parameter to rounding. Over 101 equal stations, the distance between the
oracle and Arris seam traces reaches `0.00144014` for the default and
`2.01e-13` for the explicit loft.

## Native inspection and bounds

The baseline wheel is `arris-0.15.0.dev0-cp310-abi3-manylinux_2_34_x86_64.whl`
built from Arris `5aa5b8a52e44ab2835d86fe51ebce4860a91939a`. Its SHA-256
is `b6d14464bf86cfa3fb4e5f0f1a19fb9c8bf75c57a5171da4aceaa16fd3046e46`.
All three programs build in fresh 5 s Gym workers with one solid, one shell
and genus zero. The frozen prediction still ends at `unsupported_api`
with `Solid.makeLoft`.

| Native program | Body SHA-256 | Worker time |
| --- | --- | ---: |
| Two circles | `aab4f38f13935451dac75d6731a4afd8649c1df89127da23d4aee27d5daa79d8` | 0.116 s |
| Three circles, default | `a34bb5641960dda0d8eee5127eb61487f202a94ce485372f46d90d0493f6ca69` | 0.126 s |
| Three circles, explicit | `8311e3ed7fbb5359f61fd14ad79ee374e3d08241d488847d1b9b45c7dc5100d8` | 0.125 s |

Both three-circle hashes match the published baseline. A fresh live build
with the same wheel writes the exact worker bytes. Its provenance-bearing
native export also passes Full after read-back. All three live and
read-back reports have zero violations and zero unchecked rows, with
`V/E/F/L/S = 2/3/3/3/1` and Euler residual zero. Each operation generates ten
entities from ten span-zero loft roles. `StartCap` and `EndCap` are f0 and
f1, the `Side` is f2, `StartEdge` and `EndEdge` generate e0 and e1, and
`Rise` generates e2. Native translation preserves every role. The native
dump and isometric render show a single side with the seam used twice and
two planar caps.

The explicit loft's baseline boxes below agree live and after native read-back.
Each row gives the lower and upper XYZ corners. The cap and rim boxes
match the drawing-frame closed forms with two and one units of tolerance
padding respectively. The quadratic seam has monotone X and Y, constant Z,
and one unit of padding. The vertex, edge and face tolerances are `1e-7`.

| Entity | Tight min / max | Padded min / max | Tight steps |
| --- | --- | --- | ---: |
| First rim e0 | (−0.454504160010, −0.172100666708, −0.105000000000) / (−0.405495839990, 0.032100666708, 0.105000000000) | (−0.454504260010, −0.172100766708, −0.105000100000) / (−0.405495739990, 0.032100766708, 0.105000100000) | 5 |
| Last rim e1 | (−0.264166346310, −0.143851111425, −0.075000000000) / (−0.238574773690, 0.003949671425, 0.075000000000) | (−0.264166446310, −0.143851211425, −0.075000100000) / (−0.238574673690, 0.003949771425, 0.075000100000) | 5 |
| Seam e2 | (−0.405495839990, 0.003949671425, 0) / (−0.264166346310, 0.032100666708, 0) | (−0.405495939990, 0.003949571425, −0.000000100000) / (−0.264166246310, 0.032100766708, 0.000000100000) | 3 |
| First cap f0 | (−0.454504160010, −0.172100666708, −0.105000000000) / (−0.405495839990, 0.032100666708, 0.105000000000) | (−0.454504360010, −0.172100866708, −0.105000200000) / (−0.405495639990, 0.032100866708, 0.105000200000) | 9 |
| Last cap f1 | (−0.264166346310, −0.143851111425, −0.075000000000) / (−0.238574773690, 0.003949671425, 0.075000000000) | (−0.264166546310, −0.143851311425, −0.075000200000) / (−0.238574573690, 0.003949871425, 0.075000200000) | 6 |
| Side f2 | (−0.454504160010, −0.182127325843, −0.105271729686) / (−0.238574773690, 0.032100666708, 0.105271729686) | (−0.454504360010, −0.201717784363, −0.108139831056) / (−0.238574573690, 0.032100866708, 0.108139831056) | 73 |
| Body union | (−0.454504160010, −0.182127325843, −0.105271729686) / (−0.238574773690, 0.032100666708, 0.105271729686) | (−0.454504360010, −0.201717784363, −0.108139831056) / (−0.238574573690, 0.032100866708, 0.108139831056) | 80 |

The side alone supplies the three excess sides. Its trimmed control hull
extends beyond the oracle by `0.019590364587` at lower Y and
`0.002868015710` at both Z extremes. Certifying the side and applying the
existing tolerance padding brings the six expected sides within `1e-6` of
the frozen AddOptimal box. The two rims and their cap pcurves reach the
closed-form extrema at their span endpoints. Their current padded boxes
already hold. The seam already qualifies as a single quadratic span. Direct
edge certification takes three steps per rim and zero splits or preparation
steps on the monotone seam. The public tight query also meters closure.

| Loft | Tight steps, side / body | Baseline body bounds median, padded / tight | Max padded gap | Max tight gap |
| --- | ---: | ---: | ---: | ---: |
| Two circles | 12 / 19 | 0.261 / 0.007 ms | 1.00e-7 | 1.00e-7 |
| Three circles, default | 71 / 78 | 0.240 / 0.896 ms | 0.0202751 | 0.000307121 |
| Three circles, explicit | 73 / 80 | 0.242 / 0.933 ms | 0.0195904 | 1.00e-7 |

The median is over 25 queries in the installed release wheel. The existing
64-step face limit fits the ruled side. Both three-circle sides require
more work even if their bounded line trims are eligible.
[ADR-0093](../../../../docs/adr/0093-a-tight-box-is-outer-within-the-linear-tolerance.md) ·
[ADR-0130](../../../../docs/adr/0130-certify-bounded-refinement-of-the-python-tolerance-envelope.md)

The explicit loft's native measures differ from the oracle by
`2.37084e-7` in volume and `2.71171e-9` in area, each divided by the larger
magnitude. Its centroid distance over the oracle box diagonal is
`9.91782e-6`. The default control gives `0.00455966`, `0.00201794` and
`0.000783508` respectively.

## Final acceptance

The wheel built with `maturin build --release --locked` from Arris
`ceabd621327675df30a7f87d427a539bf543e0a1` has SHA-256
`8c381868a04aede30dbee01128701023c24c6bfbe885479d2b37242872a42b70`.
The same wheel ran the prefixes, the Python query tests and both
consumer replays under Python 3.12.3. All three native body hashes
match the baseline table above. Each live body and its native read-back
pass Full with one solid, one genus-zero shell, zero violations and zero
unchecked rows. The [explicit loft dump](dump.txt) records the clamped
side and its paired uses of the seam.

The closed biquadratic skins certify within the 96-step per-face
limit. The explicit loft retains the tight boxes and the padded cap,
rim and seam boxes in the baseline entity table. The side and the
body union both have the certified padded box
`(-0.454504360010, -0.182127425843, -0.105271829686)` to
`(-0.238574573690, 0.032100866708, 0.105271829686)`. The six signed
differences from the pinned AddOptimal box in min XYZ, max XYZ order
are `(-1.00333e-7, -6.06616e-9, -1.43397e-8, +1.00174e-7, +1.00000e-7, +1.43397e-8)`.
For every loft, the release-wheel tests verify edge and face enclosure
with tolerance padding and equality of the body and padded face union.
All per-entity boxes and work counts agree live and after native
read-back and are recorded in `native-geometry.json`.

| Entity | Two-circle tight steps | Default tight steps | Explicit tight steps |
| --- | ---: | ---: | ---: |
| First rim e0 | 5 | 5 | 5 |
| Last rim e1 | 5 | 5 | 5 |
| Seam e2 | 3 | 3 | 3 |
| First cap f0 | 9 | 9 | 9 |
| Last cap f1 | 6 | 6 | 6 |
| Side f2 | 12 | 71 | 73 |
| Body union | 19 | 78 | 80 |

| Loft | Body bounds median, padded / tight | Max padded gap | 5 s worker margin |
| --- | ---: | ---: | ---: |
| Two circles | 0.267 / 0.007 ms | `1.00000e-7` | 4.863 s |
| Three circles, default | 1.150 / 0.919 ms | `3.07221e-4` | 4.837 s |
| Three circles, explicit | 1.173 / 0.932 ms | `1.00333e-7` | 4.866 s |

Times are medians over 25 live queries per box. The default control's
residual extents follow its different section placement. A fresh worker
replays the unmodified frozen prediction as `unsupported_api` with
`Solid.makeLoft` and 4.994 s of deadline margin. Both normalized oracle
STEP bodies and all eight entries in `SHA256SUMS` match their pins.
The [measure attribution](#measure-error-budget) reproduces byte for
byte, including the unresolved Z moment and the frozen Gym gaps.

## Measure error budget

The independent integration uses the trimmed surfaces on the original
CadQuery solid and on each pinned three-circle native body. It checks all
four line pcurves of each skin, including both seam uses. It integrates
each planar cap over a fan from an interior point to its stored rim
pcurve and checks the direction of the fan Jacobian at the quadrature
nodes. Open CASCADE supplies the original surfaces and pcurve
derivatives. The native integration evaluates the serialized control
points and weights in homogeneous Bernstein form with analytic first
derivatives.

Tensor Gauss–Legendre integration splits at every knot break. Orders 8,
12, 20 and 28 use one cell per span and the final order-28 pass bisects
each span in both coordinates. Area integrates the norm of the surface
Jacobian. Volume and first moments use the divergence theorem, with
sums evaluated about a point near the body and moments then expressed
about the global origin. One radial and three axis-aligned flux fields
give the same integrals on a closed boundary. The empirical error
allowance takes the larger of the last two refinement changes and adds
32 machine epsilons scaled by area and a length of 0.4. The table takes
the largest allowance across all four flux fields. These estimates
describe observed integration convergence and floating-point scale.

| Independent body | Area error | Volume error | First moment error, max over XYZ | Derived centroid X / Y |
| --- | ---: | ---: | ---: | --- |
| Original Open CASCADE | `1.22e-15` | `4.69e-16` | `1.87e-16` | `-0.349999512608905 / -0.082569511797961` |
| Arris default | `1.22e-15` | `4.70e-16` | `1.88e-16` | `-0.349829701007760 / -0.082800891425060` |
| Arris explicit | `1.16e-15` | `4.70e-16` | `1.88e-16` | `-0.349999512584927 / -0.082569511449077` |

The original oracle's volume changes by as much as `7.64e-7` over the
four flux fields between orders 8 and 12, `8.43e-12` from 12 to 20 and
`4.34e-18` from 20 to 28. Bisecting the spans at order 28 changes
volume by at most `8.68e-19`. Adaptive GProp on that same original
solid at requested relative errors `1e-8`, `1e-11` and `1e-13`
agrees with the independent radial integral to `3.61e-16` in area,
`1.22e-17` in volume and `4.34e-18` in every first moment.

For each row, the three contributions sum to Arris native minus frozen
Gym. The geometry term uses the finest radial integral on each body.
Its interval includes all four corresponding flux differences and
both empirical error allowances.

| Explicit loft measure | Arris native minus own integral | Geometry, Arris integral minus oracle integral | Oracle integral minus default GProp | Arris native minus default GProp | Geometry interval |
| --- | ---: | ---: | ---: | ---: | --- |
| Area | `+2.78e-17` | `+4.42586e-10` | `-1.67e-16` | `+4.42586e-10` | `[4.42583e-10, 4.42589e-10]` |
| Volume | `+8.67e-19` | `+2.06968e-11` | `+1.23167e-9` | `+1.25237e-9` | `[2.06958e-11, 2.06978e-11]` |
| First moment X | `-2.17e-19` | `-7.11722e-12` | `-1.55433e-9` | `-1.56145e-9` | `[-7.11760e-12, -7.11684e-12]` |
| First moment Y | `+1.08e-19` | `+1.34006e-13` | `-1.94514e-8` | `-1.94513e-8` | `[1.33633e-13, 1.34378e-13]` |
| First moment Z | `+3.75e-21` | `-7.91e-20` | `-1.11e-19` | `-1.86e-19` | `[-3.72e-16, 3.72e-16]` |

The Z moment is unresolved within the integration allowance. The geometry
contribution to the centroid Z difference lies within `±7.05e-14` in
length units. The nearly symmetric bodies put both modeled Z centroids
within that scale of zero. For X and Y, dividing the integrated moments
by their volumes gives the centroids in the first table. The original
oracle's default GProp centroid is `(-0.349999299968078,
-0.08256584871992348, 3.29e-17)`. Its same-body centroid shift dominates
the frozen centroid delta.

| Loft and measure source | Relative volume | Relative area | Centroid distance / oracle diagonal |
| --- | ---: | ---: | ---: |
| Default, Gym | `4.55966e-3` | `2.01794e-3` | `7.83508e-4` |
| Default, independent | `4.55943e-3` | `2.01794e-3` | `7.75840e-4` |
| Explicit, Gym | `2.37084e-7` | `2.71171e-9` | `9.91782e-6` |
| Explicit, independent | `3.91810e-9` | `2.71171e-9` | `9.45335e-10` |

The independent explicit centroid distance has an estimated interval
of `[9.45080e-10, 9.45589e-10]` after dividing by the oracle diagonal
`0.369929618088661`. The independent default control retains geometry
differences of `+3.30020e-4` in area, `+2.41949e-5` in volume,
`-7.56708e-6` in the X moment and `-3.22559e-6` in the Y moment.
Its geometry difference in the Z moment lies within `±3.72e-16`.
Its Arris native measures agree with its own integral within the
estimated error. The report retains the default GProp values for Gym,
including the explicit volume, area and centroid gaps above `1e-9`.

## Consumer continuity

The [pinned replay recipes][continuity] use Gym
`fe5a8446823e3e9d144b012dd5b1fc7a4d59708e` with BenchCAD
`5919f578ab09ec283603a082fab07c7639ab56eb`, and Gym
`90051d8c7f3f08ebb36f6a6a1c92ac60a042d84e` with the cached CAD-Recode
validation snapshot `17d554bbc50a23de6cf6a742a3e0ed867f000153`.
The CAD-Recode programs match the frozen oracle rows by stem and
SHA-256 before scoring. Stems 99 and 146 share one source hash.

BenchCAD matches all 42 verdicts and native body hashes by stem and
source SHA-256 against the [same-domain retirement baseline][baseline].
There are 33 agreements and nine unclassified builds. All 42 pass
Full after native read-back with zero violations and zero unchecked
rows. The independent sprocket calculation passes. CAD-Recode matches
all 968 verdicts by stem and source SHA-256, with 940 builds
(918 agreements and 22 unclassified) and 28 `OpDegenerateError`
refusals. There are zero checker failures, internal errors or timeouts.
Both oracle archives, both fidelity archives and the BenchCAD native
Full report match the same-domain retirement byte for byte.

| Replay output | SHA-256 |
| --- | --- |
| BenchCAD oracle archive | `20d861f8d4b34de5565564dc31840242e4ebd6421022b3f1bc932e7bdaf7dcbb` |
| BenchCAD fidelity archive | `c926c9892c5da830204ebeee29ebfa0e8db4f0063e7ac8ad71af14b53d27fc93` |
| BenchCAD native Full report | `3552910ea84b961d0a46cca050368e8e8b78f4f5c51ee03de17695148978283c` |
| CAD-Recode oracle archive | `023832778e951a7901c1ba1c75d6f11ad0bf83b94266156bec4cbca6b3989bd3` |
| CAD-Recode fidelity archive | `cd3a749553af54ec73db87d3033e898ef41679d1b88df5d290adf820076b133b` |

## Reproduce

From the Arris root, set `fixture` to this directory's absolute path and
`capture` to a new absolute output directory. Set `gym_source` to the Gym
reference checkout. The following extracts the pinned prediction and checks
its exact bytes.

```sh
git -C "$gym_source" show bdf739e772642c2f61211516a9930103efc15127:tests/fixtures/benchcad-vision2code/matched/gpt-6-luna/predictions.jsonl \
  > "$capture/predictions.jsonl"
python3.12 - "$capture" <<'PY'
import json
import sys
from pathlib import Path

capture = Path(sys.argv[1])
with (capture / "predictions.jsonl").open(encoding="utf-8") as lines:
    [row] = [
        row for line in lines if (row := json.loads(line))["record_id"]
        == "venturi_tube_002867_s20260505"
    ]
(capture / "frozen-prediction.py").write_bytes(row["program"].encode("utf-8"))
PY
cmp "$capture/frozen-prediction.py" "$fixture/frozen-prediction.py"
```

In an isolated Gym checkout at `dd7df8d1463d7de1773d2d70abee8090736f9c51`,
use Python 3.12.3 and set `wheel` to the absolute Arris wheel path.

```sh
uv sync --locked --python 3.12.3
uv sync --locked --project tools/oracle --python 3.12.3
uv pip install --reinstall --no-deps --python .venv/bin/python "$wheel"
PYTHONPATH=tools/oracle tools/oracle/.venv/bin/python "$fixture/replay.py" oracle "$capture"
tools/oracle/.venv/bin/python "$fixture/inspect_loft.py" oracle "$capture"
PYTHONPATH=src:tools .venv/bin/python "$fixture/replay.py" workers "$capture"
.venv/bin/python "$fixture/inspect_loft.py" candidate "$capture"
tools/oracle/.venv/bin/python "$fixture/measure_loft.py" oracle "$capture"
.venv/bin/python "$fixture/measure_loft.py" candidate "$capture"
.venv/bin/python "$fixture/measure_loft.py" summary "$capture"
cmp "$fixture/expected.json" "$capture/oracle.json"
gzip -dc "$fixture/oracle.step.gz" | cmp - "$capture/three-circle-oracle.step"
gzip -dc "$fixture/two-circle-oracle.step.gz" | cmp - "$capture/two-circle-oracle.step"
```

The reports are `workers.json`, `native-geometry.json`, `oracle.json` and
`oracle-geometry.json`. The measure replay adds `arris-measures.json`,
`oracle-measures.json` and `measure-budget.json`. Store the four
[pinned continuity inputs][continuity]
under `$capture/continuity/` with the names in `SHA256SUMS`, then run
`(cd "$capture" && sha256sum --check --strict "$fixture/SHA256SUMS")`.

From the Arris root, run the focused loft corpus and Python query suite.
The corpus rebuilds the explicit loft from `sections.json` and compares its
live and native read-back dumps with `dump.txt`. The Python tests check both
oracle boxes, per-entity padding, the body union and all ten provenance
roles live and after native read-back. They exercise the budget and
cancellation through `Model.tight_bounds`. The Rust binding test checks a
whole-turn shift of the trim chart and the conservative box when the budget
is spent.

```sh
ARRIS_ORACLE_CACHE=off cargo test -p arris --test corpus loft_
cargo test -p arris --test corpus_lint
tools/py-test.sh tests/test_queries.py
ARRIS_PROPTEST_CASES=16 cargo nextest run --profile fast -p arris-py -E 'test(/^geometry::bounds/)'
```

To test the same installed release wheel, use Python 3.12.3 from a
separate environment and the Arris checkout's test sources.

```sh
uv venv --python 3.12.3 "$capture/wheel-tests"
uv pip install --python "$capture/wheel-tests/bin/python" "arris[test] @ file://$wheel"
(cd crates/arris-py && PYTHONHASHSEED=0 "$capture/wheel-tests/bin/python" -m pytest tests/test_queries.py)
```

Use the [consumer replay recipes][continuity] with this wheel and
compare their captures against the [same-domain retirement hashes][baseline].

[gym]: https://github.com/arris-labs/arris-gym/blob/dd7df8d1463d7de1773d2d70abee8090736f9c51/docs/reports/arris-0.14.0.md#three-section-luna-prefix
[prediction]: https://github.com/arris-labs/arris-gym/blob/bdf739e772642c2f61211516a9930103efc15127/tests/fixtures/benchcad-vision2code/matched/gpt-6-luna/predictions.jsonl
[continuity]: ../../blend/split-side-chamfer-full/README.md#consumer-replay
[baseline]: ../../boolean/gym-split-cylinder/README.md#consumer-continuity
