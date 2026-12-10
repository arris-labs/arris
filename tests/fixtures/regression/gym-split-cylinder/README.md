# Gym split-cylinder cleanup and chamfers

The three [Gym regression inputs](gym/) are byte-identical at Gym
[`2d225b163aad41004c370cfd7ce09e8a99a3344a`][gym] and
[`31d3eefd02a87e1dfeed4af522d5e6aacbc499ea`][fixtures]. Their CadQuery
2.3.0 and cadquery-ocp 7.9.3.0 reports include the SHA-256 of the input
program and normalized STEP data. The [stage report][stages] records the
preceding standalone Boolean controls. The exact prefix sources end at
`base` and `rebuilt` in the corresponding Gym programs.

The pinned Gym adapter on Arris 0.14.0 reproduces the outcomes in
[gym/native-0.14.0.jsonl](gym/native-0.14.0.jsonl). Cleanup retains the
raw five-face body bytes. The positive-X rim selector reports
`unsupported_api` because that boundary is split. After the new cut,
the parallel selector includes the interior ruling `+e60` and chamfer
returns `OpDegenerateError` with `TangentChain` on `+e60, +f32, +f33`.
The oracle's cleaned body has four faces. The joined-rim and trimmed
parallel-edge chamfers each have six.

| Result | CadQuery faces | Volume | Area |
| --- | ---: | ---: | ---: |
| Raw cut prefix | 5 | 117.34792265819115 | 152.64333345380902 |
| Cleaned cut | 4 | 117.34792265819115 | 152.64333345380905 |
| Joined positive-X rim chamfer | 6 | 116.63380282604507 | 149.10325046302057 |
| Trim prefix after cleanup | 4 | 88.01094199364334 | 129.15099042263066 |
| Parallel-edge chamfer after trim | 6 | 87.82666238875672 | 127.89614974907579 |

## Native cut and trim

The Rust reduction builds the same YZ circle extrusion and translated
XY box extrusions as Gym. Both prefix bodies reproduce the Gym 0.14.0
body SHA-256, with the empty provenance record that Gym's worker writes.
The Rust test also audits the live cut provenance and checks the prefix
bodies at Full before and after native read-back with provenance. The
volumes, areas, centroids and tight bounds agree with the locked oracle
at the Gym component limit. Both native shells have genus and Euler
residual zero.

The [cut dump](cut-prefix-dump.txt) shows two forward cylindrical faces
`f17/f18` on `S2`. The cylinder has origin `(-2, 0, 0)`, radius 5,
axis `+X`, and chart axes `+Y, +Z`. The stock seam becomes their
interior divider `e2` at `(Y, Z) = (5, 0)`, over edge parameter
`[0, 4]`. Its reversed use on `f17` has pcurve `(0, t)`. Its forward
use on `f18` has pcurve `(2π, t)`. These uses now lie on separate faces.
The retained cut plane is at `Y = 1`. Its two ruling edges end the
cylindrical region at `Z = ±√24`.

Let `α = acos(1/5) ≈ 1.369438406005`. The cylindrical boundary pcurves
at the caps lie at `v = 0` and `v = 4`, with angular intervals
`[0, α]` and `[2π − α, 2π]`. Each cap's two fragments lie on the
same radius-five circle, oriented about `+X`.

| Cap | Fragment interval | Effective cap use | Effective wall use |
| --- | --- | --- | --- |
| `X = −2`, `f15` | `[0, α]` | `−e27` | `+e27` on `f17` |
| `X = −2`, `f15` | `[2π − α, 2π]` | `−e28` | `+e28` on `f18` |
| `X = 2`, `f16` | `[0, α]` | `+e29` | `−e29` on `f17` |
| `X = 2`, `f16` | `[2π − α, 2π]` | `+e30` | `−e30` on `f18` |

The [raw trim dump](trim-prefix-dump.txt) keeps the cylinder support and
the negative-X cap. The trim plane moves the other cap to `X = 1`, so
its wall pcurves lie at `v = 3`. The divider `e60` runs over
`[0, 3]` with the same opposed pcurves on `f32/f33`. The positive-X
cap uses `+e62/+e63` on the same angular intervals; their wall uses
are reversed. The trim oracle applies CadQuery cleanup before the
second cut and keeps one cylindrical face.

## Native cleanup and positive-X cap chamfer

The [cleaned dump](split-topology-dump.txt) shows four vertices, six edges,
four faces and one shell of genus zero. The retained cylinder develops
over `[-α, α] × [0, 4]`. Each cap has one joined arc over `[-α, α]`
and one chord. Both original walls map to the joined wall, and each
pair of arcs maps to one rim. The divider and its two junctions have no
image. Public tight bounds follow the analytic segment on each face. Point
classification agrees around the divider and its two rim junctions.

Gym's `>X` selector takes the arc and chord of the cap at `X = 2`.
Their distance-0.25 chamfers meet at each convex axial corner in the
cone–plane section. Both bodies pass Full live and after native
read-back with zero unchecked rows. The cleanup and chamfer agree with
the locked measures in the table above, including the native public
tight bounds. `ARRIS_BLESS=1` regenerates the cleanup dump and renders
the two bodies under `target/inspect/` when running the Rust reduction.

## Second cut and parallel-edge chamfer

The [second cut on the cleaned body](clean-trim-dump.txt) leaves one
cylinder wall, `f35`, over `[−α, α] × [0, 3]`. It retains the joined
arc `e35` at `X = −2` and creates one arc `e63` at `X = 1`.
The only lines parallel to X are the ruling edges `e61` and `e62`
where the cylinder meets the cut plane at `Y = 1`. Both go directly
to chamfer at distance 0.25.

The [parallel-edge chamfer](after-new-cut-dump.txt) has one cylinder
wall and two chamfer faces. The second cut and chamfer each have one
genus-zero shell with Euler residual zero. Each matches the locked
oracle measures and tight bounds and passes Full live and after native
read-back with zero unchecked rows. `ARRIS_BLESS=1` regenerates both
dumps and renders the bodies under `target/inspect/`.

## Gym candidate replay

The pinned Gym runner passes five uncached attempts each for the cleanup,
joined-rim chamfer and parallel-edge chamfer. The release wheel has SHA-256
`033fce53e04716f01ff46385f6d9ced8c81c05b9636ff35872495367e87490bd`.

The joined-rim chamfer exposed a padded-bounds difference in Python.
The cone chart rectangle combined the smaller cap radius with the angular
endpoint from the larger radius, giving a minimum Y of `0.9499997402`.
Certifying the fitted cone trims with the existing 64-step refinement
limit brings the padded bound within the pinned limit of the oracle's
`Y = 1`. The Rust tight query already certified the trimmed cone.

In an isolated checkout of Gym at [the runner pin][gym], replace the
body of `cq._solid.Solid.clean` with these lines. The ordinary selectors
read the returned topology. The adapter carries the seam placement records
and standalone-cylinder flag through cleanup, and a standalone cylinder
keeps its true seam and bounds.

```python
source = self._solid
cleaned = source.apply(source.model.unify_same_domain(source.body))
return Solid._from_solid(
    cleaned,
    self._seams,
    standalone_cylinder=self._standalone_cylinder,
)
```

From the isolated Gym root, start with Python 3.12.3 and set `wheel` to
the absolute path of the candidate wheel. The locked environment supplies
Gym's dependencies, then the wheel supplies Arris. The runner uses
`.venv/bin/python`.

```sh
uv sync --locked --python 3.12.3
uv pip install --reinstall --no-deps --python .venv/bin/python "$wheel"
PYTEST_ADDOPTS="--junitxml=../step4-gym-final.xml" uv run --no-sync pytest \
  --runxfail tests/test_regression.py \
  -k 'cq-solid-clean-split-topology or cq-solid-clean-joined-rim or cq-solid-clean-after-new-cut'
```

## Consumer continuity

The same wheel from Arris `7e5bfb3056385dadc37b954ed4eca79134ab02e3`
ran both [consumer replay recipes][continuity] with Python 3.12.3.
The BenchCAD replay used Gym `fe5a8446823e3e9d144b012dd5b1fc7a4d59708e`
and BenchCAD `5919f578ab09ec283603a082fab07c7639ab56eb`. The CAD-Recode
replay used Gym `90051d8c7f3f08ebb36f6a6a1c92ac60a042d84e` and the
cached validation snapshot at `17d554bbc50a23de6cf6a742a3e0ed867f000153`.
The cached CAD-Recode programs matched the frozen archive by stem and
source SHA-256 before scoring with the pinned Gym runner. The input
slice and three pinned archives passed `sha256sum --check --strict`.

BenchCAD matched all 42 verdicts and native body digests by stem and
source SHA-256 against the [continuity baseline][continuity]. All 42
bodies passed Full after native read-back with zero violations and zero
unchecked rows. The native Full report matches byte for byte, and the
independent sprocket calculation passes. There are 33 agreements and nine
unclassified builds.

CAD-Recode matched all 968 verdicts by stem and source SHA-256. There
are 940 builds, with 918 agreements and 22 unclassified outcomes, and
28 `OpDegenerateError` refusals. There are zero checker failures,
internal errors or timeouts. Stem 317 still reports the same-lump
contact at `+v44` and `+v45`. All 968 frozen oracle rows built and
were reused. Stems 99 and 146 share one source hash and identical
reports, so the pinned runner counts 967 cached reports.

Both replayed oracle archives match the continuity baseline byte for
byte. The fidelity tables retain every baseline field apart from the
Arris wheel version and the resulting table digest.

| Replay output | SHA-256 |
| --- | --- |
| BenchCAD oracle table | `7b9ffcd9f558301422ffa0feb98c8b54b52e8dbdda4bb767baa240bea7ce646e` |
| BenchCAD oracle archive | `20d861f8d4b34de5565564dc31840242e4ebd6421022b3f1bc932e7bdaf7dcbb` |
| BenchCAD fidelity table | `29b861ada8dc9771f5bb7fa8a86c9fb327d1c7c76ae2b9e67c17571951f67be7` |
| BenchCAD fidelity archive | `c926c9892c5da830204ebeee29ebfa0e8db4f0063e7ac8ad71af14b53d27fc93` |
| BenchCAD native Full report | `3552910ea84b961d0a46cca050368e8e8b78f4f5c51ee03de17695148978283c` |
| CAD-Recode oracle table | `8d28ce1199f0b98f0878bdd63789fcfed2ee2e2648178b9a7289b17f2c1f195f` |
| CAD-Recode oracle archive | `023832778e951a7901c1ba1c75d6f11ad0bf83b94266156bec4cbca6b3989bd3` |
| CAD-Recode fidelity table | `acbed513416efe14449ed8c65da8757352a91c29a60b294f8d79ed47f14345b1` |
| CAD-Recode fidelity archive | `cd3a749553af54ec73db87d3033e898ef41679d1b88df5d290adf820076b133b` |

## Reproduce

Run the native reduction from the Arris root.

```sh
ARRIS_ORACLE_CACHE=off cargo test -p arris --test same_domain
```

Set `fixture` to the absolute path of this directory's `gym` directory
and `capture` to an existing absolute output directory. In the pinned
Gym checkout with `uv sync --locked --project tools/oracle` completed,
run the following to reproduce all five oracle reports and their STEP
data. The interpreter reports Python 3.12.3.

```sh
PYTHONPATH=tools/oracle tools/oracle/.venv/bin/python - "$fixture" "$capture" <<'PY'
import json
import sys
from pathlib import Path
from worker import run_program

fixture, capture = map(Path, sys.argv[1:])
for case in ("cut-prefix", "trim-prefix", "split-topology", "joined-rim", "after-new-cut"):
    name = case if case.endswith("-prefix") else f"{case}-program"
    report = run_program((fixture / f"{name}.py").read_text())
    assert report["status"] == "ok", (case, report)
    (capture / f"{case}.step").write_text(report.pop("step_text"))
    (capture / f"{case}-oracle.json").write_text(json.dumps(report, indent=2, sort_keys=True) + "\n")
    assert report == json.loads((fixture / f"{case}-oracle.json").read_text()), case
PY
```

The native baseline uses the same working directory, with Arris 0.14.0
installed in Gym's main virtual environment.

```sh
PYTHONPATH=src:tools .venv/bin/python - "$fixture" "$capture" <<'PY'
import json
import sys
from pathlib import Path
from arris_gym import run

fixture, capture = map(Path, sys.argv[1:])
rows = []
for case in ("cut-prefix", "trim-prefix", "split-topology", "joined-rim", "after-new-cut"):
    name = case if case.endswith("-prefix") else f"{case}-program"
    result = run((fixture / f"{name}.py").read_text(), dialect="cq", timeout=5.0)
    row = result.model_dump(mode="json", exclude={"body", "seconds"})
    row["body_sha256"] = None if result.body is None else result.body.sha256
    rows.append({"case": case, **row})
(capture / "gym-native-prefixes.jsonl").write_text(
    "".join(json.dumps(row, sort_keys=True) + "\n" for row in rows)
)
PY
cmp "$capture/gym-native-prefixes.jsonl" "$fixture/native-0.14.0.jsonl"
```

[gym]: https://github.com/arris-labs/arris-gym/tree/2d225b163aad41004c370cfd7ce09e8a99a3344a/tests/fixtures/regression
[fixtures]: https://github.com/arris-labs/arris-gym/tree/31d3eefd02a87e1dfeed4af522d5e6aacbc499ea/tests/fixtures/regression
[stages]: https://github.com/arris-labs/arris-gym/blob/2d225b163aad41004c370cfd7ce09e8a99a3344a/tests/fixtures/solid-cut/stages.jsonl
[continuity]: ../../blend/split-side-chamfer-full/README.md#consumer-replay
