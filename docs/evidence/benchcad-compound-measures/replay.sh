#!/usr/bin/env bash
# Run from Arris 24dc0907 with sibling arris-gym e9659b88 and its locked venv.
set -eu
record=$(cd "$(dirname "$0")" && pwd)
d=$(mktemp -d)
trap 'rm -rf "$d"' EXIT
cp "$record/probe.py" "$d/"
gym=$(cd "${ARRIS_GYM_CHECKOUT:-../arris-gym}" && pwd)
test "$(git -C "$gym" rev-parse HEAD)" = e9659b886354243a2042271335a1b11eaf122727
(cd "$gym/tests/fixtures/benchcad-compound-targets/exports" && sha256sum --check --strict "$record/SHA256SUMS")
export OPENBLAS_NUM_THREADS=1 PYTHONDONTWRITEBYTECODE=1 PYTHONPATH="$gym/src"
export PYO3_PYTHON="$gym/.venv/bin/python"
cargo build --locked --release -p arris-py --features extension-module
mkdir -p "$d/arris"
cp crates/arris-py/python/arris/*.py "$d/arris/"
cp -R crates/arris-py/python/arris/build "$d/arris/"
cp target/release/libarris_py.so "$d/arris/_arris.abi3.so"
for stem in flat_link_009653 knob_008648 torus_link_017596 hollow_tube_013566; do
  timeout 600 "$PYO3_PYTHON" "$d/probe.py" "$gym/tests/fixtures/benchcad-compound-targets/exports/${stem}_s20260505.step.gz"
done
