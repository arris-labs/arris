# Plan: fuse-cylinder-bridge-over-tangent-pair

- Started: 2026-12-05
- Milestone: Gym consumer follow-up [beside the cycles](../ROADMAP.md#cylinder-bridge-over-a-tangent-pair), with C16 continuity
- Idea: `docs/ideas/fuse-cylinder-bridge-over-tangent-pair.md` (absorbed)

## Goal

Fuse a compound of two externally tangent circular cylinders with a
third cylinder that overlaps both and whose wall meets their full
contact ruling. All three are parallel with flush caps.
The reduced chain and the first three lobes of the frozen Gym knob
build one solid, agree with independent measures, and pass Full before
and after native read-back. Record the full prediction's score or first
remaining blocker.

## Non-goals

- Other touching-body constructions, general changes to section sharing,
  and the first-boss dangler from Dec 4.
- Gym dialect and scoring changes and repairs to later knob operations
  with distinct causes.

## Design deltas

- Trace the public binary fuse through the pave model, common blocks,
  edge images and the face arrangement in `arris-ops/src/boolean/`.
  Dump both fuses and locate the first stage that disagrees with the
  geometry. At the second fuse, follow the two source shells' contact
  edges, the cap rim hits and every section block on the shared ruling.
  At the tied arrangement entries, compare canonical paves, bounded 3D
  supports, parameter directions, both written charts and material
  sides. The same angle and curvature can occur for different uses.
- Resolve the certified incidence at the stage that owns it. ADR-0004
  governs the decomposition. ADR-0118 and ADR-0131 give bounded
  straight-block comparison and reuse where their preconditions hold.
  The selected rule must account for the cylindrical walls and flush cap
  trims, preserve both shells' source identities in provenance, and
  respect the existing assembly and contact rules of ADR-0088 and
  ADR-0090. Use incident tolerances, deterministic order and the
  operation's meter (ADR-0030). Record the rule and its limits in an ADR
  and [Architecture §Operations](../ARCHITECTURE.md#operations).
- The implementation belongs in `arris-ops`. Exercise public Rust
  `ops::fuse(&mut Model, Body, Body, &Control<'_>) -> Result<(Body, Provenance), OpError>`
  and Python `Model.fuse` / `Solid.fuse`. Use the glossary's terms
  *pave*, *common block*, *image* and *section edge*.

### Pinned geometry and consumer

All three cylinders have radius `r = 0.25`, height `h = 0.74` and +Z
axes. Their base centers are `(r, 0, 0)`, `(-r, 0, 0)` and
`(0, r, 0)`. The first pair touches along `(0, 0, z)`. The third
wall passes through that ruling and its two cap rims through the ruling
ends. The two positive-area lens overlaps give volume
`h r² (2π + 2)`. The pinned oracle gives one solid, volume
`0.3830973204570558`, area `3.3601767270538963`, centroid
`(0, 0.07759081293782648, 0.37)` and bounds
`[-0.5, -0.25, 0]..[0.5, 0.5, 0.74]`.
[Gym reduction and oracle](https://github.com/arris-labs/arris-gym/tree/901a1cffee90df1e6acbf6dd4b1e04e9e54bc3e2/tests/fixtures/regression/cq-fuse-cylinder-bridge)

Use Gym at `901a1cffee90df1e6acbf6dd4b1e04e9e54bc3e2` and its locked
CadQuery 2.3.0 / OCP 7.9.3.0 oracle. The reduction and Matched GPT-6 Luna
`lobed_knob_008476_s20260505` both hit the duplicate-curve invariant on the
installed wheel from Arris `3d7cc27e`. Preserve the original program
hash `18b9a4a7c331d59f02089fc8851cf2b7d4cf9a0aa399e5dd70d0607270e09bdc`.
For the prefix, keep all four cylinder constructions, run the loop over
`lobes[1:3]` and end before the boss with a blank line and
`result = body`. With a final LF the prefix hash is
`558b807dfda5ea0b033ce7625af1b95bee154910bab700c66c8c57c43b802cc5`.
[Frozen Gym report](https://github.com/arris-labs/arris-gym/blob/901a1cffee90df1e6acbf6dd4b1e04e9e54bc3e2/docs/reports/benchcad-vision2code-solid-fuse.md#changed-records-and-first-blockers)

## Steps

**[1]** routine, with prescribed checks. **[2]** careful, geometry or
numerics within a given design. **[3]** unproven, establish the algorithm
or its bound. The grade selects the tier in `.agents/tiers.md`.

- [x] Step 1 **[3]** — Add the chained reproduction as an ignored Rust
  corpus fixture under `regression/` with the desired result and oracle.
  Inspect both operands and the first fuse's two separately owned shells.
  Trace the rejecting entries in the second fuse and confirm the same
  incidence on the hashed Gym prefix. Pin the prefix bytes and oracle.
- [x] Step 2 **[3]** — Implement the evidenced rule through public
  `fuse`, write its ADR and promote the fixture to `boolean/` with its
  blessed dump. Audit the contact's retained trims and provenance,
  including original sources through the two operations. Verify Full
  and interruption rollback. Run the pinned Gym reduction and prefix
  on the candidate wheel in this step and add the changelog bullet.
- [x] Step 3 **[2]** — Pin a jointly posed case, independently moved
  cylinder seams, both second-fuse operand orders and the same fuse with
  a native-read compound. Bracket the incidence with a bridge whose
  interior covers the ruling and one that overlaps both cylinders but
  leaves their contact exposed. Compare each new case with its oracle,
  exercise budget and caller-poll interruption on the repaired path, and
  update the counted cancellation corpus.
- [x] Step 4 **[2]** — Run the acceptance corpus, preserve C16 continuity,
  and replay and score the full frozen Gym prediction. Record source and
  wheel hashes, oracle comparisons, each later stage's outcome, and the
  final score or blocker in the fixture README.

## Acceptance

- At baseline, `cargo test -p arris --test corpus
  regression_fuse_cylinder_bridge_over_tangent_pair -- --ignored --nocapture`
  reaches the expected invariant. On the fix,
  `ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus
  -E 'test(/^boolean_/)'` passes. The first fuse has two separately owned
  lumps. The exact bridge and the successful controls have one genus-zero
  shell and one lump. Check oracle measures and topology, and probes in
  each lobe, on the retained ruling and clear of the union. Full before
  and after native read-back has zero violations and zero unchecked
  rows. Use `(0, 0, 0.37)` on the retained ruling and
  `(0, -0.125, 0.37)` outside. Document geometric justification for any
  topology count convention. The exposed offset expects
  `TangentContact` and remains an ignored regression until the refusal
  works.
- The equal-height tangent-cylinder fuse, covered and exposed box joins,
  dovetail duplicate-curve, and box-and-upright cases preserve their
  recorded outcomes. Run `cargo nextest run -p arris-ops --test boolean_prop
  --test multi_tool_prop --test cancel`. Budget and caller-poll interruption
  preserve the input model's native bytes.
- In the pinned Gym checkout with the candidate wheel installed, run
  `.venv/bin/python -m pytest --runxfail tests/test_regression.py -k
  cq-fuse-cylinder-bridge`. Check the three-lobe prefix against its
  locked oracle and Full limits above. In a fresh scratch directory run
  `.venv/bin/python tools/benchcad/vision2code.py prepare-matched
  --include-api-arms --out "$scratch/matched"` and
  `.venv/bin/python tools/benchcad/vision2code.py replay --bundle
  "$scratch/matched/gpt-6-luna" --out "$scratch/replay" --record-id
  lobed_knob_008476_s20260505`. Record the actual pairing and score.
- Run the [C16 continuity recipe](../../tests/fixtures/boolean/fuse-pull-handle-cylinder-tangency/README.md#c16-continuity-replay).
  Preserve the 42 BenchCAD Full verdicts, the same 938 CAD-Recode builds
  and 30 typed refusals by stem and hash, and the script corpus's 70
  builds and one `SurfaceCollapses`. Run the full gate at retirement.

## Docs to update on completion

- Architecture §Operations, the ADR index and the new ADR for the
  bounded incidence rule. Update data model §Provenance if the recorded
  source contract needs clarification.
- Roadmap §Cylinder bridge over a tangent pair, fixture README, Backlog
  findings for measured residuals, and `AGENTS.md` current state. Keep
  the changelog bullet with the behavior change.

## Settled

- The bridge chart receives a section from the right wall and an
  image of the left wall's seam. The two affine traces run in the
  same direction between the same canonical paves on bounded
  supports that agree to rounding. The bridge covers the +Y
  portions of the old walls and is covered on either side of the
  ruling by the respective old wall. The two −Y wall portions keep
  opposite uses of one edge at the ruling. The signed offsets
  separate the crossings. Both offsets build at baseline. The covered
  offset is a passing control. At the exposed offset, Full misses a
  contact between one wall's seam and the other wall's interior. The
  ignored regression asserts the `TangentContact` refusal required by
  ADR-0088 and keeps the oracle's four-use ruling and odd Euler line.
- Fuse keeps the seam block after the bounded comparison and changes which
  incidences enter the face arrangements during fuse. The pinned Gym
  regression record omits four fields that pytest reads after a
  successful build. With the locked oracle's area and centroid and the
  known shell and genus counts filled in a scratch copy, the exact
  pytest selection passes. The prefix and reduction also pass direct
  Full, native read-back and oracle comparisons.
  [ADR-0133](../adr/0133-share-a-cylinder-bridge-ruling-with-an-inherited-seam.md)
