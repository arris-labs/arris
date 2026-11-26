#!/usr/bin/env bash
# Exercise the replay and verification targets on two revisions.
set -euo pipefail
tools=$(dirname "$(realpath "$0")")
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
cd "$scratch"
git init -q -b main
git config user.email test@example.com
git config user.name test
printf 'baseline\n' > marker
git add marker
git commit -qm baseline
baseline="$scratch/baseline checkout"
git worktree add -q --detach "$baseline" HEAD
printf 'candidate\n' > marker
git commit -qam candidate

export CARGO_TARGET_DIR="$scratch/target/verify"
export ARRIS_GATE_SCOPE=off
record='mkdir -p "$CARGO_TARGET_DIR" && cp marker "$CARGO_TARGET_DIR/marker"'
"$tools/at-commit.sh" HEAD sh -ec "$record"
"$tools/replay-in-worktree.sh" "$baseline" sh -ec "$record"
[ "$(cat "$baseline/target/replay/marker")" = baseline ]
[ "$(cat "$CARGO_TARGET_DIR/marker")" = candidate ]

echo "replay-in-worktree-test: ok"
