# Plan — c14-tangent-boss-arrangements

- Started 2026-11-30
- Milestone [C14 — BenchCAD's boolean arrangements](../ROADMAP.md#c14--benchcads-boolean-arrangements)
- Idea `docs/ideas/benchcad-boolean-arrangements.md` (remaining work absorbed). The accepted C14 checkpoint is recorded in [ADR-0106](../adr/0106-extend-continuous-flow-through-c14.md#decision).

## Goal

The three recorded tangent-boss unions build manifold solids through public
`fuse`, pass Full after native read-back and meet their committed Open CASCADE
comparisons. The posed single-boss and chained Nightly fuses build and agree
with their closed forms. The 15 pinned BenchCAD arrangements and 24 retainer
controls retain their accepted results.

## Non-goals

- The other split, section and multi-tool findings, the unrelated Nightly
  traces, and the [C14 out list](../ROADMAP.md#c14--benchcads-boolean-arrangements).
  The shared CAD-Recode, real-part and script replay runs at `/close-cycle`.

## Design deltas

- Use the existing `fuse(&mut Model, Body, Body, &Control<'_>) -> Result<(Body,
  Provenance), OpError>` and the existing `common` and `cut` entry points.
  Scope the changes to boolean internals in `arris-ops`. Public types,
  signatures, format and crate boundaries stay as specified.
- Trace candidate hits, vertex components, paves, common blocks, images and
  section blocks into the written chart and its clockwise walk. Start in
  `boolean/pave/{hits,sections,coincident}.rs` and `boolean/pave/mod.rs`.
  Read the cyclic order in `boolean/pieces.rs` if the incidence is complete.
  Diagnose the coplanar cap before choosing between vertex canonicalisation,
  image placement and half-edge order. [Architecture §Operations](../ARCHITECTURE.md#operations)
- On the bar end, distinguish a straight plane–plane section and a nearby
  curved rim with the same canonical ends. In the past-cap case, distinguish
  the short circular section's actual side of the planar trim even when the
  midpoint is in its band and both paves are claimed by that trim. Limit
  new decisions to the supports and incidences their evidence certifies.
  Exercise true common blocks, the bucket rim offset and the resolved I-beam
  drill seam as controls. [ADR-0004](../adr/0004-booleans-by-general-fuse-over-coedges.md) ·
  [ADR-0110](../adr/0110-an-exterior-trim-touch-decides-its-block.md) ·
  [ADR-0112](../adr/0112-preserve-a-plane-section-beside-a-cylinder-seam.md)
- Keep geometric side, entity tolerance and the checker’s L4 clearance
  distinct. Preserve measured image and endpoint floors, metering and
  deterministic provenance. Keep the one-turn and manifold checks. Record
  each new incidence rule in an ADR in its fixing commit.
  [Data model §Tolerances](../DATA-MODEL.md#tolerances) ·
  [§Provenance](../DATA-MODEL.md#provenance) ·
  [ADR-0113](../adr/0113-bound-an-edge-image-by-its-receiving-face-tolerance.md)

## Steps

**[1]** routine, the design and tests are mechanical. **[2]** careful,
a geometric or numeric case within a given design. **[3]** unproven,
the robustness or bound of an algorithm must be established here.

- [x] Step 1 **[3]** — Use [inspect](../../.agents/skills/inspect/SKILL.md)
  on Full operands for the three fixtures and Nightly chunks 359 and 617.
  Record the first wrong incidence, beginning with the coplanar corner and
  chained fuse. Compare the unmerged hits and paves to the canonical vertex
  and ordered outgoing rays. If either chunk has a distinct cause, capture
  its smallest ignored public-operation fixture with its own oracle.
- [x] Step 2 **[3]** — Repair the proved coplanar cap cause and promote
  `fuse-tangent-boss-coplanar-cap-corner`. Verify a posed chained fuse
  through the second union, including the first union after native read-back.
  Cover a corner crossing on either side of the vertex-merge boundary and
  exact coincidence at the corner. Record the rule and oracle evidence.
- [x] Step 3 **[3]** — Repair incorrect curved-rim substitution or placement
  on the bar end where `along_block` accepts a short straight section.
  Promote `fuse-tangent-boss-near-bar-edge` and exercise chunk 359. Pair the
  reproducer with an oracle-backed true shared edge and a resolved clearance.
  Record the rule and the expected paves and edges on the receiving end.
- [x] Step 4 **[3]** — Repair the past-cap section decision in `inside_block`
  or its upstream pave if the trace locates it there. Promote
  `fuse-tangent-boss-past-bar-cap`. Trace the cap arc from the side crossing
  through the seam to its twin uses, and verify inside and outside controls
  with their own oracle values. Record the rule and the L4 outcome.
- [x] Step 5 **[2]** — Run the boolean corpus, property suites and recorded
  tangent-boss chunks. Replay the pinned 39 BenchCAD rows on the candidate
  wheel. Record the replay identities, verdicts and topology with the fixture
  evidence and update the finding with the replays that passed.
  [Acceptance evidence](../../tests/fixtures/regression/tangent-boss-arrangements.md)

## Acceptance

- Run the three ignored rows to establish the baseline.

  ```sh
  cargo nextest run -p arris --test corpus --run-ignored only -E 'test(/^regression_fuse_tangent_boss_/)'
  ```

  After promotion to `boolean/`, run the ordinary corpus with blessed
  dumps. Each result has one genus-zero
  shell. The recorded face counts are 11, 10 and 10 for corner, near edge
  and past cap respectively. Use the committed volume, area, centroid, counts
  and probe expectations. Explain any oracle imprint difference with the
  existing fixture conventions and evidence.
- At each fixing step, exercise the first public `fuse` that reaches the
  changed decision. Require Full with zero unchecked rows after native
  read-back, audited provenance, deterministic bytes and rollback on budget
  and caller-poll interruption. Across the fixes, use equivalent periodic
  charts, a common rigid pose and both directions of unequal incident
  tolerances. Bracket any new stopping or clearance decision with model or
  entity tolerances and keep each positive variant within the solid contract.

  ```sh
  cargo nextest run -p arris --test corpus -E 'test(/^boolean_/)'
  cargo nextest run -p arris-ops --test tangency_prop --test boolean_prop --test multi_tool_prop --test cancel_prop
  ```

- Replay chunks 359 and 617, and historical chunks 311, 421, 123, 223, 107,
  592 and 233, using their respective seed and `ARRIS_PROPTEST_CASES=5000`.
  The named single and chained fuses must succeed and agree with the closed
  forms. Assert this on saved inputs or equivalent fixtures as well as
  running the property, whose tally allows typed refusals in random draws.
  [Finding and replay command](../BACKLOG.md#face-arrangement-is-not-a-subdivision-in-split-and-multi-tool-properties)
- Build a candidate wheel and install it in the locked `fe5a8446` runner
  environment. In the `1d577e976` BenchCAD fidelity table, select the 6/7/2
  `OpInternalError` arrangement rows specified in C14 and the 24
  `bearing_retainer_cap_` rows with status `checker_fail`. Run
  `.venv/bin/python -E -s tools/cq_corpus.py --corpus benchcad --slice
  "$checkpoint_dir/slice.txt" --replay-oracle-rows "$checkpoint_dir/pinned-oracle.jsonl.gz"
  --out-dir "$checkpoint_dir/out" --work-dir "$checkpoint_dir/chunks" --workers 4 --timeout 240`.
  Match all stems and source SHA-256 values. Apply the pinned limits and the
  C14 independent comparisons for the collars and I-beam `010860`. Require
  Full after native read-back within the replay deadline and preserve the
  24 retainer agreements. [Pinned replay record](../../tests/fixtures/regression/benchcad-i-beams.md#pinned-39-row-replay)

## Docs to update on completion

- `docs/ARCHITECTURE.md` §Operations for the proved placement, section or
  node rules. Update `docs/DATA-MODEL.md` §Tolerances and `GLOSSARY.md`
  wherever a rule changes their text.
- `docs/BACKLOG.md` §Findings for the results and `docs/ROADMAP.md` §C14
  and `AGENTS.md` current state for the completed gate.
- `CHANGELOG.md` §Unreleased in each consumer-visible fixing commit.

## Open questions

- *Settled in step 1.* The corner fixture and chunk 617 first fail at the
  ray of a correctly placed rim image at the canonical cap corner. Step 2
  works on its direction in the written chart. Chunk 359 makes the same
  straight-to-circular block substitution as the near-bar-edge fixture.
  Both Nightly draws have existing unposed reductions with oracle values.
  [Written chart evidence](../BACKLOG.md#face-arrangement-is-not-a-subdivision-in-split-and-multi-tool-properties)
- *Settled for step 2.* The stored loops of the exact, merged and resolved
  separate-corner results pass Full after native read-back.
  [ADR-0114](../adr/0114-order-a-circular-image-at-a-merged-planar-corner.md)
  records the order certificate. A narrower unmerged cap piece reaches
  a separate [selection fault](../BACKLOG.md#a-narrow-unmerged-cap-piece-has-no-selection-verdict).
- *Settled for step 3.* The bar-end contact remains a ruling and the two
  plane sections keep their paves for the boundary decision. The fused
  end has six straight coedges. Open CASCADE's ten faces include a
  coplanar imprint along the tangent ruling and the two short rim arcs.
  The nine-face Arris result agrees on the oracle's measures and probes.
  [ADR-0115](../adr/0115-a-tangent-rim-meets-a-planar-section-at-one-point.md)
- *Settled for step 4.* The exact short circular cap block joins the
  side crossing to the seam. Below L4, the short end trim takes the
  cylinder use and the side chart continues to the upper corner.
  Open CASCADE writes a coplanar end imprint and reports ten faces.
  The nine-face Arris solid preserves the committed volume, area,
  centroid and probes and matches the exact inertia tensor. The lint
  checks declared closed-form inertia discrepancies at the fixture's
  executable tensor tolerance when it is tighter than the convention
  cross-check.
  [ADR-0116](../adr/0116-preserve-the-cap-crossing-beside-a-tangent-end.md)
