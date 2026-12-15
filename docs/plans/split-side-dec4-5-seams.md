# Split-side Dec 4–5 seams

- Started 2026-12-12 at `1d63e91016f38afa5122367829fe77af7e8e60dd`
- Side milestone [beside C16](../ROADMAP.md#split-side-dec-45-seams)
- Requested as `$plan split-side-dec4-5-seams` from the [split-side finding](../BACKLOG.md#split-side-of-a-body-is-not-an-operand-clean-at-full)
- Step 1 replay and both oracle records are pinned in
  [December 4–5 split rim fillets](../evidence/split-side-dec4-5-seams/README.md).

## Goal

Account for four independent radius `0.05` fillets on split cap rims.
Prove where each pair meets and require Full with zero violations and
zero unchecked rows live and after native read-back. If a trim actually
overruns a support, prove the obstruction, require a named size refusal
and pin a nearby admissible radius.

| Nightly shard/chunk | Side | Historical S5? at `f13c1f8513e0f177adc7463d321636e7fc304951` |
|---|---|---|
| Dec 4 1/3 | negative | s16 f118/f119 NURBS–NURBS |
| Dec 4 3/100 | negative | s15 f83/f84 NURBS–NURBS |
| Dec 5 0/135 | positive | s13 f69/f70 cylinder–NURBS |
| Dec 5 2/131 | negative | s17 f69/f70 NURBS–NURBS |

## Non-goals

Chamfers, general section completeness, new blend topology, B1, boolean
assembly, consumer rescoring and changes to property exemptions or Nightly keys.

## Design deltas

- Keep [S5](../DATA-MODEL.md#invariants) and [NURBS and mixed pairs](../architecture/checker.md#nurbs-and-mixed-pairs).
  Test every branch against both trims. A shared isocurve alone cannot
  exclude another crossing. Use each shared edge or vertex's own tolerance.
- Follow [Sections in a NURBS chart](../architecture/intersections.md#sections-in-a-nurbs-chart)
  for the cylinder (ADR-0061) and [NURBS surface pairs](../architecture/intersections.md#nurbs-surface-pairs)
  for the other three (ADR-0068). Keep section construction in `arris-geom`,
  trim decisions in `arris-check` and [walked stripe construction](../architecture/blends.md#walked-stripe-construction)
  in `arris-ops`. No public type, signature or crate boundary changes.
- If current results already pass, capture the mechanism and keep the
  change to tests and evidence. Record any new proof in an ADR with its
  first use. Unproved cases stay unchecked and block acceptance.

## Steps

Each grade sets the tier. **[1]** routine with mechanical tests,
**[2]** careful geometry within a known design, **[3]** unproven algorithm or bound.

- [x] Step 1 **[3]** — Reproduce the four JUnit reports on the historical
  revision and compare exact calls on the start revision. Preserve shrunk
  poses, tools, chart, coedge and preceding operations on both sides.
  Capture native bodies, provenance, supports, trims and section outcomes.
  Take Open CASCADE and native NX records before choosing any new law.
  Add direct tests in `split_prop` and oracle fixtures for each draw.
  Put remaining failures in `regression/` with ignored desired assertions.
- [x] Step 2 **[3]** — Resolve 0/135 first. Bound the cylinder residual
  on the retained spline patches and locate contacts relative to both
  trims. Pin the exact result and a crossing control. If needed correct
  the first failing layer, promote the fixture and rerun 0/135.
- [x] Step 3 **[3]** — Resolve 1/3, 3/100 and 2/131 separately against
  the [Dec 11 control](../evidence/split-side-dec11-blends/README.md#fillet-212-witnesses).
  Compare constrained singular descent and the retained section on each
  stored pair. Pin shared arcs and any other branches, correct any residual
  fault, promote passing fixtures and rerun all three chunks.
- [x] Step 4 **[2]** — Run acceptance below. Commit the per-draw evidence,
  oracle comparisons, historical versus current verdicts and continuity table.

## Acceptance

Extract `junit.xml` from [Dec 4](https://github.com/arris-labs/arris/actions/runs/47257112183/artifacts/15817143710)
and [Dec 5](https://github.com/arris-labs/arris/actions/runs/47510597776/artifacts/15936145594)
as the numbered files below. Add the [Dec 11 inputs](../evidence/split-side-dec11-blends/README.md#run-the-acceptance)
including its own `junit.xml` to the same absolute `inputs` directory.
Use the Arris slice at `983fbe84`, Gym BenchCAD archives at `1d577e97`
and CAD-Recode at `90051d8c`. Set `gym_source` to the Gym checkout.

```sh
set -eu
prior="$PWD/docs/evidence/split-side-dec11-blends"
evidence="$PWD/docs/evidence/split-side-dec4-5-seams"
out=$(mktemp -d)
(cd "$inputs" && sha256sum --check --strict "$prior/inputs.sha256")
(cd "$inputs" && sha256sum --check --strict -) <<'HASHES'
e7774d6627f95965c02680a65082fea859e6308f0572c6888361f2e1fb04cb73  15817143710.xml
346dd9cc59b9389a6f51bab8d079524a0b23a28864e3b8efba62cc6e8528d9b2  15936145594.xml
HASHES
replay_split_side() {
  ARRIS_SPLIT_NATIVE_REPLAY=1 ARRIS_PROPTEST_SEED="$1" \
  ARRIS_PROPTEST_CASES=5000 ARRIS_PROPTEST_CHUNK="$3" \
  cargo nextest run -p arris-ops --test split_prop \
    -E "test(=a_side_is_an_operand_of_every_operation::shard_$2)"
}
dec4=e90c73e27bd79b14730c1a372126017313caf42e60233c927616dd8474cdb5f8
dec5=5f535dda81b1c5d00e384fc73c76a75f4ceab01ca4fe99733eeab8ff91e41496
replay_split_side "$dec4" 1 3
replay_split_side "$dec4" 3 100
replay_split_side "$dec5" 0 135
replay_split_side "$dec5" 2 131
bash "$prior/replay-chunks.sh" "$out/chunks"
cargo nextest run -p arris-ops --test split_prop --test cancel -E 'test(/split_side_/)'
cargo nextest run -p arris-check -E 'test(/full::/)'
ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus \
  -E 'test(/blend_split_side_|blend_split_cap_fillet_seam/)'
bash "$prior/replay-gym.sh" "$inputs" "$gym_source" "$out/gym" "$evidence/outputs.sha256"
```

- Require all 16 chunks and direct calls. The property tolerates internal
  blend errors. Direct tests must reject them, check Full on both halves
  and admitted blends, and audit generated stripes, modified supports and
  deleted edges. Any `BlendTooLarge` names the rim and obstructing face.
- From the first behavior change run the Full filter above including
  `s5_reports_an_interior_crossing_beside_a_shared_nurbs_isocurve`.
  Preserve the violation with both trims and clear it when either clips it.
  Test equivalent periodic charts, unequal loose tolerances on both sides
  of contact, numerical exhaustion and public fillet budget and poll stops.
  Stops and refusals preserve model bytes. Retry matches output and provenance.
- Compare exact BRepCheck status, counts, probes, centroid and in-memory
  result-minus-operand volume and area at fixture tolerance. Import NX
  native changes at scale 100 and check local rolling-ball residuals
  against both supports. Retain failed oracle attempts and measure controls.
- One locked wheel must match the [Dec 11 baseline](../evidence/split-side-dec11-blends/README.md#acceptance-replay)
  by stem and source hash, all 42 BenchCAD verdicts, digests, Full read-backs
  and sprocket comparison, 940 CAD-Recode builds and 28 typed refusals,
  with zero faults or timeouts. Check the five output archives against
  the [pre-seam hashes](../evidence/split-side-dec4-5-seams/outputs.sha256)
  from `13e17fee`.

## Docs to update on completion

- Fixture READMEs and affected checker, intersections or blends sections.
  Add a changelog bullet with any consumer-visible change in its step.
- Roadmap §Active work, Backlog §Findings and AGENTS.md Current state.

## Open questions

- *Settled in step 1.* Both Dec 4 pairs now trace one exact isocurve and
  pass Full live and after native read-back on byte-identical result
  bodies. Step 3 uses them as controls alongside Dec 11 2/12. The Dec 5
  mixed section returns `TubeCircle` at the shared arc `e120`. Step 2
  still owes a bound on the residual section against both trims. The
  Dec 5 NURBS pair returns `Unsupported` at the sampled patch-flush
  guard beside `e98`. Step 3 must determine what the guard is seeing and
  decide both trims. Native NX builds all four nominal fillets.
- *Settled in step 2.* The 0/135 cylinder trim and the retained spline
  patches confine all possible contact to the tolerance of `e120`.
  [ADR-0145](../adr/0145-enclose-a-refused-cylinder-section-at-a-shared-arc.md)
  applies that bound in S5 after `TubeCircle`. The live and native Full
  rows clear on byte-identical bodies and provenance. The crossing
  control leaves the pair unchecked when its second branch enters the
  cylinder trim.
- *Settled in step 3.* The 2/131 complete supports have a patch-flush
  region across a turn of the stock wall outside both trims.
  [ADR-0146](../adr/0146-retrace-open-nurbs-supports-over-their-trims.md)
  bounds the retry to open chart rectangles enclosing the retained faces.
  The section contains only the shared arc `e98`. A separate crossing
  survives the retry when both trims contain it, and a retained flush
  patch still leaves the pair unchecked.
- *Settled in step 1.* Dec 4 1/3 passes the custom native corpus
  comparison. Its [open tessellation](../../tests/fixtures/regression/split-side-dec04-1-3-mesh/README.md)
  remains an independent ignored regression.
- *Settled in step 4.* The maintainer approved the pre-seam output hashes
  after the `13e17fee` replay reproduced the candidate's three checksum
  differences from Dec 11. The older semantic comparison and checksum
  record remain in the [continuity evidence](../evidence/split-side-dec4-5-seams/README.md#consumer-continuity-replay).
