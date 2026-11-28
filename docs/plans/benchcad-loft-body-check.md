# Plan: benchcad-loft-body-check

- Started: 2026-11-29
- Milestone: post-C13 closure work beside the cycles (ADR-0020 §1)
- Idea: `docs/ideas/benchcad-loft-interpolation-and-body-check.md` (body worker deadline absorbed)

## Goal

The first loft from each of the three BenchCAD gear probes below returns a
checked and measured body within the arris-gym worker's existing 30 s
deadline. Each probe retains its placed sections, loft geometry, provenance
and Full validation from body import through the worker's result.

## Non-goals

- Explicit smooth loft section parameters, section correspondence changes and
  tighter geometric bounds. The corresponding measure gaps get their own work.
- Later operations in the gear programs and the arris-gym loft guards. The
  392 deferred gear programs stay in the pinned fidelity replay: 189 bevel
  gears and 110 two-section helical gears at the curved side guard, and 93
  helical gears at the three-section guard.

## Design deltas

- C13 left this closure gap open. On Arris 0.12.0 the consumer's three
  loft-only programs timed out in the body worker. Building the same loft
  and returning a unit box took 0.029–0.036 s. The pinned CadQuery 2.3.0 /
  Open CASCADE 7.9.3.0 prefixes each returned a valid solid (arris-gym
  ADR-0026 and `tests/fixtures/lofts/README.md`).
- Profile the worker path in order: build/write, `Model.read_body` (decode,
  import and transactional Full check under ADR-0029 §6), the worker's
  explicit `Model.check(body, "full")`, `mass_properties` and `bounds`.
  Attribute any checker cost to its row and, for S5, distinguish domain
  construction, candidate enumeration, tracing and subdivision. Time the
  stages separately in a diagnostic run and keep the actual sandbox for the
  deadline verdict.
- `docs/ARCHITECTURE.md` §The checker and `docs/DATA-MODEL.md` §Invariants
  describe the current Full rules. If S5 dominates, start with equivalent
  work reduction in `arris-check` (`full.rs`, `domain.rs`, `tree.rs`).
  A face-pair filter uses conservative trimmed face bounds with the current
  entity tolerances and falls through on absent or inconclusive bounds.
  Use a geometric shortcut only with a documented sufficient condition
  over the actual trims and their tolerances. Degree, shared topology and
  loft ancestry alone are insufficient. Preserve the existing trace and
  subdivision fallback and the distinction between a clear pair, a violation
  and an unchecked pair (ADR-0061, ADR-0068). B1 and other callers of the
  face-pair predicate serve as scope controls.
- If body import or measurement dominates, optimize that stage on its existing
  path in `arris-io` or `arris-ops`. The body format, transactional Full read
  contract, report semantics, measurement definitions and crate boundaries
  stay fixed. The plan adds no public Rust or Python types or signatures.

## Steps

**[1]** routine, mechanical work. **[2]** careful, a geometric or numeric
case within the design. **[3]** unproven, an algorithm or bound to establish.
Each step is one commit.

- [x] Step 1 **[2]** — Record the three exact first-loft prefixes in
  `tests/fixtures/regression/` with source hashes, attribution and prefix
  oracle records. Cut each oracle program at its first `.loft()`. Use the
  original XY bevel and XZ helical placements, cumulative normal offsets
  and drawing order. Add the ignored reproduction,
  profile the current release build and publish the stage timings and counts
  in the fixture notes. Use the unit-box return and the 48-nonplanar-side
  twisted polygon from arris-gym's loft fixtures as timing controls. Capture
  complete baseline reports and measures with a diagnostic budget if needed.
- [x] Step 2 **[3]** — Optimize the dominant phase from Step 1 and replay
  all three prefixes after the change. If the current build already meets
  the deadline and correctness checks, record that result and proceed to
  the corpus regression. For S5, start with the focused checks below and
  compare canonical reports with the original path on the same bodies. If
  a proof changes which pairs need the tracer, record its
  preconditions, fallback and regression evidence in a new ADR. Keep the
  shortcut in S5 if the B1 controls disagree under its different meeting
  rule. If the proof fails on a fold, contact or tolerance case, retain the
  original path for that case.
- [x] Step 3 **[2]** — Promote the passing regression fixtures to
  `tests/fixtures/loft/`, bless the corpus dumps and run the release wheel
  through five fresh one-worker sandbox runs per prefix. Publish the replay
  command, before/after stage timings, Full report comparison and measure
  deltas alongside the fixtures.

## Acceptance

Run the first loft of each pinned BenchCAD `code_gen` program at
`5919f578ab09ec283603a082fab07c7639ab56eb` (CC BY 4.0):

| Stem | Sections | Original source SHA-256 |
| --- | ---: | --- |
| `bevel_gear_012513_s20260505` | 2 | `1c376abb27a5b314c30471d504b29124fbb5b087c8494ca5a2d535f9f94d18ae` |
| `helical_gear_009003_s20260505` | 2 | `75b09782bb3a281e07a5a959c7b70025edbbb1881dc546a150511bef69d57ff5` |
| `helical_gear_004294_s20260505` | 3 | `c101ea48fda87fc6f7dac846329d5786ea46bc059dc387c9ea373ae398cb383d` |

- Oracle: run `tools/oracle_run.py --workers 1 --out PREFIX_REPORTS PREFIX_FILES...`
  from arris-gym with its pinned oracle. Record each prefix's hash, valid
  solid count, volume, area, centroid and bounds. Run the Arris recipe against
  the workspace oracle as well. Use existing fixture and arris-gym ADR-0005
  tolerances for like constructions. Where the pinned CadQuery geometry or
  bounds already differ, record the deltas and establish the Arris recipe's
  own geometric or oracle reference before changing code. Carry the known
  fidelity gaps forward explicitly. Hold counts, provenance and judged
  measures to the recorded baseline for each Arris prefix.
- Worker: run the matching direct `Sketch.loft` programs through
  `arris_gym.run(source, dialect="arris", timeout=30)` with the default
  memory limit and the unmodified worker. All 15 runs return `ok` within
  30 s. On each body require zero Full violations and zero new unchecked
  rows versus the timed baseline. Any formerly unchecked pair cleared by
  the change needs the certificate recorded in Step 2.
- First checker probe: `cargo test -p arris-ops --test loft s5_holds_a_twisted_ruled_loft_to_its_fold_and_a_matched_one_clean`
  and `cargo test -p arris-check --test full`. The matched loft stays clean,
  the fold still reports S5, the tangent NURBS pair and its crossing variant
  keep their verdicts, and the periodic rim and loose-tolerance B1 wall
  keep theirs. For pruning, compare against unpruned reports with unequal
  entity tolerances, gaps on both sides of the tolerance and equivalent
  periodic charts. For a certificate, exercise shared edges and shared
  vertices, cross-through and near-tangent controls, and inconclusive
  cases at the numerical stopping limit.
- Run `cargo test -p arris --test corpus loft_`,
  `cargo test -p arris-ops --test loft --test loft_prop` and
  `cargo test -p arris-io --test body --test cancel`. If the optimized path
  is metered, exercise cancellation and work limits through the affected
  public read or query with the new path active. A stopped read rolls back.
- Run `cargo test -p arris-ops --test surface_properties` with the rational
  square and polynomial strip controls for active trims on grid lines.

## Docs to update on completion

- `docs/ARCHITECTURE.md` §The checker and `docs/DATA-MODEL.md` §Invariants
  for any new face-pair rule. If Step 2 changes the read or measurement
  implementation, update the relevant §Native format or checker flux text.
- `docs/ROADMAP.md` §Beside the cycles and `AGENTS.md` current state with
  the closure result. `CHANGELOG.md` Unreleased with the consumer-visible
  improvement.

## Open questions

- Settled in Step 1. Both Full checks spend most of their time tracing S5
  pairs, particularly on the three-section loft. Start with that cost.
  Mass properties also take 19–28 s, so measure the whole worker again
  before deciding whether the quadrature needs equivalent work reduction.
  The [baseline profile](../../tests/fixtures/loft/benchcad-loft-body-check.md)
  records the attribution and the fidelity gaps.
- Settled in Step 2. The first trim-cell cover and quadrature change
  still left the three-section gear over the deadline. Keep the cover
  local to S5, refine it further along the rails and reduce allocation
  and copying within the existing Bernstein tracer. Retirement review
  restored sampled grid-line panels on contributing boundary pieces and
  made the quadrature bypass only the exactly zero Green terms (ADR-0105).
