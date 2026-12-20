# BenchCAD compound separation cost

Arris baseline `3fd09c8768d24c4586915e8c3ac16faa1490c28b`,
Gym fixture pin `2f0626a56a733decac4deaec9da37a16ab02f434`.
The [complete baseline results](baseline.txt) record interference on
solids 0 and 1 in file order. Both operand orders are recorded for each
hinge. The five BenchCAD exports match their manifest's decompressed
file SHA-256. The hinge inputs are the Arris query fixtures.

Each process ran a release build with a 30 s time limit and a 512 MiB
address-space limit. The instrumented baseline returned identical
results. It counted successful domain constructions only at candidate
evaluation sites.

| Input | First builds | Repeat builds | Distance steps |
| --- | ---: | ---: | ---: |
| Gridfinity 003403 | 13 | 819 | 6688 |
| Impeller 002257 | 47 | 3097 | 32028 |
| Impeller 007795 | 56 | 4392 | 42240 |
| Spur gear 000005 | 122 | 9783 | 111427 |
| Spur gear 000825 | 14 | 6512 | 96596 |


## Release comparison
The instrumented cached build constructed exactly one successful domain
per visited face on all five BenchCAD rows. Its construction counts
matched the first-build column above.

The same probe opened each STEP with default options and timed public
`interference` after reading. It ran three fresh processes per input per
revision under the baseline limits. A poll counted work in both revisions.
The full results matched [the uncached record](baseline.txt) exactly.
Hinge step counts cover the full interference call. The other rows
return `Apart` directly from distance.

Times are medians with observed ranges in milliseconds. Peak RSS is the
maximum per input over the three processes in KiB and includes STEP
reading. Both hinge orders run in each hinge process and share its RSS.
Local build activity overlapped some measurements. The table records the
observations without treating the ratios as a machine-independent speedup.

| Input | Order | Steps | Baseline ms (range) | Cached ms (range) | Baseline KiB | Cached KiB |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| gridfinity_bin_003403_s20260505 | 0, 1 | 6688 | 2.71 (2.63–3.93) | 1.90 (1.85–1.91) | 8672 | 8808 |
| hinge-end | 0, 1 | 3651 | 186.98 (174.36–226.05) | 39.63 (38.82–40.01) | 15100 | 16952 |
| hinge-end | 1, 0 | 3651 | 178.61 (164.68–212.07) | 36.35 (36.06–37.81) | 15100 | 16952 |
| hinge-middle | 0, 1 | 3651 | 166.09 (165.24–220.00) | 42.18 (39.15–57.78) | 15316 | 15708 |
| hinge-middle | 1, 0 | 3651 | 182.25 (163.61–206.94) | 35.85 (35.42–52.58) | 15316 | 15708 |
| impeller_002257_s20260505 | 0, 1 | 32028 | 3386.34 (2416.21–3973.60) | 120.37 (116.33–124.62) | 32748 | 51792 |
| impeller_007795_s20260505 | 0, 1 | 42240 | 5596.34 (5418.27–7542.45) | 123.19 (120.29–132.01) | 33944 | 47576 |
| spur_gear_000005_s20260507 | 0, 1 | 111427 | 4429.46 (4015.78–5535.74) | 195.61 (189.42–212.00) | 51988 | 62064 |
| spur_gear_000825_s20260505 | 0, 1 | 96596 | 6875.22 (5426.19–7535.76) | 196.82 (191.41–216.25) | 59136 | 81516 |


## Gym admission

The [replay comparison](gym.json) records worker durations separately
from admission verdicts for one release wheel per revision. Both runs
used the same host, pinned Gym checkout, locked Python 3.12 environment
and one worker. All five rows passed at 30 s with identical body hashes,
counts and measures. The 5 s replay passed two rows on the baseline and
five with domain reuse. Each of the three changed rows timed out on the
baseline. These are the observed outcomes of this run under the shared
deadline. The calibrated historical replay already admitted all five.

From a scratch checkout of Gym at the pin above, use the
[release wheel procedure](../../../tests/fixtures/regression/step-hinge-tangency/README.md#final-acceptance)
to install each Arris build in turn. Run the default one-worker replay
with the scratch checkout's locked interpreter and fresh output paths.

```bash
bundle=tests/fixtures/benchcad-compound-targets
ids=(gridfinity_bin_003403_s20260505 impeller_002257_s20260505
     impeller_007795_s20260505 spur_gear_000005_s20260507 spur_gear_000825_s20260505)
args=()
for id in "${ids[@]}"; do args+=(--stem "$id"); done
for limit in 30 5; do
  .venv/bin/python tools/benchcad/compound_targets.py replay --bundle "$bundle" \
    --out "$(mktemp -d)/rows" --target-timeout "$limit" "${args[@]}"
done
```
