# Box at Gym's minimum width

The origin-anchored box has dimensions `h = nextafter(1e-7, +inf)`, 3
and 4. The thin dimension is `0x1.ad7f29abcaf49p-24` in binary64.
The closed forms are volume `12*h`, area `24 + 14*h`, centroid
`(h/2, 1.5, 2)` and face areas `12`, `4*h` and `3*h` in pairs
normal to X, Y and Z. The body spans `(0, 0, 0)` to `(h, 3, 4)`.
It has one solid, one shell, six faces and loops, twelve edges, eight
vertices and zero Euler residual.

The [pinned Gym fixture](https://github.com/arris-labs/arris-gym/tree/5fb13d145d4638c548a1451ba285faf1da2336a9/tests/fixtures/regression/arris-box-oracle-minimum)
constructs the same box through `Solid.box` and the oracle's
`cadquery.Solid.makeBox`. The unmodified [Gym oracle](gym-oracle.json)
records CadQuery 2.3.0 and Open CASCADE 7.9.3.0. Its BRepGProp measures
agree with the closed forms. The separate [corpus oracle](expected.json)
records Open CASCADE 8.0.1.0.0, including the topology and an outside
probe. Regenerate it from the Arris root.

```sh
tools/oracle/.venv/bin/python tools/oracle/expected.py \
  tests/fixtures/primitive/box-checker-thin-face-area
```

## Open CASCADE STEP self-test

Open CASCADE 8.0.1.0.0 writes eight vertices and twelve edges in its
STEP file. At the default 1 mm system length unit its own transfer
returns four vertices and eight edges, with volume `8e-7`. The
fixture sets `occt_step_self_read_unit_mm` to `0.125` mm, which
transfers the same file at eight times the coordinate scale. The
self-test converts the result back to millimetres. The transferred
solid has eight vertices and twelve edges, volume `1.2e-6` and area
`24.000001400000002`, and all 21 comparison rows pass at the
fixture's default tolerances.

## Baseline

The release-candidate wheel is Arris 0.14.0 at
`94a2ab454a72627209e8a18b36d4aaa95d39cf3a` with SHA-256
`47969cc5adaf71fe14866dea71a93acd77d497e79876b3890ab2f512b43ac31e`.
Run the fixture with that wheel in an isolated checkout of the pinned
Gym revision.

```sh
uv sync --locked
uv pip install --reinstall /path/to/arris-0.14.0-cp310-abi3-manylinux_2_34_x86_64.whl
uv run --no-sync pytest --runxfail tests/test_regression.py -k arris-box-oracle-minimum
```

Pytest fails at the comparison for attempt 0 after the five executions.
A direct replay of all five programs through the same sandbox records
`checker_fail` on every attempt with the native body reader's four L4
rows. The live Full checker reports the same rows, with zero unchecked
rows. The body reader raises `BodyRejectedError` on that report.

| Width | Live Full violations | Native read-back |
| --- | --- | --- |
| `0x1.ad7f29abcaf47p-24` | L4 on `f0/f1/f2/f4`, S5 on `s0` for `f3/f5` | `BodyRejectedError` |
| `0x1.ad7f29abcaf48p-24` | L4 on `f0/f1/f2/f4`, S5 on `s0` for `f3/f5` | `BodyRejectedError` |
| `0x1.ad7f29abcaf49p-24` | L4 on `f0/f1/f2/f4` | `BodyRejectedError` |
| `2e-7` | Zero violations and zero unchecked rows | Full passes with zero unchecked rows |

At the pinned width the live volume is `1.2000000000000002e-6` and
the area is `24.00000140000001`. The centroid is
`(5.0000000000000004e-8, 1.5, 2)`. The rejected planar faces have
short sides of `1.0000000000000001e-7` and long sides of 3 on `f0/f1`
and 4 on `f2/f4`. Their measured areas are
`3.000000000000002e-7` and `4.0000000000000025e-7`, respectively.
L4 reports “loop 0 has zero signed area” on those four faces because its
width test uses `h*l/(h+l)` for a rectangle with sides `h` and `l`.
Both effective widths fall below the `1e-7` chart clearance. The broad
`f3/f5` faces are separated by `h`.

The ignored Rust corpus test at `8a1aa897` states the required outcome
for the same geometry. Expose the failure on that revision from the
Arris root.

```sh
ARRIS_ORACLE_CACHE=off cargo test -p arris --test corpus \
  box_checker_thin_face_area -- --ignored
```

In the debug test build, the constructor's output check raises the
kernel-bug assertion on the same four L4 rows.

## Candidate

The [box corpus test](../../../../crates/arris/tests/corpus/box_checker_thin_face_area.rs)
checks Full, the tight bounds and areas of all six faces, the body
measures and its box-role provenance live and after native read-back.
The [dump](dump.txt) records the six axis-aligned rectangular charts and
zero Euler residual. The exact boundary and the adjacent smaller float
still report the four L4 violations and the S5 violation between the
broad faces. At the pinned width and at `2e-7`, Full reports zero
violations and zero unchecked rows live and after native read-back.

The unmodified Gym runner reaches `Status.OK` with the candidate wheel
then raises `KeyError: 'shells'` while comparing the fixture. The pinned
`expected.json` predates the required `shells` and `genus` fields. The
[replay patch](gym-expected-measures.patch) supplements this box's
in-memory expected measures with one shell and genus zero so Gym can
check them along with the pinned values. All extracted inputs retain
their SHA-256 digests. The patch's SHA-256 is
`365a69e3cd90744930ec091328ec26f011744aa166cc54b7e37b118d289dd280`.

In the isolated Gym checkout at `5fb13d145d4638c548a1451ba285faf1da2336a9`,
use its locked environment on Python 3.12.13.

```sh
uv sync --locked
uv pip install --reinstall /path/to/arris-0.15.0.dev0-cp310-abi3-manylinux_2_34_x86_64.whl
patch -p1 < /path/to/arris/tests/fixtures/primitive/box-checker-thin-face-area/gym-expected-measures.patch
uv run --no-sync pytest --runxfail tests/test_regression.py -k arris-box-oracle-minimum
```

The candidate was built with `maturin build --release --locked` and has
SHA-256 `adee66fce4a12c845d7a9131d634bced4cbb48122065c48911171bbe22751739`.
The patched test passed across all five attempts.

## Consumer continuity

The same candidate wheel also ran on Gym
`fe5a8446823e3e9d144b012dd5b1fc7a4d59708e` for BenchCAD and
`90051d8c7f3f08ebb36f6a6a1c92ac60a042d84e` for CAD-Recode. Use the
[split-side continuity recipes](../../blend/split-side-chamfer-full/README.md#consumer-replay)
for the reference datasets, scoring and native read-back. The candidate
source is the Step 2 tree at `f5fc8b44f8a450be04d561ecef06a3173cbfec8f`.

The capture is under `target/box-checker-replay/continuity` in the
Arris checkout. It holds the two locked Gym checkouts (`bench-gym` and
`cad-gym`), each with its own Python 3.12.13 candidate environment.
Each oracle environment uses `/usr/bin/python3.12` (3.12.3). In each Gym
checkout, run `uv sync --locked --extra corpus` and
`uv sync --locked --project tools/oracle --python /usr/bin/python3.12`
before installing the same candidate wheel with
`uv pip install --python .venv/bin/python --reinstall --no-deps "$wheel"`.

Extract these inputs with `git show` and verify their SHA-256 digests
with `sha256sum --check --strict`. The table's file paths are relative
to the capture.

| Input | Source | SHA-256 |
| --- | --- | --- |
| `bench/slice.txt` | Arris `af8a24ec:tests/fixtures/blend/benchcad-sprocket-point-contact/replay-slice.txt` | `05ef942843acdc1a147d6266d0ebaad05089fc4cd94f53da007268bed9745c5c` |
| `bench/oracle.jsonl.gz` | Gym `1d577e97620336a122099bce4d01f66d7b4abe82:tests/fixtures/c2/benchcad/oracle.jsonl.gz` | `dbe87e0dc897e0d2eaf505a34a26f5503a4f2b1c24a4d5abefff78fc58961a8d` |
| `bench/fidelity.json.gz` | Same Gym revision, `tests/fixtures/c2/benchcad/fidelity.json.gz` | `1ecd08b9e7134af41ee5ec0e62b4dbfa22c81867f494f372810de3ccdefc6620` |
| `cad/oracle.jsonl.gz` | CAD-Recode Gym pin above, `tests/fixtures/c2/cadrecode/oracle.jsonl.gz` | `023832778e951a7901c1ba1c75d6f11ad0bf83b94266156bec4cbca6b3989bd3` |

Start from the Arris checkout with a fresh capture prepared as above.
The replay uses local dataset snapshots via `HF_HUB_OFFLINE=1`.

```sh
set -eu
checkout=$(git rev-parse --show-toplevel)
capture="$checkout/target/box-checker-replay/continuity"
fixture="$checkout/tests/fixtures/blend/benchcad-sprocket-point-contact"
export HF_HUB_OFFLINE=1
cat > "$capture/cad-local.py" <<'PYTHON'
import gzip
from hashlib import sha256
import importlib
import json
from pathlib import Path
import sys

from arris_gym.census import cadrecode

oracle_path = Path(sys.argv.pop(1))
with gzip.open(oracle_path, 'rt', encoding='utf-8') as stream:
    rows = [json.loads(line) for line in stream]
expected = {entry['stem']: entry['report']['program_sha256'] for entry in rows}
root = Path.home() / '.cache/huggingface/hub/datasets--filapro--cad-recode/snapshots'
paths = sorted((root / cadrecode.REVISION / cadrecode.CONFIG).rglob('*.py'))
found = {path.stem: sha256(path.read_bytes()).hexdigest() for path in paths}
assert len(expected) == len(rows) == len(found) == len(paths) == 968
assert expected == found
print(f'Validated {len(found)} cached source hashes against the pinned oracle rows', flush=True)
cadrecode.download = lambda: paths
sys.path.insert(0, str(Path.cwd() / 'tools'))
runner = importlib.import_module('cq_corpus')
raise SystemExit(runner.main(sys.argv[1:]))
PYTHON
(
  cd "$capture/bench-gym"
  .venv/bin/python -E -s tools/cq_corpus.py --corpus benchcad \
    --slice "$capture/bench/slice.txt" --replay-oracle-rows "$capture/bench/oracle.jsonl.gz" \
    --out-dir "$capture/bench/out" --work-dir "$capture/bench/chunks" --workers 4 --timeout 240
  PYTHONPATH=tools .venv/bin/python -s "$fixture/check_replay.py" "$capture/bench"
  .venv/bin/python "$fixture/analytic_sprocket.py" "$capture/bench/sprocket.py"
)
(
  cd "$capture/cad-gym"
  .venv/bin/python -E -s "$capture/cad-local.py" "$capture/cad/oracle.jsonl.gz" \
    --corpus cadrecode --oracle-rows "$capture/cad/oracle.jsonl.gz" \
    --out-dir "$capture/cad/out" --work-dir "$capture/cad/chunks" --workers 4
)
```

The local CAD-Recode wrapper in the capture reads the `val` snapshot of
`filapro/cad-recode` at `17d554bbc50a23de6cf6a742a3e0ed867f000153`.
It verifies that all 968 stems and the SHA-256 of their source bytes
match the frozen oracle rows, supplies those paths to
`arris_gym.census.cadrecode.download` and calls `tools/cq_corpus.py`'s
`main` with the remaining arguments. The runner reports 967 distinct
oracle source hashes because stems 99 and 146 share one source.

BenchCAD built all 42 programs, with 33 agreements and nine unclassified
outcomes. By stem and source SHA-256, all 42 native body digests and Full
read-back reports match the split-side baseline. Every read-back has
zero violations and zero unchecked rows. The independent sprocket
calculation also repeats.

CAD-Recode built 940 of 968 programs, with 918 agreements, 22
unclassified outcomes, and 28 typed `OpDegenerateError` refusals.
Stem 317 retains that refusal on `+v44` and `+v45`. There were zero
checker failures, internal errors or timeouts. All 968 frozen
oracle rows and all 42 selected BenchCAD oracle rows reproduce
byte for byte. Every fidelity row, keyed by stem and source hash,
matches the split-side baseline after accounting for the new Arris
version field.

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
