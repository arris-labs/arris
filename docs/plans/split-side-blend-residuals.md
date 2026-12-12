# Plan. Split-side blend residuals

- Started 2026-12-11 from `17dd56a17bf4fccf0213b354aa34181aa1b54916`
- Milestone beside C16, [roadmap selection](../ROADMAP.md#split-side-blend-residuals)
- Source finding [split-side Full failures](../BACKLOG.md#split-side-of-a-body-is-not-an-operand-clean-at-full)
- Oracle access. Step 1 uses the NX machine through the existing
  [split-fillet capture procedure](../../tests/fixtures/blend/split-side-fillet-full/README.md#nx-native-results)
  for walked blends without an exact closed form.

## Goal

Resolve the returned-body E8/L5 chamfer and the two returned-body L5/S5
fillets in the pinned draws below. On a Full-valid split operand, each
blend must build an independently verified body that passes Full live
and after native read-back, or return an existing typed geometric
refusal with a measured witness and an admitted neighboring control.

## Non-goals

- Undecided S5 pairs that still reproduce after this work, including
  Dec 9 shard 1/chunk 58 and shard 2/chunk 10, remain a separate slice.
- General blend-network expansion, changes to Full validation policy,
  split-measure conservation and consumer fidelity rescoring are deferred.

## Design deltas

- Architecture §Operations. Keep the selected cap use, tangent chain,
  periodic placement and retained trim incidences from each draw.
  Examine the fillet contacts against the drilled wall and both caps
  before rebuild. For the chamfer, compare the two reported edge
  parameters against the 3D curve and both contact pcurves across the
  affected spans. Locate the first divergent decision before changing
  blend construction. Use the existing refusal with the implicated
  entities when the requested size is proved out of reach.
- Architecture §The checker and Data Model §Invariants (E8, L5, S5)
  change only if the stored geometry establishes an incorrect predicate.
  Compare the reported witnesses in model space against the actual
  curve range, face trims and shared topology. If a predicate changes,
  test a checker-valid case that exercises its assumptions, a genuine
  crossing and the existing shared-isocurve interior-crossing control.
  Record changed reach or predicate scope in the relevant ADR, including
  ADR-0062 for walked contacts and ADR-0068 for NURBS sections.
- Existing Rust and Python signatures, public types and crate dependencies
  are retained. The geometry decision stays in the owning crate
  (`arris-ops`, `arris-check` or `arris-geom`). New fixtures exercise the
  public blend entry points.

## Steps

**[1]** routine, with mechanical checks. **[2]** careful, with a
geometric or numeric case inside an existing design. **[3]** unproven,
with robustness or a bound to establish. The grade selects the tier.

- [x] Step 1 **[3]** — Run the three pinned draws on the start revision.
  Rebuild each shrunk operand, inspect both split sides at Full and save
  the first bad edge, loop or face-pair witness. Reduce independently,
  preserving the selected rim and failure. Record the Open CASCADE and
  applicable NX or closed-form oracle before choosing a correction.
  Keep live failures as ignored regression fixtures with the desired
  result. If a draw already passes, require the same direct geometry
  and oracle checks before recording it as covered.
- [x] Step 2 **[3]** — Resolve the Dec 8 positive-side fillet. Use
  the measured witness to determine whether the far-cap rule applies.
  Land the passing fixture and control with the applicable ADR.
  Replay the draw and check the Dec 9 reduction for the same effect.
- [x] Step 3 **[3]** — Resolve the Dec 9 negative-side fillet and replay
  its draw. If the preceding change already covers it, land the passing
  fixture and control with the evidence of the shared cause. Otherwise
  land the independent correction with its measured scope.
- [x] Step 4 **[3]** — Resolve the Dec 1 chamfer's E8 and L5 witnesses
  and replay the draw. Land its oracle-backed fixture, admitted control
  and the applicable ADR. Keep the Dec 7 chamfer overrun and control as
  scope checks.
- [x] Step 5 **[2]** — Run focused corpus and continuity acceptance on
  one candidate. Replay the two Dec 9 undecided draws and log their
  verdicts explicitly. Keep Nightly keys that still cover open draws.

## Acceptance

- For each row use `ARRIS_PROPTEST_SEED` from the seed block,
  `ARRIS_PROPTEST_CASES=5000`, `ARRIS_PROPTEST_CHUNK` from the table and
  `cargo nextest run -p arris-ops --test split_prop -E 'test(=a_side_is_an_operand_of_every_operation::shard_N)'`.
  Require all three target chunks to pass and verify the exact outcome
  separately in the reduced public call. The shard property skips
  `OpError::Internal` for blends.

| JUnit run | Shard / chunk | Target and historical witness |
|---|---|---|
| [Dec 8](https://github.com/arris-labs/arris/actions/runs/48067503678/artifacts/16195104167), `f13c1f85` | 1 / 13 | Positive fillet, L5 `f87`, S5 `f44/f88` |
| [Dec 9](https://github.com/arris-labs/arris/actions/runs/48328746495/artifacts/16315910983), `af8a24ec` | 3 / 59 | Negative fillet, L5 `f86`, S5 `f3/f89` |
| [Dec 1](https://github.com/arris-labs/arris/actions/runs/46724009680/artifacts/15544499110), `263156f1` | 0 / 102 | Positive chamfer, E8 `e159` and L5 `f88` |

```sh
dec01=50282632e318d12a748762e16b408ef6de64b4e3c2f987ac1e247a27c9314de7
dec08=83c79fdf587a2227a38a1156b9493155ace8c65f62d1294ae99dff196b8d8bc6
dec09=772ec56887c924a0c593d07bcd7c9d20fc8a2278eb8ee3aa860c285145720df5
```

- Require zero violations and zero unchecked rows on both split sides and
  each admitted result, including after native read-back. Run equivalent
  periodic charts, audit provenance and check budget and cancellation
  rollback with byte-identical retry. Assert the typed variant and its
  entities and unchanged model bytes for each justified refusal.
- With `ARRIS_ORACLE_CACHE=off`, run the new corpus cases and
  `cargo nextest run -p arris --test corpus -E 'test(/blend_split_side_|blend_split_cap_fillet_seam/)'`.
  Run the [four previously fixed split chunks](../../tests/fixtures/blend/split-cap-fillet-seam/README.md#pinned-draws)
  and the checker shared-isocurve crossing test linked there. Use exact
  Open CASCADE BRepCheck, counts, probes and in-memory result-minus-operand
  mass properties. Use NX native measurements and local contact
  residuals where ADR-0073 applies. Record numeric oracle values and
  fixture tolerances in step 1 before setting assertions.
- Run the [pinned consumer recipes](../../tests/fixtures/blend/split-side-chamfer-full/README.md#consumer-replay)
  with one locked wheel. Match the
  [reviewed split-fillet baseline](../../tests/fixtures/blend/split-side-fillet-full/README.md#consumer-replay)
  by stem and source hash. BenchCAD keeps 42 verdicts and native body
  digests, including Full read-back and the independent sprocket measure
  comparison. CAD-Recode keeps 940 builds and 28 typed refusals.

Check the extracted inputs with `sha256sum --check --strict`.

```text
53ebf9b4b2ca935c05cdf398e950e4c7e913377bf6e3f53f48d6727a652f57c5  dec01/junit.xml
a8d123a93e31ae5b5511edfe97893809a657a263450e733824163e589ff59304  dec08/junit.xml
93a8b274ea5cf6985f08d032b28861ebf7279cabae0bc69b721baa6d0a6fa90e  dec09/junit.xml
05ef942843acdc1a147d6266d0ebaad05089fc4cd94f53da007268bed9745c5c  benchcad-slice.txt
dbe87e0dc897e0d2eaf505a34a26f5503a4f2b1c24a4d5abefff78fc58961a8d  benchcad-oracle.jsonl.gz
1ecd08b9e7134af41ee5ec0e62b4dbfa22c81867f494f372810de3ccdefc6620  benchcad-baseline-fidelity.json.gz
023832778e951a7901c1ba1c75d6f11ad0bf83b94266156bec4cbca6b3989bd3  cadrecode-oracle.jsonl.gz
```

## Docs to update on completion

- Architecture §Operations and §The checker, Data Model §Invariants and
  relevant ADRs for any changed construction or predicate.
- Fixture READMEs with measured witnesses, oracle and replay records.
- Roadmap selection, Backlog §Findings and AGENTS.md Current state with
  the verified outcomes. Write consumer-visible changes under
  Unreleased in the fixing commit.

## Open questions

- Settled in [Step 1 evidence](../evidence/split-side-blend-residuals/README.md).
  The Dec 8 stripe reaches another bore at the split cap. NX admits the
  size by subdividing the retained cap, which is outside the present
  rebuild's scope. The Dec 9 stripe exceeds the far-cap clearance and
  the start revision already refuses it by name. The Dec 1 exact equal
  chord forms a folded wall contact before pcurve fitting.
- Settled for the Dec 1 fixture. The `0.025` control uses a refined Open
  CASCADE fit for the whole-body comparison at corpus defaults. Its
  [README](../../tests/fixtures/blend/split-side-bore-chamfer-fold/README.md)
  records the default and refined fit evidence. The direct in-memory
  changes use the Step 1 oracle values and the `1e-6` absolute tolerance.
