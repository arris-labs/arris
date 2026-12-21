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
  positive side, [boolean-quadric+split JUnit](https://github.com/arris-labs/arris/actions/runs/48844036096/artifacts/16570617162).
  Fillet 3/72 L5 f73 and f76 and S5 f29/f78. Chamfer 0/96 E8 e114,
  L5 f68 and S5 f68/f70. Fillet 2/12 S5? f66/f67 (both NURBS).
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
  0/149 leaves S5? s15 f82/f83 (both NURBS). [Local replay](#december-split-operand-replays)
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

## December 13

[Run 49130939347](https://github.com/arris-labs/arris/actions/runs/49130939347)
on `af8a24ec0ad475fdce94872a9ffc5d90c9468fbb` has 18 failures in 13
JUnits, 15 in green jobs. Replay with
`ARRIS_PROPTEST_SEED=6912fdaf4e7e40d60ceb6126de21fafd436f3ad126ffdf75038b68ef33684346`,
`ARRIS_PROPTEST_CASES=5000` and the shard and `ARRIS_PROPTEST_CHUNK`
below. Differential uses `ARRIS_DIFF_CASES=1000`.

- [Multi-tool differential](../../BACKLOG.md#differential-multi-tool-disagreements).
  [Case 883](https://github.com/arris-labs/arris/actions/runs/49130939347/artifacts/16686740374)
  reports volume 99796.41273255962 against 99773.61198485526 from
  Open CASCADE. After 64 shrink candidates the volumes are
  95540.32867694851 and 95517.52819861338. The cause remains open.
- [Blend-rest](https://github.com/arris-labs/arris/actions/runs/49130939347/artifacts/16692601277)
  reports [cusp corner](../../BACKLOG.md#cusp-corner-complement-fillets-no-closed-form-torus-pair)
  cancellation and rollback 0/29 without a closed form for torus edges
  e15/e22 and [four-edge fillet](../../BACKLOG.md#blend-properties-leave-s5-undecided)
  1/93 S5? s3 torus f35/f36. Green blend-named reports oblique chains
  1/4 S5? s5 plane f47 against NURBS f55.
- [Split Full](../../BACKLOG.md#split-side-of-a-body-is-not-an-operand-clean-at-full).
  [Three fillets](https://github.com/arris-labs/arris/actions/runs/49130939347/artifacts/16689652588)
  report L5 self-intersection and S5 crossing. Negative 2/35 f123 and
  s18 f57/f124, positive 0/91 f88 and s13 f40/f91, negative 1/110
  f118 and s19 f35/f122. Replay before assigning to current main.
- [Extrema](../../BACKLOG.md#extrema-surfaces-and-neighbours-fail-on-nurbs-grids).
  [Workspace JUnit](https://github.com/arris-labs/arris/actions/runs/49130939347/artifacts/16695544483)
  reports a nonstationary curve point in random_nurbs_pairs n2/134,
  omitted minima in nurbs_feet n0/126 and n2/75 and random_pairs s0/46,
  and a missing maximum in nurbs_heights h1/181.
- [Section turning points](../../BACKLOG.md#nurbs-trace-and-section-properties).
  Shard 0 refuses NURBS/torus chunk 380, horn/spindle 525 and torus/cone 227.
- [Timeouts](../../BACKLOG.md#nightly-tests-time-out-at-four-hours).
  At 7200 s without chunks, intersect_surfaces every_other_pair_is_unsupported
  and both [sweep shard 2 properties](https://github.com/arris-labs/arris/actions/runs/49130939347/artifacts/16695617883)
  for STEP round-trip and checker or named refusal timed out.

Four fuzz jobs passed. [body_read](https://github.com/arris-labs/arris/actions/runs/49130939347/job/151133624943)
was cancelled after four hours. [Real parts](https://github.com/arris-labs/arris/actions/runs/49130939347/artifacts/16683973059)
retains the CTC-02 AP242 drill-count disagreement and seven waits,
146 agreements and seven mutual refusals in 153 stages.
[Bench](https://github.com/arris-labs/arris/actions/runs/49130939347/artifacts/16683868988)
reports zero shared cases past 3×.

## December 14

[Run 49347062677](https://github.com/arris-labs/arris/actions/runs/49347062677)
on `af8a24ec0ad475fdce94872a9ffc5d90c9468fbb` has 12 failures in 13
JUnit reports, 10 in green jobs. Replay with
`ARRIS_PROPTEST_SEED=490ac63d84eae16b467da3029172cc89f834c46a2c7b387f8f6889d7f1705c26`,
`ARRIS_PROPTEST_CASES=5000` and the shard and `ARRIS_PROPTEST_CHUNK` below.

- [Blend-named and corpus](https://github.com/arris-labs/arris/actions/runs/49347062677/job/151857808803)
  failed. [Cone twins](../../BACKLOG.md#nurbs-twin-and-spline-equalities-fail)
  7/70 exhausted 2962 fit spans at deviation 2.0554e-8.
  [Oblique chains](../../BACKLOG.md#blend-properties-leave-s5-undecided)
  3/121 left S5 s7 plane f68 against NURBS f78 undecided.
- [Split Full](../../BACKLOG.md#split-side-of-a-body-is-not-an-operand-clean-at-full)
  reports negative fillet 1/52 with L5 f53 and S5 s16 f52/f55 crossing.
  Positive fillet 2/35 left S5 s13 f72/f73 undecided. [Local replay](#december-split-operand-replays)
- [Extrema](../../BACKLOG.md#extrema-surfaces-and-neighbours-fail-on-nurbs-grids)
  reports a nonstationary curve point in random_nurbs_pairs n2/100,
  omitted minima in nurbs_feet n1/103 and n2/17 and an omitted maximum
  in nurbs_heights h2/47. [Line against NURBS](../../BACKLOG.md#nurbs-twin-and-spline-equalities-fail)
  1/59 misses the drawn point despite a tangent hit at t=100.00040826335345.
- [Horn and spindle](../../BACKLOG.md#nurbs-trace-and-section-properties)
  0/68 refuses indistinguishable torus/torus turning points.
  [Turned ends](../../BACKLOG.md#cusp-corner-complement-fillets-no-closed-form-torus-pair)
  2/117 refuses torus e42 against cylinder f26 without a closed form.
  [Surface intersection](../../BACKLOG.md#nightly-tests-time-out-at-four-hours)
  every_other_pair_is_unsupported timed out at 7200 s without a chunk.

Differential and four fuzz jobs passed.
[body_read](https://github.com/arris-labs/arris/actions/runs/49347062677/job/151857735297)
was cancelled after four hours. [Real parts](https://github.com/arris-labs/arris/actions/runs/49347062677/job/151857734458)
retains the CTC-02 AP242 drill-count disagreement and seven waits,
146 agreements and seven mutual refusals across 153 stages.
Bench reports zero shared cases past 3×.

## December 15

[Run 49653948682](https://github.com/arris-labs/arris/actions/runs/49653948682)
on `af8a24ec0ad475fdce94872a9ffc5d90c9468fbb` has 22 failures across
13 JUnits, ten in green jobs. Use `ARRIS_PROPTEST_CASES=5000`,
`ARRIS_PROPTEST_SEED=ed1c35150a3a580af5b22bc55b6b0fff3be9384f11af863e34474f300ff9a7ea`
and the shard and `ARRIS_PROPTEST_CHUNK` below.

- Red [blend-named](https://github.com/arris-labs/arris/actions/runs/49653948682/job/152934096772)
  reports [surface twins](../../BACKLOG.md#nurbs-twin-and-spline-equalities-fail)
  0/32 plane/cone fit deviation 0.000491396 after 2683 spans and 3/5
  count 2 vs 1. [Oblique chains](../../BACKLOG.md#blend-properties-leave-s5-undecided)
  3/20 leaves s7 f64/f72 undecided.
- Red [workspace](https://github.com/arris-labs/arris/actions/runs/49653948682/job/152934096802)
  reports [loose rational bounds](../../BACKLOG.md#tight-bounds-of-a-trimmed-rational-curve-exceed-sampled-extremum)
  0/540 (Z minimum −14.365904 vs −14.364189),
  [missing minima](../../BACKLOG.md#extrema-surfaces-and-neighbours-fail-on-nurbs-grids)
  feet n0/65, heights h0/92 and random pairs s2/120.
  [Line/NURBS](../../BACKLOG.md#nurbs-twin-and-spline-equalities-fail)
  misses the drawn point 1/139 and 3/48. Grazing torus twin 2/148
  gives a hit absent on the analytic surface. Horn and spindle 0/69
  refuses indistinguishable turning points. Surface intersection
  every_other_pair_is_unsupported times out at 7200 s without a chunk.
- [Split Full](https://github.com/arris-labs/arris/actions/runs/49653948682/artifacts/16953436827)
  leaves three positive fillet NURBS pairs unchecked in s13, 2/7
  f72/f73, 1/5 f60/f61 and 3/69 f50/f51.
  [Cut-many vs chain](../../BACKLOG.md#cut-many-differs-from-the-chain-of-cuts)
  differs by two edges and two vertices at 1/8 and 4/17.
- [Cusp corner](../../BACKLOG.md#cusp-corner-complement-fillets-no-closed-form-torus-pair)
  refuses e15/e22 for cancellation 1/101 and mutual trim 2/69 and 1/101.
  [Turned ends](../../BACKLOG.md#turned-end-fillet-edge-self-intersects)
  0/79 and 3/143 report E8 e54.

Differential and four fuzz jobs pass.
[body_read](https://github.com/arris-labs/arris/actions/runs/49653948682/job/152934035098)
was cancelled during fuzzing after four hours. Real parts retains
the CTC-02 AP242 drill-count disagreement and seven waits, 146 agreements
and seven mutual refusals across 153 stages. Bench has zero shared cases past 3×.

## December 16

[Run 49807670788](https://github.com/arris-labs/arris/actions/runs/49807670788)
on `af8a24ec0ad475fdce94872a9ffc5d90c9468fbb` has 15 failures across
13 JUnits, 11 in green jobs. Use `ARRIS_PROPTEST_CASES=5000`,
`ARRIS_PROPTEST_SEED=bf2fa8c8ab18f1736b985e5f04b02838e2bafb5b39b725f678bb5508a9730717`
and the shard and `ARRIS_PROPTEST_CHUNK` below. Differential uses
`ARRIS_DIFF_CASES=1000`.

- Red [multi-tool differential](https://github.com/arris-labs/arris/actions/runs/49807670788/artifacts/17017649630)
  case 524 reports Out against Open CASCADE In at `m4-z--out` and,
  after 64 shrink candidates, at `m3-y--out`. [Attribution](#case-524-probe-attribution)
- Red [split](https://github.com/arris-labs/arris/actions/runs/49807670788/artifacts/17020527967)
  reports reversed sheet area 46.978590708393114 vs 46.978589975593934
  at 2/152. Positive chamfer 1/33 reports E8 e77 and L5 f50.
  At 3/35 [arrangement](../../BACKLOG.md#face-arrangement-is-not-a-subdivision-in-split-and-multi-tool-properties)
  f4 fails to turn once while building the input.
- [Cut-many vs chain](../../BACKLOG.md#cut-many-differs-from-the-chain-of-cuts)
  0/48 gives 45 edges and 30 vertices vs 47 and 32.
  [Oblique chains](../../BACKLOG.md#blend-properties-leave-s5-undecided)
  leave S5 undecided at 1/7 s7 f68/f78 and 3/79 s5 f43/f53.
  Cusp cancellation 1/200 refuses torus edges e15/e22.
  Turned ends 0/140 reports E8 e54.
- [NURBS feet](../../BACKLOG.md#extrema-surfaces-and-neighbours-fail-on-nurbs-grids)
  omit minima n1/56, n0/171 and n2/17. Line/NURBS 1/87 misses the
  drawn point. [Cone trace](../../BACKLOG.md#nurbs-trace-and-section-properties)
  0/330 lies 6.707e-7 off a surface. Horn and spindle 0/492 refuses
  indistinguishable torus turning points.

Four fuzz jobs pass.
[body_read](https://github.com/arris-labs/arris/actions/runs/49807670788/job/153456026056)
was cancelled during fuzzing after four hours. Real parts has seven waits
and a CTC-02 AP242 survey timeout, 139 agreements and seven mutual refusals
across 146 reported stages. Bench has zero shared cases past 3×.

## December 12 to 14 split rim replay

On 2026-12-17 at `1edf219111dbe0d98337ea24d8a4114621993b65` the
[split operand finding](../../BACKLOG.md#split-side-of-a-body-is-not-an-operand-clean-at-full)
reproduced on four of five archived L5/S5 fillets. Stop after these
five minima and one half-radius control per draw. Require a clean Full
result live and after native read-back with audited provenance, or a
geometric refusal naming the relevant entities with no model changes.

| December JUnit | Shard/chunk | Side and first rim | At 0.05, live L5 / S5 | Native read rejection L5 / S5 | At 0.025 |
| --- | --- | --- | --- | --- | --- |
| [12](#december-12) | 1/17 | positive −e98 | f84 / f54,f86 | f8 / f5,f10 | Clean |
| [13](#december-13) | 2/35 | negative −e104 | f123 / f57,f124 | f11 / f4,f12 | Clean |
| [13](#december-13) | 0/91 | positive +e99 | f88 / f40,f91 | f8 / f1,f11 | Clean |
| [13](#december-13) | 1/110 | negative +e97 | f118 / f35,f122 | f8 / f4,f12 | Clean |
| [14](https://github.com/arris-labs/arris/actions/runs/49347062677/artifacts/16809697392) | 1/52 | negative +e44 | BlendTooLarge +e45,+f32 | No body | Same refusal |

The scratch replay checked each reconstructed Case against its full
pretty-printed JUnit minimum, keeping the quaternion components and
tool directions unchanged. Both split halves passed Full live and
after native read-back in all five draws. Follow the
[operand property](../../../crates/arris-ops/tests/split_prop.rs)
through the posed box cut and fuse. For negative draws also keep the
preceding positive side operations in order. Clone the model before
the selected fillet for each radius. Check the returned body live,
audit provenance and independently write and read the native body.
All eight returned bodies passed the provenance audit. Both refusals
left the complete native model byte-identical.

All five seeded chunks completed within the 180 s per-chunk limit.
The four failures reproduced the archived minima verbatim and the
native rejections above. Dec 14 chunk 52 passed.

Replay each chunk with the day's seed above and the table's shard and
chunk. The property checks native read-back first and tolerates internal
blend errors, so inspect the exact call separately for a passing chunk.

```sh
ARRIS_PROPTEST_SEED="$seed" ARRIS_PROPTEST_CASES=5000 \
ARRIS_PROPTEST_CHUNK="$chunk" ARRIS_SPLIT_NATIVE_REPLAY=1 \
cargo test --locked -p arris-ops --test split_prop -- \
  "a_side_is_an_operand_of_every_operation::shard_$shard" --exact
```

All four invalid results have a self-intersecting loop on a plane
and two cylinders crossing away from their shared edges. Three inputs
are drilled rounded boxes and one is a drilled box. The refused input
is a drilled cylinder. Establish the limiting geometry on each before
choosing a shared guard. Compare the [Dec 11 bore limit](../split-side-dec11-blends/README.md)
and retain the four smaller successes. The common symptom alone does
not prove a common obstruction or that 0.05 is infeasible. Exact
fixtures and independent oracle records remain open.

## December split operand replays

On 2026-12-17 at `c210cded`, replay the six archived JUnit minima in
`split_prop` at size 0.05. Keep the printed unit vectors and quaternions,
the first positive cap coedge and the preceding cut and fuse. For the
chamfer also run the preceding fillet, as in `dec11_blend_prefix`. The
printed inputs match the archives. Each positive half passes Full.
Each exact call including checks ran within 40 s and 2 GiB.

| Nightly | Shard/chunk | First rim | Archived finding | Current result |
| --- | --- | --- | --- | --- |
| [Dec 12](#december-12) | 0/149 | e50 | S5? f82/f83 | Fillet passes |
| [Dec 14](https://github.com/arris-labs/arris/actions/runs/49347062677/artifacts/16809697392) | 2/35 | e48 | S5? f72/f73 | Fillet passes |
| [Dec 15](#december-15) | 2/7 | e49 | S5? f72/f73 | Fillet passes |
| Dec 15 | 1/5 | e51 | S5? f60/f61 | Fillet passes |
| Dec 15 | 3/69 | e34 | S5? f50/f51 | Fillet passes |
| [Dec 16](#december-16) | 1/33 | e44 | E8 e77 and L5 f50 | `Degenerate` with `Blend(TooLarge)` on e44 and f31 |

All five returned fillets pass Full with zero unchecked rows live and
after native body read-back. The chamfer leaves the native model bytes
unchanged. The Dec 11 tests `split_side_dec11_fillet_2_12` and
`split_side_dec11_chamfer_0_96` cover related outcomes. These six inputs
remain in the Nightly artifacts.

Using each day’s seed, 5000 cases and the indicated chunk of
`a_side_is_an_operand_of_every_operation` without native replay, five
chunks pass within 45 s each. Dec 15 shard 2 chunk 7 times out at
45 s and again at 150 s under 2 GiB. Its exact minimum passes in
12.05 s including native read-back. The wider chunk remains unresolved.

## Case 524 probe attribution

On `c210cded` draw `multi_tool_recipe()` with the [Dec 16](#december-16)
seed through zero-based index 524 using `prop::runner_with_seed`. Judge
only that recipe and the JUnit JSON after 64 shrink candidates. Use
`ARRIS_ORACLE_CACHE=off`, `oracle::expected_batch` and `differential::judge`.
Both reproduce `Disagree(probes)` within a combined 60 s and 4 GiB
address-space limit per process. Both Arris unions pass Full with zero
unchecked rows. Both kernels classify each input operand as Outside.

Undo the mirror in the recipe plane, subtract the cylinder translation
and project onto the rotated cylinder axis. The top chamfer only removes
material. The other operands lie within 20 mm of their translations by
their primitive dimensions and shell thicknesses. The nearest of those
translations is over 154 mm from the probe in each recipe.

| Probe | Cylinder coordinates in mm | Open CASCADE fused solid reporting In |
| --- | --- | --- |
| Original `m4-z--out` | Axial −6.718234697064055, below base −6.708234697064028 | X maximum −41.45197 vs probe X 51.55707 |
| Shrink `m3-y--out` | Radial 4.590746332586679, beyond radius 4.580746332586662 | X maximum −42.70895 vs probe X 50.33927 |

Both points are outside by 0.01 mm at probe tolerance 1e-7 mm. In OCP
8.0.1.0, classify each result solid separately and bound it with
`BRepBndLib.AddOptimal_s` without triangulation and with shape tolerances.
Only the distant solid reports In. The mirrored cylinder reports Out
in isolation and in the result. Moving each probe 0.02 mm inward along
the respective axial or radial direction gives In on the cylinder and
the union. This establishes an oracle error at both original positions.
Keep the differential visible until the exact recipes and controls are
pinned. The existing [binary cut](../../../tests/fixtures/boolean/differential-binary-cut-classification/README.md)
covers a different operation.

## December 17

[Run 50009948221](https://github.com/arris-labs/arris/actions/runs/50009948221)
on `af8a24ec0ad475fdce94872a9ffc5d90c9468fbb` has 12 failures in
13 JUnits, three in a green job. Seed job passed. Replay with
`ARRIS_PROPTEST_SEED=34486566e87efd931bda1538867c61deabbf1526f605d2d12b18489495cf760b`,
`ARRIS_PROPTEST_CASES=5000` and shard/`ARRIS_PROPTEST_CHUNK` below.
These are runner observations pending current-main replay.

- Red [multi-tool differential](https://github.com/arris-labs/arris/actions/runs/50009948221/artifacts/17103351563)
  with `ARRIS_DIFF_CASES=1000` compares 952, agrees on 951. Case 410
  gives Arris In against OCCT On at `o3-y--in`, then `o2-y--in` after
  64 shrink candidates. Check both points against the original tools.
- Green [split_prop](https://github.com/arris-labs/arris/actions/runs/50009948221/artifacts/17116230710)
  reports negative fillet 2/45 L5 f105 and S5 s17 f55/f109, positive
  chamfer 1/111 E8 e123 and L5 f68, positive fillet 0/106 unchecked
  S5 s13 f52/f53. Replay the exact operations and check native read-back.
- Red [workspace-rest](https://github.com/arris-labs/arris/actions/runs/50009948221/artifacts/17117236398)
  misses NURBS feet n0/8, n1/0, n2/142. Cone/cylinder
  `extrema_surfaces::random_pairs::s2` 2/68 returns no extrema against
  a sampled local minimum of 4.254103659202207. Line/NURBS 3/56
  misses the drawn hit. Cone/cone 1/37 exhausts 2697 fit spans at
  deviation 1.4699742588704192e−7. NURBS/cone 0/223 and horn/spindle
  0/149 refuse unresolved turning points. Other ten JUnits are clean.
- [Real parts](https://github.com/arris-labs/arris/actions/runs/50009948221/artifacts/17097127136)
  repeats CTC-02 AP242 drill_x counts and seven waits. Across 27 surveys
  146 stages agree and seven mutually refuse.
  [Bench](https://github.com/arris-labs/arris/actions/runs/50009948221/artifacts/17096869820)
  has zero shared cases past 3×. STEP read and all three intersection
  fuzz jobs pass. [Body read](https://github.com/arris-labs/arris/actions/runs/50009948221/job/154156786486)
  was cancelled after four hours of job time, with no uploaded artifact.

### December 17 split operand replay

On Dec 18 at `fe275067002432bf10b0b62550ed6307009f6db8`, all three
[archived minima](https://github.com/arris-labs/arris/actions/runs/50009948221/artifacts/17116230710)
give clean bodies or named size refusals. Each scratch test compared
the pretty-printed Case with the archive before running it. Keep the
printed directions and quaternion components without normalization.
Use the [operand property](../../../crates/arris-ops/tests/split_prop.rs)
`exercise_sides` callback at the selected rim after cut and fuse.
Keep the preceding positive operations for the negative draw and run
the preceding 0.05 fillet for the chamfer. Clone that state per size.

| Shard/chunk | Operation | 0.05 | 0.025 control |
| --- | --- | --- | --- |
| 2/45 | Negative fillet +e106 | TooLarge +e106 and +e65 | Clean |
| 1/111 | Positive chamfer −e37 | TooLarge +e37 and +f27 | Clean |
| 0/106 | Positive fillet +e33 | Clean | Clean |

Both `Degenerate` refusals carry `Blend(TooLarge)` and preserve the
complete native model bytes. Both split halves in every draw and all
four successful blends pass Full with nothing unchecked live and after
native body read-back. Each draw including its control finished within
90 s and 2 GiB. This checks containment, not the exact limiting size.

All three seeded chunks also passed with native replay under 180 s
and 2 GiB each. Use the [Dec 17 seed](#december-17) and the table above.

```sh
ARRIS_PROPTEST_SEED="$seed" ARRIS_PROPTEST_CASES=5000 \
ARRIS_PROPTEST_CHUNK="$chunk" ARRIS_SPLIT_NATIVE_REPLAY=1 \
cargo test --locked -p arris-ops --test split_prop -- \
  "a_side_is_an_operand_of_every_operation::shard_$shard" --exact
```

Related tests in [dec12_14](../../../crates/arris-ops/tests/split_prop/dec12_14.rs),
`split_side_dec11_chamfer_0_96` and `split_side_dec11_fillet_2_12`
cover these outcomes on other draws. Keep the exact minima for batched
fixture and oracle coverage. No residual invalid success on these inputs.

## December 18

[Run 50254779125](https://github.com/arris-labs/arris/actions/runs/50254779125)
on `af8a24ec0ad475fdce94872a9ffc5d90c9468fbb` has 22 failures across
13 JUnits including three timeouts and seven failures in green jobs.
Six JUnits are clean. Seed passed. Use
`ARRIS_PROPTEST_SEED=952a36392a498b426923405e19fb1fadf321dc0e7b9c36b3b26ddc13d4866a5d`,
`ARRIS_PROPTEST_CASES=5000` and the shard and `ARRIS_PROPTEST_CHUNK`
below. The [split replay](#december-18-split-operand-replay) checks both
split failures on current main.

- Red [multi-tool differential](https://github.com/arris-labs/arris/actions/runs/50254779125/artifacts/17210658585)
  with `ARRIS_DIFF_CASES=1000` reports 960 agreements. Case 556 builds
  a body in Arris while Open CASCADE records no solid, also after
  64 shrink candidates. Check the original construction independently.
- Green [split](https://github.com/arris-labs/arris/actions/runs/50254779125/artifacts/17220183678)
  reports positive chamfer 1/24 E8 e75, L5 f53 and S5 s15 f53/f55.
  Positive fillet 3/30 leaves S5 s13 f81/f82 unchecked.
- Green [multi-tool](https://github.com/arris-labs/arris/actions/runs/50254779125/artifacts/17221888656)
  reports cut_many versus chain counts [1,7,36,24] versus [1,7,38,26]
  at 0/38 and [2,20,57,38] versus [2,20,59,40] at 5/35.
- Green [blend-rest](https://github.com/arris-labs/arris/actions/runs/50254779125/artifacts/17219184249)
  cusp complement rollback 0/297 lacks a closed form for tori +e15/+e22.
  Green [sweep](https://github.com/arris-labs/arris/actions/runs/50254779125/artifacts/17225756120)
  STEP round-trip and checker/refusal shard 1 each time out at 7200 s.
- Red [blend-named and corpus](https://github.com/arris-labs/arris/actions/runs/50254779125/artifacts/17228283829)
  sphere/elliptic-cylinder twins 7/23 exhaust 3999 fit spans at deviation
  1.9606111236643826e−8. Oblique chains 2/37 leave S5 s5 plane f43
  against NURBS f53 unchecked.
- Red [workspace-rest](https://github.com/arris-labs/arris/actions/runs/50254779125/artifacts/17229626068)
  misses NURBS feet n0/16, n1/47, n2/116 and height maximum h2/132.
  Curve/surface n2/118 is nonstationary on the curve. Surface pairs
  miss sampled minima for plane/cylinder s0/29 and cone/cylinder
  s1/31 and s3/0. Line/ellipse 0/511 returns a hit off the first curve
  at its parameter. Horn/spindle 0/432 and torus/cone 0/259 refuse
  unresolved turning points. `every_other_pair_is_unsupported` times
  out at 7200 s.
- [Real parts](https://github.com/arris-labs/arris/actions/runs/50254779125/artifacts/17209405618)
  repeats CTC-02 AP242 drill_x counts and seven waits. Across 27 surveys
  146 stages agree and seven mutually refuse.
  [Bench](https://github.com/arris-labs/arris/actions/runs/50254779125/artifacts/17210181390)
  reports zero shared cases past 3×. STEP read and all three intersection
  fuzz jobs pass. [Body read](https://github.com/arris-labs/arris/actions/runs/50254779125/job/154998530638)
  was cancelled after 4 h 5 min with no uploaded artifact.

### December 18 split operand replay

At `fe275067002432bf10b0b62550ed6307009f6db8` both archived positive
rims meet the expected contract. Require a clean Full report live and
after native body read-back or a named size refusal with unchanged
native model bytes. The property also permits internal blend errors,
so check the exact calls separately.

| Shard/chunk | First positive cap coedge | 0.05 | 0.025 | Smaller controls |
| --- | --- | --- | --- | --- |
| 1/24 | Chamfer −e37 | TooLarge +e37 and +f27 | Same refusal | Clean at 0.0125 and 0.00625 |
| 3/30 | Fillet +e45 | Clean | Clean | None needed |

Use the [Dec 17 scratch procedure and chunk command](#december-17-split-operand-replay)
with the [Dec 18 seed](#december-18) and the two
[JUnit minima](https://github.com/arris-labs/arris/actions/runs/50254779125/artifacts/17220183678).
Both reconstructed Cases matched the printed inputs. Both halves of
each split, the preceding 0.05 fillet for 1/24 and every admitted blend
passed both checks with nothing unchecked. Both chamfer refusals were
`Degenerate` with `Blend(TooLarge)` and preserved the bytes. The extra
controls locate a passing size without establishing the exact limit.
Each pair of sizes finished within 90 s and 2 GiB. Both seeded chunks
passed with native replay under 180 s and 2 GiB each (27.51 s for 1/24,
75.77 s for 3/30).

The [Dec 11 chamfer and fillet](../split-side-dec11-blends/README.md)
cover related outcomes. Keep these exact draws open for batched fixture
and oracle coverage with Dec 17.

## December 19

[Run 50462089027](https://github.com/arris-labs/arris/actions/runs/50462089027)
on `af8a24ec0ad475fdce94872a9ffc5d90c9468fbb` has 16 failures in
13 JUnits, including three timeouts and ten failures in green jobs.
Six JUnits are clean. Seed passed. Replay properties with
`ARRIS_PROPTEST_SEED=cef87b81784d1b9a961675a09da7cba2e585f04dd2dda81ec2ace0c2632aa0f9`,
`ARRIS_PROPTEST_CASES=5000` and the shard and `ARRIS_PROPTEST_CHUNK`
below. These are remote observations pending local attribution.

- Red [loft](https://github.com/arris-labs/arris/actions/runs/50462089027/artifacts/17307319105)
  section reversal 0/131 reports a builder error on smooth profiles.
  Edge e0 is used twice in the same direction.
- Red [workspace-rest](https://github.com/arris-labs/arris/actions/runs/50462089027/artifacts/17308657827)
  reports rational trim 0/106 Y maximum 36.01203681 against sampled
  36.00961458, omitted NURBS minima n2/114 and h0/101, unresolved
  torus/cone turning points on horn/spindle 0/245 and a 7200 s
  timeout in `every_other_pair_is_unsupported`.
- Green [sweep](https://github.com/arris-labs/arris/actions/runs/50462089027/artifacts/17309705054)
  STEP round-trip and checker/refusal both report S5 crossings on s0
  including f3/f10 at 3/5 and both time out at 7200 s on shard 0.
- Green [split](https://github.com/arris-labs/arris/actions/runs/50462089027/artifacts/17309736744)
  positive fillet 0/29 reports L5 f91 loop 0 and S5 s13 f52/f99.
  Green [blend](https://github.com/arris-labs/arris/actions/runs/50462089027/artifacts/17309718504)
  oblique chains 2/30 and 3/79 leave S5 s7 plane f64 against NURBS f72 unchecked.
- Green [multi-tool](https://github.com/arris-labs/arris/actions/runs/50462089027/artifacts/17307081988)
  reports cut_many versus chain counts [1,14,54,36] versus [1,14,56,38]
  at 6/23 and [1,11,48,32] versus [1,11,50,34] at 7/58.
  Green [differential](https://github.com/arris-labs/arris/actions/runs/50462089027/artifacts/17302426112)
  records 938 agreements with `ARRIS_DIFF_CASES=1000`. Multi-tool case
  87 has 52 vertices and 78 edges against 51 and 77 in Open CASCADE.
- Red [real parts](https://github.com/arris-labs/arris/actions/runs/50462089027/artifacts/17299364540)
  repeats CTC-02 AP242 drill_x counts and seven waits. The 27 surveys
  give 146 agreements and seven mutual refusals across 153 stages.
  [Bench](https://github.com/arris-labs/arris/actions/runs/50462089027/artifacts/17300012986)
  has zero shared cases past 3×. STEP read and all three intersection
  fuzz jobs pass. [Body read](https://github.com/arris-labs/arris/actions/runs/50462089027/job/155703762368)
  was cancelled during fuzzing after 4 h 5 min with no uploaded artifact.

### December 19 split operand replay

On Dec 20 at `3fd09c8768d24c4586915e8c3ac16faa1490c28b`, the positive
fillet from shard 0, chunk 29 no longer returns the body with L5 on f91
and S5 on f52/f99. At radius 0.05 the call returns `Degenerate` with
`Blend(TooLarge)` on +e97 and +f47 and preserves the native model bytes.
Both split halves and the 0.025 fillet pass Full with nothing unchecked
live and after native read-back.

Use the [Dec 17 scratch procedure and command](#december-17-split-operand-replay)
with the [Dec 19 seed](#december-19), `shard=0` and `chunk=29`.
The pretty-printed Case matched the [JUnit minimum](https://github.com/arris-labs/arris/actions/runs/50462089027/artifacts/17309736744)
byte for byte. At the positive cap rim −e95 after cut and fuse, clone
the model per radius and require a clean body or a named size refusal
with unchanged bytes. The exact calls took 10.79 s and the seeded chunk
with native replay passed in 23.68 s under a combined 180 s and 2 GiB
limit excluding compilation.

The [Dec 11 fillet and control](../../../crates/arris-ops/tests/split_prop.rs)
cover the same outcomes on 3/72. Keep 0/29 open for a fixture and
independent oracle alongside Dec 17–18. This replay establishes containment
only. The limiting radius is unknown.

## December 20

[Run 50600062244](https://github.com/arris-labs/arris/actions/runs/50600062244)
on `af8a24ec0ad475fdce94872a9ffc5d90c9468fbb` has 20 failures across
13 JUnits, 17 in green jobs including three timeouts. Five reports are
clean. Seed passed. Use 5,000 property cases, the shard/chunk below and
`ARRIS_PROPTEST_SEED=79484db0dd2c69bf236c935c429bc0b38633b8c02821b1108c92c6c3a8502d44`.
The [local replay](#december-20-split-operand-replay) covers negative fillet 0/32 only.

- Green [split](https://github.com/arris-labs/arris/actions/runs/50600062244/artifacts/17362715705)
  negative fillet 0/32 reports L5 f69 loop 0 and S5 s15 f51/f73.
  Positive fillet 3/43 leaves S5 s12 f52/f53 unchecked.
- Green [blend](https://github.com/arris-labs/arris/actions/runs/50600062244/artifacts/17367097071)
  oblique chains 1/55 and 3/76 leave S5 s5 f47/f55 and s7 f64/f72
  unchecked. [Cusp](https://github.com/arris-labs/arris/actions/runs/50600062244/artifacts/17365284459)
  mutual trim 1/0 and rollback 0/291 refuse torus/torus e15/e22.
- Both green [sweep](https://github.com/arris-labs/arris/actions/runs/50600062244/artifacts/17365545363)
  properties time out on shard 0 at 7200 s.
- Green [workspace-rest](https://github.com/arris-labs/arris/actions/runs/50600062244/artifacts/17363460631)
  misses NURBS feet minima n0/128, n1/23, n2/9, height maximum h1/69
  and a sampled cone/cylinder minimum s1/86. NURBS/cone 0/307 and
  horn/spindle torus/torus 0/351 refuse indistinguishable turning
  points. `every_other_pair_is_unsupported` times out at 7200 s.
- Green [multi-tool](https://github.com/arris-labs/arris/actions/runs/50600062244/artifacts/17363666560)
  3/34 gives [1,18,72,48] against [1,18,74,50] in the chain.
- Red [loft](https://github.com/arris-labs/arris/actions/runs/50600062244/artifacts/17361780206)
  smooth section reversal 1/44 uses e0 twice in the same direction.
- Red [differential](https://github.com/arris-labs/arris/actions/runs/50600062244/artifacts/17358884626)
  with `ARRIS_DIFF_CASES=1000` has 955 multi-tool agreements. Case 139
  gives 64 vertices and 96 edges against 63 and 95. Drawn recipes
  have 733 agreements. Case 231 gives area 140.0473425900127 against
  140.04674861458125 (relative 4.24125e−6 above 3.62577e−6). Case 336
  returns `Internal(Lumps)`. All three retain their signatures after shrinking.
- Red [real parts](https://github.com/arris-labs/arris/actions/runs/50600062244/artifacts/17355289291)
  repeats CTC-02 AP242 drill_x counts and seven excluded waits. The
  27 surveys give 146 agreements and seven mutual refusals in 153 stages.
  [Bench](https://github.com/arris-labs/arris/actions/runs/50600062244/artifacts/17356369293)
  has zero shared cases past 3×. STEP read and all three intersection
  fuzz jobs pass. [Body read](https://github.com/arris-labs/arris/actions/runs/50600062244/job/156132726048)
  was cancelled during fuzzing after 4 h 5 min without an uploaded artifact.

### December 20 split operand replay

On Dec 21 at `f7db8cdc0d267f8231cb7c423c6e0df3e8d9b510`, negative
fillet 0/32 returned `Degenerate` with `Blend(TooLarge)` on +e85 and
+e46 at radius 0.05. The complete native model bytes stayed unchanged.
Both split halves and the 0.025 control passed Full with zero unchecked
rows live and after native read-back. The L5 and S5 violations did
not recur.

Use the [Dec 17 scratch procedure and command](#december-17-split-operand-replay)
with the [Dec 20 seed](#december-20), `shard=0` and `chunk=32`.
The pretty-printed Case matched the [JUnit minimum](https://github.com/arris-labs/arris/actions/runs/50600062244/artifacts/17362715705)
byte for byte. Preserve the positive operations and clone the model
at negative cap rim −e85 after cut and fuse for each radius. Require
a Full-clean result or a named size refusal with unchanged bytes.
The exact replay took 0.34 s of 90 s and the seeded chunk with native
replay passed in 17.58 s of 180 s, each under 2 GiB excluding compilation.

The [Dec 12–14 tests](../../../crates/arris-ops/tests/split_prop/dec12_14.rs)
cover related draws. Batch this minimum with Dec 17–19 for a fixture
and independent oracle. The limiting radius remains unknown.
