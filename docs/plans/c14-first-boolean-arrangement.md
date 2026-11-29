# Plan: c14-first-boolean-arrangement

- Started: 2026-11-29
- Milestone: [C14 — BenchCAD's boolean arrangements](../ROADMAP.md#c14--benchcads-boolean-arrangements)
- Idea: [BenchCAD's boolean arrangements](../ideas/benchcad-boolean-arrangements.md) (shaft collar portion of accepted option A absorbed, checkpoint governed by ADR-0106).

## Goal

The seven pinned BenchCAD shaft collars build through their transverse
cuts after rim filleting. Each final solid passes Full after native
read-back and meets the measurement limits against the independently
verified collar reference. Two oracle-backed reductions exercise the
first failing cut in the one-rim and two-rim builds. The 24 retainer
cap controls still agree.

## Non-goals

- Bucket hole assignment and I-beam turning faults are separate C14 selections.
- Tangent-boss fuse reductions remain C14 checkpoint work. Use them as
  regression controls here, with their current failures recorded.
- Other consumer work stays under the C14 roadmap's out list.

## Design deltas

- The public entry point is `arris_ops::cut(&mut Model, Body, Body,
  &Control<'_>) -> Result<(Body, Provenance), OpError>`, exercised through
  the existing Rust facade and BenchCAD binding. Work within the existing
  public types, signatures, crate boundaries and manifold solid contract.
- [Architecture §Operations](../ARCHITECTURE.md#operations) describes
  the shared pave model and clockwise face walk. Inspect
  `crates/arris-ops/src/boolean/pave/{hits,sections}.rs` and
  `boolean/pieces.rs` to locate the first wrong incidence. A
  `SplitFault::Turn` can arise before the walk counts turns. Check paves,
  section blocks, pcurve ends in the written chart, and angular order
  against the exact supports. ADR-0004 governs subdivision and ADR-0104
  gives a prior support-based rule for a different rim configuration.
  Keep the subdivision checks and use entity tolerances.
- [Data model §Tolerances](../DATA-MODEL.md#tolerances) and
  [§Provenance](../DATA-MODEL.md#provenance) govern pcurve agreement and
  section/rim origins. Check kept face ids and attribute modified rim
  pieces and generated section edges to their sources. Record any new
  rule in an ADR in the commit that establishes it and update the
  affected design section there.

## Steps

**[1]** routine, the design and tests are mechanical. **[2]** careful,
a geometric or numeric case within a given design. **[3]** unproven,
the robustness or bound of an algorithm must be established here.

- [x] Step 1 **[3]** — Reduce the first transverse cut of
  `shaft_collar_003754_s20260505` (two rims, `f21`) and
  `shaft_collar_017799_s20260505` (one rim, `f16`). Check both actual
  operands at Full, then trace the first incorrect incidence with
  [the inspect skill](../../.agents/skills/inspect/SKILL.md). Land the
  ignored reductions with fresh Open CASCADE records for those recipes.
  Record stem, source span, hashes, section/loop evidence and topology.
  [Paired traces and oracle records](../../tests/fixtures/regression/benchcad-shaft-collars.md)
- [x] Step 2 **[3]** — Correct the two-rim reduction at the stage that
  first loses the subdivision. If the evidence calls for a new rule,
  land its ADR with the fix. Promote the reduction with Full, oracle,
  provenance and deterministic dump assertions. Through public `cut`,
  exercise a step budget and caller poll within the affected pass and
  compare model bytes before and after both interruptions.
- [x] Step 3 **[2, tier 3]** — Promote the one-rim reduction after
  checking its incidence against step 2. If it requires a distinct rule,
  give it its own oracle-backed fix and ADR. Compare rigid poses and,
  where a periodic face is involved, equivalent seam placements. Use
  oracle-backed offsets on both sides of the critical contact or match
  threshold, measured against the incident face tolerances. Hold any new
  certificate to checker-valid inputs on both sides of its preconditions.
- [x] Step 4 **[2]** — Replay the seven full programs with the candidate
  wheel, including the repeated cuts, and the 24 retainer controls.
  Record commit, wheel hash, table digest, measures and topology.
  Rerun the eight other arrangement rows and current tangent-boss
  controls to record their outcomes for the next selection. Use
  `test(/^regression_fuse_tangent_boss_/)` with `--run-ignored only`
  in the corpus binary and replay Nightly chunk 359 from Findings.
  [Replay results](../../tests/fixtures/regression/benchcad-shaft-collars.md#full-program-replay)
- [x] Step 5 **[3]** — Reduce and locate the first wrong incidence in
  `017017`'s first cut and `018706`'s second. Capture Full operands and
  pinned oracle measures, then fix and promote the reductions with
  provenance and native read-back checks.
  [Reductions and replay](../../tests/fixtures/regression/benchcad-shaft-collars.md#bore-made-rim-and-repeated-drill)
- [x] Step 6 **[3]** — Resolve the remaining bounds and mass-property
  differences against independent geometric evidence and rerun the
  39-row replay. Check the seven collars and 24 retainers against the
  acceptance limits below.

## Acceptance

- Register both reductions as `boolean_benchcad_shaft_collar_*` in
  `crates/arris/tests/corpus.rs`. Run the reductions, the periodic and
  tolerance variants, and existing rim and boolean controls.

  ```sh
  cargo nextest run -p arris --test corpus -E 'test(/^boolean_/)'
  cargo nextest run -p arris-ops --test boolean_prop --test cancel_prop
  ```

  Match volume, area, centroid and topology to each reduction's own
  oracle, with point classifications at the cut where they distinguish
  the two sides. Record tolerances from the operands and fixture oracle
  before setting any tighter threshold. Recheck the promoted results
  at Full after native read-back and as operands of a follow-on cut.
- Use the wheel build, locked environments and interpreter from the
  [checkpoint recipe](../../.agents/skills/close-cycle/SKILL.md#cad-recode-on-the-c13-candidate),
  with arris-gym `fe5a8446823e3e9d144b012dd5b1fc7a4d59708e` as runner.
  From that checkout generate a slice from the pinned fidelity table.

  ```sh
  ref=1d577e97620336a122099bce4d01f66d7b4abe82
  root=tests/fixtures/c2/benchcad
  git show "$ref:$root/fidelity.json.gz" | gzip -dc |
    .venv/bin/python -c '
  import json, sys
  for entry in json.load(sys.stdin)["entries"]:
      row = entry["row"]
      refusal = row["refusal"] or {}
      if (refusal.get("kind") == "OpInternalError" and
          refusal["message"].startswith("kernel bug: the face arrangement is not a subdivision")) or (
          entry["name"].startswith("bearing_retainer_cap_") and row["status"] == "checker_fail"):
          print(entry["name"])
  ' > "$checkpoint_dir/slice.txt"
  .venv/bin/python -E -s tools/cq_corpus.py --corpus benchcad \
    --slice "$checkpoint_dir/slice.txt" --replay-oracle-rows "$root/oracle.jsonl.gz" \
    --out-dir "$checkpoint_dir/out" --work-dir "$checkpoint_dir/chunks" --workers 4 --timeout 240
  ```

  Assert 6 buckets, 7 shaft collars, 2 I-beams and 24 retainer caps.
  Check the returned stem and hash against the fidelity table and its
  pinned oracle row. The runner checks the actual program hash. Require
  `status=ok` and Full after native read-back for each collar and
  retainer, and `outcome=agree` for each retainer. Retain the pinned
  collar verdicts in the replay record. For the seven collars, use the
  source-geometry integrals cross-checked against adaptive Open CASCADE
  for volume, area and centroid, and compare `Model.tight_bounds` to
  the exact source extents. Apply the runner's existing fidelity
  tolerances to those four comparisons. Capture the seven collar
  topology records from `Sandbox.run_many` results with the same wheel
  and deadline, and require one solid per oracle row.

## Docs to update on completion

- `docs/ROADMAP.md` §C14 and `AGENTS.md` current state — record what
  builds and the remaining C14 evidence.
- `docs/ARCHITECTURE.md` §Operations and `docs/DATA-MODEL.md`
  §Tolerances or §Provenance — reflect any changed subdivision,
  tolerance or origin rule. Add any new or sharpened term to `GLOSSARY.md`.
- `CHANGELOG.md` §Unreleased — describe the newly working cut in the
  commit that delivers it.

## Open questions

- *Settled in step 1.* Both cuts lose the same incidence on the drill
  seam. The shared pave is present. The fitted torus section's endpoint
  derivative orders its ray outside the written loop. The exact
  supports give a seam-parallel tangent and a bend into the chart.
  Step 2 targets the order at this node.
- *Settled in step 1.* Both reduced oracle results satisfy the manifold
  solid contract. Each is one valid solid with opposite edge uses and one
  circular fan per vertex.
- *Settled in step 2.* [ADR-0107](../adr/0107-torus-support-orders-a-section-at-a-cylinder-ruling.md)
  certifies the bend into the cylinder trim at the ruling. The two-rim
  reduction and its native read-back build. An ignored import regression
  holds the reader fault on Open CASCADE's STEP of the cut.
- *Settled in step 3.* The one-rim reduction uses the same rule and
  builds in its common rigid pose and with the seam moved outside the
  stock. The raised and lowered drills at ten face tolerances match
  their separate oracles. A drill lowered by half a face tolerance
  still fails subdivision after the seam is imaged on the cap. The
  [one-flank regression](../../tests/fixtures/regression/benchcad-shaft-collar-seam-within-tolerance/fixture.json)
  holds that separate case for the backlog.
- *Settled in step 4.* The full-program replay passes Full for five
  collars and agrees for all 24 retainer caps. Two collar turns remain.
  Tight bounds fit the existing threshold on all five completed
  collars, and their mass-property deltas still need investigation.
  Steps 5 and 6 address the remaining work under the original acceptance.
- *Settled in step 5.* The bore-made rim shifts the inner torus off
  the cap by coordinate rounding. The repeated cut meets the same
  torus through a fitted edge image and common block. ADR-0108 locates
  the planar blend meridian from its support and applies the existing
  contact certificate to the image. The focused replay builds both
  original programs through Full after native read-back.
- *Settled in step 6.* The maintainer approved the independent collar
  comparison at the existing tolerances. Integration of the source
  solids and adaptive Open CASCADE measurements identify the pinned
  oracle's quadrature error. All seven collars pass Full after native
  read-back and meet the measurement limits with tight bounds. The
  pinned replay records seven `ok / unclassified` collars and 24
  `ok / agree` retainers.
  [Replay and derivation](../../tests/fixtures/regression/benchcad-shaft-collars.md#final-39-row-replay-and-independent-measurements)
