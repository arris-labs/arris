#!/usr/bin/env bash
# Reproduce the four historical property chunks on the pinned old tree.
set -euo pipefail

root="$(git rev-parse --show-toplevel)"
tree="$(realpath "${1:?pass the detached historical worktree}")"
out="$(realpath -m "${2:?pass a fresh log directory}")"
test "$(git -C "$tree" rev-parse HEAD)" = f13c1f8513e0f177adc7463d321636e7fc304951
mkdir "$out"
run() {
    local day="$1" shard="$2" chunk="$3" seed="$4" status=0
    local name="$out/dec$day-$shard-$chunk"
    ARRIS_PROPTEST_SEED="$seed" ARRIS_PROPTEST_CASES=5000 ARRIS_PROPTEST_CHUNK="$chunk" \
        "$root/tools/replay-in-worktree.sh" "$tree" cargo nextest run -p arris-ops --test split_prop \
        -E "test(=a_side_is_an_operand_of_every_operation::shard_$shard)" > "$name.log" 2>&1 || status="$?"
    printf '%s\n' "$status" > "$name.status"
    test "$status" = 100
}

dec4=e90c73e27bd79b14730c1a372126017313caf42e60233c927616dd8474cdb5f8
dec5=5f535dda81b1c5d00e384fc73c76a75f4ceab01ca4fe99733eeab8ff91e41496
run 04 1 3 "$dec4" & one=$!
run 04 3 100 "$dec4" & two=$!
run 05 0 135 "$dec5" & three=$!
run 05 2 131 "$dec5" & four=$!
status=0
for job in "$one" "$two" "$three" "$four"; do
    wait "$job" || status=1
done
exit "$status"
