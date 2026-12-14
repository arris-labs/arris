#!/usr/bin/env bash
# Run from Arris 24dc0907 with the pinned Gym checkout available for its bytes.
set -euo pipefail
record=$(cd "$(dirname "$0")" && pwd)
gym=$(cd "${ARRIS_GYM_CHECKOUT:-../arris-gym}" && pwd)
out=${ARRIS_PROBE_OUT:-target/benchcad-compound-diagnostic}
archives="$gym/tests/fixtures/benchcad-compound-targets/exports"
test "$(git rev-parse HEAD)" = 24dc09071623e80948a97bb230a9db8974dd7dc5
test "$(git -C "$gym" rev-parse HEAD)" = e9659b886354243a2042271335a1b11eaf122727
(cd "$archives" && sha256sum --check --strict "$record/SHA256SUMS")
mkdir -p "$out"
cargo build --locked --release -p arris --message-format json >"$out/cargo.json"
rlib=$(python3 - "$out/cargo.json" <<'PY'
import json
import sys

with open(sys.argv[1]) as messages:
    for line in messages:
        message = json.loads(line)
        if (message.get("reason") == "compiler-artifact"
                and message["target"]["name"] == "arris"):
            artifact = next(name for name in message["filenames"] if name.endswith(".rlib"))
            print(artifact)
            break
    else:
        sys.exit("release arris artifact was not found")
PY
)
rustc --edition 2024 -O -L "dependency=$(dirname "$rlib")/deps" --extern "arris=$rlib" \
    "$record/diagnose.rs" -o "$out/probe"

run() {
    local stem=$1 variant=$2 result
    gzip -dc "$archives/${stem}_s20260505.step.gz" >"$out/$stem.step"
    if timeout 600 prlimit --as=536870912 "$out/probe" "$out/$stem.step" "$variant" \
        >"$out/$stem-$variant.txt" 2>&1; then
        result=0
    else
        result=$?
        failed=1
    fi
    printf '%s %s exit=%s\n' "$stem" "$variant" "$result"
}
failed=0
for stem in flat_link_009653 knob_008648 torus_link_017596; do
    run "$stem" original
done
for variant in original-plates snapped plate-and-box; do
    run hollow_tube_013566 "$variant"
done
exit "$failed"
