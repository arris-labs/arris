# BenchCAD cross-hole bounds rescore

The [per-stem report](report.json) reconciles 198 historical
`arris_bug` bounds rows from BenchCAD. The replay builds 126 clevis
pins and 72 shaft collars. All 198 pass Full after native read-back
with zero violations and zero unchecked rows. Both the ordinary and
tight queries meet the absolute `1e-6` limit on all six sides. The
largest tight delta is `+1.236316977681895e-7` on `max_z` of
`clevis_pin_015960_s20260505`, consistent with the earlier rounded
maximum of `1.24e-7`. The largest absolute ordinary delta is
`2.0000004496978363e-7`.

| Verdict | Historical archive | Ordinary replay | Tight rescore |
| --- | ---: | ---: | ---: |
| `arris_bug` | 198 | 0 | 0 |
| `unclassified` | 0 | 198 | 198 |

Relative volume and normalized centroid exceed Gym's limits on every
program. Relative area exceeds its limit on 197 programs, with
`shaft_collar_017997_s20260505` the exception. Solid counts agree on
all 198. The independent reductions and the independently integrated
C16 collars cover different programs. The report retains the original
bounds evidence and records each residual measure difference.

## Reproduce the rescore

Use the locked Gym checkout at
`fe5a8446823e3e9d144b012dd5b1fc7a4d59708e` with BenchCAD
`5919f578ab09ec283603a082fab07c7639ab56eb`. The candidate wheel was
built from Arris `54a6338c3ed0f20f9eb8d1cfd528d7e8ee5c6472`.
The oracle and fidelity archives come from Gym
`1d577e97620336a122099bce4d01f66d7b4abe82`.

From the Arris checkout, set `gym` to the absolute path of locked Gym,
with its environment prepared in `.venv`. Build from the candidate
source and keep the wheel for both replays.

```sh
checkout=$(git rev-parse --show-toplevel)
fixture="$checkout/tests/fixtures/query/tight-bounds-cross-hole"
gym_python="$gym/.venv/bin/python"
pin=1d577e97620336a122099bce4d01f66d7b4abe82
replay=$(mktemp -d)
frozen="$replay/frozen"
mkdir "$frozen"
test "$(git -C "$gym" rev-parse HEAD)" = fe5a8446823e3e9d144b012dd5b1fc7a4d59708e
git -C "$gym" show "$pin:tests/fixtures/c2/benchcad/fidelity.json.gz" > "$frozen/fidelity.json.gz"
git -C "$gym" show "$pin:tests/fixtures/c2/benchcad/oracle.jsonl.gz" > "$frozen/oracle.jsonl.gz"
arris_sha=$(git -C "$checkout" rev-parse 54a6338c3ed0f20f9eb8d1cfd528d7e8ee5c6472)
src="$replay/arris-source"
git -C "$checkout" archive "$arris_sha" > "$replay/arris-source.tar"
mkdir "$src"
tar -xf "$replay/arris-source.tar" -C "$src"
(
  cd "$src/crates/arris-py"
  maturin build --release --locked -o "$replay/wheel" -i "$gym_python"
)
set -- "$replay"/wheel/*.whl
wheel=$1
uv pip install --python "$gym_python" --reinstall --no-deps "$wheel"
cd "$gym"
PYTHONPATH=tools "$gym_python" -s "$fixture/rescore.py" \
  --fidelity "$frozen/fidelity.json.gz" --oracle "$frozen/oracle.jsonl.gz" --out "$replay/full"
PYTHONPATH=tools "$gym_python" -s "$fixture/report.py" --capture "$replay/full" \
  --arris-sha "$arris_sha" --wheel "$wheel" --out "$replay/report.json"
```

The audit uses a 30 s sandbox deadline and writes the input slice,
paired measurements and retained native bodies under `full/`.
A worker checker failure records the stem, Full stage, and Gym's
violation rows. Regenerating the report with the original capture and
original wheel reproduces the committed report byte for byte. The
report embeds the wheel SHA-256. A wheel built from the clean archive
can have a different digest because the archive excludes local
`.pyc` files. For a fresh replay, compare the per-stem rows and summary.

| Replay input | SHA-256 |
| --- | --- |
| Candidate wheel | `873ed468a11286b205d2b02ef430032e8f0a557d9e1d6547005b47a402880591` |
| Pinned fidelity archive | `1ecd08b9e7134af41ee5ec0e62b4dbfa22c81867f494f372810de3ccdefc6620` |
| Pinned oracle archive | `dbe87e0dc897e0d2eaf505a34a26f5503a4f2b1c24a4d5abefff78fc58961a8d` |
| Sorted, newline-terminated 198-row slice | `8fa4a057923e6b3ee9967258b03188e213a803aa792efc527aff223df82cdd5a` |

## Bounds probes

Run from the Arris checkout.

```sh
cargo nextest run -p arris --test corpus \
  -E 'test(=query_tight_bounds_cross_hole) | test(=query_tight_bounds_clevis_pin)'
tools/py-test.sh tests/test_queries.py \
  -k 'tight_bounds_of_a_shaft_collar or tight_bounds_of_a_clevis_pin or tight_bounds_checks_handle_ownership_and_accepts_controls'
```

All three Python probes pass, covering the collar and pin bounds, handle
ownership, and interruption controls.

The Rust reductions match their independent boxes and pinned Open
CASCADE records within `1e-6`. The radius-2, height-2 cylinder reaches
`[-2, -2, 0]` and `[2, 2, 2]`. The chamfered pin reaches
`[-5.94, -21.385, -5.94]` and `[5.94, 21.385, 5.94]`.

## C16 continuity

Keep the same installed wheel and follow the
[pinned 42-row replay](../../blend/benchcad-sprocket-point-contact/README.md#pinned-42-row-replay)
with fresh output and chunk directories. The corpus run uses Gym's
ordinary bounds query. The follow-up audit uses the pinned acceptance
comparisons, including the independent checks for the seven collars,
one I-beam and the sprocket.

```sh
c16=$(mktemp -d)
c16_fixture="$checkout/tests/fixtures/blend/benchcad-sprocket-point-contact"
cp "$c16_fixture/replay-slice.txt" "$c16/slice.txt"
cp "$frozen/fidelity.json.gz" "$frozen/oracle.jsonl.gz" "$c16/"
cd "$gym"
"$gym_python" -E -s tools/cq_corpus.py --corpus benchcad \
  --slice "$c16/slice.txt" --replay-oracle-rows "$c16/oracle.jsonl.gz" \
  --out-dir "$c16/out" --work-dir "$c16/chunks" --workers 4 --timeout 240
PYTHONPATH=tools "$gym_python" -s "$c16_fixture/check_replay.py" "$c16"
python3 "$c16_fixture/analytic_sprocket.py" "$c16/sprocket.py"
```

All 42 builds pass Full after native read-back with zero violations and
zero unchecked rows. The 33 agreements and nine unclassified outcomes
meet the pinned acceptance comparisons. The slice, oracle table,
fidelity table, fidelity archive and native Full report match the
[contact 317 baseline](../../regression/cad-recode-sketch-contact-317/README.md#acceptance-replay).
The Full report includes every stem's native body SHA-256. Hashing the
42 retained bodies reproduces all 42 recorded values.

| Continuity artifact | SHA-256 |
| --- | --- |
| 42-row slice | `05ef942843acdc1a147d6266d0ebaad05089fc4cd94f53da007268bed9745c5c` |
| Replayed oracle table digest | `7b9ffcd9f558301422ffa0feb98c8b54b52e8dbdda4bb767baa240bea7ce646e` |
| Candidate fidelity table digest | `a62c0699c319ee9be5ef401f4e585dc6f0aa8b74270a1a75344ffd2ecdcc0fec` |
| Candidate fidelity archive | `111bae05ed6d6503c8a1136437133cf7e2103737ad6eaa79fa8dc3700dfa68e4` |
| Native Full report | `3552910ea84b961d0a46cca050368e8e8b78f4f5c51ee03de17695148978283c` |
