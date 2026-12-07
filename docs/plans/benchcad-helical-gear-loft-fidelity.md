# Plan: benchcad-helical-gear-loft-fidelity

- Started: 2026-12-07
- Milestone: consumer follow-up beside C16, under “Beside the cycles”
- Source: [backlog](../BACKLOG.md) and [pinned loft measurements](../../tests/fixtures/loft/benchcad-gear-loft-validation.md)

## Goal

Reproduce the geometry of the two pinned BenchCAD helical gear first
lofts with the existing Arris loft API. Replay all 93 guarded
three-section helical programs against their frozen full-program oracle
rows and establish which meet Gym's fidelity and worker limits. Retain
a reduction and the first failing stage for each distinct residual.

## Non-goals

- General CadQuery wire compatibility for unequal edge counts, curved
  edges, nested wires or closed lofts.
- Public Gym guard or static reach changes, family-wide admission of the
  189 bevel and 110 two-section helical programs, and unrelated checker,
  boolean or performance work.

## Design deltas

- In [ARCHITECTURE, Operations](../ARCHITECTURE.md#operations) and
  [DATA-MODEL, Profiles](../DATA-MODEL.md#profiles), ADR-0065 and ADR-0129
  already give callers control over drawing starts and smooth loft section
  parameters. The diagnostic adapter rotates the ordered polygon vertices
  before building placed `Sketch` values and supplies
  `Sketch.loft(..., kind="smooth", section_parameters=...)` for three
  sections when the oracle requires it. Two sections use
  `Sketch.loft(..., kind="smooth")`. This introduces no public types,
  signature changes, crate edges or native representation changes.
- Recover the oracle's cap-to-cap rails from its actual prefix solids.
  Compare cyclic start and winding matches in world coordinates. On the
  three-section prefix, recover the middle `v` from the side surfaces and
  verify it across rails, the mid-section, and an interior side point.
  Test phase and `v` independently against drawing-order and chord
  controls. The first step records the evidence before an ADR settles
  the bounded correspondence and parameter rule. A replay rule must use
  geometry and model tolerances, with deterministic tie handling and a
  typed refusal for inputs outside its demonstrated domain.
- Run the diagnostic adapter in a disposable copy of the locked Gym
  checkout, through its normal `Workplane.loft` and sandbox entry points.
  Route only the proven polygon context for the selected replay. Preserve
  workplane placement, pending-wire consumption, `combine` semantics and
  downstream operations so every replay compares the original source hash.
  Keep Arris-side fixtures and the reproducible adapter under `tests/fixtures/`.

## Steps

Complexity grades also select the tier in `.agents/tiers.md`. **[1]**
routine, defined design and mechanical verification. **[2]** careful,
geometric or numeric work within a design. **[3]** unproven, needs evidence
for robustness or a bound.

- [x] Step 1 **[3]** — Extract matched rails and middle `v` from the
  pinned CadQuery prefix geometry. Rebuild both prefixes with those
  inputs, compare controlled phase and parameter variations against the
  pinned measures, and save the [witness geometry and comparisons](../../tests/fixtures/loft/benchcad-helical-gear-fidelity/README.md).
- [x] Step 2 **[3]** — Establish and document the deterministic rule in
  an ADR and add passing prefix regressions. Use the same rule for both
  prefixes. Exercise shifted starts, reversed outlines, a rigid pose and
  symmetric ties using checker-valid oracle-backed controls. Run both
  prefixes through Python and Full native read-back in this step.
- [x] Step 3 **[2]** — Add the diagnostic adapter and replay audit. Run
  the full `004294` chain and a selected three-section chain with
  downstream `cutBlind`. Check placement, stock combination and retained
  wires against Gym's controls. Test build refusal and timeout, native
  write/read, Full violation and unchecked, and measure/score failures.
  Assert a nonzero exit and a saved stem, stage and typed detail for
  each injected failure.
- [x] Step 4 **[2]** — Replay the 93 rows with a release wheel and frozen
  oracle input. Record the verdicts, typed residuals and deadline margins,
  save the first failing operation and an oracle-backed reduction for
  each distinct failure, and rerun the continuity controls.

## Acceptance

- Run `cargo test --release -p arris --test corpus loft_` and
  `cargo test --release -p arris --test corpus tight_bounds_loft_`.
  Replay both rephased prefixes and the retained drawing-order controls.
  For `009003` and `004294`, respectively, compare volume
  `7201.237371730002` and `23093.323693719994`, centroid and six padded
  bounds sides from their `oracle-report.json`. For area compare
  `2809.7266113848427` and `6108.137633371834` from adaptive integration
  of the same pinned bodies. Use Gym ADR-0005's
  scoring limits (relative volume and area and normalized centroid
  `1e-9`, absolute bound sides `1e-6`). Report the unchanged Gym
  verdicts separately against the frozen areas `2809.727238637701` and
  `6107.92155572115`. Require one solid with Full
  clean before and after read-back, and audited deterministic provenance.
  Run five fresh workers per rephased prefix at the same limits as the
  full-program replay.
- Run the [15 original gear workers](../../tests/fixtures/loft/benchcad-gear-loft-validation.md#replay)
  and the [three Gym lofts](../../tests/fixtures/loft/gym-explicit-loft-validation.md#tight-bounds-release-wheel-replay).
  Match their saved measures, Full reports and native body digests.
- Extract the three BenchCAD archives from Gym
  `fe5a8446823e3e9d144b012dd5b1fc7a4d59708e` at
  `tests/fixtures/c2/benchcad/`. The BenchCAD `code_gen` revision is
  `5919f578ab09ec283603a082fab07c7639ab56eb`. Filter the program census
  to deferred `helical_gear_` stems with three `Workplane.polyline` calls
  and one `Workplane.loft`. Write the sorted stems, one per line with a
  final newline, to `stems.txt`. All 93 source hashes must match the
  93 valid frozen oracle rows.

  | File | SHA-256 |
  | --- | --- |
  | `programs.jsonl.gz` | `1bcf5adc66d46ce012f3461e179b48ce4cb3ae5946e8c6512b0cb9537d71c64c` |
  | `oracle.jsonl.gz` | `dbe87e0dc897e0d2eaf505a34a26f5503a4f2b1c24a4d5abefff78fc58961a8d` |
  | `fidelity.json.gz` | `1ecd08b9e7134af41ee5ec0e62b4dbfa22c81867f494f372810de3ccdefc6620` |
  | `stems.txt` | `00415e3129a8850b2307d462426665df1a8926dd31631e71ebfd62c31f6fc7af` |

- In the diagnostic Gym environment, run
  `python -E -s tools/cq_corpus.py --corpus benchcad --slice "$replay/stems.txt" --replay-oracle-rows "$replay/oracle.jsonl.gz" --out-dir "$replay/out" --work-dir "$replay/chunks" --workers 1 --timeout 30`
  and run the step 3 audit with the same wheel, locked inputs and fresh
  workers (512 MiB each). Record one outcome per stem, with status,
  geometry deltas, Full read-back and timings; only bodies within the
  deadline and passing Full with zero violations and unchecked rows
  qualify. Report `agree` using Gym's actual comparisons, including solid
  and face counts. Retain all failures and score disagreements.
- With the stock Gym adapter, replay the [42 C16 rows](../../tests/fixtures/blend/benchcad-sprocket-point-contact/README.md#pinned-42-row-replay)
  and the [968 CAD-Recode programs](../../tests/fixtures/boolean/fuse-pull-handle-cylinder-tangency/README.md#cad-recode).
  Match the [contact 317 baseline](../../tests/fixtures/regression/cad-recode-sketch-contact-317/README.md#acceptance-replay)
  by row and C16 native digest, including all 940 CAD-Recode builds.

## Docs to update on completion

- Loft fixture notes and new replay README — original and rephased results,
  commands for the captured artifacts, wheel and report hashes, and the
  93-row measurement and timing summary.
- ROADMAP and AGENTS current state — measured outcomes. BACKLOG —
  close the prefix finding when proven and keep any residual program
  work and Gym admission decision with the measured evidence.

## Open questions

- Settled ([ADR-0139](../adr/0139-pair-parallel-polygon-loft-sections-before-interpolation.md)):
  minimize the wire-centred vertex distance between adjacent sections
  over starts and windings. Refuse scores tied within the model's linear
  tolerance. For three sections use the Euclidean chord of the full
  aligned pole array with the first vertex repeated at the end.
- Settled (maintainer, 2026-12-07): use the pinned prefix solids'
  adaptive area for the geometry gate. Applying Gym's default integration
  to the CadQuery prefix solids and the Arris STEP results reproduces
  the frozen area. Adaptive integration on both geometries agrees with
  the Arris measurement. Report the two frozen prefix verdicts and
  retain the frozen rows for the 93-program replay.
- ⚠ OPEN: Do the 93 rows support lifting Gym's guard, or do any distinct
  geometry or runtime gaps remain? The agent records the replay evidence
  in step 4 for the separate Gym decision.
