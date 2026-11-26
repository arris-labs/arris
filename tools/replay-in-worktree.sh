#!/usr/bin/env bash
# Run a replay in an existing worktree with a Cargo target local to that tree.
set -euo pipefail
if [ "$#" -lt 2 ]; then
  echo "usage: tools/replay-in-worktree.sh <worktree> <command> [args…]" >&2
  exit 2
fi
tree=$(git -C "$1" rev-parse --show-toplevel)
shift
cd "$tree"
export CARGO_TARGET_DIR="$tree/target/replay"
exec "$@"
