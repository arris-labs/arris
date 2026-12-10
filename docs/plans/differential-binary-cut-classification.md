# Plan — Differential binary-cut classification

- Started: 2026-12-11
- Milestone: [Beside the cycles](../ROADMAP.md#differential-binary-cut-classification)
- Idea: `docs/ideas/differential-binary-cut-classification.md` (absorbed).
  Decision of 2026-12-11, Q1 A: investigate the saved binary cut and
  let the first demonstrated divergence scope any correction.

## Goal

Preserve the Dec 10 binary-cut reduction and its recorded oracle
occupancy. Hold Arris to the proven `Outside` classification at the
saved world-space point and to oracle agreement on both cap controls.
Report the pinned Open CASCADE false positive as a known disagreement
in the differential.

## Non-goals

- The [November multi-tool disagreement](../BACKLOG.md#differential-multi-tool-probe-classifies-out-instead-of-in).
- Changes to kernel classification, construction or tolerances. The
  oracle disagreement is specific to the saved probe and its pinned
  recipes.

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
- Step 2 compares `o0`, `o1`, `m2`, `r1` and `r2` at that point using both
  recipe interpreters. Measure distance to the **trimmed** boundary,
  including edges and vertices, using Open CASCADE's
  `BRepExtrema_DistShapeShape` from a probe vertex to boundary faces and
  Arris's face-domain queries. Record the relevant entity tolerances and
  flag points in either boundary band. For points clear of both bands,
  check the union and difference membership identities. Compare the
  local result boundaries and ray hits to distinguish incorrect
  construction from incorrect query parity.
- Apply [ADR-0015](../adr/0015-a-fixture-may-declare-the-oracle-wrong.md)'s
  independent-evidence rule to this exact probe and record the
  classification amendment with the test change. Keep Open CASCADE's
  actual `In` in the generated oracle record. Require Arris `Outside`
  independently of that record. All other comparisons follow
  [ADR-0024](../adr/0024-the-measuring-harness.md).
- Identify the original and reduced cases by recipe identity, the
  corresponding probe label, exact coordinates, oracle pin and
  `In` versus `Outside` result. A match accounts for that probe only.
  Check every other probe and all remaining stages, including provenance.
  Count the known disagreement separately from agreement and from the
  differential's recipe exclusions with the debug harness outcome
  `Outcome::KnownOracleDisagreement`.

## Steps

**[1]** routine, **[2]** careful geometry or numerics within an existing
design, **[3]** unproven algorithm or bound. The grade is the execution tier.

- [x] Step 1 **[2]** — Recover and hash-check the reduced recipe. Rebuild
  both kernels on current main with the cache off. Generate `expected.json`
  with `tools/oracle/expected.py` and pin the `In` result. If it fails,
  add the ignored `regression_differential_binary_cut_classification`
  corpus fixture and demonstrate the exact failing stage. If it passes,
  locate the resolving change by replay and land the passing fixture.
  The [reduction](../../tests/fixtures/boolean/differential-binary-cut-classification/README.md)
  reproduced `Out` against `In` at the probes stage.
- [x] Step 2 **[3]** — Run the operand and prefix comparisons above,
  inspect the geometry with `/inspect`, and pin measured inside/outside
  controls with oracle classes and clearance on either side of the
  relevant boundary. The fixture README records the first divergence,
  ray and trim evidence, cap controls, original draw identity and the
  approved scope decision.
- [x] Step 3 **[2]** — Record the pinned disagreement in the corpus
  and differential. Run the saved case and controls through the public
  query live and after native write/read. Move the passing fixture
  into `boolean/`, record both controls, enable
  `boolean_differential_binary_cut_classification` and bless its dump.
  Amend ADR-0015 and verify that the acceptance applies to the saved
  probe only.
- [ ] Step 4 **[2]** — Run final acceptance and record the revisions,
  differential histograms and consumer replay comparisons in the fixture
  README. Record the known oracle disagreement separately in the Dec 10
  replay histogram.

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
  probe tolerance and `Outside` in Arris, live and after native read-back.
  The nearby controls retain their pinned classes. Full, counts, mesh,
  provenance and dump hold under the existing corpus checks, with
  measures from the oracle's `GProp` path and the recipe's limits.
- Run `cargo test -p arris --test touching_lumps` for shell nesting
  and downstream cuts. Run `cargo test -p arris --test differential
  arris_and_the_oracle_agree_on_drawn_recipes -- --exact --nocapture`
  with `ARRIS_DIFF_CASES=1000` and `ARRIS_ORACLE_CACHE=off`, first with the Dec 10
  seed and then with `ARRIS_PROPTEST_SEED` unset for the fixed seed.
  Case 237 reports the known disagreement at the exact saved probe.
  Both runs have zero failures and introduce zero exclusions or other
  accepted disagreements.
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
## Settled

- On 2026-12-11 the maintainer approved `Outside` as the required Arris
  result and `In` as a known Open CASCADE disagreement. The first
  divergence occurs on the ellipse prism before its pose, fuse and cut.
  The inverse poses put the saved probe above the upper caps of both
  fuse operands, and the probe clears both kernels' trimmed boundary
  bands by at least 8.0895 units on every measured body.
