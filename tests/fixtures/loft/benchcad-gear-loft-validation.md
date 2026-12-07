# BenchCAD first-loft body checks

The three directories preserve the prefix through the first `.loft()`
from the [BenchCAD dataset](https://huggingface.co/datasets/BenchCAD/BenchCAD)
`code_gen` revision
`5919f578ab09ec283603a082fab07c7639ab56eb`, licensed under
[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
`oracle.py` keeps the source text through the loft call and closes the
result expression. `program.py` translates the placed polygons into
`Sketch.loft(kind="smooth")`, pairing the original drawing starts.
The source starts the bevel on XY and both helical gears on XZ. A
positive XZ offset advances along −Y in CadQuery and Arris.
The [helical gear prefix witnesses](benchcad-helical-gear-fidelity/README.md)
record the rail correspondence, the controlled rephased rebuilds and the
area integration results for the same two helical prefixes.

| Fixture | Original source SHA-256 | Plane offsets along the normal | Edges per section |
| --- | --- | --- | ---: |
| [Bevel 012513](benchcad-bevel-gear-012513) | `1c376abb27a5b314c30471d504b29124fbb5b087c8494ca5a2d535f9f94d18ae` | XY 0, 9.29 | 144 |
| [Helical 009003](benchcad-helical-gear-009003) | `75b09782bb3a281e07a5a959c7b70025edbbb1881dc546a150511bef69d57ff5` | XZ 0, 19.94 | 196 |
| [Helical 004294](benchcad-helical-gear-004294) | `c101ea48fda87fc6f7dac846329d5786ea46bc059dc387c9ea373ae398cb383d` | XZ 0, 14.21, 28.42 | 196 |

`oracle-report.json` records the prefix hash, measures and valid single
solid from CadQuery 2.3.0 and Open CASCADE 7.9.3.0. `expected.json`
records the workspace Open CASCADE 8.0.1.0.0 construction. Its standard
`ThruSections` construction matches bevel. For the helical programs,
both CadQuery and the standard workspace loft rephase the section starts.
The workspace's `drawn_polygon` construction instead sews the placed
caps with one exact Bézier side per pair of corresponding drawn edges.
Each vertex rail is linear for two sections and interpolates three for
Helical 004294. The two summed chords for Helical 004294 are equal,
giving middle parameter 0.5 and middle Bézier pole
`2 P_middle − (P_first + P_last)/2`. The caps, sides and their measurements
therefore follow from the listed vertices. The workspace oracle also
read and measured each Arris STEP export. All three matched the
drawing-order reference at the fixture tolerances, including inertia,
counts and probe classifications.

The two-section tight bounds are the union of the cap bounds. On the
three-section loft each side at a fixed height parameter is a line
between two quadratic rails. Evaluating each rail's coordinate at the
endpoints and any interior stationary point gives tight bounds
`[-18, -28.42, -17.854] .. [18, 0, 17.854]`, the same to the oracle's
padding as CadQuery's bounds. The Arris baseline's conservative control-net
box reaches approximately ±27.501 in X and ±27.061 in Z.

The table compares the Arris baseline with the pinned CadQuery prefixes
using arris-gym ADR-0005. The relative measure deltas use the larger measure
as denominator. The centroid distance is divided by the reference box
diagonal. The bound delta is the largest absolute coordinate difference.

| Fixture | Volume delta | Area delta | Centroid distance / diagonal | Bound delta |
| --- | ---: | ---: | ---: | ---: |
| Bevel 012513 | < 1e-15 | < 1e-15 | < 1e-15 | 1.00e-7 |
| Helical 009003 | −10.21% | +0.814% | 3.06e-8 | 1.00e-7 |
| Helical 004294 | −8.85% | +12.46% | < 1e-15 | 9.5010001 |

`arris-baseline.json` records each direct program's full report, measures,
face kinds and loft provenance fingerprint. Each body has one shell and
one solid, with zero violations and zero unchecked rows after native
read-back. The bevel has 144 NURBS side faces and two planar caps. Each
helical has 196 NURBS side faces and two planar caps.

The [rephased helical prefixes](benchcad-helical-gear-fidelity/README.md)
recover the pinned CadQuery volumes and adaptive areas using the same
smooth loft API. This page retains the drawing-order controls. All 15
stock workers match their saved measures, Full reports and native body
digests in the [continuity replay](benchcad-helical-gear-fidelity/README.md#stock-adapter-continuity).

## Baseline timings

The release build is Arris `a1934769fe6bf80ebad7eb9360c2e2528075e49c`
(0.13.0.dev0) with arris-gym `b5a50df1ad122a98fca4e94d1200756cd0db83fa`
on an AMD Ryzen 9 7950X. Each deadline verdict uses a fresh sandbox with
the default memory limit. Diagnostics time the same kernel calls without
the worker deadline. The elapsed figures are single-run observations
in seconds, including cold worker startup in the sandbox columns.

| Fixture | Build | Write bytes | Read body | Explicit Full | Mass properties | Bounds | Sandbox | Build, return unit box sandbox |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- | ---: |
| Bevel 012513 | 0.039 | 0.0012 | 8.15 | 7.91 | 18.61 | 0.0022 | timeout, 30.11 | 1.05 |
| Helical 009003 | 0.026 | 0.0014 | 15.66 | 15.41 | 23.98 | 0.0026 | timeout, 30.10 | 1.05 |
| Helical 004294 | 0.044 | 0.0017 | 33.42 | 32.94 | 27.99 | 0.0028 | timeout, 30.10 | 1.07 |
| Twisted polygon, 48 NURBS side faces | 0.115 | 0.0004 | 2.48 | 2.44 | 6.06 | 0.0007 | ok, 12.05 | |

The twisted polygon uses `curved-side-limit` in arris-gym's
`tests/fixtures/lofts/runtime-contexts.json`. The unit-box control runs
the gear's build in the program worker and leaves the body worker with
only the box to read and measure. In diagnostic runs, writing, reading,
explicitly checking and measuring the box together took under 2 ms.

Separate instrumentation of the transactional Full check timed native
decode at 0.32–0.49 ms on the gears and import plus validation at
0.51–0.73 ms. The table gives the instrumented check's elapsed times and
S5 work for that pass. The explicit Full pass has the same pair counts
and work distribution.

| Fixture | Domains, E8 and L5 (ms) | S5 box collection (µs) | S5 pairs | Rejected by boxes | NURBS traces (two NURBS) | S5 total (s) | Trace time (s) | Subdivision calls | B1/B2 (s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Bevel 012513 | 4.50 | 4.73 | 10,585 | 9,317 | 1,268 (980) | 6.28 | 6.24 | 0 | 1.64 |
| Helical 009003 | 6.12 | 5.86 | 19,503 | 14,661 | 4,842 (4,450) | 13.11 | 13.06 | 0 | 2.28 |
| Helical 004294 | 6.18 | 5.83 | 19,503 | 11,051 | 8,452 (8,060) | 31.23 | 31.17 | 0 | 2.54 |
| Twisted polygon | 1.52 | 2.15 | 1,225 | 1,065 | 160 (64) | 1.85 | 1.84 | 0 | 0.57 |

Pair enumeration, box tests and remaining S5 work together took at most
0.06 s per check. Tracing gives the first optimization target. The
measured body also pays for ten separate flux components and an area
integral in `mass_properties`. That stage alone leaves around 2 s of
the deadline on the largest baseline, so the worker replay will show
whether S5 changes suffice.

## Optimized release timings

The replay used a release wheel built from Arris
`fcd91c38f4b9055f7246c002f3dfcd2b6a1358a9` and arris-gym
`62c42779cc5125c6642d2b059882f8e2e0da8557`. The arris-gym package source
matches the baseline revision's. Stage timings are single runs in
seconds on the same machine as the baseline.
[ADR-0105](../../../docs/adr/0105-s5-reuses-bounds-of-spline-trim-cells.md)

| Fixture | Build | Write bytes | Read body | Explicit Full | Mass properties | Bounds |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Bevel 012513 | 0.019 | 0.0009 | 2.87 | 2.88 | 5.61 | 0.0019 |
| Helical 009003 | 0.022 | 0.0012 | 4.22 | 4.05 | 7.82 | 0.0026 |
| Helical 004294 | 0.024 | 0.0014 | 7.04 | 7.08 | 8.70 | 0.0026 |
| Twisted polygon, 48 NURBS side faces | 0.131 | 0.0004 | 1.06 | 1.06 | 1.88 | 0.0007 |

The twisted polygon control returned `ok` in 4.91 s through the
sandbox. The three unit-box return controls finished in 0.99–1.00 s.

The diagnostic Full reports match the saved baseline reports, including
Euler counts and zero violations and unchecked rows. Native body bytes,
loft provenance fingerprints, face kinds, bounds and solid counts also
match. The table measures changes against the Arris baseline. Inertia
uses the maximum absolute component change.

| Fixture | Volume delta | Area delta | Centroid distance | Inertia delta |
| --- | ---: | ---: | ---: | ---: |
| Bevel 012513 | 0 | 0 | 0 | 0 |
| Helical 009003 | 0 | 0 | 0 | 0 |
| Helical 004294 | 0 | 0 | 0 | 0 |

All 15 fresh sandbox runs returned `ok` within 30 s. Each returned zero
violations and a native body digest matching its diagnostic run, which
also checks for unchecked rows. The worker counts and measurements
match those same diagnostic results.

| Fixture | Run 1 (s) | Run 2 (s) | Run 3 (s) | Run 4 (s) | Run 5 (s) |
| --- | ---: | ---: | ---: | ---: | ---: |
| Bevel 012513 | 13.02 | 12.40 | 12.71 | 12.40 | 12.50 |
| Helical 009003 | 16.94 | 17.03 | 16.86 | 16.76 | 16.79 |
| Helical 004294 | 24.60 | 24.66 | 24.56 | 24.48 | 24.34 |

## Explicit parameter change replay

The [Gym reductions replay](gym-explicit-loft-validation.md#installed-release-wheel-replay)
records the Arris release wheel digest and the pinned Gym environment
used here. The three original prefixes ran with the chord default.
An initial series overlapped the 3,232-test verification of step 2.
One Helical 004294 run reached the body worker deadline at 30.04 s.
The other 14 workers passed, and all three diagnostics matched the
baseline. After the background verification finished, the full series
ran again with the same wheel, environment and limits.
All 15 fresh workers in that series returned `ok` within 30 s at 512 MiB per worker.

| Fixture | Run 1 (s) | Run 2 (s) | Run 3 (s) | Run 4 (s) | Run 5 (s) |
| --- | ---: | ---: | ---: | ---: | ---: |
| Bevel 012513 | 11.53 | 11.43 | 11.28 | 11.45 | 11.62 |
| Helical 004294 | 23.71 | 23.77 | 23.73 | 23.61 | 23.81 |
| Helical 009003 | 15.78 | 15.62 | 16.18 | 16.04 | 15.93 |

The native read-back diagnostics matched each `arris-baseline.json`
exactly for volume, area, centroid, inertia, bounds, solid count,
face kinds and the complete Full report. Each report had one shell,
genus 0, zero violations and zero unchecked rows. The worker's native
body digest, measures, topology counts and face kinds matched the
diagnostic run for all five repeats of each prefix. Each diagnostic
matched the baseline program digest and provenance fingerprint, including
the generated, modified and deleted row counts.

| Fixture | Native body SHA-256 | Provenance SHA-256 |
| --- | --- | --- |
| Bevel 012513 | `4414b77bf1c8236c2d88ac255136d12c0e3ea884c745aceefb7a2a670749989e` | `3571284f33148bf04e582fdbf84ea16985837c904b3e92a18a0211f904768797` |
| Helical 004294 | `db9bdce0d5a63effca79f178ec095df53fe63ec6f28aaf9972cd2df5f6c32124` | `f759215cc2092382bb3d5bb693e1160d0d12260d8cecb74908fc6be3280d2fbb` |
| Helical 009003 | `d66e72ee3d3eb3e4c26791a7232a6a8234e3bfee229d5d45aa17dc539750be85` | `f759215cc2092382bb3d5bb693e1160d0d12260d8cecb74908fc6be3280d2fbb` |

| Fixture | Build (s) | Write bytes (s) | Read body (s) | Explicit Full (s) | Mass properties (s) | Bounds (s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Bevel 012513 | 0.019 | 0.0010 | 2.88 | 2.87 | 5.69 | 0.0018 |
| Helical 004294 | 0.025 | 0.0015 | 7.62 | 7.05 | 8.65 | 0.0025 |
| Helical 009003 | 0.023 | 0.0012 | 4.06 | 4.06 | 7.80 | 0.0026 |

The commands under Replay produced `gear-workers.jsonl` and
`gear-stages.jsonl` in the local `target/explicit-loft-replay` directory.
The stage command ran in a separate process for each prefix. The
initial series is retained under `with-verification/` in that directory.

## Tight bounds release wheel replay

The [Gym replay](gym-explicit-loft-validation.md#tight-bounds-release-wheel-replay)
records the installed Arris release wheel digest and the pinned Gym
source. All 15 fresh workers returned `ok` within 30 s at 512 MiB per
worker. The first invocation recorded nine completed runs before the
command runner interrupted it. The remaining six runs used the same wheel,
environment and limits.

| Fixture | Run 1 (s) | Run 2 (s) | Run 3 (s) | Run 4 (s) | Run 5 (s) |
| --- | --- | --- | --- | --- | --- |
| Bevel 012513 | 12.91 | 12.68 | 12.98 | 13.15 | 12.77 |
| Helical 004294 | 25.46 | 25.39 | 26.36 | 25.27 | 25.06 |
| Helical 009003 | 17.14 | 17.14 | 17.53 | 17.58 | 17.11 |

Every worker matched the diagnostics after native read-back for native
body digest, bounds, volume, area, centroid, solid count, face kinds and
reported topology counts. The diagnostics matched the
[recorded native and provenance digests](#explicit-parameter-change-replay)
and each `arris-baseline.json` for the program digest, volume, area,
centroid, inertia, solid count, face kinds and generated, modified and
deleted provenance counts.

Before and after native read-back, each body had one solid, one shell,
genus 0, zero violations and zero unchecked rows. The complete Full
reports matched the baseline. Each padded box extended the exact lower
and upper coordinates outward by about 2 × 10⁻⁷ per side.

| Fixture | Vertices | Edges | Faces | Loops | Face kinds |
| --- | --- | --- | --- | --- | --- |
| Bevel 012513 | 288 | 432 | 146 | 146 | 144 nurbs, 2 plane |
| Helical 004294 | 392 | 588 | 198 | 198 | 196 nurbs, 2 plane |
| Helical 009003 | 392 | 588 | 198 | 198 | 196 nurbs, 2 plane |

| Fixture | Padded bounds | Maximum delta vs. CadQuery prefix | Maximum delta vs. Arris baseline |
| --- | --- | --- | --- |
| Bevel 012513 | `[-9.0800002, -9.0800002, -0.0000002]` .. `[9.0800002, 9.0800002, 9.2900002]` | 1.00e-07 | 0 |
| Helical 004294 | `[-18.0000002, -28.4200002, -17.8540002]` .. `[18.0000002, 0.0000002, 17.8540002]` | 1.00e-07 | 9.501 |
| Helical 009003 | `[-12.0000002, -19.9400002, -11.9480002]` .. `[12.0000002, 0.0000002, 11.9480002]` | 1.00e-07 | 0 |

The release corpus tests `loft_benchcad_` and `tight_bounds_loft_` also
passed.

## Replay

From a checkout of the commit being replayed, build a release wheel and
install it in the Python environment that has arris-gym. The sandbox
starts its workers with a fresh environment, so the interpreter must
resolve that wheel from its installed packages.

```sh
maturin build --release --locked --manifest-path crates/arris-py/Cargo.toml --out target/benchcad-wheel
uv pip install --python "$(command -v python)" --reinstall --no-deps target/benchcad-wheel/arris-*.whl
python_bin="$(command -v python)"
sha="$(git rev-parse HEAD)"
job="$PWD/target/benchcad-workers-$(git rev-parse --short "$sha")"
tools/launch-at-commit.sh "$sha" "$job" sh -c '
  "$1" tests/fixtures/benchcad_loft_probe.py --repeat 5 \
    tests/fixtures/loft/benchcad-*-gear-[0-9]* > "$2/workers.jsonl"
' sh "$python_bin" "$job"
```

In the harness, wait for the detached job with
`tools/launch-at-commit.sh --wait "$job"`. The command returns the probe's
exit status. Count the worker records with `wc -l < "$job/workers.jsonl"`
once the probe creates the file. A complete run records 15 workers.
Run the diagnostic and corpus checks separately.

```sh
for fixture in tests/fixtures/loft/benchcad-*-gear-[0-9]*; do
  python tests/fixtures/benchcad_loft_probe.py --stages "$fixture"
done
python tests/fixtures/benchcad_loft_probe.py --discard tests/fixtures/loft/benchcad-*-gear-[0-9]*
python tests/fixtures/benchcad_loft_probe.py --control ../arris-gym/tests/fixtures/lofts/runtime-contexts.json
cargo test --release -p arris --test corpus loft_benchcad_
```

Each worker repeat calls `arris_gym.run(source, dialect="arris", timeout=30)`
from a fresh Python process to avoid the sandbox's in-process cache.
The sandbox uses its default limit of 512 MiB per worker.
The per-fixture diagnostic process keeps the default Arris build model
empty at the start of each program. A shared process would accumulate
entities and change the arena indices in the provenance fingerprint.

The baseline release times out on all three lofts. To regenerate the
pinned prefix oracle reports, run from the arris-gym checkout.

```sh
python tools/oracle_run.py --workers 1 --out prefix-reports.jsonl \
  ../arris/tests/fixtures/loft/benchcad-*-gear-[0-9]*/oracle.py
```

Regenerate workspace expectations with
`uv run --project tools/oracle tools/oracle/expected.py tests/fixtures/loft/benchcad-*-gear-[0-9]*`
from Arris.
