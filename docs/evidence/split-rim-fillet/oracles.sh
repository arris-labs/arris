#!/usr/bin/env bash
# From the repository root with tools/oracle's locked environment.
set -euo pipefail
export PYTHONPATH=tools/oracle
oracle=tools/oracle/.venv/bin/python
replay=docs/evidence/split-side-dec11-blends/replay_oracles.py
root=tests/fixtures/regression
for draw in 13-2-35 12-1-17 13-0-91 13-1-110 14-1-52; do
    fixture="$root/split-side-dec$draw"
    "$oracle" tools/oracle/expected.py "$fixture"
    "$oracle" "$replay" "$fixture" > "$fixture/occt.json"
done
fixture="$root/split-side-dec13-0-91"
record=$(mktemp)
trap 'rm -f "$record"' EXIT
for variant in default nominal; do
    native="$fixture/nx/split-side-dec13-0-91-$variant"
    "$oracle" "$replay" "$fixture" --nx-case "$native" > "$fixture/nx-$variant.json"
    jq 'def measures: {volume, area, centroid, inertia};
        {source: (.nx.version + " build " + .nx.build), run: .nx.journal,
         scale: 100, accuracy: .result.accuracy, operand: (.import | measures)}
        + (.result | measures)' "$native/nx.json" > "$record"
    "$oracle" tools/oracle/second_oracle.py "$record" "$fixture" --variant "$variant"
done
