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
