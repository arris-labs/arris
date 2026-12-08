#!/usr/bin/env bash
# Check free space for the checkout, verification target and extra build or
# replay paths. Paths may be prospective. Exit 1 below the planning estimate.
#   tools/build-headroom.sh --phase <GiB> <path> [<path>...]
# checks only the supplied paths against that phase's estimate.
set -euo pipefail

minimum=${ARRIS_BUILD_MIN_FREE_GIB:-20}
if [[ ${1:-} == --phase ]]; then
  if (( $# < 3 )); then
    echo "usage: build-headroom.sh --phase <GiB> <path> [<path>...]" >&2
    exit 2
  fi
  minimum=$2
  shift 2
else
  root=$(git rev-parse --show-toplevel)
  set -- "${CARGO_TARGET_DIR:-$root/target}" "$root/target/verify" "$@"
fi
if [[ ! $minimum =~ ^[0-9]+$ ]]; then
  echo "build-headroom: the estimate in GiB must be a whole number" >&2
  exit 2
fi

status=0
for requested in "$@"; do
  path=$(realpath -m -- "$requested")
  while [[ ! -e $path ]]; do path=$(dirname -- "$path"); done
  available=$(df -Pk -- "$path" | awk 'NR == 2 {print $4}')
  if [[ ! $available =~ ^[0-9]+$ ]]; then
    echo "build-headroom: could not read available space for $requested" >&2
    exit 2
  fi
  awk -v available="$available" -v minimum="$minimum" -v path="$requested" '
    BEGIN {
      gib = available / 1048576
      printf "build-headroom: %.1f GiB free for %s (estimate %s GiB)\n", gib, path, minimum
      exit (gib < minimum)
    }' || status=1
done
exit "$status"
