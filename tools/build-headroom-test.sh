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

output=$(cd "$tmp" && "$root/tools/build-headroom.sh" --phase 5 "$replay")
[[ $output == "build-headroom: 5.0 GiB free for $replay (estimate 5 GiB)" ]]
status=0
"$root/tools/build-headroom.sh" --phase 6 "$replay" >/dev/null || status=$?
[[ $status == 1 ]]
status=0
"$root/tools/build-headroom.sh" --phase 5 2>/dev/null || status=$?
[[ $status == 2 ]]

status=0
ARRIS_BUILD_MIN_FREE_GIB=wrong "$root/tools/build-headroom.sh" 2>/dev/null || status=$?
[[ $status == 2 ]]

# The verification test half checks the active target before invoking Cargo.
git init -q "$tmp/checkout"
mkdir "$tmp/checkout/tools"
cp "$root/tools/"{build-headroom,test-half}.sh "$tmp/checkout/tools/"
cat >"$tmp/checkout/tools/gate.sh" <<'EOF'
#!/usr/bin/env bash
printf 'filter=all()\ncases=16\ndiff_cases=16\ndoc=no\n'
EOF
cat >"$tmp/bin/cargo" <<'EOF'
#!/usr/bin/env bash
printf 'cargo ran\n'
EOF
chmod +x "$tmp/checkout/tools/gate.sh" "$tmp/bin/cargo"
cd "$tmp/checkout"
status=0
output=$(CARGO_TARGET_DIR="$replay" tools/test-half.sh base) || status=$?
[[ $status == 1 && $output == *"estimate 20 GiB"* && $output != *"cargo ran"* ]]
output=$(ARRIS_BUILD_MIN_FREE_GIB=5 CARGO_TARGET_DIR="$replay" tools/test-half.sh base)
[[ $output == *"estimate 5 GiB"* && $output == *"cargo ran"* ]]
echo "build-headroom-test: ok"
