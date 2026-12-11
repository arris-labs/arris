# Plan for split-side fillet Full validation

- Started: 2026-12-11
- Milestone: beside C16 ([selection](../ROADMAP.md#split-side-fillet-full-validation))
- Idea: [Split-side blend finding](../BACKLOG.md#split-side-of-a-body-is-not-an-operand-clean-at-full), fillet portion
- Second oracle: NX 2506, build 9120, on the existing second-oracle machine. Step 1 uses the saved access configuration.

## Goal

Fillet the saved oblique split-cap rims within their geometric reach and
return bodies with zero Full violations and zero unchecked rows live and
after native read-back. Where the requested radius provably overruns
the retained trim, return the existing typed refusal naming the rim and
the obstructing entity. Preserve the pinned consumer verdicts.

## Non-goals

Independent chamfer failures, other undecided blend pairs, and general
NURBS intersection or Full validation coverage remain follow-ups.

## Design deltas

- The operation stays in `arris-ops`, through
  `fillet(&mut Model, Body, &[Edge], f64, &Control<'_>) -> Result<(Body, Provenance), OpError>`.
  The checker stays in `arris-check` with its existing geometry queries in
  `arris-geom`. Keep public types, error variants, the native format and
  the Python binding as-is. Update the fillet rustdoc if the fit bound is sharpened.
- In Architecture §Operations, trace the rolling ball's contacts and
  retained loops through `blend` and `rebuild::rewrite`. Use the fillet law
  in ADR-0062 and the seam junction in ADR-0083. The chamfer's chord
  clearance is evidence for its own law. Use the rolling-ball contact
  to settle fillet reach. When the saved radius is legal, preserve the
  selected contour and repair the first incorrect fit, trim or checker
  decision. Use existing model tolerances and control checkpoints.
- In Architecture §The checker and Data Model §Invariants, S5 distinguishes
  a crossing from a shared boundary. For the undecided stripes, first
  reproduce ADR-0068's exact-isocurve path on the saved pair. Verify the
  common trimmed arc and whether either skin actually overlaps across it.
  If a new certificate is needed, bound the whole trimmed pair outside
  the shared-edge tolerance and preserve ordinary S5 for uncertified
  pairs. A shared edge alone supplies no separation witness.
- Open CASCADE 8.0.1.0.0 records exact BRepCheck, counts, probes and
  in-memory BRepGProp measures. The saved seam recipe holds
  7 vertices, 11 edges, 6 faces, volume 1411.4079304038955 and area
  771.6030860964737. Its fixture holds centroid, inertia and tolerances.
  Record NX's in-memory result and local ball-to-support residuals before
  choosing any new law or replacing a measure target. If the oracles
  disagree, apply ADR-0073 with that local evidence. Compare delta
  measures on each kernel's own operand where absolute body measures
  conceal the blend difference.

## Steps

**[1]** routine, with mechanical tests. **[2]** careful, with a geometric
or numeric case within a given design. **[3]** unproven, with robustness
or a bound to establish.

- [x] Step 1 **[3]** — Reduce Dec 10 shard 3 chunk 5 first. Save the original
  rim coedge, its range and adjacent trims, prove the input sides pass
  Full, and locate the first bad decision behind L5 on f49 and S5 on
  f5/f52. Commit a regression with the desired verdict and a nearby
  admitted radius. Record Open CASCADE and NX verdicts and native
  measures for these cases and the saved Dec 7 seam before selecting a fix.
- [x] Step 2 **[3]** — Fix the proven cause of the L5/S5 pair and promote
  the fixture. Add or amend an ADR to record the geometric decision.
  Pass the oracle-backed fit control in equivalent charts and run the
  shard 3 chunk. For a proven overrun, assert `BlendTooLarge` with the
  relevant entities and unchanged model bytes. Exercise public
  cancellation, budget and deterministic retry on the admitted case.
- [x] Step 3 **[3]** — Resolve the posed-cylinder seam and replay Dec 7
  shard 3 chunk 33 and Dec 10 shards 0 and 1, chunks 91 and 117.
  Reduce either Dec 10 pair that requires a distinct witness.
  Promote the seam fixture and record the construction or S5 decision in
  an ADR if it changes the existing rule. Test opposite chart placements,
  a shared-edge pair with an interior crossing, and the bounded stopping
  path if a certificate is added. Re-run the L5/S5 control.
- [x] Step 4 **[2]** — Run the acceptance corpus and record the candidate
  hashes, live and native Full reports, provenance and interrupted-call
  results. Keep Nightly triage keys covering independent draws.

## Acceptance

- Run the exact split property draws using the same seeds and chunk
  selectors. For each reduced case, also assert the exact verdict via
  the public operation at `Level::Full`. Check the generated fillet faces,
  modified support faces and removed rim in provenance, stable native
  bytes on repeated input, and model rollback on an exercised stop.
  The property harness alone permits some internal errors. The direct
  cases require either a successful blend or the specific geometric refusal
  proved in step 1.

  ```sh
  dec07=b90a0e1b6b84f3d973436d87e3c61bf96bc1e26f0580b07a028a91a1a1325a3d
  dec10=5aa6a647a19bb7850d14659588adcaed41ccab02772c51d4c6d1936c0117cd52
  replay_split() {
    ARRIS_PROPTEST_SEED="$1" ARRIS_PROPTEST_CASES=5000 ARRIS_PROPTEST_CHUNK="$3" \
      cargo nextest run -p arris-ops --test split_prop \
      -E "test(=a_side_is_an_operand_of_every_operation::shard_$2)"
  }
  replay_split "$dec07" 3 33
  replay_split "$dec10" 3 5
  replay_split "$dec10" 0 91
  replay_split "$dec10" 1 117
  cargo nextest run -p arris-ops --test split_prop \
    -E 'test(/^split_side_fillet_full_dec10_/)'
  ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus \
    -E 'test(/split_cap.*fillet|split_side_(chamfer|fillet)_full/)'
  cargo nextest run -P fast -p arris-check -p arris-ops
  ```

- Run the [BenchCAD and CAD-Recode recipes](../../tests/fixtures/blend/split-side-chamfer-full/README.md#consumer-replay)
  with one locked candidate wheel. Compare with the
  [Venturi retirement baseline](../../tests/fixtures/query/gym-tilted-circle-loft/README.md#consumer-continuity)
  by stem and source hash. Require 42 matching BenchCAD verdicts and
  body digests, clean Full after native read-back and the independent
  sprocket comparison. Require all 968 matching CAD-Recode verdicts
  with 940 builds and 28 typed refusals.

The [candidate acceptance record](../../tests/fixtures/blend/split-side-fillet-full/README.md#candidate-acceptance)
holds the Full and provenance results, interrupted-call checks and
consumer hashes.

Input SHA-256 values use the extracted JUnit files and the consumer
revisions in the replay recipes. Dec 7 is `f13c1f851` and Dec 10 is
`af8a24ec`. The BenchCAD slice is from Arris `b4502c69`.
[Dec 7 artifact](https://github.com/arris-labs/arris/actions/runs/47810941546/artifacts/16072575622) ·
[Dec 10 artifact](https://github.com/arris-labs/arris/actions/runs/48597705697/artifacts/16454895587)

```text
15c6dc2f6c63594102f5e24e2df3f93e8669a3ff4620490e4aac6d8651b47e34  dec07/junit.xml
dbd68aeab6b7d78df1a2a59eb8a8290e6a71d6efbe13b659351b5e47f6665bae  dec10/junit.xml
05ef942843acdc1a147d6266d0ebaad05089fc4cd94f53da007268bed9745c5c  benchcad-slice.txt
dbe87e0dc897e0d2eaf505a34a26f5503a4f2b1c24a4d5abefff78fc58961a8d  benchcad-oracle.jsonl.gz
1ecd08b9e7134af41ee5ec0e62b4dbfa22c81867f494f372810de3ccdefc6620  benchcad-baseline-fidelity.json.gz
023832778e951a7901c1ba1c75d6f11ad0bf83b94266156bec4cbca6b3989bd3  cadrecode-oracle.jsonl.gz
```

## Docs to update on completion

- Architecture §Operations and §The checker, and Data Model §Invariants
  for any changed L5 or S5 predicate.
- Roadmap §Split-side fillet Full validation, Backlog §Findings and
  AGENTS.md Current state with the scope and measured outcomes.
- The fixture READMEs with the replay and oracle record. Put the
  consumer-visible change under Unreleased with its fixing commit.

## Open questions

- Settled: chunk 5 exceeds the rolling-ball reach of the far
  retained cap. The exact limiting radius is `0.034894831338601`.
  Radius `0.05` overruns the cap by `0.002919681536405` along the
  axis. The fitted wall contact agrees with the exact witness, but
  the fit check skips the outer loop after its interior samples miss
  the excursion. The `0.0348` control clears the cap and passes Full
  live and after native read-back. NX refuses the larger radius because
  its blend crosses a sharp edge and cannot be trimmed. NX and Open
  CASCADE both build the control and Dec 7 seam. The
  [reduction and oracle records](../../tests/fixtures/blend/split-side-fillet-full/README.md)
  preserve the measures and local ball-to-support comparisons.
- Settled: apply the end-loop crossing scan to cylindrical fillet
  contacts. The all-support trial refused the two existing CTC-05 AP242
  B-spline contacts, whose vanishing ends use tolerance-carrying
  remnants. The [ADR-0062 amendment](../adr/0062-a-blend-with-no-closed-form-is-a-walked-stripe.md#amendments)
  records the scope and the wall witness.
- Settled: both Dec 10 pairs take the same exact-isocurve path as the
  Dec 7 seam. In each direct replay the two stripes meet along the
  shared trimmed arc and pass Full live and after native read-back.
  The marcher constrains the singular descent to each open domain,
  which keeps an extrapolated tangent candidate from taking the exact
  arc's place. The [ADR-0068 amendment](../adr/0068-the-section-of-two-nurbs-surfaces-is-marched-between-certified-seeds.md#amendment-2026-12-11)
  records the decision. S5 keeps its existing shared-edge test.
