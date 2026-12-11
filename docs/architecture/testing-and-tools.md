# Testing and developer tools

[Architecture](../ARCHITECTURE.md#formats-and-tools)

## Text dump and documentation checks

- **Text dump** (`arris-debug::dump_text`): the deterministic, diffable
  rendering of a body that fixtures store and tests compare. Not a format:
  it has no reader.
- **The docs-refs lint** (`crates/arris/tests/docs_refs.rs`): a plan file
  is deleted on retirement (`.agents/rules/docs-lifecycle.md`), so a
  citation of `docs/plans/<slug>` or `plans/<slug>` — the commit-message
  form `(plans/<slug> step N)` included — left behind under `crates/`,
  `tools/`, `.githooks/` or the root `Cargo.toml` after that outlives the
  file it points at. Proven the way `corpus_lint.rs` proves its own
  rules: against a scratch tree with a citation deliberately left
  dangling next to one that still resolves, not just by running clean
  against the real tree.

## Local and CI gates

- **The gate's tiers** (ADR-0032): `.config/nextest.toml` names the `fast`
  profile (the default minus `real_*` and the slow set, every single test
  of ~30 s or more that is not a property shard, as `tools/test-timings.sh
  --slow-set` prints it; `tools/profile-test.sh` holds the difference to
  that set) and `full`
  (the default, named). `tools/gate.sh` turns a path set into the filterset,
  case counts (16 at the hook, ADR-0066) and whether `cargo doc` is due,
  and `tools/gate-test.sh` asserts it, each `arris-ops` arm against the
  tree (a `loft` change selects the `loft` area, `along.rs` the `sweep`
  area, the rest of `sweep/` the whole corpus; a `blend/` change selects the
  `blend` area and the rows of every fixture outside `blend/`, `real/` and
  `regression/` whose `fixture.json` has a fillet or chamfer, and any caller
  of `blend` outside it widens that to the whole corpus). Workflows, the
  nextest config, regression fixtures and the oracle's files are placed
  too: a workflow or the config runs no nextest, only its tool test; a
  regression fixture runs the lint and the tests that read its slug; an
  oracle file runs the packages and binaries that call it. By default
  the pre-commit hook defers the test half when the parent passed or
  its verification is in flight. A queued run is covered by the next
  one over its range. A failed or missing verdict runs the test half
  inline over the changes since the last verified commit.
  `ARRIS_VERIFY=inline` waits for an in-flight verdict and runs the test
  half before committing (ADR-0078, ADR-0085).
  For changes to code or test behavior, `/retire` runs the full
  profile at 256 cases and records the verdict. `/close-cycle` and
  `/release` can reuse that verdict through `tools/gate-reuse.sh` while
  no code path differs. For a tooling-only change limited to shell
  scripts under `tools/`, workflow YAML and prose, `/retire` runs
  the affected checks and exercises changed routing. Full CI runs 1000
  cases. A pull
  request runs the cheap jobs and `pr-fast`, which uses the base
  revision's `tools/pr-check.sh` on the PR head to check its commits and
  run the tests its changes reach. A passing local `pr-check` verifies
  the topic tip for the push hook if it has no passing verdict. The
  `full-ci` label adds the full suite (ADR-0091). `tools/stop-gate.sh`
  stops a stuck hook or test run in the current checkout.
- **`tools/ci-reuse.sh`**: whether a push needs the suite again (ADR-0069).
  Finds the nearest green `main` commit, holds the diff to an allow-list of
  version-only and prose changes and prints `skip=true|false`; fails
  closed. `--self-test` runs it over scratch repositories.
- **`tools/test-timings.sh`**: the suite's wall clock, per test binary and
  whole, at whatever `ARRIS_PROPTEST_CASES` is set to; `--profile` times one
  nextest profile and lists its slowest tests; `--slow-set` prints the
  names the `fast` profile holds out of the hook, at the hook's case
  counts, with a 5/6 margin for a name already in it. Sharding the boolean
  properties and moving the suite onto `cargo nextest` took
  `cargo nextest run --workspace` from 445.68 s to 70.92 s at 256 cases and
  from 1656.26 s to 254.13 s at 1000, measured with this script on a
  16-core machine — 6.3×, within a tenth of the floor that machine's total
  work over its cores allows. Not a benchmark harness: it times binaries,
  not operations.

## Corpus benchmark and reader cost

- **The corpus benchmark** (`crates/arris/benches/corpus.rs`, `harness =
  false`, ADR-0024 §4): for every fixture under `boolean/`, `sweep/` and
  `blend/` whose recipe builds, the build and the tessellation at its
  `mesh_chord`, timed apart by `arris_debug::bench`. For every `real/`
  part that does not wait, the reader's read of its file, and the checker
  at `Fast` alone on each solid read. The reader runs that check in every
  build, so the read less the check is the reader without it. A part
  shrunk to a file another part already has is skipped. The timer takes a
  warm-up and five timed runs, their median and median absolute
  deviation, and writes a JSON `Report`. `--save` writes a report,
  `--compare` prints each case's ratio against a saved one, flagging
  those past `bench::RATIO_FLAG` (3×), and `--table` writes that
  comparison as markdown. A `*-holes-cut-many` fixture adds two cases, its
  `cut_many` and the chain of one-tool `cut`s that makes the same solid,
  timed apart (the 10×10 grid: 0.94 s against 21.5 s, 23×). Time is never a gate. `tools/bench-compare.sh`
  runs it against `target/bench/baseline.json` (`--bless` sets it) or a
  report named, and the nightly runs the same script against the last
  night's report. On the reference machine it is 514 cases (build 8.40 s, mesh
  6.90 s, read 25.68 s; measured 2026-10-07).
- **The reader's cost** in a release build (the benchmark's read cases,
  ADR-0025 §Consequences). The committed tier's files read in
  0.3 ms to 0.29 s each, 14 of 16 solid instances read. Two files are
  slower: CTC-05 in 2.08 s, the fits of a solid refused for a gap, and
  FTC-07 in 22.6 s, its fitted pcurves on B-spline faces. The checker at
  `Fast` is 2.4% (FTC-07) to 83% of a read, 36% to 83% on every other
  part it checks: 0.98 s of the 25.68 s, where it was 0.074 s of 20.99 s
  when this was first measured; the rise is not yet attributed.

## Real-part and script corpora

- **The real-part corpus** (ADR-0026). Its committed tier is the
  `part` fixtures under `real/`, run by `cargo test`
  (`tests/fixtures/README.md` §Part fixtures). Its fetched tier is
  `tools/real-parts.sh`: NIST's archives fetched into
  `target/real-parts/`, every file held to `tools/real-parts.sha256`,
  and each surveyed in its own process under a timeout
  (`arris_debug::survey`: Arris's read held to Open CASCADE's through
  the oracle's cache, then the battery). A failure is a panic, a
  checker-rejected `Ok`, an `Ok` outside the oracle's measures or a
  battery stage that is a kernel fault. It writes `histogram.md`,
  `failures.md` and `both.md`, the histogram over both tiers, and
  `fillet-by-part.md`, the fillet column by part (`arris_debug::census`:
  for each solid whose fillet stage Arris refuses, its first refusal at
  the battery's radius and what every blendable edge alone meets;
  `--example real_parts -- --census-committed` for the committed tier),
  and exits
  1 on a failure no line of `tools/real-parts.waits` excludes by a
  fixture still under `regression/`. `cargo run -p arris-debug
  --example real_parts -- --committed` prints the committed tier's
  histogram from its fixtures, which record the cycle of each refusal
  (`arris_debug::histogram`). `--example battery -- --write|--record`
  derives a part's battery operands and records each stage's class.
- **The script corpus** (`crates/arris-py/corpus/`, ADR-0067). 15 hobby
  parts and 3 CAE parts written as Python scripts on the raw binding (`part.py`),
  each calling operations as `run.stage("<name>", ...)`. Layout per part:
  `<slug>/part.py` (the script), `<slug>/oracle.json` (the same part as an
  oracle recipe with `checkpoints`), `<slug>/expected.json` (written by
  `expected.py` from Open CASCADE), and `<slug>/outcome.json` (what each
  stage did: `"ok"`, typed refusal, or `"not reached"`). A stage Open
  CASCADE cannot build records `{"refused": why}` in `expected.json`. A
  fault (`OpInternalError`, `ModelPoisonedError`, non-Arris exception, or
  checker failure) fails the test until shrunk to a
  `tests/fixtures/regression/` fixture and listed in
  `crates/arris-py/corpus/waits`. Run by
  `pytest crates/arris-py/tests/test_script_corpus.py` (each reached stage
  held to `Full` check, checkpoints, and byte-deterministic STEP round
  trip; CAE parts assert face tags survive cuts and reach the mesh).
  `tools/script-corpus.sh` runs `arris-debug`'s example `script_corpus` and
  writes `target/script-corpus/histogram.md`. Four parts (enclosure,
  spur-gear-blank, cantilever, duct-obstacle) also have `<slug>/build.py`,
  the same part on `arris.build`; the harness runs it against the same
  `oracle.json`, `expected.json` and `outcome.json`, and
  `corpus/README.md` records the line counts of both.

## Fuzzing and Nightly

- **The fuzz targets** (`fuzz/`, ADR-0024 §5): a crate outside the
  workspace (`exclude = ["fuzz"]`), unpublished, on nightly under
  `cargo fuzz` with `libfuzzer-sys` and `arbitrary`, none of them
  workspace dependencies. There are five targets. `intersect_surfaces`,
  `intersect_curve_surface` and `intersect_curves` each decode analytic
  operands in a pose from bytes, including NURBS curves given by their
  control points and the fitted curves of a section of two decoded
  surfaces. A number is folded into its range, so a mutation still
  decodes, and one in range decodes as itself, so `fuzz/seed.rs` writes
  every `tests/fixtures/geom/` pair as a seed. Each target asserts no
  panic, every hit on both operands within the tolerance (a surface
  pair's curves inside the region asked for), and the same answer twice.
  `step_read` runs `step::read` on any text into two fresh models,
  seeded from Arris's and Open CASCADE's STEP of every solid fixture's
  result, and asserts no panic, the same answer twice and a parse error
  placed inside the text. `body_read` runs `body::read` on any bytes and
  `body::from_json` on any that are UTF-8, seeded from the guard's files
  and read into a model that already holds a body, and asserts no panic,
  the same answer twice, a checker-green body on every read, and the
  model unchanged on every refusal. They run without ASan
  (`-s none`), which finds nothing in `forbid(unsafe_code)` crates and
  costs twentyfold. `fuzz/show.rs`
  decodes a crash.
- **`nightly.yml`** (ADR-0024 §3), on a schedule and on
  `workflow_dispatch`, with `ARRIS_ORACLE_CACHE=off` throughout. Its
  `seed` job draws one seed per run, `sha256` of the UTC date, printed as
  `ARRIS_PROPTEST_SEED=…`; a dispatch may replay a given one. On that
  seed it runs every property on a budget (ADR-0086): a shard runs chunks of
  8 cases until `ARRIS_PROPTEST_BUDGET` (3600 s) would be passed, with 5000
  cases, five times CI's, as the ceiling, and a failure prints the
  `ARRIS_PROPTEST_CHUNK` that replays its chunk alone. The properties run
  in 12 jobs packed by nextest filterset first-fit-decreasing on their
  measured times (each job's figure is in a comment of its matrix entry),
  two `-rest` jobs taking what the others do not name, under the `nightly`
  nextest profile (a 2 h cap per test, 4 h for the differential, a
  `global-timeout` that still writes JUnit). Each property and differential
  job's JUnit goes to `tools/nightly-triage.sh`, which prints every failure
  by signature: one listed in `tools/nightly-known.txt` under its open
  finding leaves the job green, a new one is red. It also runs the
  differential at 1000 recipes with the
  corpus's ignored tests, the corpus benchmark against the last night's
  report, each fuzz target for 30 minutes from a corpus kept in the
  Actions cache, and `tools/real-parts.sh` with the NIST archives cached
  by the manifest's hash, its histogram and failure list uploaded. A
  new signature fails its triage job. Fuzz failures fail their target's
  job. The `real-parts` job applies its own waits.
  The differential job's separate run of ignored corpus tests also has
  its own verdict.

## Oracle and debugging tools

- **The oracle** (`tools/oracle/`, Python 3.12, Open CASCADE through the
  `cadquery-ocp` wheels in a `uv` environment): `expected.py` builds each
  fixture's recipe in OCCT and writes `expected.json`; `compare.py` reads
  an Arris STEP file and compares it against that within the fixture's
  tolerances; `selftest.py` proves the oracle against closed forms and its
  own STEP. A second fixture kind, `geometry` (`tests/fixtures/geom/`),
  has no solid: named analytic surfaces and curves that the oracle
  evaluates, projects onto and intersects, and that
  `crates/arris-geom/tests/oracle.rs` compares Arris against — the
  parametrisation's ground truth. A third, `query` (`tests/fixtures/query/`,
  ADR-0053), is a solid recipe and the questions asked of its result
  (`arris_debug::query`), answered by the oracle, one kind for every query
  of the query cycle. It is run, never linked; no crate
  depends on it. The fixture format is `tests/fixtures/README.md`; its
  role is roadmap §Fixtures.
- **`arris-debug`** is dev-facing: the text dump (`dump_text`), the
  sample bodies built by hand through the raw insert with explicit
  pcurves (`sample::{cuboid, cuboid_nurbs, unit_box, cylinder, sphere,
  torus, patch}` — what the checker's tests start from, since they
  cannot use `arris-ops`; `sphere` is the body with a seam and two
  degenerate pole edges, `torus` the genus-1 one with two seams and no
  pole, and `patch` a rectangular sheet of any surface kind, the
  tessellation's property tests' operand) and through the Euler
  operators (`sample::frame`, the genus-1 twin of `boolean/frame-cut`), the rasteriser (`render_png`), the shaded labelled rasteriser (`render_labelled`, colouring triangles by provenance or role; `tools/showcase.sh` drives it for the README), and the samplers
  that feed it a curve or a surface without a body (`polyline_of`,
  `wireframe_of`), the Rerun stream, the fixture loader and corpus lint
  (`fixtures`; a solid fixture the runner compares under `primitive/`,
  `transform/`, `boolean/`, `sweep/`, `provenance/`, `blend/`, `offset/` or `shell/` without its
  committed dump per variant fails the lint, so an ignored fixture there does; a
  failure waiting for its fix sits under `regression/`, and fails the lint
  once it has a dump), the corpus runner (`corpus::run`, a module tree of `mod`, `stages`,
  `read_back`, `inputs` and `step/` by op family, where `build_step` is one
  dispatch over `fixtures::Step` — whose `Step::TAGS` a test holds against
  every `op ==` branch of the oracle's `recipe.py` — the fixture test of
  roadmap §Fixtures, one function per `corpus::Stage`, the six that read
  no file — checker, counts, measure, mesh, probes, provenance — run
  together by `corpus::run` before the STEP round trip and the dump — a `profile` step built into a `geom::Profile` kept
  beside the bodies for the sweep steps that name it, no body and no
  accounting of its own; a `scale_body` step finds its source by `of` and
  applies its positive finite `factor` about the world origin, using
  `gp_Trsf.SetScale` in the Open CASCADE oracle; a `fillet` or `chamfer` step's edges named by a point each,
  the edge `classify_point` answers `On(Edge)` for when no second edge of
  the body passes within the fixture's `probe` of the point, a
  `CorpusError::EdgePoint` otherwise; a `step` step's solid read by
  `arris_io::step::read` from the file beside the recipe, held to the
  recipe's SHA-256 of it and named by its `#id` — and, where an assembly
  places it more than once, by the placement whose centroid is nearest a
  point — the reader's refusal of it `CorpusError::Refused` (ADR-0026);
  a `part` fixture's file read whole by `part::run`, every solid held to
  the outcome the fixture records, each read one matched to the oracle's
  healed reading of its `#id` by centroid and put through the checker,
  counts where healing changed no topology, mass properties, mesh and
  dump (`tests/fixtures/README.md` §Part fixtures);
  checker, counts — a solid per lump — and genus,
  the oracle's reading
  of the STEP, the mass properties against the oracle's within the
  fixture's tolerances, the mesh closed and within `mesh_volume_rel`,
  every probe held to the recorded oracle class at the recipe's probe
  tolerance, or to the independently proven class for a pinned oracle
  disagreement (ADR-0015), provenance accounting, the dump;
  `ARRIS_BLESS=1` writing `dump.txt` (`dump.<variant>.txt` for another
  variant); a result the
  oracle recorded no solid for must fail with `OpError::Degenerate`, and
  one the recipe marks `analytic.expect_error` with that typed refusal,
  the run ending there with the oracle's numbers kept as the record of
  what Open CASCADE builds; one whose recipe states a convention Arris
  does not follow, `analytic.counts_differ`, held to the recipe's own
  counts with the oracle's kept as the record; one whose recipe states
  the oracle's measurements wrong, `analytic.measure_differs`, held to
  its closed forms of volume, area, centroid and inertia in the measure
  stage, the mesh check and `compare.py` alike — ADR-0015)
  over the
  oracle seam (`oracle::compare`: STEP under `target/inspect/`, which the runner
  names `<area>-<slug>-<variant>`, plus a digest of the directory for a
  scratch copy of a fixture, so two runs of a recipe never write one file;
  then `compare.py` through `uv`, a missing environment a loud error;
  `oracle::scratch_fixture`: a test's own recipe written under
  `target/inspect/<name>/` with its `expected.json` from `expected.py`
  — through `oracle::expected_batch`, which answers many such
  directories in one `expected.py` process, a recipe the oracle refuses
  an answer of its own and the rest still built —
  for a body the corpus does not hold — the revolves closing at a cone's
  apex or a sphere's pole, and the STEP tests' own bodies — held to the
  oracle's reading of its STEP all the same; every settled answer —
  a `MATCH`, a scratch `expected.json`, an STL reading — kept in
  `oracle::cache` under `target/oracle-cache/` by a key over every input
  the script reads and the oracle's own sources, so an unchanged call
  starts no Python, and `ARRIS_ORACLE_CACHE=off`, which CI sets, bypasses
  it — ADR-0024), and
  the seeded property-test runner and strategies (`prop`,
  with every analytic surface and curve in a random pose and random
  clamped NURBS curves and surfaces under `prop::geom`; sketches under
  `prop::profile` — `star`, a polygon with arcs and holes in either
  orientation; `rectilinear`, a staircase of segments parallel and
  perpendicular to an axis beside it or, half the time, reaching it —
  sides along the axis and notches cut in from it — and `general`, a
  convex polygon beside an axis or, one time in three, with a side along
  it, the chords beside that side closing at a cone's apex or a sphere's
  pole, whose segments sweep cones both ways, spheres and tori,
  the last two each given as a `Sweep` with the axis, a revolve angle and an extrude
  length; `prop::sweep`, Pappus's
  theorems as the oracle a sweep's volume and area are held to, taken
  in the profile's plane by `region_integral` and a quadrature over its
  boundary, an independent path from `measure`'s flux; and
  `prop::recipe`, whole corpus recipes — two to four boxes, cylinders and
  swept sketches, a box or cylinder edge blended, one face offset or the
  whole hollowed by `shell` first, each placed near
  the others under a shared pose and chained by one to three booleans,
  probed at every operand's centre and just in and out of its faces —
  which `corpus::build` builds without a directory or an oracle answer,
  and which the differential runs through both kernels — `differential::run`,
  ADR-0024 §2: `ARRIS_DIFF_CASES` recipes drawn from the property seed
  under `target/inspect/differential/`, answered by one
  `expected_batch`, judged on every core against `corpus::stages` with
  no dump and no STEP round trip, and sorted into `Agree`, `BothRefuse`,
  `KnownOracleDisagreement` after the independently proven class and all
  ordinary stages pass for a pinned probe (ADR-0015),
  `ArrisRefuses` counted per refusal name (`differential::refusal`: a
  `Degenerate`'s or an `Unsupported`'s), `OracleRefuses`, and the four
  that fail the run — `Disagree { stage }` (measurements held to the
  first-order bound of a boundary known to `t_arris + t_occ`, counts net
  of vertices that only split an edge), `CheckerViolation` (the checker
  at `Full`, an input it rejects, or the debug build's guard caught as a
  panic on the test side), `Internal` (a caught kernel fault, named by
  it) and `Panic` — unless a named exclusion
  (`differential::EXCLUSIONS`, each citing the `regression/` fixtures it
  waits on, which the corpus lint holds present) covers the symptom, when
  it is counted `Excluded` under its name; the property tests over the
  same booleans hold the same list (`exclusion_of_panic`,
  `exclusion_of_error`); each failing case shrunk through its
  `ValueTree` for at most `ARRIS_DIFF_SHRINK` candidates, the oracle run
  per candidate through its cache, and printed as a `fixture.json`;
  `crates/arris/tests/differential.rs` runs it and prints the
  histogram; `prop::recipe::multi_tool_recipe` draws one multi-tool `cut`
  or `fuse` of two to four tools in one call, a separate draw so the
  general one's seeded stream is unchanged, and the differential runs it
  against Open CASCADE's multi-tool boolean as well; `prop::recipe::split_recipe`
  draws one or two operands cut by a plane through a point near the first,
  either side kept, a third separate draw the differential holds to Open
  CASCADE's splitter). `prop` runs a
  property whole through `check`, or split across `k` shards through
  `prop_shards!`, which writes one `#[test]` per shard over a body given
  once so libtest's pool runs them at once instead of one property holding
  one thread. A shard draws from `shard_seed(base, i) = sha256(base ‖ i)`,
  which does not take `k`: raising a property's shard count shortens every
  existing shard's stream to a prefix of what it was rather than re-rolling
  the corpus, and `cases_per_shard` rounds up, so `k` shards run at least
  the configured cases and never fewer. A property whose case costs
  minutes carries a cost `c` (`/ c` after its shard list) and runs the
  configured cases over `c`, at least one a shard (ADR-0024's 2026-10-21
  amendment). A failure names its shard and
  prints the base seed and total that reproduce the whole run. It is a
  dev-dependency of the workspace's crates and never of a consumer. For
  the crates below it (`math`, `geom`, `topo`) that dev-dependency is a
  cycle, so their property tests are integration tests under
  `crates/<crate>/tests/`, where the crate is linked once and its types
  unify; a `#[cfg(test)]` module would see two copies), and `testing`
  (dev-only, not built for wasm32 since it takes `prop`'s
  `TestCaseError`: the helpers that used to be copied across test files —
  a relative-tolerance and period-aware numeric comparison (`close`,
  `close_param`), the provenance accounting a generated body's record
  owes (`entities_of`, `recorded_parts`, data-model §Provenance), and
  central differences against a curve's or surface's own analytic
  derivatives (`central_differences_curve`, `central_differences_surface`)
  — now imported once by `ops`, `geom`, `mesh` and `io`'s tests instead of held
  per file).
