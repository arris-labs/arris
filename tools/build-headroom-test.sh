#!/usr/bin/env bash
# A low-space result includes every requested filesystem, including paths
# that the replay or Cargo has yet to create.
set -euo pipefail

root=$(git rev-parse --show-toplevel)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/bin" "$tmp/replay space"
cat >"$tmp/bin/df" <<'EOF'
#!/usr/bin/env bash
printf 'Filesystem 1024-blocks Used Available Capacity Mounted on\n'
case "$3" in
  "$REPLAY_MOUNT") printf 'replay 52428800 47185920 5242880 90%% %s\n' "$3" ;;
  *) printf 'build 52428800 10485760 41943040 20%% %s\n' "$3" ;;
esac
EOF
chmod +x "$tmp/bin/df"
export PATH="$tmp/bin:$PATH" REPLAY_MOUNT="$tmp/replay space"
export CARGO_TARGET_DIR="$tmp/new target/cargo"
export ARRIS_BUILD_MIN_FREE_GIB=20

output=$("$root/tools/build-headroom.sh")
grep -Fq "40.0 GiB free for $CARGO_TARGET_DIR" <<<"$output"
grep -Fq "40.0 GiB free for $root/target/verify" <<<"$output"

replay="$REPLAY_MOUNT/new/capture"
status=0
output=$("$root/tools/build-headroom.sh" "$replay") || status=$?
[[ $status == 1 ]]
grep -Fq "5.0 GiB free for $replay" <<<"$output"
ARRIS_BUILD_MIN_FREE_GIB=5 "$root/tools/build-headroom.sh" "$replay" >/dev/null

status=0
ARRIS_BUILD_MIN_FREE_GIB=wrong "$root/tools/build-headroom.sh" 2>/dev/null || status=$?
[[ $status == 2 ]]
echo "build-headroom-test: ok"
