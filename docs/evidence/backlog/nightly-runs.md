# Nightly reviews and replay inputs

Run records serve the [findings](../../BACKLOG.md#findings). They include
review coverage, job and artifact links, commits, seeds and replay chunks.

## November 22–30

C13 selection reviewed the available artifacts from four completed
Nightlies. The 2026-11-23 differential job
[`137639038202`](https://github.com/arris-labs/arris/actions/runs/45158930788/job/137639038202)
concluded failure. Its JUnit was missing, its logs were unavailable, and
the job API identified no failed step. Selection held the marker at
11-22 and used the available evidence from later runs.

At the retainer plate selection (2026-11-27), the 11-23 differential
artifact was still absent and the job log endpoint returned HTTP 404.
The 11-26 run below is the latest completed one. Its bench, fuzz and
differential jobs passed. Three property jobs were red for recurrences
recorded below, and real-parts was red for the CTC-02 counts disagreement.

At the notched arc selection (2026-11-27), the Nightly list still ended
at 11-26. The 11-23 differential artifact remained absent and the log
endpoint still returned HTTP 404. The contiguous marker stayed at 11-22.

At the left-edge cut selection (2026-11-27),
[`45985475560`](https://github.com/arris-labs/arris/actions/runs/45985475560)
was in progress. The 11-26 run remained the latest completed run. The
11-23 differential JUnit was still absent and the log endpoint returned
HTTP 404 again. The contiguous marker stayed at 11-22.

At the edge and vertex contact selection, `45985475560` had completed.
Bench, fuzz and differential passed. `blend-seam-high+ops-rest` was red
for the chained tangent-boss fuse, `boolean-crossing+workspace-rest`
for the NURBS grid and twin assertions, and `real-parts` for the counts
disagreement below. The other property jobs passed with the known
signatures recorded under their findings. The 11-23 differential JUnit
was still absent and the job log endpoint still returned HTTP 404. The
contiguous marker stayed at 11-22.

At the dangling-section union selection (2026-11-28), the 11-27 Nightly
was still the latest completed run. The 11-23 differential artifact was
still absent and the job log endpoint again returned HTTP 404. The
contiguous marker stayed at 11-22.

The C13 checkpoint reviewed the five completed runs after 11-22. The
[11-23 differential check annotation](https://github.com/arris-labs/arris/actions/runs/45158930788/job/137639038202)
reports that the hosted runner lost communication with the server. The
job API shows nextest in progress when the job failed and JUnit upload
and triage pending. The job is accounted for under the named exclusion
`hosted-runner-lost-communication`. The differential's test results
from that run are unavailable.

Across 11-23 through 11-27, 64 JUnit reports and five real-part
reports account for the other 20 failing jobs. This covers 13 property
jobs, two differential jobs and five occurrences of the [CTC-02
survey finding](../../BACKLOG.md#ctc-02-ap242-e2-survey-timeout-and-drill-counts). The same
review checked known signatures in green jobs. All bench and fuzz jobs
passed. The [11-28 run](https://github.com/arris-labs/arris/actions/runs/46135104871)
was still in progress at this review.

The first C14 selection reviewed all 13 JUnit reports and the real-part
report from 11-28. Bench, fuzz and differential passed. The two red
property jobs reported a repeated tangent-boss arrangement fault and a
torus turning-point refusal. Real-parts was red for the CTC-02 drill
counts. Known signatures in green jobs are recorded below. The
[11-29 run](https://github.com/arris-labs/arris/actions/runs/46251923125)
was still in progress at selection.

The bucket selection reviewed all 13 JUnit reports and the 11-29
real-part report. Bench, differential and four fuzz targets passed.
`fuzz (body_read)` ran past the job's four-hour limit during `cargo
fuzz run`. The job's annotation accounts for the cancellation under
`fuzz-job-time-limit`. The run has no crash artifact for that job.
Two property jobs were red for the chained tangent-boss turn and the
rational-curve bounds assertion below. Real-parts was red for the
CTC-02 survey timeout. The known property signatures are recorded
under their findings.
[Cancelled fuzz job](https://github.com/arris-labs/arris/actions/runs/46251923125/job/141311846988)

The C14 checkpoint reviewed all 13 JUnit reports and the 11-30
real-part report. Bench, differential and four fuzz targets passed.
The [body-read fuzz job](https://github.com/arris-labs/arris/actions/runs/46410379211/job/141819436651)
was cancelled during `cargo fuzz run`. The job annotation reports the
four-hour execution limit, so `fuzz-job-time-limit` accounts for the
cancellation. The run has no crash artifact for the job. The two red
property jobs repeated the [tangent-boss dangling edge](../../BACKLOG.md#face-arrangement-is-not-a-subdivision-in-split-and-multi-tool-properties)
in `blend-seam-high+ops-rest` and the [rational-curve bounds assertion](../../BACKLOG.md#tight-bounds-of-a-trimmed-rational-curve-exceed-sampled-extremum)
in `boolean-crossing+workspace-rest`.
Real-parts was red for the [CTC-02 survey timeout](../../BACKLOG.md#ctc-02-ap242-e2-survey-timeout-and-drill-counts).
Nightly triage flags two signatures outside its known list. Both
match earlier findings. The finding blocks also record the 16
known property failures, including six in the red workspace-rest job.

| Nightly run | Main commit | Property and differential seed |
|---|---|---|
| [`45009073945`](https://github.com/arris-labs/arris/actions/runs/45009073945) (11-22) | `f36198c57397c886461f049192a89cb3b52bbf5c` | `df8e31284b7270530f6b0c4ef892509a2228c765cf5c609e4198670a7ed787e0` |
| [`45158930788`](https://github.com/arris-labs/arris/actions/runs/45158930788) (11-23) | `4408202aa415c12134241461bcc128a94ef987f9` | `f09b63beda3ca17a3ef6df924d251ace32f79abab7bc9f5a4cad14ffc75a1d0f` |
| [`45393678202`](https://github.com/arris-labs/arris/actions/runs/45393678202) (11-24) | `4408202aa415c12134241461bcc128a94ef987f9` | `a433c8ba83101c75c5b5b9199a033e85a6b3d665ef460418c99e77abffb6fded` |
| [`45602865976`](https://github.com/arris-labs/arris/actions/runs/45602865976) (11-25) | `4408202aa415c12134241461bcc128a94ef987f9` | `059da136dbf487af96e836ebb9e751b446402f1865b6089b797505d77749ae92` |
| [`45805317439`](https://github.com/arris-labs/arris/actions/runs/45805317439) (11-26) | `4408202aa415c12134241461bcc128a94ef987f9` | `e472dc53b936ab404a8bab0bdc186d249d298975cabf26e63ecb8ebd08feb24a` |
| [`45985475560`](https://github.com/arris-labs/arris/actions/runs/45985475560) (11-27) | `4408202aa415c12134241461bcc128a94ef987f9` | `1630c263a1ca99d273e4319092f2eb6bc265dc208988f8d49db60a24ebed4d42` |
| [`46135104871`](https://github.com/arris-labs/arris/actions/runs/46135104871) (11-28) | `4408202aa415c12134241461bcc128a94ef987f9` | `4c0d617c974a763f9f8f3bc12947409d1ac8da48216a58e4f2c41d85a0735141` |
| [`46251923125`](https://github.com/arris-labs/arris/actions/runs/46251923125) (11-29) | `d2a8cda27dfe03dce08679e16b9ac75950e9d248` | `86009cc361823fe705c2609f1be27298d949f513fba96aa7114f7b9b79eeffca` |
| [`46410379211`](https://github.com/arris-labs/arris/actions/runs/46410379211) (11-30) | `d2a8cda27dfe03dce08679e16b9ac75950e9d248` | `e0b7c44611a45c9d5d063bcbe6cd59728fd22547b001f20631d3fa8a6a18af17` |

The following finding updates use these run dates and commits. Use the
row's `ARRIS_PROPTEST_SEED`, `ARRIS_PROPTEST_CASES=5000` and the named
`ARRIS_PROPTEST_CHUNK` for a property, or `ARRIS_DIFF_CASES=1000` and
`ARRIS_ORACLE_CACHE=off` for a differential. The run's `junit-*`
artifacts carry the original test, report and failing input.

## December 1

C15 opening review (2026-12-02): the [Dec 1 run](https://github.com/arris-labs/arris/actions/runs/46724009680)
on `263156f1829bb8138973d1eb23c06f9a3869924d` is still in progress.
The five differential tests and four fuzz jobs pass, and bench reports
zero shared cases past 3×. Real-parts repeats the known [CTC-02 drill-count
disagreement](../../BACKLOG.md#ctc-02-ap242-e2-survey-timeout-and-drill-counts) and seven
existing waits.

At dovetail selection, the Dec 1 run is still in progress. The five
available JUnit reports have no new triage signature. The
`boolean-quadric+split` job repeats four
[split-side blend failures](../../BACKLOG.md#split-side-of-a-body-is-not-an-operand-clean-at-full)
and one [split area disagreement](../../BACKLOG.md#split-sides-differ-from-the-body-by-1e-8).
The other four reports contain zero failures. Body-read fuzz and the
remaining property jobs are still in flight, so the contiguous reviewed
marker stays at Nov 30.

At uniform body scale selection, the Dec 1 run had completed. The
review covers all 13 JUnit reports and the real-part report. Bench,
differential and four fuzz targets passed. The
[body-read fuzz job](https://github.com/arris-labs/arris/actions/runs/46724009680/job/142916837605)
hit its four-hour limit during `cargo fuzz run` and has no crash
artifact. The C15 review records a coverage exclusion for that job.
Real-parts repeated the counts disagreement and seven waits above.
The marker advances to Dec 1.

Of 25 property failures, 21 match the known list. Replay uses the
seed below with 5000 cases and the indicated shard and chunk.

| Finding | Dec 1 draws |
|---|---|
| [Split-side blend Full check](../../BACKLOG.md#split-side-of-a-body-is-not-an-operand-clean-at-full) | shard/chunk pairs 0/102, 1/11, 2/12, 3/89 |
| [Split area](../../BACKLOG.md#split-sides-differ-from-the-body-by-1e-8) | shard 1, chunk 102 |
| [Oblique blend unchecked](../../BACKLOG.md#blend-properties-leave-s5-undecided) | shard/chunk pairs 1/50 and 2/95 |
| [Cusp corner torus pair](../../BACKLOG.md#cusp-corner-complement-fillets-no-closed-form-torus-pair) | shard/chunk pairs 0/236 and 1/225 |
| [Analytic twins](../../BACKLOG.md#nurbs-twin-and-spline-equalities-fail) | equality at shard 2, chunk 64 |
| [Sweep S5](../../BACKLOG.md#sweep-props-leave-faces-crossing-away-from-their-edges) | checker property shard 1, chunk 7 |
| [Timeouts](../../BACKLOG.md#nightly-tests-time-out-at-four-hours) | sweep STEP shard 1 and `every_other_pair_is_unsupported` |
| [Extrema](../../BACKLOG.md#extrema-surfaces-and-neighbours-fail-on-nurbs-grids) | `random_nurbs_pairs::n3` 65, `nurbs_feet::n0/n1/n2` 13/42/122, `random_pairs::s3` 127 |
| [Torus traces](../../BACKLOG.md#nurbs-trace-and-section-properties) | horn/spindle chunk 191 and torus/cone chunk 309 |
| [Plane intersection origin](../../BACKLOG.md#two-random-planes-line-origin-off-the-frame) | chunk 528 |

Triage also flags four signatures outside the known list. Local chunk
replays reproduce the [tangent-bore arrangement fault](../../BACKLOG.md#face-arrangement-is-not-a-subdivision-in-split-and-multi-tool-properties),
the [analytic twin fit limit](../../BACKLOG.md#nurbs-twin-and-spline-equalities-fail)
and the [CDT area mismatch](../../BACKLOG.md#cdt-area-mismatch-for-a-star-with-a-hole).
The [meridian twin checker panic and timeout](../../BACKLOG.md#meridian-twin-blend-reports-invalid-edge-ranges)
has a checker report and shard in the artifact. The C15 checkpoint
replays the checker panic on shard 6, chunk 2.

## December 3–7

| Nightly run | Main commit | Property and differential seed |
|---|---|---|
| [`46724009680`](https://github.com/arris-labs/arris/actions/runs/46724009680) (12-01) | `263156f1829bb8138973d1eb23c06f9a3869924d` | `50282632e318d12a748762e16b408ef6de64b4e3c2f987ac1e247a27c9314de7` |
| [`47003281338`](https://github.com/arris-labs/arris/actions/runs/47003281338) (12-03) | `f13c1f8513e0f177adc7463d321636e7fc304951` | `3efe4bf19de852e6d576009d86c39f6573e0ce708b388a3a9bdc73e8f6cab8e5` |
| [`47257112183`](https://github.com/arris-labs/arris/actions/runs/47257112183) (12-04) | `f13c1f8513e0f177adc7463d321636e7fc304951` | `e90c73e27bd79b14730c1a372126017313caf42e60233c927616dd8474cdb5f8` |
| [`47510597776`](https://github.com/arris-labs/arris/actions/runs/47510597776) (12-05) | `f13c1f8513e0f177adc7463d321636e7fc304951` | `5f535dda81b1c5d00e384fc73c76a75f4ceab01ca4fe99733eeab8ff91e41496` |

Tangent-bore plan selection reviewed all 13 JUnit reports and the
real-part and bench reports from Dec 3. Triage matched 13 failures
to the known list and reported three unmatched signatures. Local
chunk replays matched all three. Two extend the [face arrangement
finding](../../BACKLOG.md#face-arrangement-is-not-a-subdivision-in-split-and-multi-tool-properties)
and one extends the [extrema finding](../../BACKLOG.md#extrema-surfaces-and-neighbours-fail-on-nurbs-grids).
The real-part report repeats the [CTC-02 AP242 survey timeout](../../BACKLOG.md#ctc-02-ap242-e2-survey-timeout-and-drill-counts)
and the seven named waits. The bench report has zero shared cases past
3×. Four fuzz jobs passed. The [body-read job](https://github.com/arris-labs/arris/actions/runs/47003281338/job/143901461514)
was cancelled during `cargo fuzz run` after about four hours and skipped
artifact upload. The review counts that job as a coverage exclusion.

| Finding | Dec 3 known reports |
|---|---|
| [Analytic twins](../../BACKLOG.md#nurbs-twin-and-spline-equalities-fail) | Shard 0, chunk 74 |
| [Oblique blend unchecked](../../BACKLOG.md#blend-properties-leave-s5-undecided) | Shard 2, chunk 22 |
| [Sweep STEP timeout](../../BACKLOG.md#nightly-tests-time-out-at-four-hours) and [sweep S5](../../BACKLOG.md#sweep-props-leave-faces-crossing-away-from-their-edges) | Shard 3 for both, S5 chunk 7 |
| [Extrema](../../BACKLOG.md#extrema-surfaces-and-neighbours-fail-on-nurbs-grids) | `nurbs_feet::n0/n2` chunks 95 and 165, `random_pairs::s2` chunk 43 |
| [Torus traces](../../BACKLOG.md#nurbs-trace-and-section-properties) | Horn/spindle chunk 18 |
| [Split-side blend Full check](../../BACKLOG.md#split-side-of-a-body-is-not-an-operand-clean-at-full) | Shard/chunk pairs 0/18, 2/21 and 3/100 |
| [Differential counts](../../BACKLOG.md#differential-multi-tool-disagreements) and [cut-many counts](../../BACKLOG.md#cut-many-differs-from-the-chain-of-cuts) | Case 324 and shard 6, chunk 57, respectively |

At the C16 shared checkpoint, Dec 3 run `47003281338` was still the
latest on `main`. The marker stays there. A second triage of all 13 JUnit
reports found 13 known failures and confirmed the three unmatched
signatures above. The two unmatched tangent draws now pass on the C16
code. The NURBS height minimum remains open. [CTC-02](../../BACKLOG.md#ctc-02-ap242-e2-survey-timeout-and-drill-counts)
accounts for the red real-parts job. The four-hour `fuzz-job-time-limit`
exclusion accounts for the cancelled body-read fuzz job, whose artifact
upload was skipped.

At the meridian twin blend selection, the [Dec 4 Nightly](https://github.com/arris-labs/arris/actions/runs/47257112183)
on `f13c1f8513e0f177adc7463d321636e7fc304951` was still running. Six
available JUnit reports had two known [sweep S5 failures](../../BACKLOG.md#sweep-props-leave-faces-crossing-away-from-their-edges)
and no unmatched signature. The real-part report repeated the [CTC-02
drill counts](../../BACKLOG.md#ctc-02-ap242-e2-survey-timeout-and-drill-counts) and the
seven named waits. The bench report had zero shared cases past 3×.
The contiguous marker stays at Dec 3 pending the remaining reports.

At the Python provenance lookup selection, Dec 4 completed and was the
latest run on `main`. Review covered all 13 JUnit reports and the real-part
and bench reports. Triage matched 12 failures to existing findings. The
red property job had two unmatched signatures on the pre-C16 source.
On `79b3db61`, bore chunk 423 passes and first-boss chunk 201 repeats the
dangling section on `f16`. Differential, bench and four fuzz jobs passed.
Bench reported zero shared cases past 3×. The real-part job was red for
the CTC-02 drill counts and recorded the seven named waits. The
[body-read fuzz job](https://github.com/arris-labs/arris/actions/runs/47257112183/job/144787076539)
hit the annotated four-hour limit during fuzzing and skipped artifact
upload. The `fuzz-job-time-limit` coverage exclusion accounts for that
job. The contiguous marker advances to Dec 4.
[Property job](https://github.com/arris-labs/arris/actions/runs/47257112183/job/144787110190) ·
[CTC-02 finding](../../BACKLOG.md#ctc-02-ap242-e2-survey-timeout-and-drill-counts)

Cylinder-bridge selection reviewed the 12 available JUnit reports and
the real-part and bench reports from Dec 5. Triage matched six known
failures and reported two unmatched signatures. On `5eaa8c17`, the
bore chunk 206 passes and the four-edge fillet chunk 31 still leaves
cylinder `f26` against torus `f36` undecided at S5. Differential,
bench and four fuzz jobs passed. Bench reports zero shared cases past
3×. The real-part report repeats the CTC-02 drill counts and seven
named waits. The body-read fuzz job exceeded its annotated four-hour
limit and has no crash artifact (`fuzz-job-time-limit`).
`boolean-crossing+workspace-rest` is still running. The contiguous
review marker remains Dec 4.
[Dec 5 Nightly](https://github.com/arris-labs/arris/actions/runs/47510597776) ·
[Body-read fuzz job](https://github.com/arris-labs/arris/actions/runs/47510597776/job/145644725967)

The I-beam follow-up review covered all 13 completed Dec 5 JUnit reports.
The final `boolean-crossing+workspace-rest` report adds five known
surface-extrema failures, one torus trace refusal and one 7200 s
timeout. Across the run, triage totals 13 known failures and the two
unmatched draws already replayed above. The real-part report has 146
agreements and seven mutual refusals across 27 parts, zero kernel-row
blockers and the CTC-02 drill-count disagreement. The body-read
`fuzz-job-time-limit` exclusion accounts for the cancelled job, so the
contiguous marker advances to Dec 5.
[Dec 5 Nightly](https://github.com/arris-labs/arris/actions/runs/47510597776)

At the Dec 6 sketch contact 394 selection, Nightly `47637956723` on
`f13c1f85` is in progress. The available IO JUnit has zero failures or
errors. The real-part report repeats the CTC-02 AP242 survey timeout
and seven named waits. The excluded CTC-02 AP203 read took 500.3 s.
The contiguous marker stays at Dec 5.
[Dec 6 Nightly](https://github.com/arris-labs/arris/actions/runs/47637956723)

Stem 71 selection reviewed the 11 available Dec 6 JUnit reports.
Triage matched eight failures to existing findings and flagged three
signatures absent from the known list. The [tangent chunk replays](../../BACKLOG.md#face-arrangement-is-not-a-subdivision-in-split-and-multi-tool-properties)
and [differential replays](../../BACKLOG.md#differential-multi-tool-disagreements) below
account for the three. The other known reports are the split-side fillets
(shard/chunk 0/124 and 1/75), split area (0/85), cut-many counts
(3/2), cusp-corner torus pair (0/74), two sweep timeouts (shard 0)
and the multi-tool differential counts (case 44). The seed is
`7aa86fb75bec8ea55d1b848d1c95fd5be50355d52667995d3680403dfc981cc7`.
The real-part result is unchanged from the 394 selection. Bench has no
shared case past 3×. Four fuzz jobs passed. The body-read fuzz job hit
its annotated four-hour limit during fuzzing and skipped artifact upload
(`fuzz-job-time-limit`). The `boolean-crossing+workspace-rest` and
`blend-named+corpus` jobs are still in progress. Dec 5 remains the
contiguous review marker.
[Body-read fuzz job](https://github.com/arris-labs/arris/actions/runs/47637956723/job/146045416665)

Stem 317 selection reviewed all 13 JUnit reports from the completed Dec 6
run. The two late reports account for ten more failures: two
[oblique-chain S5 draws](../../BACKLOG.md#blend-properties-leave-s5-undecided), three
[grid minima](../../BACKLOG.md#extrema-surfaces-and-neighbours-fail-on-nurbs-grids), two
[line–NURBS hits](../../BACKLOG.md#nurbs-twin-and-spline-equalities-fail), the
[horn-torus coverage assertion](../../BACKLOG.md#torus-horn-and-spindle-section-test-panics),
a [torus–cone refusal](../../BACKLOG.md#nurbs-trace-and-section-properties) and the
[`every_other_pair_is_unsupported` timeout](../../BACKLOG.md#nightly-tests-time-out-at-four-hours).
The late reports add no new triage signature. The real-part timeout
and body-read fuzz cancellation remain as recorded above. The
contiguous marker advances to Dec 6, the latest listed main Nightly.
[Dec 6 Nightly](https://github.com/arris-labs/arris/actions/runs/47637956723)

At helical gear selection, Dec 7 Nightly `47810941546` on
`f13c1f85` is in progress. The ten available JUnit reports have
13 failures: eight matched known signatures and five new triage
keys belong to the existing tangent arrangement, NURBS twin,
NURBS extrema and differential findings below. The replay seed is
`b90a0e1b6b84f3d973436d87e3c61bf96bc1e26f0580b07a028a91a1a1325a3d`.
The real-part report completed 27 surveys with zero kernel-row blockers,
one CTC-02 AP242 drill-count disagreement and seven named waits.
Bench has no shared case past 3×. Four fuzz jobs passed. Body-read fuzz
and three property jobs were still running. Dec 6 remains the contiguous
review marker.
[Dec 7 Nightly](https://github.com/arris-labs/arris/actions/runs/47810941546)

Split-side chamfer selection reviewed all 13 JUnit reports from the
completed Dec 7 run. The three late reports (`boolean-rest+loft`,
`boolean-quartic+multi-tool-operands` and `multi-tool-rest+twin-rest`)
had no failures. Across the run, eight failures matched known signatures
and five new keys mapped to existing findings for
[tangent arrangements](../../BACKLOG.md#face-arrangement-is-not-a-subdivision-in-split-and-multi-tool-properties),
[NURBS twins](../../BACKLOG.md#nurbs-twin-and-spline-equalities-fail),
[surface extrema](../../BACKLOG.md#extrema-surfaces-and-neighbours-fail-on-nurbs-grids)
and [differential counts](../../BACKLOG.md#differential-multi-tool-disagreements).
The green split job retained the known positive-side chamfer failure.
The real-part report confirms the CTC-02 drill-count disagreement and
the seven named waits. Bench has no shared case past 3×. Four fuzz jobs
passed. The body-read fuzz job hit its annotated four-hour limit during
fuzzing and skipped artifact upload (`fuzz-job-time-limit`). The
contiguous marker advances to Dec 7, the latest listed main Nightly.
[Dec 7 Nightly](https://github.com/arris-labs/arris/actions/runs/47810941546) ·
[Body-read fuzz job](https://github.com/arris-labs/arris/actions/runs/47810941546/job/146600842071)

## December 8–9

Thin-box selection reviewed all 13 JUnit reports and the real-part
report for each of Dec 8 and Dec 9. Both differential jobs passed. Dec 8
recorded 15 known failures and three new triage keys for existing
findings. Dec 9 recorded 17 known failures. The table maps the failing
draws to their existing findings. The JUnit artifacts retain the exact
test names, shrunk inputs and replay commands. Use 5,000 cases for the
property chunks below.

| Nightly run | Main commit | Property and differential seed |
|---|---|---|
| [`48067503678`](https://github.com/arris-labs/arris/actions/runs/48067503678) (Dec 8) | `f13c1f8513e0f177adc7463d321636e7fc304951` | `83c79fdf587a2227a38a1156b9493155ace8c65f62d1294ae99dff196b8d8bc6` |
| [`48328746495`](https://github.com/arris-labs/arris/actions/runs/48328746495) (Dec 9) | `af8a24ec0ad475fdce94872a9ffc5d90c9468fbb` | `772ec56887c924a0c593d07bcd7c9d20fc8a2278eb8ee3aa860c285145720df5` |

| Finding | Dec 8 draws | Dec 9 draws |
|---|---|---|
| [Cusp complement fillets](../../BACKLOG.md#cusp-corner-complement-fillets-no-closed-form-torus-pair) | rollback shard 0 chunk 225, mutual trim shard 2 chunk 3 | rollback shard 1 chunk 127, mutual trim shard 2 chunk 14 |
| [Undecided blend pairs](../../BACKLOG.md#blend-properties-leave-s5-undecided) | four-edge fillet shard 1 chunk 61, torus pair f35/f36 (new triage key) | oblique chain shard 3 chunk 29, plane/NURBS f64/f72 |
| [Turned-end edge](../../BACKLOG.md#turned-end-fillet-edge-self-intersects) | shard 0 chunk 127, E8 on e55 near parameter 1.14850697 | — |
| [Tangent arrangement](../../BACKLOG.md#face-arrangement-is-not-a-subdivision-in-split-and-multi-tool-properties) | tangent column chunk 8, dangling section on f29 (new triage key on the pre-fix nightly commit) | — |
| [Extrema](../../BACKLOG.md#extrema-surfaces-and-neighbours-fail-on-nurbs-grids) | feet n0/201, n1/145, n2/33, heights h0/23 (new triage key), h1/50, pairs s1/67 | feet n0/19, n1/11, pairs s3/22 |
| [NURBS twins and line hits](../../BACKLOG.md#nurbs-twin-and-spline-equalities-fail) | line against NURBS shard 0 chunk 152 | analytic twins shard 0 chunk 40, line against NURBS shard 0 chunk 45 |
| [Section turning points](../../BACKLOG.md#nurbs-trace-and-section-properties) | horn/spindle chunk 343, torus/cone chunk 346 | horn/spindle chunk 549 |
| [Split measures](../../BACKLOG.md#split-sides-differ-from-the-body-by-1e-8) | reversed plane area shard 0 chunk 133 | — |
| [Split-side Full](../../BACKLOG.md#split-side-of-a-body-is-not-an-operand-clean-at-full) | fillet shard 1 chunk 13, L5/S5 | fillet shards 1/58 and 2/10 undecided, shard 3/59 L5/S5 |
| [Multi-tool counts](../../BACKLOG.md#cut-many-differs-from-the-chain-of-cuts) | shards 2/44 and 6/35 | — |
| [Sweep S5](../../BACKLOG.md#sweep-props-leave-faces-crossing-away-from-their-edges) | — | both properties, shards 0 and 2 chunk 4 |
| [Timeout](../../BACKLOG.md#nightly-tests-time-out-at-four-hours) | — | `every_other_pair_is_unsupported` |

The real-part jobs retained seven named waits and zero kernel-row
blockers. Dec 8 recorded 153 battery stages across 27 surveys and the
CTC-02 AP242 drill-count disagreement. Dec 9 recorded 146 stages across
26 completed surveys and the CTC-02 AP242 survey timeout. Both bench
reports have zero shared cases past 3×. Four fuzz jobs passed on each
run; each body-read fuzz job exceeded its annotated four-hour limit
during fuzzing (`fuzz-job-time-limit`), with no crash artifact.
[Dec 8 body-read job](https://github.com/arris-labs/arris/actions/runs/48067503678/job/147481261885) ·
[Dec 9 body-read job](https://github.com/arris-labs/arris/actions/runs/48328746495/job/148391004463)

## December 10

Same-domain selection reviewed the available artifacts from the
in-progress Dec 10 run `48597705697` on
`af8a24ec0ad475fdce94872a9ffc5d90c9468fbb`. The real-part report repeats
the [CTC-02 drill count disagreement](../../BACKLOG.md#ctc-02-ap242-e2-survey-timeout-and-drill-counts).
The [differential probe disagreement](https://github.com/arris-labs/arris/actions/runs/48597705697/job/149334935180)
has a saved reduction. The available blend-seam-low and sweep-rest JUnit
has no failures. The contiguous marker remains at Dec 9.
[Dec 10 Nightly](https://github.com/arris-labs/arris/actions/runs/48597705697)

Binary-cut selection reviewed all 12 available JUnit reports, the
real-part report and the bench comparison. The differential disagrees
on one probe in 1,000 draws. Nine property failures match known
signatures. Three new triage keys cover a recurring NURBS minimum
miss, a split cap area discrepancy and a torus section refusal. The
real-part report has 153 battery stages across 27 surveys, with zero
kernel-row blockers, the CTC-02 AP242 drill-count disagreement and
seven named waits. Bench has zero shared cases past 3×. Four fuzz jobs
passed. Body-read fuzz hit the annotated four-hour limit during fuzzing
(`fuzz-job-time-limit`) with no crash artifact. `blend-named+corpus`
is still running, so the contiguous marker stays at Dec 9.
[Dec 10 Nightly](https://github.com/arris-labs/arris/actions/runs/48597705697) ·
[Body-read fuzz job](https://github.com/arris-labs/arris/actions/runs/48597705697/job/149334874293)

Tilted-circle loft selection reviewed all 13 JUnit reports from the
completed Dec 10 run. The final `blend-named+corpus` job passed triage
with one known oblique-chain S5? result. The final totals are ten known
property failures, the three property triage keys below and the binary-cut
differential disagreement. The completed jobs retain the real-part, bench
and fuzz results above. The binary-cut replay accounts for the differential
on the local tip. The contiguous marker advances to Dec 10.
[Final blend job](https://github.com/arris-labs/arris/actions/runs/48597705697/job/149334935567) ·
[Binary-cut replay](../../BACKLOG.md#dec-10-binary-cut-probe)

Replay the property draws with `ARRIS_PROPTEST_CASES=5000`,
the indicated `ARRIS_PROPTEST_CHUNK` and Dec 10 seed
`5aa6a647a19bb7850d14659588adcaed41ccab02772c51d4c6d1936c0117cd52`.
The JUnit reports retain the exact tests and shrunk inputs.

| Finding | Dec 10 draws |
|---|---|
| [Undecided blend pairs](../../BACKLOG.md#blend-properties-leave-s5-undecided) | `run_over_edge::oblique_chains_meet_on_the_rulings_offset::shard_1`, chunk 46, plane/NURBS f43/f53 |
| [Turned-end edge](../../BACKLOG.md#turned-end-fillet-edge-self-intersects) | `turned::ends_fillet_as_their_sections::shard_1`, chunk 88, E8 on e55 near parameter 1.27625817 |
| [Extrema](../../BACKLOG.md#extrema-surfaces-and-neighbours-fail-on-nurbs-grids) | `nurbs_feet` n0/24 and n2/39; `nurbs_heights` h0/169 (new triage key), minimum at UV `[1.8268229166667507, 1.4462890625]` missing from three reported points |
| [Section turning points](../../BACKLOG.md#nurbs-trace-and-section-properties) | `random_horn_and_spindle_sections_keep_their_band`, chunk 365 |
| [Torus and elliptic cylinder](../../BACKLOG.md#torus-and-elliptic-cylinder-section-refuses-as-curve-tangent) | `every_quadric_pair_meets_on_both_surfaces::shard_1`, chunk 24 (new triage key) |
| [Split measures](../../BACKLOG.md#split-sides-differ-from-the-body-by-1e-8) | `a_section_is_the_splits_cap::shard_0`, chunk 7 (new triage key), area `101.53991413747444` against `101.53991370685668` |
| [Split-side Full](../../BACKLOG.md#split-side-of-a-body-is-not-an-operand-clean-at-full) | `a_side_is_an_operand_of_every_operation` fillet shard 3/5 (L5 and S5), 0/91 and 1/117 (S5?) |
| [Multi-tool counts](../../BACKLOG.md#cut-many-differs-from-the-chain-of-cuts) | `cut_many_is_the_chain_of_cuts::shard_1`, chunk 29, counts `[1, 9, 36, 24]` against `[1, 9, 38, 26]` |
| [Timeout](../../BACKLOG.md#nightly-tests-time-out-at-four-hours) | `every_other_pair_is_unsupported` |

## December 11

[Run 48844036096](https://github.com/arris-labs/arris/actions/runs/48844036096)
at `af8a24ec0ad475fdce94872a9ffc5d90c9468fbb` completed with 13
JUnit reports. Replay with `ARRIS_PROPTEST_CASES=5000`, the indicated
shard and `ARRIS_PROPTEST_CHUNK`, and
`ARRIS_PROPTEST_SEED=8cf7e84e772af381bbdb0fbfa849bc4a11aa576b02ba494abe2a71c4cfafad12`.
The green property jobs reported five known failures (shard/chunk).

- [Split Full](../../BACKLOG.md#split-side-of-a-body-is-not-an-operand-clean-at-full),
  positive side, boolean-quadric+split. Fillet 2/12 S5? f66/f67,
  chamfer 0/96 E8 e114, fillet 3/72 L5 f73 and f76 and S5 f29/f78.
- [Cusp corner](../../BACKLOG.md#cusp-corner-complement-fillets-no-closed-form-torus-pair),
  blend-rest mutual trim 3/131, no closed form for torus edges e15/e22.
- [Undecided blend](../../BACKLOG.md#blend-properties-leave-s5-undecided).
  The blend-named+corpus report includes a fifth known draw.
  Oblique chains shard 2, chunk 45 leaves S5? on s5, plane f43 against
  NURBS f53.

The [boolean-crossing+workspace-rest JUnit](https://github.com/arris-labs/arris/actions/runs/48844036096/artifacts/16578623002)
has eight known failures and two failures under one unlisted signature.

- [Extrema](../../BACKLOG.md#extrema-surfaces-and-neighbours-fail-on-nurbs-grids).
  `nurbs_heights` misses the grid minimum at UV
  `[1.1748046875, 0.030273437500003723]` among three points (h1/68)
  and `[0.1089620590209961, 0.2247937520345046]` among two (h0/90).
  Triage lists maxima only. Known draws are `random_nurbs_pairs`
  n2/95 and `nurbs_feet` n0/92, n1/1 and n2/7.
- [Line and NURBS](../../BACKLOG.md#nurbs-twin-and-spline-equalities-fail).
  The grid piercing is missing on shard 0, chunk 130.
- [Section turning points](../../BACKLOG.md#nurbs-trace-and-section-properties).
  NURBS/torus chunk 142, horn/spindle chunk 402 and torus/cone chunk
  583 all refuse indistinguishable turning points.

Differential passed. Four fuzz jobs passed and
[body_read](https://github.com/arris-labs/arris/actions/runs/48844036096/job/150191415859)
exceeded four hours before artifact upload.
[Real parts](https://github.com/arris-labs/arris/actions/runs/48844036096/artifacts/16555698592)
reports 146 agreements and seven mutual refusals across 153 stages.
The CTC-02 AP242 drill count and seven named waits remain.
[Bench](https://github.com/arris-labs/arris/actions/runs/48844036096/artifacts/16559077765)
has no shared case past 3×.

## December 12

[Run 49000255494](https://github.com/arris-labs/arris/actions/runs/49000255494)
on `af8a24ec0ad475fdce94872a9ffc5d90c9468fbb` has nine failures in
13 JUnits including differential. For the eight reported chunks use
`ARRIS_PROPTEST_CASES=5000`, the shard and `ARRIS_PROPTEST_CHUNK` below
and `ARRIS_PROPTEST_SEED=1fa2d30b1dd63a63093727a8d4f09d784e74fc1e15f91ced26ba47af438f20d8`.

- [Blend S5](../../BACKLOG.md#blend-properties-leave-s5-undecided).
  [blend-rest](https://github.com/arris-labs/arris/actions/runs/49000255494/artifacts/16638407063)
  failed on the unlisted four-edge vertex fillet 0/41, S5? s3 cylinder
  f28 / torus f35. The green blend-named job
  recorded oblique chains 2/35 with S5? s5 plane f43 / NURBS f53.
- [Split Full](../../BACKLOG.md#split-side-of-a-body-is-not-an-operand-clean-at-full).
  Both [positive fillets](https://github.com/arris-labs/arris/actions/runs/49000255494/artifacts/16636592819)
  predate the Dec 11 fixes. 1/17 reports L5 f84 and S5 s13 f54/f86.
  0/149 leaves S5? s15 f82/f83 (both NURBS). Replay before assigning
  either draw to a current fault.
- [Extrema](../../BACKLOG.md#extrema-surfaces-and-neighbours-fail-on-nurbs-grids).
  `nurbs_feet` misses grid minima in n1/10, n2/38 and n0/105 (3, 0
  and 3 points). `random_pairs` s3/126 misses a local minimum at
  [4.949576498653727, 81.59830729166902].
- [Timeout](../../BACKLOG.md#nightly-tests-time-out-at-four-hours).
  `intersect_surfaces::every_other_pair_is_unsupported` reached 7200 s
  without a chunk. Eight failures were in green jobs.

Differential and four fuzz jobs passed.
[body_read](https://github.com/arris-labs/arris/actions/runs/49000255494/job/150715020845)
was cancelled after four hours. [Real parts](https://github.com/arris-labs/arris/actions/runs/49000255494/artifacts/16628054508)
failed with the CTC-02 AP242 drill-count disagreement and seven named
waits. The 153 survey stages give 146 agreements and seven mutual refusals.
[Bench](https://github.com/arris-labs/arris/actions/runs/49000255494/artifacts/16629043937)
reports zero shared cases past 3×.
