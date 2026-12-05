#!/usr/bin/env bash
# Launch pinned acceptance when the harness has no completion notification.
# The new job directory holds sha, job.log and, on completion, exit.status.
#   tools/launch-at-commit.sh <sha> <new-job-directory> <command> [args…]
#   tools/launch-at-commit.sh --wait <job-directory>
set -euo pipefail

if [[ ${1:-} == --wait && $# == 2 ]]; then
  job=$2
  if [[ ! -f $job/completion.lock ]]; then
    echo "launch-at-commit: no completion lock in $job" >&2
    exit 2
  fi
  exec 9<"$job/completion.lock"
  flock -s 9
  if [[ ! -f $job/exit.status ]] || ! IFS= read -r status <"$job/exit.status" ||
     [[ ! $status =~ ^(0|[1-9][0-9]{0,2})$ ]] || (( status > 255 )); then
    echo "launch-at-commit: no valid exit status in $job" >&2
    exit 2
  fi
  exit "$status"
fi

if [[ $# -lt 3 || $1 == --wait ]]; then
  echo "usage: tools/launch-at-commit.sh <sha> <new-job-directory> <command> [args…]" >&2
  echo "       tools/launch-at-commit.sh --wait <job-directory>" >&2
  exit 2
fi
sha=$(git rev-parse --verify "$1^{commit}")
job=$2
shift 2
at_commit="$(dirname "$(realpath "$0")")/at-commit.sh"

command -v setsid >/dev/null
env --default-signal=INT,QUIT true
umask 077
mkdir -- "$job"
job=$(realpath -- "$job")
printf '%s\n' "$sha" >"$job/sha"
exec 9>"$job/completion.lock"
flock -x 9

# A background shell ignores INT and QUIT. Restore the defaults before the
# pinned command starts so Python can install its usual Ctrl-C handler.
# Only the detached verdict writer keeps the completion lock after launch.
setsid env --default-signal=INT,QUIT bash -c '
  job=$1
  shift
  status=0
  "$@" 9>&- || status=$?
  printf "%s\n" "$status" >"$job/exit.status.tmp"
  mv -- "$job/exit.status.tmp" "$job/exit.status"
' launch-at-commit "$job" "$at_commit" "$sha" "$@" </dev/null >"$job/job.log" 2>&1 &
printf '%s\n' "$job"
