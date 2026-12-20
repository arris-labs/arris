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
