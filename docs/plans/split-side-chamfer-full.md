# Plan for split-side chamfer Full validation

- Started 2026-12-08
- Milestone beside C16. [Roadmap selection](../ROADMAP.md#split-side-chamfer-full-validation)
- Source. [Split-side finding][finding] and [Dec 7 split JUnit][junit]
- Oracle access. A walked reduction with no closed form needs a
  second-kernel run on the reduced operand in Step 1, per ADR-0073.

## Goal

For the Dec 7 positive split-cap rim, an admissible chamfer returns a
solid that agrees with the oracle and passes Full live and after native
read-back. If a geometric witness proves the requested trim cannot fit
under the existing chamfer contract, the operation returns the existing
typed refusal naming the affected incidence.

## Non-goals

- Fillet-only failures, independent E8 and unchecked S5 signatures, and
  general chamfer run-over. [ADR-0071](../adr/0071-a-blend-that-runs-over-an-edge-rolls-on-it.md#consequences)
- Same-domain face merging, general checker policy, and release scope.

## Design deltas

- Preserve the cylinder's pose, split frame and cap chart from `Case`.
  Select the positive cap via `Role::Split(SplitPart::Cap(PlaneSide::Positive))`
  and record the property-selected coedge's world midpoint, orientation,
  curve range, incident faces and neighboring trims. Use the same
  physical edge on the oracle's split result. [ADR-0051](../adr/0051-split-by-a-plane-is-one-decomposition-with-two-selections.md)
- Trace the first mismatch from split cap to contact construction, end
  trims, pcurves and `rebuild::rewrite`. Use the L5 loop and S5 witness
  points to locate the first invalid input to those stages. If the rim
  takes the walked path, compare the two contacts against ADR-0062 §4's
  normal-plane chord at `0.05` and check their retained domains and end
  incidences. Preserve a period translate or seam incidence through the
  reduction wherever the trace shows it affects the outcome.
  [Architecture §Operations][ops] · [ADR-0007][blend] · [ADR-0062][walked]
- Prefer a correction at the first incorrect construction or trim. A
  checker correction requires an independently valid body with the same
  witness and dedicated L5/S5 controls for both genuine crossings and
  valid contacts. Retain the entity tolerance and provenance rules in
  the split and chamfer entry points. Scope the implementation to
  private kernel logic behind `arris_ops::split` and `arris_ops::chamfer`,
  within the existing crate boundaries. [Invariants](../DATA-MODEL.md#invariants) · [Provenance](../DATA-MODEL.md#provenance)

## Steps

**[1]** routine, with the result checked mechanically. **[2]** careful
geometry or numerics within an existing design. **[3]** unproven,
requiring a robustness or bounding argument. The grade sets the tier.

- [x] Step 1 **[3]**. Replay the pinned chunk and use `/inspect` on
  both split sides, the selected rim and the L5/S5 witnesses. Reduce to
  `tests/fixtures/regression/split-side-chamfer-full/` with an ignored test
  asserting the desired outcome. Pin the oracle for the selected operand
  and chamfer, and record the first bad decision. Compare Dec 5 shard
  1/chunk 2 and Nov 30 shard 3/chunk 5 to establish whether they take
  the same failing path.
- [x] Step 2 **[3]**. Correct that decision and run the exact case,
  reduction and controls below in the same commit. Check interruption
  and deterministic retry through public `chamfer`. Activate and bless
  the passing fixture in `blend/`, including the cancellation counts.
  Write an ADR if the trim or checker needs a new geometric rule. Record
  the restored consumer behavior in `CHANGELOG.md` under Unreleased.
- [x] Step 3 **[1]**. Run the replay corpus and record the source, oracle
  methods, Full reports and verdict deltas in the [fixture][reduction].
  Run the full gate at retirement.

## Acceptance

- The [split JUnit][junit] from source `f13c1f8513e0f177adc7463d321636e7fc304951`
  retains `Case` and the report (`L5 f55`, `S5 s13` for `f5/f57`). Verify
  the extracted `junit.xml` SHA-256 and replay on both revisions. Assert
  the target outcome by running the saved `Case` directly through
  `split` and `chamfer`. Report any other chunk failures by signature.

  ```sh
  ARRIS_PROPTEST_SEED=b90a0e1b6b84f3d973436d87e3c61bf96bc1e26f0580b07a028a91a1a1325a3d \
  ARRIS_PROPTEST_CASES=5000 ARRIS_PROPTEST_CHUNK=33 \
    cargo nextest run -p arris-ops --test split_prop \
      -E 'test(=a_side_is_an_operand_of_every_operation::shard_3)'
  ```

- Use `tools/oracle/expected.py` with the locked Open CASCADE splitter
  and `BRepFilletAPI_MakeChamfer`. Verify the requested edge was taken
  and the result is valid before pinning counts, probe classifications,
  BRepGProp volume, area, centroid and inertia at fixture tolerances.
  Compare the live result and native read-back at Full with zero
  violations and unchecked rows. Audit split and chamfer provenance.
  For a walked reduction without a closed form, capture the second
  kernel's measures before choosing a rule and apply ADR-0073's
  local-evidence requirement for any Open CASCADE disagreement. Pin a
  nearby successful distance or plane, and an equivalent cap chart.
  Exercise any new trim limit on both sides with model tolerances. An
  admissible oracle case must build. A refusal needs a geometric witness
  and a test for the existing typed reason and named incidence.
- Run the new `blend_split_side_chamfer_full` test and these controls.
  The near-hole case keeps its `BlendTooLarge` refusal. The disc and
  sprocket chamfers and walked split-cap fillets retain their verdicts.
  A late poll and exhausted budget must return `Interrupted`, preserve
  the model state, and allow a deterministic successful retry on an
  admitted case.

  ```sh
  ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus \
    -E 'test(split_side_chamfer_full) | test(split_cylinder_rim_chamfer_past_a_hole) | test(split_rim_disc_chamfer) | test(benchcad_sprocket_point_contact) | test(split_cap_rim_fillet)'
  cargo nextest run -p arris --test corpus_lint
  cargo nextest run -p arris-check --test full -E 'test(l5_) | test(s5_)'
  cargo nextest run -p arris-ops --test split_prop --test blend_prop --test cancel
  ```

- Use one release wheel for the [42-row BenchCAD replay][benchcad] and
  the [968-program CAD-Recode replay][cadrecode], using their pinned
  runners and frozen Open CASCADE oracle rows. Match by stem and source
  hash against [contact 317 continuity][baseline]. Preserve all 42
  verdicts and native body digests with Full native read-back. Preserve
  CAD-Recode's 940 builds, 918 agreements, 22 unclassified outcomes and
  28 typed refusals, with zero checker failures, internals or timeouts.
  Verify `sha256sum --check --strict` on the extracted inputs below.

  ```text
  15c6dc2f6c63594102f5e24e2df3f93e8669a3ff4620490e4aac6d8651b47e34  junit.xml
  05ef942843acdc1a147d6266d0ebaad05089fc4cd94f53da007268bed9745c5c  benchcad-slice.txt
  dbe87e0dc897e0d2eaf505a34a26f5503a4f2b1c24a4d5abefff78fc58961a8d  benchcad-oracle.jsonl.gz
  1ecd08b9e7134af41ee5ec0e62b4dbfa22c81867f494f372810de3ccdefc6620  benchcad-baseline-fidelity.json.gz
  023832778e951a7901c1ba1c75d6f11ad0bf83b94266156bec4cbca6b3989bd3  cadrecode-oracle.jsonl.gz
  ```

## Docs to update on completion

- Record replay evidence with the fixture and any new rule in its ADR
  and Architecture §Operations or Data Model §Invariants as applicable.
- Update the Roadmap, AGENTS.md current state and the Backlog finding.
  Retire triage keys only after checking the other draws they cover.

## Open questions

- Settled in Step 1. The positive cap's walked chamfer reaches past the
  cylinder's far cap. Its fit check skips the whole wall loop because a
  contact end lies on another coedge of that loop. The exact axial chord
  clears at `0.04965` and overreaches at `0.04970` and `0.05`. The Nov 30
  draw crosses the far cap on the second seam arc and Dec 5 crosses a
  drilled edge on the outer loop. The fixture records both Full witnesses
  and the valid nearby Open CASCADE reference. [Reduction and evidence][reduction]
- Settled in Step 2. Open walked chamfer contacts are checked between
  their crossings of loops that carry an end. The shared fillet fit
  keeps its existing treatment of those loops, which two NIST fillets
  need. The Dec 7 chunk reaches a separate `S5?` on a positive-side
  fillet after the chamfer is corrected. [Fillet reduction][fillet]
- **Retirement gate pending.** The independent NX comparison still
  needs an in-memory operand and chamfer record for the two cap charts.
  The six inputs are prepared for `0.04965`, `0.04970` and `0.05`.
  The configured NX runner's SSH connection timed out. Resume the
  comparison when it is reachable.

[finding]: ../BACKLOG.md#split-side-of-a-body-is-not-an-operand-clean-at-full
[junit]: https://github.com/arris-labs/arris/actions/runs/47810941546/artifacts/16072575622
[blend]: ../adr/0007-blends-as-rolling-ball-stripes-on-analytic-pairs.md
[walked]: ../adr/0062-a-blend-with-no-closed-form-is-a-walked-stripe.md
[ops]: ../ARCHITECTURE.md#operations
[benchcad]: ../../tests/fixtures/blend/benchcad-sprocket-point-contact/README.md#pinned-42-row-replay
[cadrecode]: ../../tests/fixtures/boolean/fuse-pull-handle-cylinder-tangency/README.md#cad-recode
[baseline]: ../../tests/fixtures/regression/cad-recode-sketch-contact-317/README.md#acceptance-replay
[reduction]: ../../tests/fixtures/blend/split-side-chamfer-full/README.md
[fillet]: ../../tests/fixtures/regression/split-cap-fillet-seam-undecided/README.md
