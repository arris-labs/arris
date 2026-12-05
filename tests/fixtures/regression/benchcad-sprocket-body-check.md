# BenchCAD sprocket body-check replay

## Inputs and host

The baseline ran on 2026-12-06.

- Gym `40556060e28b91b6b678492731cb5837d4cbcdd0`, BenchCAD
  `code_gen` `5919f578ab09ec283603a082fab07c7639ab56eb` (CC-BY-4.0).
  The five stems are `double_simplex_sprocket_<number>_s20260505`.
  `006913` is the control. Each source hash matched the frozen fidelity
  and oracle rows. The uncompressed `oracle.jsonl.gz` SHA-256 is
  `db298f073af368bc5a73f6856134cd0c8bcafa4bb3a9f6a7911de668fd49136b`.
- Published Arris 0.13.0, x86-64 manylinux2014 wheel from the Gym lock,
  SHA-256 `5e14d0bd06f17dc77f1846fee8e3e792063a53ab9e6f0fc7a96c8c020e235e7f`.
- Development Arris 0.14.0.dev0, x86-64 manylinux 2.34 wheel built with
  `maturin build --release --locked` from
  `c7d5f96196cdc586809086a6d4b37f540f6cb53d`, SHA-256
  `e945522253f935498ab9b5dc6dbafaa80a5cca60d8e59e7e0aab68e34b96d85d`.
- AMD Ryzen 9 7950X, 16 cores and 32 hardware threads, affinity 0–31,
  no cgroup CPU quota, CPU governor `powersave`, CPython 3.12.13 and
  NumPy 2.3.4 on both wheels. Gym limited each sandbox worker to 512 MiB
  of address space. Runs within the matrix ran sequentially, with one
  or four programs allowed in flight within each run.

| Stem | Program SHA-256 | Independent volume | Independent area |
| --- | --- | ---: | ---: |
| `009108` | `d9ab53a723093f12d67ba2cd4681e6232ee10f728aac2ac6ec856745c99f852e` | 3255566.6679703263 | 377324.79773513693 |
| `009154` | `d3341a18d538b2b404248f49b7917740412d4f724ed59988ed067fc5e257ba14` | 4431750.149412653 | 469225.3371573093 |
| `011623` | `536c1c1ceedfa148ed7f6e5b748314db5c082b3e62d62f802a40775a7e42acbc` | 1192001.5803563155 | 214409.0271885097 |
| `013358` | `3cf7a62ba2c7fd276214d105ea99ebae3c086732ad1e07af66c7b1a34a2ef73c` | 237419.80068095255 | 70203.71371444745 |
| `006913` | `6bbf8daa9497bf7315cd776eecd76a8bb21c68d9101d97918acebda24dfe5d9f` | 48864.3438513469 | 15467.475758088663 |

The independent centroid and bounds for each stem are in Gym's
`verdicts.json`. [Pinned Gym records](https://github.com/arris-labs/arris-gym/tree/40556060e28b91b6b678492731cb5837d4cbcdd0/tests/fixtures/c2/benchcad)

## Replay

From the pinned Gym tree, use `uv sync --locked --extra corpus`.
Use the locked Python environment for the release, then install the
development wheel with `uv pip install --no-deps` into a separate copy
of that environment. Set `run` to a new directory for each repetition
and select the Python executable for that wheel.

```sh
printf 'double_simplex_sprocket_%s_s20260505\n' \
  009108 009154 011623 013358 006913 > "$slice"
benchcad=tests/fixtures/c2/benchcad
mkdir -p "$run"
"$python" -E -s tools/cq_corpus.py --corpus benchcad \
  --slice "$slice" --replay-oracle-rows "$benchcad/oracle.jsonl.gz" \
  --verdicts "$benchcad/verdicts.json" --out-dir "$run/out" \
  --work-dir "$run/chunks" --timings "$run/timings.jsonl" \
  --workers "$workers" --timeout "$deadline"
```

For each wheel, run three repetitions with one worker and then three
with four workers at 240 s, then repeat both at 30 s. Each entry below
is elapsed time and signed deadline margin in seconds, followed by the
Gym build status. Gym retries timed-out jobs once and identifies the
worker that hit the shared deadline. The margin includes per-job worker
startup and result delivery. Each job gets its own deadline when it starts.

## Deadline results

All 120 executions completed on their first attempt. All 60 release rows
matched the corresponding frozen fidelity rows exactly. The development
rows differed from the frozen rows only in the Arris version. Every
240 s run produced five `ok` builds classified `occt_wrong` against
the pinned oracle, as did each 30 s run.

| Wheel | 240 s, one worker | 240 s, four workers | 30 s, one worker | 30 s, four workers |
| --- | ---: | ---: | ---: | ---: |
| 0.13.0 | +213.022 s | +212.466 s | +2.865 s | +2.331 s |
| 0.14.0.dev0 | +213.246 s | +212.472 s | +3.162 s | +2.275 s |

Each cell gives the smallest deadline margin across the five stems and
three repetitions.

### Release wheel

240 s deadline, 1 worker.

| Stem | Run 1 | Run 2 | Run 3 | Final disagreement class |
| --- | --- | --- | --- | --- |
| 009108 | 26.052 (+213.948, ok) | 25.893 (+214.107, ok) | 25.954 (+214.046, ok) | occt_wrong |
| 009154 | 26.723 (+213.277, ok) | 26.505 (+213.495, ok) | 26.509 (+213.491, ok) | occt_wrong |
| 011623 | 26.978 (+213.022, ok) | 26.667 (+213.333, ok) | 26.613 (+213.387, ok) | occt_wrong |
| 013358 | 26.584 (+213.416, ok) | 26.531 (+213.469, ok) | 26.641 (+213.359, ok) | occt_wrong |
| 006913 | 2.811 (+237.189, ok) | 2.807 (+237.193, ok) | 2.810 (+237.190, ok) | occt_wrong |

240 s deadline, 4 workers.

| Stem | Run 1 | Run 2 | Run 3 | Final disagreement class |
| --- | --- | --- | --- | --- |
| 009108 | 26.765 (+213.235, ok) | 26.784 (+213.216, ok) | 26.774 (+213.226, ok) | occt_wrong |
| 009154 | 27.421 (+212.579, ok) | 27.453 (+212.547, ok) | 27.534 (+212.466, ok) | occt_wrong |
| 011623 | 27.445 (+212.555, ok) | 27.517 (+212.483, ok) | 27.490 (+212.510, ok) | occt_wrong |
| 013358 | 27.286 (+212.714, ok) | 27.394 (+212.606, ok) | 27.358 (+212.642, ok) | occt_wrong |
| 006913 | 2.909 (+237.091, ok) | 2.886 (+237.114, ok) | 2.899 (+237.101, ok) | occt_wrong |

30 s deadline, 1 worker.

| Stem | Run 1 | Run 2 | Run 3 | Final disagreement class |
| --- | --- | --- | --- | --- |
| 009108 | 25.944 (+4.056, ok) | 25.910 (+4.090, ok) | 25.875 (+4.125, ok) | occt_wrong |
| 009154 | 26.556 (+3.444, ok) | 26.470 (+3.530, ok) | 26.422 (+3.578, ok) | occt_wrong |
| 011623 | 26.559 (+3.441, ok) | 26.629 (+3.371, ok) | 26.552 (+3.448, ok) | occt_wrong |
| 013358 | 26.533 (+3.467, ok) | 26.532 (+3.468, ok) | 27.135 (+2.865, ok) | occt_wrong |
| 006913 | 2.800 (+27.200, ok) | 2.814 (+27.186, ok) | 2.798 (+27.202, ok) | occt_wrong |

30 s deadline, 4 workers.

| Stem | Run 1 | Run 2 | Run 3 | Final disagreement class |
| --- | --- | --- | --- | --- |
| 009108 | 26.769 (+3.231, ok) | 26.734 (+3.266, ok) | 26.845 (+3.155, ok) | occt_wrong |
| 009154 | 27.436 (+2.564, ok) | 27.402 (+2.598, ok) | 27.669 (+2.331, ok) | occt_wrong |
| 011623 | 27.476 (+2.524, ok) | 27.493 (+2.507, ok) | 27.661 (+2.339, ok) | occt_wrong |
| 013358 | 27.310 (+2.690, ok) | 27.330 (+2.670, ok) | 27.462 (+2.538, ok) | occt_wrong |
| 006913 | 2.901 (+27.099, ok) | 2.902 (+27.098, ok) | 2.921 (+27.079, ok) | occt_wrong |


### Development wheel

240 s deadline, 1 worker.

| Stem | Run 1 | Run 2 | Run 3 | Final disagreement class |
| --- | --- | --- | --- | --- |
| 009108 | 26.016 (+213.984, ok) | 25.964 (+214.036, ok) | 25.950 (+214.050, ok) | occt_wrong |
| 009154 | 26.598 (+213.402, ok) | 26.565 (+213.435, ok) | 26.485 (+213.515, ok) | occt_wrong |
| 011623 | 26.754 (+213.246, ok) | 26.612 (+213.388, ok) | 26.634 (+213.366, ok) | occt_wrong |
| 013358 | 26.557 (+213.443, ok) | 26.532 (+213.468, ok) | 26.549 (+213.451, ok) | occt_wrong |
| 006913 | 2.807 (+237.193, ok) | 2.798 (+237.202, ok) | 2.807 (+237.193, ok) | occt_wrong |

240 s deadline, 4 workers.

| Stem | Run 1 | Run 2 | Run 3 | Final disagreement class |
| --- | --- | --- | --- | --- |
| 009108 | 26.828 (+213.172, ok) | 26.795 (+213.205, ok) | 26.904 (+213.096, ok) | occt_wrong |
| 009154 | 27.518 (+212.482, ok) | 27.390 (+212.610, ok) | 27.477 (+212.523, ok) | occt_wrong |
| 011623 | 27.519 (+212.481, ok) | 27.515 (+212.485, ok) | 27.528 (+212.472, ok) | occt_wrong |
| 013358 | 27.484 (+212.516, ok) | 27.391 (+212.609, ok) | 27.317 (+212.683, ok) | occt_wrong |
| 006913 | 2.904 (+237.096, ok) | 2.911 (+237.089, ok) | 2.898 (+237.102, ok) | occt_wrong |

30 s deadline, 1 worker.

| Stem | Run 1 | Run 2 | Run 3 | Final disagreement class |
| --- | --- | --- | --- | --- |
| 009108 | 25.922 (+4.078, ok) | 25.943 (+4.057, ok) | 25.943 (+4.057, ok) | occt_wrong |
| 009154 | 26.550 (+3.450, ok) | 26.459 (+3.541, ok) | 26.499 (+3.501, ok) | occt_wrong |
| 011623 | 26.644 (+3.356, ok) | 26.615 (+3.385, ok) | 26.712 (+3.288, ok) | occt_wrong |
| 013358 | 26.539 (+3.461, ok) | 26.534 (+3.466, ok) | 26.838 (+3.162, ok) | occt_wrong |
| 006913 | 2.805 (+27.195, ok) | 2.799 (+27.201, ok) | 2.794 (+27.206, ok) | occt_wrong |

30 s deadline, 4 workers.

| Stem | Run 1 | Run 2 | Run 3 | Final disagreement class |
| --- | --- | --- | --- | --- |
| 009108 | 26.830 (+3.170, ok) | 26.984 (+3.016, ok) | 26.893 (+3.107, ok) | occt_wrong |
| 009154 | 27.407 (+2.593, ok) | 27.426 (+2.574, ok) | 27.353 (+2.647, ok) | occt_wrong |
| 011623 | 27.725 (+2.275, ok) | 27.486 (+2.514, ok) | 27.570 (+2.430, ok) | occt_wrong |
| 013358 | 27.370 (+2.630, ok) | 27.343 (+2.657, ok) | 27.386 (+2.614, ok) | occt_wrong |
| 006913 | 2.896 (+27.104, ok) | 2.911 (+27.089, ok) | 2.902 (+27.098, ok) | occt_wrong |

## Native read-back and independent measures

A separate 240 s sandbox run per wheel retained the uninstrumented
body bytes and measurements. Both wheels built one solid and the
body worker returned zero Full violations for each stem. Gym's
agreement limits were `1e-9` for relative volume, relative area
and centroid distance over the reference diagonal, and `1e-6`
for the largest absolute bounds deviation.
Both wheels returned identical measurements.
The native body SHA-256 matched between wheels for each stem.

| Stem | Arris faces | Relative volume | Relative area | Centroid / diagonal | Absolute bounds |
| --- | ---: | ---: | ---: | ---: | ---: |
| `009108` | 6383 | 1.43e-15 | 4.01e-15 | 7.26e-17 | 2e-07 |
| `009154` | 6493 | 1.98e-14 | 1.33e-14 | 3.25e-17 | 2e-07 |
| `011623` | 6492 | 8.99e-15 | 4.34e-15 | 3.1e-17 | 2e-07 |
| `013358` | 6492 | 4.9e-16 | 1.87e-15 | 8.1e-17 | 2e-07 |
| `006913` | 1519 | 3.75e-14 | 1.06e-13 | 1.04e-14 | 2e-07 |

## Sandbox phase profiling

Use the same locked Gym checkout, wheel environments and five-stem slice as
the deadline replay. Submit the five unmodified sources from
`arris_gym.census.benchcad.read()` to a new `Sandbox().run_many` for each
repetition, with `dialect="cq"`, the default 512 MiB worker limit and
`timeout=240`. Run three repetitions with one worker and three with four
workers on each wheel.

For the `009154` prefixes, retain lines 1–27 through the second `.union()`
or lines 1–29 through `.hole(156.54)`, then close the outer expression and
append `show_object(result)`. Run each prefix twice in isolation per wheel.
The full-program replay covers the final keyway. Each prefix builds anew
from the same source start. Set `mode` to `full` or `prefix` and select the
wheel's Python as for the deadline replay.

```sh
"$python" -E -s - "$slice" "$workers" "$mode" <<'PY_PROFILE'
from pathlib import Path
from sys import argv

from arris_gym import Sandbox
from arris_gym.census import benchcad

slice_file, workers, mode = argv[1:]
stems = set(Path(slice_file).read_text().splitlines())
programs = [p for p in benchcad.read() if p.stem in stems]
assert {p.stem for p in programs} == stems
texts = [p.text for p in programs]
if mode == "prefix":
    program = next(p.text for p in programs if "_009154_" in p.stem)
    lines = program.splitlines(keepends=True)
    texts = ["".join(lines[:end]) + ")\nshow_object(result)\n" for end in (27, 29)]
with Sandbox() as sandbox:
    results = sandbox.run_many(texts, dialect="cq", timeout=240, workers=int(workers))
    assert sandbox.executions == len(texts)
for result in results:
    assert result.status.value == "ok" and not result.violations
    print(result.program_sha256, result.body.sha256, result.seconds)
PY_PROFILE
```

In a scratch Gym checkout, record the differences of `time.monotonic_ns()`
and `time.process_time_ns()` on entry and exit of these calls.

| Gym file | Span | Call |
| --- | --- | --- |
| `sandbox/_program.py` | Construction | `exec(code, namespace)` |
| `sandbox/_program.py` | Write | `solid.model.write_body(solid.body)` |
| `sandbox/_body.py` | Read | `model.read_body(data)` |
| `sandbox/_body.py` | Explicit Full | `model.check(body, CHECK_LEVEL)` |
| `sandbox/_body.py` | Measurement | `_measures(model, body, report, tight_bounds=…)` |
| `sandbox/_run.py` | Frame parsing | `program_verdict` and `body_verdict` |

Keep the probes on the existing worker paths and carry their records over
the existing stderr pipe. Emit the caller's trace after computing
`ExecResult.seconds`. The two workers still use one deadline. The residual
wall time is elapsed time minus the five worker spans and the two frame
parsing spans. It includes worker setup and exit, Python compilation and CQ
setup, frame writing and transport, and probe serialization. The frame
parsing CPU delta comes from the caller process and can include its other
threads. The residual has only a wall measurement.

Compare each full-program result with the same wheel's uninstrumented
sandbox result using its program hash, native body SHA-256, measurements
and violation list. For the explicit Full comparison, read the saved native
bytes into a fresh model on the same wheel and call `Model.check(body,
"full")` without timing. Compare the report text, ordered violation strings
and ordered unchecked rows by code and text. Check the measurements again
on that body using Gym's measurement routine.

The original timing probe recorded the report text digest, ordered
violation strings and an ordered unchecked-row digest. Gym's
measurements captured faces, shells and genus from the report. To
compare the entire Euler line, extend the probe's report record with
`repr(report.euler)` after the timed Full span. Submit one
copy of each of the seven matched body digests per wheel directly to
`Zygote.execute(JobKind.BODY, ...)` with a fresh 240 s deadline and the
same 512 MiB limit. Compare that worker's report, including Euler, with
the fresh untimed check and compare both sets of measurements with the
saved results. The phase tables use the original program and body worker
timings. The supplemental replay runs the body worker on saved native
bytes and supplies the Euler comparison.

### Matched outputs

All 60 full-program profiles matched their uninstrumented same-wheel
program hashes, body digests, measurements and the recorded parts of
the explicit Full reports. The prefix timings also repeated with
identical digests, report records and measurements. All 14 supplemental
body-worker replays matched their same-wheel untimed checks on the full
report and measurements. Every check returned zero violations and zero
unchecked rows. The Euler lines matched on both wheels, with counts
given as vertices, nondegenerate edges, faces, loops, shells and genus.

| Stem or prefix | Native body SHA-256 on both wheels | Euler counts |
| --- | --- | --- |
| `006913` | `085f64811b08274ce5ae5c7510447b7439f988ffeb872d9d7cb8c4e4ac687a44` | 2021, 3535, 1519, 1524, 1, 1 |
| `009108` | `03b318437dbaeab01b1780f2b8d09776442e8ac57ec57313d5a8add80bad553e` | 8509, 14887, 6383, 6388, 1, 1 |
| `009154` | `118567470a746c4014d76c428695143db877c27c76305006e9ed253eb84155d4` | 8655, 15142, 6493, 6499, 1, 1 |
| `009154-bore` | `7eb71f8fcb07c126d5ac0bbbf1c604bcbc77c26799ac21bc28018543757ca4dd` | 8647, 15130, 6489, 6495, 1, 1 |
| `009154-second-union` | `3a87b9819f2bced8c92971c5b1f5463c5f2b3badb6861bf9505a7351b2d8d1d8` | 8645, 15127, 6488, 6492, 1, 0 |
| `011623` | `af544653f97ede0e2ff8e8e239773076e95fde3c083be6732a0778345631a888` | 8654, 15140, 6492, 6498, 1, 1 |
| `013358` | `68537ed440c20305f551e855ef39eda979929cb9dd29abd8a9b70e14a1bce2ee` | 8654, 15140, 6492, 6498, 1, 1 |

### `009154` after the unions and cuts

The phase entries are observed wall / process CPU ranges in seconds.
Elapsed and residual columns give wall time in seconds. Each prefix
cell covers two isolated runs. The keyway row uses the three isolated
full-program runs per wheel.

| Wheel | Body delivered | Faces | Construction | Write | Native read | Explicit Full | Measurement | Residual | Elapsed |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0.13.0 | Second union | 6488 | 13.57–13.59 / 13.57–13.59 | 0.017–0.018 / 0.017–0.018 | 4.00–4.01 / 4.00–4.01 | 3.98 / 3.98 | 0.97–0.98 / 0.97–0.98 | 1.00 | 23.55–23.57 |
| 0.13.0 | Bore | 6489 | 14.87–14.90 / 14.87–14.90 | 0.017–0.018 / 0.017–0.018 | 4.02–4.06 / 4.02–4.06 | 3.99–4.00 / 3.99–4.00 | 0.97–0.98 / 0.97–0.98 | 0.99 | 24.87–24.95 |
| 0.13.0 | Keyway | 6493 | 16.41–16.50 / 16.41–16.49 | 0.017 / 0.017 | 4.04–4.05 / 4.04–4.05 | 3.99–4.02 / 3.99–4.02 | 0.99 / 0.99 | 0.99–1.00 | 26.45–26.56 |
| 0.14.0.dev0 | Second union | 6488 | 13.61–13.66 / 13.61–13.65 | 0.018 / 0.018 | 4.02–4.03 / 4.02–4.03 | 4.00–4.15 / 4.00–4.15 | 0.97 / 0.97 | 0.99 | 23.66–23.77 |
| 0.14.0.dev0 | Bore | 6489 | 14.86–14.88 / 14.85–14.87 | 0.017 / 0.017 | 4.03 / 4.03 | 3.98 / 3.98 | 0.96–0.97 / 0.96–0.97 | 0.99–1.00 | 24.86–24.87 |
| 0.14.0.dev0 | Keyway | 6493 | 16.39–16.46 / 16.39–16.46 | 0.017–0.018 / 0.017–0.018 | 4.05–4.08 / 4.05–4.08 | 4.00–4.04 / 4.00–4.04 | 0.97–0.98 / 0.97–0.98 | 0.99–1.00 | 26.48–26.53 |

Across all 48 complete large-sprocket profiles, construction took
16.12–17.63 s wall and accounted for 61.6–64.3% of elapsed time. Native
read took 3.78–4.29 s and explicit Full took 3.73–4.26 s. These two
stages already totaled about 8 s after the second union
of `009154`. The two cuts increased the face count from 6488 to 6493
and brought its isolated construction up from 13.57–13.66 s to
16.39–16.50 s.

The smaller `006913` body took 0.92–0.96 s to construct, 0.34–0.35 s
to read, 0.33–0.35 s for explicit Full and 0.23–0.25 s to measure.
Its residual wall time stayed near 1 s, about as long as all three
body-worker spans combined. Over all profiles, the residual ranged
from 0.96–1.05 s. Program-frame parsing took 0.71–4.04 ms wall and
process CPU. Body-frame parsing took 0.04–0.11 ms on both clocks.

### Complete program phase ranges

Each row covers three 240 s runs. Elapsed and residual are wall seconds.
Construction, write, native read, explicit Full and measurement show wall
/ process CPU seconds. The last two columns give percentages of each
run's elapsed wall time, calculated before rounding. Read + Full includes
both the native read's internal validation and the explicit Full check.
The deadline tables above give the actual margins at both deadlines.

#### Arris 0.13.0

| Stem | Workers | Elapsed | Construction | Write | Native read | Explicit Full | Measurement | Residual | Construction (%) | Read + Full (%) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `006913` | 1 | 2.79–2.80 | 0.92 / 0.91–0.92 | 0.004 / 0.004 | 0.34–0.35 / 0.34–0.35 | 0.33–0.34 / 0.33–0.34 | 0.23 / 0.23 | 0.97 | 32.77–32.92 | 23.93–24.13 |
| `006913` | 4 | 2.89–2.90 | 0.95 / 0.95 | 0.004 / 0.004 | 0.35 / 0.35 | 0.34 / 0.34 | 0.24–0.25 / 0.24–0.25 | 1.01 | 32.64–32.82 | 23.67–23.87 |
| `009108` | 1 | 25.86–25.92 | 16.12–16.16 / 16.12–16.15 | 0.017 / 0.017 | 3.90–3.95 / 3.90–3.95 | 3.85–3.86 / 3.85–3.86 | 0.97 / 0.97 | 0.99 | 62.20–62.35 | 30.01–30.15 |
| `009108` | 4 | 26.59–26.96 | 16.56–16.70 / 16.56–16.70 | 0.019 / 0.019 | 4.01–4.03 / 4.01–4.03 | 3.96–4.26 / 3.96–4.26 | 1.00–1.04 / 1.00–1.04 | 1.04 | 61.58–62.37 | 29.78–30.76 |
| `009154` | 1 | 26.45–26.56 | 16.41–16.50 / 16.41–16.49 | 0.017 / 0.017 | 4.04–4.05 / 4.04–4.05 | 3.99–4.02 / 3.99–4.02 | 0.99 / 0.99 | 0.99–1.00 | 62.05–62.10 | 30.34–30.38 |
| `009154` | 4 | 27.28–27.35 | 16.94–16.99 / 16.94–16.99 | 0.019 / 0.019 | 4.14–4.18 / 4.14–4.18 | 4.10–4.15 / 4.10–4.15 | 1.01–1.06 / 1.01–1.06 | 1.03–1.04 | 62.03–62.12 | 30.14–30.38 |
| `011623` | 1 | 26.56–26.61 | 16.51–16.54 / 16.51–16.54 | 0.017–0.018 / 0.017–0.018 | 4.03–4.09 / 4.03–4.09 | 3.99–4.01 / 3.99–4.01 | 0.99–1.00 / 0.99–1.00 | 0.99 | 62.09–62.24 | 30.22–30.37 |
| `011623` | 4 | 27.38–27.54 | 17.07–17.13 / 17.07–17.13 | 0.018 / 0.018 | 4.14–4.17 / 4.14–4.17 | 4.10–4.13 / 4.10–4.13 | 1.02–1.06 / 1.02–1.06 | 1.03–1.04 | 62.18–62.33 | 30.08–30.24 |
| `013358` | 1 | 26.43–26.51 | 16.91–16.95 / 16.91–16.95 | 0.021 / 0.021 | 3.78–3.82 / 3.78–3.82 | 3.73–3.74 / 3.73–3.74 | 0.99 / 0.99 | 0.99 | 63.94–63.99 | 28.44–28.49 |
| `013358` | 4 | 27.15–27.29 | 17.43–17.54 / 17.43–17.54 | 0.021–0.022 / 0.021–0.022 | 3.88–3.89 / 3.88–3.89 | 3.78–3.87 / 3.78–3.87 | 0.98–1.01 / 0.98–1.01 | 1.04–1.05 | 64.10–64.27 | 28.10–28.40 |

#### Arris 0.14.0.dev0

| Stem | Workers | Elapsed | Construction | Write | Native read | Explicit Full | Measurement | Residual | Construction (%) | Read + Full (%) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `006913` | 1 | 2.80–2.83 | 0.93 / 0.93 | 0.004 / 0.004 | 0.34 / 0.34 | 0.33–0.35 / 0.33–0.35 | 0.23 / 0.23 | 0.96–0.97 | 33.06–33.24 | 23.79–24.43 |
| `006913` | 4 | 2.90–2.91 | 0.95–0.96 / 0.95–0.96 | 0.004 / 0.004 | 0.35 / 0.35 | 0.34 / 0.34 | 0.24–0.25 / 0.24–0.25 | 1.01 | 32.87–33.08 | 23.61–23.74 |
| `009108` | 1 | 25.87–26.12 | 16.12–16.16 / 16.11–16.16 | 0.017–0.018 / 0.017–0.018 | 3.92–4.16 / 3.92–4.16 | 3.86–3.87 / 3.86–3.87 | 0.96–0.97 / 0.96–0.97 | 0.99 | 61.70–62.31 | 30.03–30.71 |
| `009108` | 4 | 26.77–26.87 | 16.67–16.72 / 16.67–16.72 | 0.019 / 0.019 | 4.02–4.08 / 4.02–4.08 | 3.98–4.00 / 3.98–4.00 | 1.02–1.04 / 1.02–1.04 | 1.03–1.04 | 62.23–62.36 | 29.87–30.05 |
| `009154` | 1 | 26.48–26.53 | 16.39–16.46 / 16.39–16.46 | 0.017–0.018 / 0.017–0.018 | 4.05–4.08 / 4.05–4.08 | 4.00–4.04 / 4.00–4.04 | 0.97–0.98 / 0.97–0.98 | 0.99–1.00 | 61.91–62.07 | 30.45–30.56 |
| `009154` | 4 | 27.38–27.49 | 17.01–17.07 / 17.01–17.07 | 0.019–0.020 / 0.019–0.020 | 4.15–4.29 / 4.15–4.29 | 4.11 / 4.11 | 1.03–1.04 / 1.03–1.04 | 1.03–1.04 | 61.87–62.24 | 30.12–30.54 |
| `011623` | 1 | 26.61–26.66 | 16.56–16.59 / 16.56–16.58 | 0.017–0.018 / 0.017–0.018 | 4.06–4.09 / 4.06–4.09 | 4.00 / 4.00 | 0.98–0.99 / 0.98–0.99 | 0.99 | 62.15–62.25 | 30.26–30.35 |
| `011623` | 4 | 27.47–27.52 | 17.09–17.10 / 17.09–17.10 | 0.018–0.020 / 0.018–0.020 | 4.16–4.17 / 4.16–4.17 | 4.11–4.15 / 4.10–4.15 | 1.03–1.05 / 1.03–1.05 | 1.03–1.04 | 62.16–62.24 | 30.15–30.21 |
| `013358` | 1 | 26.48–26.59 | 16.96–17.02 / 16.96–17.01 | 0.019 / 0.019 | 3.79–3.83 / 3.79–3.82 | 3.74–3.75 / 3.74–3.75 | 0.97–0.99 / 0.97–0.99 | 0.99–1.00 | 63.96–64.06 | 28.46–28.50 |
| `013358` | 4 | 27.31–27.43 | 17.54–17.63 / 17.53–17.63 | 0.020 / 0.020 | 3.91–3.95 / 3.91–3.95 | 3.80–3.81 / 3.80–3.81 | 0.99–1.01 / 0.99–1.01 | 1.04–1.05 | 64.21–64.28 | 28.15–28.28 |

### Effect of concurrent workers

Moving from one to four workers raised median elapsed time by 0.83–0.90 s
for the four large sprockets across both wheels. Construction accounted
for the biggest increase, 0.48–0.62 s. Native read and explicit Full
each added 0.05–0.14 s, and residual wall time added 0.04–0.06 s.
Construction, read, explicit Full and measurement each stayed within
5 ms of their process CPU times across the profiles. The slowdown showed
up in CPU time as well as wall time. The cause of the extra CPU time
remains undetermined. The smaller control added 0.10 s to
median elapsed on both wheels.

### Native read breakdown

Stock-wheel samples frequently lost caller frames. The native breakdown
uses wall spans in scratch release-mode Rust builds from the two wheel
sources. Read each saved body into a fresh model through
`arris_io::body::read`. Time the binary header and compatibility decode
together, and time the import transaction and its `check(m, copy,
Level::Full)` call. Subtract the nested Full span from the import span
to obtain import and validation outside the checker. The timed Gym
workers above used the original wheels.

| Source | Bodies | Header and decode (ms) | Import outside Full (ms) | Internal Full (ms) | Internal Full share of Rust read |
| --- | --- | ---: | ---: | ---: | ---: |
| `23cd0a58` | Four large stems and two prefixes | 7.7–9.3 | 21.1–25.6 | 3735–3998 | 99.1–99.3% |
| `23cd0a58` | 006913 | 4.0 | 6.3 | 336 | 97.0% |
| `c7d5f961` | Four large stems and two prefixes | 7.4–11.8 | 20.7–25.5 | 3808–4113 | 99.1–99.3% |
| `c7d5f961` | 006913 | 3.3 | 6.4 | 337 | 97.2% |

## Recommendation

Defer a performance change. The historical 30 s miss did not recur in
this five-program replay. The 30 s runs had at least 2.865 s of margin
with one worker and 2.275 s with four. Both wheels delivered identical
native body bytes and measurements, and every explicit Full report
had zero violations and zero unchecked rows. The comparison covers
three repetitions per setting on one x86-64 host. The original misses
occurred in the full corpus and its eight-worker retry. Earlier Gym
results also include aarch64 and different execution environments.
These runs establish the observed margins for this host and slice.
[Historical deadline evidence](../../../docs/ROADMAP.md#benchcad-sprocket-body-check-profiling)

If misses recur, profile the failing workload on the affected host
and worker setting. Start by measuring whether the body worker can
use the Full report already computed during the native read. For the
large bodies this could save roughly four seconds per job, the cost
of the explicit Full pass. An experiment should preserve the native
read's validation and rejection semantics, and prove that the report
available to Gym has the same ordered violations, unchecked rows and
Euler line, with the same body digests and measures on the five pinned
programs.
Construction is the largest phase, but these spans aggregate the
whole program and give no basis for choosing a kernel optimisation
within it. [Native read validation](../../../docs/adr/0029-body-bytes.md)
