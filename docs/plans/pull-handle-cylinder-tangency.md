# Plan: pull-handle-cylinder-tangency

- Started: 2026-12-03
- Milestone: [Pull-handle cylinder tangency, beside the cycles](../ROADMAP.md#beside-the-cycles)
- Idea: `docs/ideas/pull-handle-cylinder-tangency.md` (absorbed, option A)

## Goal

The overlapping upright and crossbar build through public `fuse` at
exact end-cap tangency. The reduced union passes Full after native
read-back, agrees with its independent measures and audits provenance.
All 176 pinned BenchCAD pull handles build within their worker deadline,
pass Full after native read-back and meet Gym's pinned comparison limits
against their approved references.

## Non-goals

General tangent-contact support, checker scope or tolerance-policy
changes, unrelated shell and loft work, and changes to consumer programs,
oracle verdicts or worker deadlines.

## Design deltas

- In [Architecture §Operations](../ARCHITECTURE.md#operations), trace the
  first divergent incidence through the face pairs, edge–face hits,
  paves, trimmed section blocks, face arrangements and piece selection.
  The conic–plane intersector already returns a touch. The same
  plane–circle error can come from an unresolved `On` piece in
  `boolean/result.rs`. Compare the exact case with both offsets and the
  first failing union of `pull_handle_005424_s20260505` before choosing
  which stage to change.
- Preserve the distinct cap and seam incidences of
  [ADR-0122](../adr/0122-keep-a-tangent-bore-seam-out-of-the-column-wall.md)
  and [ADR-0123](../adr/0123-preserve-a-cap-crossing-at-an-interior-tangency.md).
  [ADR-0101](../adr/0101-a-bounded-tangent-ruling-can-separate-cut-lumps.md)
  supplies a bounded-ruling precedent for cuts. If a fuse needs a new
  contact rule, record an ADR with the geometric certificate, endpoint
  incidences, kept coedge sectors and refusal boundary. Use the
  [Data Model §Tolerances](../DATA-MODEL.md#tolerances) distinction between
  coordinate rounding and entity tolerance, and §Provenance for the
  origins of new or reused section edges and vertices.
- Keep the repair within the existing boolean and geometry layers.
  Public entry points are `arris_ops::fuse(m: &mut Model, a: Body, b: Body,
  control: &Control<'_>) -> Result<(Body, Provenance), OpError>` and Python
  `Solid.fuse`. Public types, signatures, crate dependencies and glossary
  terms have no planned deltas.
- Reduction geometry: radius-one leg from `(0, 0, -3)` along `+z` for
  three units and radius-one bar from `(x, 0, 0)` along `+x` to `x = 3`.
  At `x = -1`, the cap meets the leg wall on a ruling and its top rim
  at a point. The interiors overlap by `8/3`. The upright's top disk
  and four square units of wall from each cylinder leave the exterior.
  For `V = 7π − 8/3`, the union has area `17π − 8`, centroid
  `(4π/V, 0, −33π/(8V))` and bounds `(-1, -1, -3)` to `(3, 1, 1)`.
  CadQuery 2.3.0 / OCCT 7.9.3.0 gives one valid solid, one shell and
  five faces. Deltas from the closed forms are `1.59e-10` relative
  volume, `2.26e-10` relative area and `1.12e-10` absolute centroid.

## Steps

**[1]** routine with mechanical checks, **[2]** careful work in a given
design, **[3]** unproven algorithm or bound. Grades select
[tiers](../../.agents/tiers.md).

- [x] Step 1 **[2]** — Use `inspect` to pin the exact reduction as an ignored
  `regression/fuse-pull-handle-cylinder-tangency` fixture and record oracle
  rows for it and the two offset controls using `tools/oracle/expected.py`.
  Run the ignored case explicitly and verify the expected refusal. Trace
  the first divergent incidence in the reduction and pinned program prefix
  with Full-clean inputs, then record it in the fixture notes.
- [x] Step 2 **[3]** — Repair the demonstrated incidence and add an ADR if
  the admissible tangent cases change. Promote the passing reduction and
  controls to `boolean/` with blessed dumps. Test the tolerance boundary,
  equivalent cylinder charts and stop behavior through public `fuse` in
  the same commit, and add the consumer-facing `Unreleased` bullet.
- [x] Step 3 **[2]** — Replay the pinned program prefix and all 176 handles
  with a wheel from the repaired commit. Add a reproducible check under
  the fixture for hashes, verdicts and native Full reports. If later
  features fail, record their first failing prefixes and independent
  values before sizing any follow-up within this plan.
- [x] Step 4 **[2]** — Run the C16 continuity corpus and document the
  pinned wheel, per-family verdicts and replay digests in the fixture
  notes. Run the full gate on the pinned tip at retirement.

## Acceptance

- Run the corpus with the live oracle and the public-entry checks.
  The reduced case must build one solid and one shell with Euler
  residual zero. Compare volume and area to the closed forms within
  `1e-9` relative, centroid within `1e-9` absolute and exact bounds
  within the model's linear tolerance. Match the oracle's remaining
  fixture fields, with any equivalent imprint documented and checked
  by incidence. The `x = -1.1` and `x = -0.9` controls keep the far
  cap fixed and use their own oracle rows. For any contact certificate,
  exercise checker-valid gaps and overlaps inside and outside the
  entity tolerance, a seam on and away from the contact, a rigid pose
  and reversed operands. Check classification and measures in each
  pose against its corresponding reference, Full with zero violations
  and unchecked rows after native read-back, provenance and deterministic
  bytes for repeated identical input. Check late budget and caller-poll
  interruption, input bytes and next ids, then retry successfully.

  ```sh
  ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus \
    -E 'test(fuse_pull_handle_cylinder_tangency) | test(fuse_tangent_boss) | test(cut_bore_tangent_column)'
  cargo nextest run -p arris-ops --test multi_tool --test cancel \
    -E 'test(tools_touching) | test(a_budget_stops_every_operation)'
  ```

- Build and install the pinned candidate wheel per the
  [BenchCAD replay recipe](../../tests/fixtures/blend/benchcad-sprocket-point-contact/README.md#pinned-42-row-replay).
  Use the C16 runner, corpus and oracle pins. Extract the `stem` fields
  with prefix `pull_handle_` from the pinned oracle archive and write
  them in lexical order, one per line. Assert 176 lines and SHA-256
  `3ef6d24b5c189988fbb0e2a9b6e58c01b80ff03137c43a7c22727e776ef4cf0a`.
  Run in the locked Gym checkout with fresh output and chunk directories.

  ```sh
  .venv/bin/python -E -s tools/cq_corpus.py --corpus benchcad \
    --slice "$replay/slice.txt" --replay-oracle-rows "$replay/oracle.jsonl.gz" \
    --out-dir "$replay/out" --work-dir "$replay/chunks" --workers 4 --timeout 30
  ```

  Require oracle digest `00b3eca7294255dcd29f4703b24b7a415d088abe94424c6d4efab3b559f62696`,
  all 176 pinned program hashes and zero Full violations or unchecked
  rows on the retained native bodies. Require raw `ok / agree` and frozen
  oracle agreement on 149 rows. For the other 27, preserve raw
  `ok / unclassified` and require agreement with the approved source
  integrals at the same limits. Match each approval by
  [stem and source hash](../../tests/fixtures/boolean/fuse-pull-handle-cylinder-tangency/analytic-references.json).
  C16 baseline fidelity digest is
  `ac03ac6f942a71c4060f96f0a496b1a65f82ee652ab6b7a6376b0b8fe4e7f86d`.
- Replay the [42 BenchCAD rows](../../tests/fixtures/blend/benchcad-sprocket-point-contact/README.md#pinned-42-row-replay)
  with their existing verdicts and native Full checks. Run the
  [CAD-Recode replay](../../.agents/skills/close-cycle/SKILL.md#cad-recode-on-the-c13-candidate)
  with the [C16 pins](../ROADMAP.md#c16--tangent-contact-face-arrangements)
  and preserve the same 938 builds and 30 `OpDegenerateError` refusals
  by stem and source hash. Repeat the 13 seeded chunks and focused corpus in the
  [C16 tangent replay](../../tests/fixtures/regression/tangent-boss-arrangements.md#c16-candidate-replay).

## Docs to update on completion

- Architecture §Operations, Data Model §Tolerances and §Provenance for
  any new rules, ADR index if needed, and fixture notes with the traces,
  oracle references and replay results.
- Roadmap §Beside the cycles and `AGENTS.md` current state. Confirm the
  `Unreleased` bullet landed with the fix.

## Open questions

- Settled in Step 1. The whole crossbar cap's sample is on the
  upright's circular rim at the end of the bounded tangent ruling.
  Piece selection recognizes an axial seam edge and a contact-end
  vertex, but has no rule for this ordinary rim edge. Both traces
  retain the expected section blocks at the other end of the ruling.
  [Fixture evidence](../../tests/fixtures/boolean/fuse-pull-handle-cylinder-tangency/README.md)
- Settled in Step 2. [ADR-0124](../adr/0124-a-tangent-ruling-can-end-on-an-ordinary-rim.md)
  supplies the ordinary rim certificate. The recorded turn that loses
  the lower crossing pave and the shallow overlap that leaves a cap
  segment below chart clearance have separate regression fixtures.
- Settled in Step 3. All 176 programs build within the deadline and
  pass Full after native read-back. The later feet, bores and grips all
  build. The measured differences already occur at the three-cylinder
  union in the 27 unclassified rows.
  [Replay evidence](../../tests/fixtures/boolean/fuse-pull-handle-cylinder-tangency/README.md#pinned-176-row-replay)
- Settled in Step 3. The maintainer approved the source integrals for
  the 27 disputed rows by stem and source hash. The same Gym limits
  apply and the other 149 rows require agreement with the frozen
  oracle. All raw verdicts and the oracle archive are preserved.
