# Plan — Differential binary-cut classification

- Started: 2026-12-11
- Milestone: [Beside the cycles](../ROADMAP.md#differential-binary-cut-classification)
- Idea: `docs/ideas/differential-binary-cut-classification.md` (absorbed).
  Decision of 2026-12-11, Q1 A: investigate the saved binary cut and
  let the first demonstrated divergence scope any correction.

## Goal

Pin the Dec 10 binary cut and its oracle occupancy. Establish where the
two kernels first differ at the saved world-space point. If the evidence
supports a local correction, the result classifies the saved point
`Inside` and agrees on nearby controls through the public query. If
current main already agrees, preserve the regression and identify the
change that resolved it.

## Non-goals

- The [November multi-tool disagreement](../BACKLOG.md#differential-multi-tool-probe-classifies-out-instead-of-in).
- Changes to the shared classification, tolerance or oracle contract.
  Any broader design starts with a separate decision and, when required, an ADR.

## Design deltas

- The reduction fuses the posed extrusions `o0` and `o1` into `r1`,
  then cuts the mirrored, posed revolve `m2` from `r1` to make `r2`.
  The original `m3-centre` and reduced `m2-centre` are the same point,
  `[-92.06648579316303, 21.16612425056386, 55.83038979527974]`.
  The recorded differential passed checker, counts, measures and mesh
  before Arris answered `Out` and Open CASCADE answered `In`.
- Use the existing `arris_debug::corpus::build` and
  `arris_ops::query::classify_points(&Model, Body, &[Point3], &Control)
  -> Result<Vec<Option<Classification>>, OpError>`. Public signatures,
  crate dependencies and provenance contracts stay as specified in
  [Architecture §Operations](../ARCHITECTURE.md#operations) and
  [ADR-0004](../adr/0004-booleans-by-general-fuse-over-coedges.md).
- Compare `o0`, `o1`, `m2`, `r1` and `r2` at that point using both
  recipe interpreters. Measure distance to the **trimmed** boundary,
  including edges and vertices, using Open CASCADE's
  `BRepExtrema_DistShapeShape` from a probe vertex to boundary faces and
  Arris's face-domain queries. Record the relevant entity tolerances and
  flag points in either boundary band. For points clear of both bands,
  check the union and difference membership identities. Compare the
  local result boundaries and ray hits to distinguish incorrect
  construction from incorrect query parity.
- A construction correction takes the first divergent operation in
  `arris-ops`. A predicate correction takes the first divergent
  decision in the query path or the existing `arris-check` classifier.
  The latter also serves shell nesting and boolean piece selection.
  Preserve the [checker rules](../ARCHITECTURE.md#the-checker) and
  [entity tolerances](../DATA-MODEL.md#tolerances). Apply
  [ADR-0024](../adr/0024-the-measuring-harness.md) to the fixture and
  [ADR-0015](../adr/0015-a-fixture-may-declare-the-oracle-wrong.md) if
  independent evidence contradicts the oracle.

## Steps

**[1]** routine, **[2]** careful geometry or numerics within an existing
design, **[3]** unproven algorithm or bound. The grade is the execution tier.

- [x] Step 1 **[2]** — Recover and hash-check the reduced recipe. Rebuild
  both kernels on current main with the cache off. Generate `expected.json`
  with `tools/oracle/expected.py` and pin the `In` result. If it fails,
  add the ignored `regression_differential_binary_cut_classification`
  corpus fixture and demonstrate the exact failing stage. If it passes,
  locate the resolving change by replay and land the passing fixture.
  The [regression fixture](../../tests/fixtures/regression/differential-binary-cut-classification/README.md)
  reproduces `Out` against `In` at the probes stage.
- [ ] Step 2 **[3]** — Run the operand and prefix comparisons above,
  inspect the geometry with `/inspect`, and pin measured inside/outside
  controls with oracle classes and clearance on either side of the
  relevant boundary. Record the first divergence, ray and trim evidence,
  and the supported correction in the fixture README. If Step 1 found a
  prior fix, use the historical failure for diagnosis and check the
  controls on current main. If a local change
  cannot resolve it within the existing contracts, stop for a scope
  decision with the saved evidence.
- [ ] Step 3 **[2]** — Correct the demonstrated local decision, if needed.
  Run the saved case and controls through the public query live and after
  native write/read, and run the
  affected layer's tests. Move the passing fixture into `boolean/`,
  enable `boolean_differential_binary_cut_classification`, and bless its
  dump. Add an Unreleased bullet if the behavior changes in this step.
- [ ] Step 4 **[2]** — Run final acceptance and record the revisions,
  differential histograms and consumer replay comparisons in the fixture
  README. If Step 1 found a prior fix, use that evidence in place of a
  correction commit and run the same acceptance on current main.

## Acceptance

- The [Dec 10 differential job](https://github.com/arris-labs/arris/actions/runs/48597705697/job/149334935180)
  tested `af8a24ec0ad475fdce94872a9ffc5d90c9468fbb` with seed
  `5aa6a647a19bb7850d14659588adcaed41ccab02772c51d4c6d1936c0117cd52`.
  From `junit-differential/junit.xml`, take the JSON object immediately
  after the `shrunk in 64 candidates` line in the failing test's
  `<failure>` text. Write the decoded XML text of that object plus one
  LF and check SHA-256
  `a4fc1a0055d7770916458113598a7b28d937a931f3020dfa210fa2a85f413cce`.
  If the artifact expires, regenerate from the tested revision and seed.
- `ARRIS_ORACLE_CACHE=off cargo test -p arris --test corpus
  boolean_differential_binary_cut_classification` and
  `cargo test -p arris --test corpus_lint` pass. The saved probe is
  `In` by Open CASCADE's `BRepClass3d_SolidClassifier` at the recorded
  probe tolerance and `Inside` in Arris, live and after native read-back.
  The nearby controls retain their pinned classes. Full, counts, mesh,
  provenance and dump hold under the existing corpus checks, with
  measures from the oracle's `GProp` path and the recipe's limits.
- Run `cargo test -p arris-check --test classify` if the shared classifier
  changes, plus `cargo test -p arris --test touching_lumps` for shell
  nesting and downstream cuts. Run `cargo test -p arris --test differential
  arris_and_the_oracle_agree_on_drawn_recipes -- --exact --nocapture`
  with `ARRIS_DIFF_CASES=1000` and `ARRIS_ORACLE_CACHE=off`, first with the Dec 10
  seed and then with `ARRIS_PROPTEST_SEED` unset for the fixed seed.
  Case 237 agrees and neither run introduces failures or exclusions.
- From one candidate wheel, run the pinned
  [consumer replays](../../tests/fixtures/blend/split-side-chamfer-full/README.md#consumer-replay)
  against the frozen CadQuery and Open CASCADE rows. Match the
  [same-domain retirement baseline](../../tests/fixtures/boolean/gym-split-cylinder/README.md#consumer-continuity)
  by stem and source hash. All 42 BenchCAD verdicts, native body digests
  and Full reports hold. All 968 CAD-Recode verdicts hold, including 940
  builds and the typed same-lump refusal on stem 317.

## Docs to update on completion

- Roadmap and Backlog Findings record the diagnosed layer, fixture and
  replay evidence. Replace the roadmap's plan link with the fixture
  evidence at retirement. Update the AGENTS.md current state and next item.
- Update Architecture §Operations or §The checker if the correction
  changes an algorithm documented there. Update public-facing release
  notes through the Unreleased bullet in the behavior-changing commit.

## Open questions

- ⚠ OPEN: Where does the first divergence occur, and is the saved point
  clear of both boundary bands? The executing agent settles this by Step 2
  and records the evidence that supports the correction or a scope decision.
