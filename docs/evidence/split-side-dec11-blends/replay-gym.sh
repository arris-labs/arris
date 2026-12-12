#!/usr/bin/env bash
# Run from the Arris checkout with a verified source tip and a fresh output directory.
set -euo pipefail

inputs=$(realpath "$1")
gym_source=$(realpath "$2")
replay=$(realpath -m "$3")
root=$(git rev-parse --show-toplevel)
evidence="$root/docs/evidence/split-side-dec11-blends"
fixture="$root/tests/fixtures/blend/benchcad-sprocket-point-contact"
python=${ARRIS_REPLAY_PYTHON:-/usr/bin/python3.12}
maturin=${ARRIS_REPLAY_MATURIN:-maturin}
bench_pin=fe5a8446823e3e9d144b012dd5b1fc7a4d59708e
cad_pin=90051d8c7f3f08ebb36f6a6a1c92ac60a042d84e
bench_archive=1d577e97620336a122099bce4d01f66d7b4abe82
start=983fbe84983b1d1b94790b1b07d1324e3951cfb4

(cd "$inputs" && sha256sum --check --strict "$evidence/inputs.sha256")
git -C "$root" show "$start:tests/fixtures/blend/benchcad-sprocket-point-contact/replay-slice.txt" \
  | cmp - "$inputs/benchcad-slice.txt"
git -C "$gym_source" show "$bench_archive:tests/fixtures/c2/benchcad/oracle.jsonl.gz" \
  | cmp - "$inputs/benchcad-oracle.jsonl.gz"
git -C "$gym_source" show "$bench_archive:tests/fixtures/c2/benchcad/fidelity.json.gz" \
  | cmp - "$inputs/benchcad-baseline-fidelity.json.gz"
git -C "$gym_source" show "$cad_pin:tests/fixtures/c2/cadrecode/oracle.jsonl.gz" \
  | cmp - "$inputs/cadrecode-oracle.jsonl.gz"

mkdir "$replay"
cd "$root"
git rev-parse HEAD > "$replay/source.sha"
"$maturin" build --release --locked --manifest-path crates/arris-py/Cargo.toml \
  --interpreter "$python" --out "$replay/wheel"
wheels=("$replay"/wheel/*.whl)
[[ ${#wheels[@]} == 1 ]]
wheel=${wheels[0]}
sha256sum "$wheel" > "$replay/wheel.sha256"

setup_gym() {
  local name=$1 pin=$2
  mkdir "$replay/$name" "$replay/$name-gym"
  git -C "$gym_source" archive "$pin" | tar -x -C "$replay/$name-gym"
  cd "$replay/$name-gym"
  uv sync --offline --locked --extra corpus --python "$python"
  if [[ $name == cad ]]; then
    uv sync --offline --locked --project tools/oracle --python "$python"
  fi
  uv pip install --reinstall --no-deps --python .venv/bin/python "$wheel"
  .venv/bin/python -I -c 'import arris; print(arris.__version__, arris.__file__)'
}

export HF_HUB_OFFLINE=1 ARRIS_ORACLE_CACHE=off
(
  setup_gym bench "$bench_pin"
  run="$replay/bench"
  cp "$inputs/benchcad-slice.txt" "$run/slice.txt"
  cp "$inputs/benchcad-oracle.jsonl.gz" "$run/oracle.jsonl.gz"
  cp "$inputs/benchcad-baseline-fidelity.json.gz" "$run/fidelity.json.gz"
  .venv/bin/python -E -s tools/cq_corpus.py --corpus benchcad \
    --slice "$run/slice.txt" --replay-oracle-rows "$run/oracle.jsonl.gz" \
    --out-dir "$run/out" --work-dir "$run/chunks" --workers 4 --timeout 240
  PYTHONPATH=tools .venv/bin/python -s "$fixture/check_replay.py" "$run"
  "$python" "$fixture/analytic_sprocket.py" "$run/sprocket.py"
) > "$replay/bench.log" 2>&1 &
bench_job=$!
(
  setup_gym cad "$cad_pin"
  run="$replay/cad"
  cp "$inputs/cadrecode-oracle.jsonl.gz" "$run/oracle.jsonl.gz"
  # Supply the pinned scorer the cached sources and check every stem and source hash.
  .venv/bin/python -E -s - --corpus cadrecode --oracle-rows "$run/oracle.jsonl.gz" \
    --out-dir "$run/out" --work-dir "$run/chunks" --workers 4 <<'PY'
import gzip
from hashlib import sha256
import json
import os
from pathlib import Path
import sys

from arris_gym.census import cadrecode

sys.path.insert(0, str(Path.cwd() / "tools"))
import cq_corpus

hub = Path(os.environ.get("HF_HUB_CACHE", Path(os.environ.get("HF_HOME", Path.home() / ".cache/huggingface")) / "hub"))
snapshot = hub / "datasets--filapro--cad-recode/snapshots/17d554bbc50a23de6cf6a742a3e0ed867f000153/val"
programs = cadrecode.read_files(sorted(snapshot.rglob("*.py")))
archive = Path(sys.argv[sys.argv.index("--oracle-rows") + 1])
with gzip.open(archive, "rt") as oracle:
    rows = [json.loads(line) for line in oracle]
assert len(programs) == len(rows) == 968
assert {program.stem: sha256(program.text.encode()).hexdigest() for program in programs} == {
    row["stem"]: row["report"]["program_sha256"] for row in rows
}
cadrecode.read = lambda: programs
raise SystemExit(cq_corpus.main())
PY
) > "$replay/cad.log" 2>&1 &
cad_job=$!
bench_exit=0
cad_exit=0
wait "$bench_job" || bench_exit=$?
wait "$cad_job" || cad_exit=$?
printf 'BenchCAD exit %s, CAD-Recode exit %s\n' "$bench_exit" "$cad_exit"
[[ $bench_exit == 0 && $cad_exit == 0 ]]

# Dec 9's reviewed archives cover every verdict, source hash, measure and native digest.
cd "$replay"
sha256sum --check --strict <<'SUMS'
20d861f8d4b34de5565564dc31840242e4ebd6421022b3f1bc932e7bdaf7dcbb  bench/out/oracle.jsonl.gz
c926c9892c5da830204ebeee29ebfa0e8db4f0063e7ac8ad71af14b53d27fc93  bench/out/fidelity.json.gz
3552910ea84b961d0a46cca050368e8e8b78f4f5c51ee03de17695148978283c  bench/benchcad-native.json
023832778e951a7901c1ba1c75d6f11ad0bf83b94266156bec4cbca6b3989bd3  cad/out/oracle.jsonl.gz
cd3a749553af54ec73db87d3033e898ef41679d1b88df5d290adf820076b133b  cad/out/fidelity.json.gz
SUMS
