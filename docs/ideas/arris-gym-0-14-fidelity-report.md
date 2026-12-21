# arris-gym fidelity gaps on arris 0.14.0

The pinned BenchCAD and CAD-Recode fidelity replays compare arris 0.14.0
against committed CadQuery 2.3.0 and Open CASCADE 7.9.3.0 reports. x86-64
and aarch64 matched both fidelity digests. Both corpora recorded zero
timeouts and zero unclassified rows.
[Replay evidence](https://github.com/arris-labs/arris-gym/blob/3988f7c8acf5afe60ce34eb92fa1aef8e52f4614/docs/reports/arris-0.14.0.md#cross-architecture-verification)

| Corpus | Programs | Agreements | arris refusals | arris bugs | Licence |
| --- | ---: | ---: | ---: | ---: | --- |
| BenchCAD `code_gen` | 17,900 | 13,106 | 592 | 54 | CC-BY-4.0 |
| CAD-Recode validation | 968 | 918 | 28 | 0 | CC-BY-NC-4.0 |

The row-level evidence remains in the pinned fidelity tables. The arris
reports group refusals by kind and verbatim message and list the bug rows
with their program hashes and available reductions. Use the fixture
README beside each report for the corpus revision and replay commands.
[BenchCAD table and arris report](https://github.com/arris-labs/arris-gym/tree/3988f7c8acf5afe60ce34eb92fa1aef8e52f4614/tests/fixtures/c2/benchcad) ·
[CAD-Recode table and arris report](https://github.com/arris-labs/arris-gym/tree/3988f7c8acf5afe60ce34eb92fa1aef8e52f4614/tests/fixtures/c2/cadrecode)

Separate replay reductions cover [bounds and tessellation](arris-gym-0-14-bounds-and-tessellation.md),
[compound target failures](benchcad-compound-target-kernel-failures.md),
[CAD-Recode STEP admission](cadrecode-step-readback-and-contact.md),
[CAD-Recode prediction tessellation](../evidence/backlog/cadrecode-prediction-score-tessellation.md),
and the Cadrille [sketch union](cadrille-sketch-union-checker.md) and
[curved cutout](cadrille-curved-cutout-arrangement.md).
