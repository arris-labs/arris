#!/usr/bin/env bash
set -euo pipefail
out=$(realpath -m "$1")
mkdir -p "$out"
export ARRIS_SPLIT_NATIVE_REPLAY=1
jobs=()
replay() {
  ARRIS_PROPTEST_SEED="$2" ARRIS_PROPTEST_CASES=5000 ARRIS_PROPTEST_CHUNK="$4" \
    cargo nextest run -p arris-ops --test split_prop \
    -E "test(=a_side_is_an_operand_of_every_operation::shard_$3)" >"$out/$1-$3-$4.log" 2>&1 &
  jobs+=("$!")
}
replay dec11 8cf7e84e772af381bbdb0fbfa849bc4a11aa576b02ba494abe2a71c4cfafad12 3 72
replay dec11 8cf7e84e772af381bbdb0fbfa849bc4a11aa576b02ba494abe2a71c4cfafad12 0 96
replay dec11 8cf7e84e772af381bbdb0fbfa849bc4a11aa576b02ba494abe2a71c4cfafad12 2 12
replay dec08 83c79fdf587a2227a38a1156b9493155ace8c65f62d1294ae99dff196b8d8bc6 1 13
replay dec09 772ec56887c924a0c593d07bcd7c9d20fc8a2278eb8ee3aa860c285145720df5 3 59
replay dec01 50282632e318d12a748762e16b408ef6de64b4e3c2f987ac1e247a27c9314de7 0 102
replay dec07 b90a0e1b6b84f3d973436d87e3c61bf96bc1e26f0580b07a028a91a1a1325a3d 3 33
replay dec10 5aa6a647a19bb7850d14659588adcaed41ccab02772c51d4c6d1936c0117cd52 0 91
replay dec10 5aa6a647a19bb7850d14659588adcaed41ccab02772c51d4c6d1936c0117cd52 1 117
replay dec10 5aa6a647a19bb7850d14659588adcaed41ccab02772c51d4c6d1936c0117cd52 3 5
replay dec09 772ec56887c924a0c593d07bcd7c9d20fc8a2278eb8ee3aa860c285145720df5 1 58
replay dec09 772ec56887c924a0c593d07bcd7c9d20fc8a2278eb8ee3aa860c285145720df5 2 10

result=0
for job in "${jobs[@]}"; do
  wait "$job" || result=1
done
exit "$result"
