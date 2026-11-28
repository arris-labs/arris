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
padding as CadQuery's bounds. Arris's current conservative control-net
box reaches approximately ±27.501 in X and ±27.061 in Z.

The table compares Arris with the pinned CadQuery prefixes using
arris-gym ADR-0005. The relative measure deltas use the larger measure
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
`26d722502c18855341997fbda34e86a9f588e832` and arris-gym
`62c42779cc5125c6642d2b059882f8e2e0da8557`. The arris-gym package source
matches the baseline revision's. Stage timings are single runs in
seconds on the same machine as the baseline, with other test work active.
[ADR-0105](../../../docs/adr/0105-s5-reuses-bounds-of-spline-trim-cells.md)

| Fixture | Build | Write bytes | Read body | Explicit Full | Mass properties | Bounds |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Bevel 012513 | 0.028 | 0.0015 | 3.38 | 4.22 | 1.47 | 0.0033 |
| Helical 009003 | 0.025 | 0.0014 | 6.37 | 5.99 | 1.41 | 0.0039 |
| Helical 004294 | 0.037 | 0.0019 | 9.58 | 8.74 | 1.85 | 0.0029 |
| Twisted polygon, 48 NURBS side faces | 0.162 | 0.0005 | 1.55 | 1.08 | 0.30 | 0.0007 |

The twisted polygon control also returned `ok` in 4.18 s through the
sandbox.

The diagnostic Full reports match the saved baseline reports, including
Euler counts and zero violations and unchecked rows. Native body bytes,
loft provenance fingerprints, face kinds, bounds and solid counts also
match. The table measures changes against the Arris baseline. Inertia
uses the maximum absolute component change.

| Fixture | Volume delta | Area delta | Centroid distance | Inertia delta |
| --- | ---: | ---: | ---: | ---: |
| Bevel 012513 | 0 | +2.27e-13 | 3.24e-16 | 1.14e-13 |
| Helical 009003 | −9.09e-13 | 0 | 5.21e-16 | 5.82e-11 |
| Helical 004294 | 0 | +8.50e-10 | 6.81e-16 | 4.66e-10 |

All 15 fresh sandbox runs returned `ok` within 30 s. Each returned zero
violations and a native body digest matching its diagnostic run, which
also checks for unchecked rows. The worker counts and measurements
match those same diagnostic results.

| Fixture | Run 1 (s) | Run 2 (s) | Run 3 (s) | Run 4 (s) | Run 5 (s) |
| --- | ---: | ---: | ---: | ---: | ---: |
| Bevel 012513 | 8.69 | 8.91 | 8.08 | 7.93 | 8.69 |
| Helical 009003 | 9.45 | 9.47 | 9.45 | 9.38 | 9.41 |
| Helical 004294 | 23.51 | 21.11 | 20.41 | 17.38 | 17.35 |

## Replay

From the workspace, build a release wheel and install it in the Python
environment that has arris-gym. The sandbox starts its workers with a
fresh environment, so the interpreter must resolve that wheel from its
installed packages.

```sh
maturin build --release --locked --manifest-path crates/arris-py/Cargo.toml --out target/benchcad-wheel
uv pip install --python "$(command -v python)" --reinstall --no-deps target/benchcad-wheel/arris-*.whl
python tests/fixtures/benchcad_loft_probe.py --repeat 5 tests/fixtures/loft/benchcad-*-gear-*
for fixture in tests/fixtures/loft/benchcad-*-gear-*; do
  python tests/fixtures/benchcad_loft_probe.py --stages "$fixture"
done
python tests/fixtures/benchcad_loft_probe.py --discard tests/fixtures/loft/benchcad-*-gear-*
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
  ../arris/tests/fixtures/loft/benchcad-*-gear-*/oracle.py
```

Regenerate workspace expectations with
`uv run --project tools/oracle tools/oracle/expected.py tests/fixtures/loft/benchcad-*-gear-*`
from Arris.
