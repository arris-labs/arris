# BenchCAD helical gear loft fidelity

## Pinned prefix witnesses

The [drawing-order controls](../benchcad-gear-loft-validation.md) preserve
the first loft of each BenchCAD program. The witness runs those original
CadQuery prefixes and checks their program and normalized STEP data hashes
against the pinned reports. The source solid has two plane caps and 196
polynomial B-spline sides in each case.

| Prefix | Starting vertex indices | Winding | Side degrees in `(u, v)` | Middle `v` |
| --- | --- | --- | --- | --- |
| [009003](../benchcad-helical-gear-009003) | `[0, 169]` | forward in both sections | `(1, 1)` | |
| [004294](../benchcad-helical-gear-004294) | `[0, 169, 0]` | forward in all sections | `(1, 2)` | 0.5 |

The witness matches both ends of all 196 cap-to-cap rails to the drawn
vertices in world coordinates using the Open CASCADE face tolerance.
Each rail is the common isoparametric boundary of the two neighboring
sides. The sampled 3D edges agree with these boundaries within
(5.33 × 10⁻¹⁵) length units. Testing every cyclic start in both
windings leaves one correspondence for each section.

For 004294, bisection on the height of each side at both rail boundaries
and at 37% across the side recovers `v = 0.5` on all 196 sides. The
middle rail evaluation matches the drawn vertices within (1.13 × 10⁻¹⁴)
length units, and the interior evaluation matches the corresponding
interior point on the drawn middle edge within (9.57 × 10⁻¹⁵).
For example, the first rail passes through
`(14.141, 0, -3.227)`, `(14.553, -14.21, -2.697)` and
`(14.141, -28.42, -3.227)`.

## Controlled Arris rebuilds

The builder rotates the vertices before calling `Sketch.loft` and uses
the original XZ placements. Each case produces one solid with 198 faces
and zero Full violations or unchecked rows. The comparison also reads the
matched cases' STEP exports with Open CASCADE and compares all rail and
side samples in world coordinates. The [saved comparison](prefix-comparison.json)
includes raw measures, bounds, geometry samples and native body digests.
The maximum separation across the sampled matched surfaces is
3.67 × 10⁻¹⁵ for 009003 and 1.07 × 10⁻¹⁴ for 004294.

| Prefix and control | Volume | Arris area | Relative volume delta vs. frozen | Relative area delta vs. adaptive |
| --- | ---: | ---: | ---: | ---: |
| 009003 drawing-order chord | 6465.843518416672 | 2832.791435749535 | −0.1021205 | +0.0081421 |
| 009003 matched | 7201.237371730000 | 2809.726611384844 | −3.79e-16 | +3.24e-16 |
| 004294 drawing order, chord or explicit 0.5 | 21050.18598681599 | 6977.588690680099 | −0.0884731 | +0.124606 |
| 004294 matched, chord or explicit 0.5 | 23093.323693720005 | 6108.137633371839 | +4.73e-16 | +7.44e-16 |
| 004294 matched, explicit 0.45 | 23093.70331512606 | 6111.246446143427 | +1.64e-5 | +5.09e-4 |

The two 004294 chord sums are equal after rephasing since the first and
last outlines coincide in XZ and the height intervals are equal. The
drawing-order chords also happen to give 0.5. Setting 0.5 explicitly
therefore isolates the correspondence change. The 0.45 control isolates
the parameter change while retaining the recovered correspondence.

## Area integration

| Geometry and area method | 009003 | 004294 |
| --- | ---: | ---: |
| CadQuery prefix, frozen Gym default integration | 2809.727238637701 | 6107.92155572115 |
| Arris STEP, same default Open CASCADE integration | 2809.7272386377003 | 6107.921555721153 |
| CadQuery prefix, adaptive Open CASCADE at `1e-12` | 2809.7266113848427 | 6108.137633371834 |
| Arris STEP, adaptive Open CASCADE at `1e-12` | 2809.7266113848436 | 6108.137633371839 |

The standard and adaptive Open CASCADE calculations use the same
geometry. Their differences reproduce on both kernels' bodies. In the
frozen Gym comparison, rephased Arris differs on area by (2.23 × 10⁻⁷)
and (3.54 × 10⁻⁵) respectively, beyond the (10⁻⁹) limit. The matched
cases satisfy the geometry gate with the adaptive CadQuery areas. The
volume, normalized centroid and six padded bounds still use the frozen
references. The 93-program Gym replay keeps its frozen oracle rows.

## Replay

The CadQuery environment is CPython 3.12.3, CadQuery 2.3.0 and
`cadquery-ocp` 7.9.3.0 with the Gym oracle worker from
`fe5a8446823e3e9d144b012dd5b1fc7a4d59708e`. Its source SHA-256 is
`059b2479f7b46421b448a6ab26d61afa74edc752170298b26d705451d14839e1`.
The Arris interpreter is CPython 3.12.13 with the release wheel from
Arris `4aae6a2319729837f8a6ffb7db47100a2d67ac61`, SHA-256
`37727e1dd2c4710bed8c0150455308f329780783e0123b23d94227ea2ccffeca`.

Run from the Arris checkout with those environments installed. Set the
paths to the two interpreters and the pinned Gym worker as needed.

```sh
capture=target/benchcad-helical-step1
script=tests/fixtures/loft/benchcad-helical-gear-fidelity/prefix_witness.py
oracle_python=../arris-gym/tools/oracle/.venv/bin/python
oracle_worker=../arris-gym/tools/oracle/worker.py
arris_python=target/transverse-bore-step3/gym/.venv/bin/python
"$oracle_python" -E -s "$script" extract "$capture" --oracle-worker "$oracle_worker"
"$arris_python" -E -s "$script" rebuild "$capture"
"$oracle_python" -E -s "$script" compare "$capture" --oracle-worker "$oracle_worker"
```

The capture contains `*-cadquery.step`, `*-oracle.json` with every rail
and side sample, Arris `*.step` and `*.body` files for all seven cases,
the `*-arris.json` checker and measure records, and `comparison.json`.

## Correspondence regression

[ADR-0139](../../../../docs/adr/0139-pair-parallel-polygon-loft-sections-before-interpolation.md)
defines the bounded rule used by [the replay builder](polygon_loft.py).
It finds both pinned correspondences from the placed polygons. The gaps
between the best and second-best mean distances are `0.00576386` for
009003 and `0.00286532` for both pairs in 004294. The model's linear
tolerance is `1e-7`. In 004294 both pole chords have equal length, so the
explicit middle parameter is `0.5`.

[The controls](oracle-controls.json) retain Open CASCADE's measurements
and rail samples. The asymmetric triple separates the pole chord from
height-based and Arris default parameters. Its anchored starts give middle
`v = 0.34297762356626493`, including after remapping later starts, reversing
the middle outline and applying an oblique rigid pose. Moving the first
start changes the repeated pole and gives `v = 0.34351089262133233`. The
square-to-diamond bodies have score gaps of `0`, `3.58e-9` and `1.83e-6`.
The first two produce a typed ambiguity listing the same two pairings.
The third recovers the oracle's pairing. Building the first two with the
oracle's recorded pairings also passes Full. The control bounds use the
tight query, since their intermediate poles extend beyond the surfaces.
The largest difference between corresponding oracle and Arris STEP rail
samples across the controls is `5.41e-15` length units.

The Python regression runs Full on each prefix before and after native
read-back in a diagnostic process. Five fresh workers per prefix then
build and measure the same body after native read-back and Full, with 30
seconds and 512 MiB per worker. The provenance audit checks one loft role
per output body, shell, face, edge and vertex in both models. Geometry
and provenance digests agree across the diagnostic and timed workers.
The geometry gate uses the adaptive areas above and the original volumes,
centroids and padded bounds. Gym's comparator reports both prefixes as
`unclassified` against the frozen areas. Full also passes before and
after native read-back on all control bodies.

| Prefix | Timed workers | Minimum time (s) | Maximum time (s) | Minimum deadline margin (s) |
| --- | ---: | ---: | ---: | ---: |
| 009003 | 5 | 16.63 | 17.94 | 12.06 |
| 004294 | 5 | 22.89 | 23.82 | 6.18 |

Run the correspondence regression from the Arris checkout with the
CadQuery interpreter and Gym oracle worker above. Set `gym_python` to the
interpreter with the Arris release wheel and Gym
`fe5a8446823e3e9d144b012dd5b1fc7a4d59708e` installed. The captured run used
CPython 3.12.13 and the wheel from Arris
`54a6338c3ed0f20f9eb8d1cfd528d7e8ee5c6472`, SHA-256
`873ed468a11286b205d2b02ef430032e8f0a557d9e1d6547005b47a402880591`.

```sh
capture=target/benchcad-helical-step2
dir=tests/fixtures/loft/benchcad-helical-gear-fidelity
script=$dir/prefix_regression.py
"$oracle_python" -E -s "$script" oracle "$capture" --oracle-worker "$oracle_worker"
cmp "$capture/oracle-controls.json" "$dir/oracle-controls.json"
"$gym_python" -E -s "$script" check "$capture"
"$oracle_python" -E -s "$script" compare "$capture"
```

The capture contains the controls' oracle and Arris STEP bodies, Arris
native bodies with provenance, `prefix-full.json`, `prefix-workers.json`,
`control-results.json` and `control-rail-deviations.json` from Open
CASCADE's Arris STEP read-back.

## Full-program diagnostic

The [replay installer](replay_audit.py) verifies the three archived
Gym files, selects the 93 deferred helical stems from the pinned
program census, and checks their source hashes against both the pinned
BenchCAD corpus and the valid frozen oracle rows. The
[disposable Gym patch](gym-diagnostic.patch) calls the ADR-0139 builder
in `Workplane.loft` for those exact source hashes, with three closed
straight polygons and no holes. It passes the original placed sections.
Gym then combines with stock as requested and consumes the pending wires
on the result. The subsequent operations run on the original chain.

Gym's sandbox runs the source and writes the native body in the program
worker. The body worker imports it into a fresh model, checks Full with
zero violations and unchecked rows, and uses Gym's measures. Both workers
share the 30 s program deadline and each has a 512 MiB limit. The audit
records their combined time and deadline margin, the candidate and frozen
measures, each signed bounds difference, Gym's comparator output and the
native digest. Gym judges solid count and retains the face-count delta
in the score record. The audit saves a JSON record per stem and a
native body whenever Gym returns one. A failed stage or score makes the
audit exit 1 after saving the records.

The full `004294` chain includes a through-hole. The `012605` chain
includes a hole, a `cutBlind` counterbore and a through-cut. Both hit the
30 s deadline in the body worker on the smoke run. With a 180 s diagnostic
deadline, both finish with one solid and a clean Full read-back. The
frozen area deltas below leave both Gym scores unclassified. The bounds,
volume and centroid meet Gym's limits.

| Full program | Diagnostic time (s) | Relative area delta | Candidate minus oracle faces |
| --- | ---: | ---: | ---: |
| `004294` | 31.45 | 3.24e-5 | 0 |
| `012605` | 50.86 | 2.48e-5 | +1 |

The regression verifies placement, default stock combination,
`combine=False`, and the separately retained branch. It checks a
nonzero exit and the saved stem, stage and type for build refusal and
timeout, native write and read, Full violation and unchecked, measure
failure, score exception and score disagreement. Gym's loft and
plane-change fixture suites also run against the disposable patch.

### Replay the audit

From the Arris checkout, set `capture` to an absolute output directory.
Use the release wheel and Gym revision from the correspondence replay
above. The commands below use the cached pinned BenchCAD Parquet shards.
Without a populated Hugging Face cache, omit `HF_HUB_OFFLINE=1` to fetch
the pinned revision. For local shards at another path, pass
`--parquet /absolute/path/to/code_gen/data` to the installer and audit.

```sh
capture="$PWD/target/benchcad-helical-step3"
fixture="$PWD/tests/fixtures/loft/benchcad-helical-gear-fidelity"
gym_pin=fe5a8446823e3e9d144b012dd5b1fc7a4d59708e
mkdir -p "$capture/frozen"
git clone --shared ../arris-gym "$capture/gym"
git -C "$capture/gym" checkout --detach "$gym_pin"
for archive in programs.jsonl.gz oracle.jsonl.gz fidelity.json.gz; do
  git -C "$capture/gym" show "$gym_pin:tests/fixtures/c2/benchcad/$archive" \
    > "$capture/frozen/$archive"
done
cd "$capture/gym"
uv sync --frozen --extra corpus
uv pip install --python .venv/bin/python --reinstall --no-deps "$wheel"
export HF_HUB_OFFLINE=1
.venv/bin/python -E -s "$fixture/replay_audit.py" install "$capture/frozen" "$capture"
.venv/bin/python -E -s "$fixture/replay_regression.py" "$capture/failure-regression"
.venv/bin/python -E -s -m pytest -q tests/test_cq_loft.py tests/test_cq_plane_sections.py
```

Set `wheel` to the absolute wheel path before running these commands.
Run the smoke audits separately from that same directory. Each writes
`audit.json`, individual stem records and any native bodies. Both
captured runs exit 1 because the timed runs reached the body-worker
deadline and the longer runs disagree on frozen area.

```sh
.venv/bin/python -E -s "$fixture/replay_audit.py" audit \
  "$capture/frozen" "$capture/smoke-timed" \
  --stem helical_gear_004294_s20260505 --stem helical_gear_012605_s20260505
.venv/bin/python -E -s "$fixture/replay_audit.py" audit \
  "$capture/frozen" "$capture/smoke-diagnostic" --timeout 180 \
  --stem helical_gear_004294_s20260505 --stem helical_gear_012605_s20260505
```

For the 93-row run, use fresh output and chunk directories and omit the
smoke stem and diagnostic deadline options.

```sh
.venv/bin/python -E -s tools/cq_corpus.py --corpus benchcad \
  --slice "$capture/stems.txt" --replay-oracle-rows "$capture/frozen/oracle.jsonl.gz" \
  --out-dir "$capture/out" --work-dir "$capture/chunks" --workers 1 --timeout 30
.venv/bin/python -E -s "$fixture/replay_audit.py" audit \
  "$capture/frozen" "$capture/audit"
```

## 93-program replay

The source hashes match the frozen census and all 93 valid oracle rows.
The same release wheel and Gym overlay as the diagnostic smoke runs
were used. Gym's corpus runner classified all 93 rows as
`timeout / unclassified` on its first pass and its timeout retry.
Zero Arris rows delivered scored geometry within the shared 30 s
deadline.

The independent audit retains one record per stem, with the frozen
measures, duration, deadline margin and the worker named by Gym. A
timeout yields no returned body, measures, deltas or Full report.
Gym judges the solid count along with its measure limits. It records
the face-count delta for bodies that reach scoring.

| Artifact | SHA-256 |
| --- | --- |
| Corpus runner fidelity table | `774179b2c95342b6c1e52ff68f575a83155b537ae833373c1e866b7f444ce879` |
| Corpus runner fidelity archive | `f724fd803a8ba49afb1d58895fca1f57f45253867a8be9e91b4eefb8ba259f1e` |
| Selected oracle table | `bdf604b03eccad8174e00c1a8ec281c8961d21dd4b526e827f9f764ac9603876` |
| Selected oracle archive | `8d3d915d204a4591315d2eb6a4f079ce1e5324078bf27114afc600e5d2a1f2eb` |
| Audit report (`audit/audit.json`) | `4eb5fde7daf433b697f3a538a747370cb37fd19c5bff8268fc7bcf1bd6344726` |
| [Reconciled rows](replay-outcomes.jsonl) | `f1f5cec1b5b92abd72ad43b773f82797b64a0eb9b746d878ad6ddd496cf62012` |

The audit and corpus runner agree on all 93 statuses and scores.
The audit's exit code is 1 because all rows timed out. The deadline
margin includes the time to collect each watchdog result.

| Program after the loft | Program worker timeouts | Body worker timeouts |
| --- | ---: | ---: |
| Through-hole | 0 | 38 |
| Through-hole, one `cutBlind`, through-cut | 25 | 4 |
| Through-hole, two `cutBlind` calls, through-cut | 15 | 0 |
| Through-hole, through-cut, four `cut` calls | 3 | 3 |
| Through-hole, through-cut, six `cut` calls | 1 | 4 |
| Total | 44 | 49 |

Program worker margins range from −34.4 ms to −31.8 ms. Body worker
margins range from −25.7 ms to −4.8 ms. The supplemental pre-loft
check of the placed sections recovered a correspondence for all 93
stems and middle `v = 0.5` for every triple. Its smallest mean pairing
score gap was `6.56e-5`, above the model's linear tolerance of `1e-7`.

### Frozen area residual on 004294

Stopping the original chain at `loft()` preserves the scoring
disagreement. The through-hole of radius 3.525 spans the full 28.42
depth. It removes two disks and adds one cylindrical wall. Its net
area contribution, `2πr(h − r)`, is `551.3801412333813`. The two
frozen CadQuery rows gain `551.3801412333814` from prefix to full
program. Arris gains `551.3801412333805` from the matched prefix to
the Full-clean full program. The agreement of these increments
locates the frozen area difference at the first loft. The hole
removes `1109.4102879861568` units of volume by `πr²h`, in agreement
with the frozen prefix and full volumes.

### Tracing the deadlines

A separate instrumented run of 004294 recorded the end of the program
worker at 8.22 s. Gym read back the body and finished Full with zero
violations and unchecked rows by 21.82 s. The body worker reached the
deadline during measurement. Removing the hole and its face selection
left the exact first loft, which completed in 23.41 s under the same
deadline. The 011780 prefix stopped after `hole()` reached Full before
timing out. The prefix stopped after the first `cutBlind()` reached
native read-back before timing out. Open CASCADE validated the two
prefixes and measured 255 and 259 faces respectively. Full-program
009738 also reached its deadline in Full. Keeping only the loft and
its cap selection reproduced the same stage on a valid 324-face oracle
body. The 507-face 004966 reached its deadline during native read-back.
Its corresponding query-only reduction reproduced the phase with a
valid 506-face oracle body.

The program worker traces also reproduced a deadline in
`Workplane.faces()`. The selector computes a centroid for each
candidate nonplanar face group to rank the groups along the specified
axis. In 017362 the first selector took 17.83 s and the second reached
the deadline. In 011780 and 016598 the third and fourth selectors,
respectively, reached the deadline after the preceding cuts finished.
The 000683 chain reached its deadline in the second selector. Its
reduction keeps the 422-face loft and repeats the first cap query.
One query delivers the native body to the body worker. Two queries
reproduce the program worker timeout in the second `faces()` call.
The two reductions have identical Open CASCADE measures and normalized
STEP data with SHA-256
`409fb6c47a03c9d67b67133c5158fcf7dca8900f34fa9587fe06a9f86ade3c99`.
The [retained traces and oracle reports](residual-evidence.json) include
the four full program-worker witnesses and the cropped programs. The
full-program Open CASCADE captures reproduce their frozen rows exactly.
The bundled report SHA-256 is
`00627c3341ac159e7e633f9c92f79588f9a3fe2bd26eb2a052d24d0ba6dcb24a`.

The [body-worker reduction](measurement-residual.json) replays only the
native result captured from the unchanged 004294 source. Gym delivered
the body worker at 8.22406 s of the original 30 s run, leaving
21.77594 s. With that budget and the same 512 MiB limit, the reduction
completed native import at 7.366 s and Full at 14.057 s, with zero
violations and unchecked rows. The watchdog returned a timeout at
21.801 s while measuring. The report retains the original source and
native body SHA-256 values, the frozen 199-face Open CASCADE row and the
observed body worker trace. SHA-256 of the report is
`9eb2288fd8d4e2515c9093a11d172b3d0bdc517b413dfe8e622a2cdf6716ce1d`.

### Reproduce the reports and reductions

Reconcile the raw corpus and audit captures to regenerate the 93 rows.

```sh
python3 "$fixture/replay_reports.py" reconcile "$capture" "$capture/replay-outcomes.jsonl"
```

The table lists the last observed stage for each of the 20 captures.
Each timeout stopped inside that stage. The 004294 first-loft control
completed measurement.

| Stem suffix | Full chain | Body operation prefixes | Repeated first face query after loft |
| --- | --- | --- | --- |
| 000683 | second `faces` | 1 Full, 2 native read | 1 native read, 2 second `faces` |
| 004294 | measurement | 1 completed | |
| 004966 | native read | | 1 native read |
| 009738 | Full | | 1 Full |
| 011780 | third `faces` | 2 Full, 3 native read | |
| 016598 | fourth `faces` | 3 Full, 4 native read | |
| 017362 | second `faces` | 1 Full, 2 native read | |

Run the traces in the disposable diagnostic Gym clone with the overlay,
release wheel and frozen inputs installed as above. Install the pinned
oracle environment before requesting fresh oracle captures. Use a fresh
output directory and keep the probes separate from the timed corpus replay.
Without a populated BenchCAD cache, leave `HF_HUB_OFFLINE` unset.

```sh
cd "$capture/gym"
uv sync --frozen --project tools/oracle --python /usr/bin/python3.12
traces="$capture/reductions"
trace() {
  number=$1
  shift
  .venv/bin/python -E -s "$fixture/replay_residual.py" \
    "$capture/frozen" "$traces" "helical_gear_${number}_s20260505" --oracle "$@"
}
for number in 000683 004294 004966 009738 011780 016598 017362; do
  trace "$number" || exit
done
for number in 000683 004294 017362; do
  trace "$number" --through 1 || exit
done
for number in 000683 011780 017362; do
  trace "$number" --through 2 || exit
done
for number in 011780 016598; do
  trace "$number" --through 3 || exit
done
trace 016598 --through 4
for number in 000683 004966 009738; do
  trace "$number" --repeat-selector 1 || exit
done
trace 000683 --repeat-selector 2

python3 "$fixture/replay_reports.py" bundle \
  "$capture/frozen" "$traces" "$capture/residual-evidence.json"
.venv/bin/python -E -s "$fixture/replay_residual.py" \
  "$capture/frozen" "$traces" helical_gear_004294_s20260505 \
  --body-only-from "$traces/helical_gear_004294_s20260505-full-30.json"
```

Each of the 20 captures writes `<stem>-<selection>-30.py` for the
source, `.json` for the timed trace, `.body` when the program worker
delivers native data, and `.oracle.json` and `.oracle.step` for the
fresh oracle. The selection is `full` for the original source, the
operation ordinal for `--through`, or `faces-N` for
`--repeat-selector N`. The bundle command checks the complete matrix,
source and body digests, normalized STEP data hashes, and the full
chains against their frozen oracle rows. The body-only probe uses the
full 004294 capture's source, native bytes and measured remaining
budget. It asserts the same measurement deadline and writes
`helical_gear_004294_s20260505-measure-only.json` with its frozen oracle
row. Worker times and deadline cutoffs depend on the machine.

### Stock adapter continuity

The same release wheel preserved every [contact 317 baseline
row](../../regression/cad-recode-sketch-contact-317/README.md#acceptance-replay)
in separate stock Gym environments. The 42 C16 BenchCAD bodies
passed Full after native read-back with zero violations and unchecked
rows. All native hashes, the frozen oracle rows, and all 33 agreements
and nine unclassified outcomes matched. The independent sprocket
calculation passed. The native report SHA-256 is
`3552910ea84b961d0a46cca050368e8e8b78f4f5c51ee03de17695148978283c`.

CAD-Recode matched all 968 oracle and fidelity rows. It produced 940
builds, 918 agreements, 22 unclassified outcomes and 28 typed refusals.
Stem 317 kept its pinned refusal. The fidelity table SHA-256 is
`6d2fb62c17c5d90011eaf117055bbada6533ffe4d6fcb7515134f72d5cefa1ec`.

All [15 drawing-order workers](../benchcad-gear-loft-validation.md#replay)
completed in 12.29–23.85 s and matched their saved native hashes, measures
and Full reports. The [three stock Gym lofts](../gym-explicit-loft-validation.md#tight-bounds-release-wheel-replay)
matched their saved reports and digests before and after read-back. The
release `loft_` corpus run passed 26 tests. The dedicated
`tight_bounds_loft_` test also passed.
