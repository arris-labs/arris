# arris-gym fidelity gaps on arris 0.12.0

Measured by arris-gym against committed reports from CadQuery 2.3.0 and
Open CASCADE 7.9.3.0. The program counts cover the entire pinned corpora.
The Linux x86-64 and aarch64 replays reproduced both fidelity digests.
[Replay run](https://github.com/arris-labs/arris-gym/actions/runs/45990557026)

| Corpus | Programs | Agreements | arris refusals | arris bugs | Licence |
| --- | ---: | ---: | ---: | ---: | --- |
| BenchCAD `code_gen` | 17,900 | 12,791 | 899 | 372 | CC-BY-4.0 |
| CAD-Recode validation | 968 | 893 | 56 | 0 | CC-BY-NC-4.0 |

The BenchCAD report groups the 899 refusals by kernel error kind and
verbatim message. Of these, 643 pair with a valid oracle build and 256
with an invalid one. Of the 372 `arris_bug` rows, 371 pair with a valid
oracle build. The largest bug groups are `clevis_pin` (126),
`shaft_collar` (72), `piston` (56), `propeller` (41), `bellows` (40)
and `bearing_retainer_cap` (24). The pinned table names every stem and
program SHA-256 and records the evidence for each explicit verdict.
[BenchCAD replay and downloads](https://github.com/arris-labs/arris-gym/tree/1d577e97620336a122099bce4d01f66d7b4abe82/tests/fixtures/c2/benchcad)

CAD-Recode's 56 refusals all pair with successful oracle builds. The
report counts 39 `OpDegenerateError`, 10 `OpInternalError` and seven
`OpProfileError` rows. The pinned table records the corresponding stems
and hashes. The kernel's existing CAD-Recode replay findings track later
candidate-wheel observations. [CAD-Recode replay and downloads](https://github.com/arris-labs/arris-gym/tree/1d577e97620336a122099bce4d01f66d7b4abe82/tests/fixtures/c2/cadrecode)

Use the linked fixture READMEs to replay each corpus at its recorded
revision. Start reductions with the comparator's verdict fixture when one
is recorded. The full tables preserve the licence on every row, including
the noncommercial restriction on CAD-Recode.
