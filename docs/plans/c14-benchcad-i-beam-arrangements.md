# Plan — c14-benchcad-i-beam-arrangements

- Started 2026-11-30
- Milestone [C14 — BenchCAD's boolean arrangements](../ROADMAP.md#c14--benchcads-boolean-arrangements)
- Idea [BenchCAD's boolean arrangements](../ideas/benchcad-boolean-arrangements.md), I-beam portion of option A absorbed under [ADR-0106](../adr/0106-extend-continuous-flow-through-c14.md).

## Goal

Both pinned BenchCAD I-beams build through the original three-point
`Workplane.hole` call on the chamfered, filleted extrusion. Each result
passes Full after native read-back within the pinned replay deadline and
agrees with Open CASCADE on volume, area, centroid and bounds. Each
remains one connected manifold solid. The buckets, shaft collars and
retainer caps keep their accepted results.

## Non-goals

- The three tangent-boss reductions remain a separate C14 selection.
  Replay them as controls and compare incidences if the fix reaches them.
- The roadmap's C14 out list and Nightly split-side fillet remain open
  for separate selection. The shared CAD-Recode, real-part and script
  corpus acceptance runs at the C14 checkpoint.

## Design deltas

- Exercise public `cut(&mut Model, Body, Body, &Control<'_>)` and
  `cut_many(&mut Model, Body, &[Body], &Control<'_>)`, both returning
  `Result<(Body, Provenance), OpError>`. The pinned CQ adapter cuts all
  three tools together. Use the existing signatures, error variants and
  crate boundaries.
- [Architecture §Operations](../ARCHITECTURE.md#operations) and
  [ADR-0004](../adr/0004-booleans-by-general-fuse-over-coedges.md)
  govern the subdivision. Trace `boolean::interferences`,
  `boolean/pave/` and `boolean/pieces.rs` from the tool and target
  trims to the first wrong incidence. Compare paves, section blocks,
  common blocks, images, and cyclic order and walk in the written chart.
  `SplitFault::Turn` identifies a failed subdivision check. Use the
  single-bore and three-tool traces to determine the stage to repair.
  Compare existing collar support ordering and bucket image rules
  (ADR-0107 to ADR-0110) wherever the same evidence occurs.
- [Data model §Topology](../DATA-MODEL.md#topology), [§Tolerances](../DATA-MODEL.md#tolerances)
  and [§Provenance](../DATA-MODEL.md#provenance) govern manifold shells,
  measured tolerances and origins. Keep the one-turn invariant and
  typed refusals for unresolved geometry. Document any new geometric
  rule in an ADR in its fixing commit.

## Steps

**[1]** routine, the design and tests are mechanical. **[2]** careful,
a geometric or numeric case within a given design. **[3]** unproven,
the robustness or bound of an algorithm must be established here.

- [x] Step 1 **[3]** — Reproduce the centre-only and full cuts for
  `008928` and `010860`, with the unfilleted single-bore control. Use
  the [inspect skill](../../.agents/skills/inspect/SKILL.md) on Full
  operands and the arrangement to identify the first wrong incidence.
  Commit the smallest ignored Rust reduction for each distinct cause,
  with its own Open CASCADE record and source stem, hash and span.
- [x] Step 2 **[3]** — Fix the first wrong incidence and promote the
  corresponding reduction. Record the rule and evidence in the ADR
  if needed. Test Full, oracle measures and probes, provenance,
  deterministic output and budget and caller-poll interruption through
  public `cut` with byte-identical native state after each interruption.
- [x] Step 3 **[2]** — Exercise the chamfer and fillet followed by the
  three-tool `cut_many`, with sequential cuts as an independent
  geometry comparison. Test a cut on a native-read operand, equivalent
  cylinder seam placements and a common rigid pose. Add oracle-backed
  tolerance variants around the incidence if it depends on a gap or
  an ordering tie. Give any distinct cause its own fix step and
  exercise interruption through the entry point that reaches it.
- [x] Step 4 **[3]** — Preserve the resolved front-plane section when a
  nearby drill ruling lies in the plane's tolerance band. Use the
  inboard and outboard [near-plane reductions](../../tests/fixtures/boolean/benchcad-i-beam-fillet-seam-near-plane/fixture.json)
  and the ten-tolerance controls to find the first incorrect substitution.
  Retain ADR-0111's exact tangent case. Promote both near-plane variants
  with Full, oracle topology, measures and probes and test rollback by
  budget and caller poll through public `cut`.
- [x] Step 5 **[2]** — Preserve the incidence tolerance order when a
  resulting edge meets a looser face. Use the
  [unequal-tolerance reduction](../../tests/fixtures/boolean/benchcad-i-beam-fillet-seam-unequal/fixture.json)
  and the reverse ordering control. Trace the edge and face origins,
  document the tolerance growth rule, and promote the reduction with
  Full, oracle checks, provenance and public `cut` rollback by budget
  and caller poll.
- [x] Step 6 **[2]** — Run the kernel checks and pinned 39-row replay.
  Retain both candidate I-beam bodies, verify Full after native
  read-back, and record topology, measures and replay identities.
  Replay the tangent-boss controls and record their outcomes.

## Acceptance

- Add `boolean_benchcad_i_beam_*` tests to `crates/arris/tests/corpus.rs`.
  Compare each reduction and variant against its own oracle for volume,
  area, centroid, topology and probe classifications. Exercise samples
  within and beyond the incident tolerance and with unequal tolerances
  where the rule reads such a band. Check any new numerical stopping
  limit at its boundary. Use the fixture's measured tolerances for its
  comparisons.

  ```sh
  cargo nextest run -p arris --test corpus -E 'test(/^boolean_/)'
  cargo nextest run -p arris-ops --test boolean_prop --test multi_tool_prop --test cancel_prop
  cargo nextest run -p arris --test corpus --run-ignored only -E 'test(/^regression_fuse_tangent_boss_/)'
  ```

  Run the tangent-boss filter while those fixtures remain ignored.
  Replay Nightly chunks 359 and 617 using their seeds and the
  [Findings command](../BACKLOG.md#face-arrangement-is-not-a-subdivision-in-split-and-multi-tool-properties).
- Install the candidate wheel in the locked environments from the
  [checkpoint recipe](../../.agents/skills/close-cycle/SKILL.md#cad-recode-on-the-c13-candidate),
  using runner `fe5a8446823e3e9d144b012dd5b1fc7a4d59708e`. From that checkout,
  run the measured consumer reduction in five fresh sandbox runs and
  replay the slice derived from BenchCAD revision `1d577e976`.

  ```sh
  .venv/bin/python -E -s "$arris_checkout/.agents/skills/close-cycle/replay-reduction.py" \
    tests/fixtures/regression/cq-filleted-beam-through-bore
  ref=1d577e97620336a122099bce4d01f66d7b4abe82
  root=tests/fixtures/c2/benchcad
  git show "$ref:$root/oracle.jsonl.gz" > "$checkpoint_dir/pinned-oracle.jsonl.gz"
  git show "$ref:$root/fidelity.json.gz" | gzip -dc | .venv/bin/python -c '
  import json, sys
  for e in json.load(sys.stdin)["entries"]:
      row = e["row"]
      fault = row["refusal"] or {}
      if (fault.get("kind") == "OpInternalError" and
          fault["message"].startswith("kernel bug: the face arrangement is not a subdivision")) or (
          e["name"].startswith("bearing_retainer_cap_") and row["status"] == "checker_fail"):
          print(e["name"])
  ' > "$checkpoint_dir/slice.txt"
  .venv/bin/python -E -s tools/cq_corpus.py --corpus benchcad \
    --slice "$checkpoint_dir/slice.txt" --replay-oracle-rows "$checkpoint_dir/pinned-oracle.jsonl.gz" \
    --out-dir "$checkpoint_dir/out" --work-dir "$checkpoint_dir/chunks" --workers 4 --timeout 240
  ```

  Match all 39 stems and source hashes to the pinned rows. Require
  two I-beams, six buckets and 24 retainers to build and meet the pinned
  fidelity limits (relative volume and area and normalized centroid
  `1e-9`, absolute bounds `1e-6`). Preserve the seven collars'
  [approved independent comparisons](../../tests/fixtures/regression/benchcad-shaft-collars.md#final-39-row-replay-and-independent-measurements).
  For the I-beams retain native bytes via `Sandbox.run_many` with the
  same wheel and deadlines. Require Full with zero unchecked rows and
  one manifold lump each. Record topology against the oracle's one
  solid and 27 faces per beam, along with any explained count difference.
  Compare the volume of `010860` to the maintainer-approved
  [source-geometry integral](../../tests/fixtures/regression/benchcad-i-beams.md#independent-integration-of-the-source-geometry)
  at the same `1e-9` relative limit. Keep its archived `ok / unclassified`
  verdict and use the pinned oracle for area, centroid and bounds.

## Docs to update on completion

- Record results in `docs/ROADMAP.md` §C14 and `AGENTS.md` current state.
  Keep evidence with the fixtures and remove retired plan links from
  the roadmap and idea. Update Findings for changed tangent-boss outcomes.
- `docs/ARCHITECTURE.md` §Operations and the affected data-model sections
  with the proved rule. Update `GLOSSARY.md` if a term is sharpened.
- `CHANGELOG.md` §Unreleased in the fixing commit.

## Open questions

- Settled in step 1. Both centre-only cuts, both three-tool cuts and the
  consumer reduction first misorder a fitted section tangent to the
  drill ruling at a transverse fillet cylinder. The shared pave and
  section block are present. A one-edge filleted box reproduces the
  fault through `cut`. The
  [traces and oracle results](../../tests/fixtures/regression/benchcad-i-beams.md)
  record the ordered rays, the analytic bend and the source identities.
- Settled in step 1. The oracle returns one valid, single-shell solid
  for each original program and the one-bore reductions. Step 6
  checks the candidate full programs after native read-back.
- Settled in step 2. [ADR-0111](../adr/0111-a-transverse-cylinder-orders-a-section-at-a-ruling.md)
  certifies the section direction for perpendicular cylindrical
  supports. Coordinate rounding decides tangency and the larger
  incident face tolerance bounds the pave's distance along the ruling.
- Settled in step 3. Both source dimensions build through `cut_many`
  and sequential cuts. Changing the drill seam or applying a common
  rigid pose preserves the Open CASCADE comparison. The tolerance
  samples found two distinct failures: a drill seam near the front
  plane displaces a resolved section before the arrangement walk, and
  a stock with higher tolerance than the drill can emit an edge with
  lower tolerance than an incident face. Steps 4 and 5 take those
  reductions before the pinned replay.
- Settled in step 4. [ADR-0112](../adr/0112-preserve-a-plane-section-beside-a-cylinder-seam.md)
  uses the resolved gap between the plane and the written seam to
  preserve their distinct hits, paves and blocks. A separate finer
  reduction exercises the typed refusal when selection would keep a
  strip below the L4 chart clearance.
- Settled in step 5. [ADR-0113](../adr/0113-bound-an-edge-image-by-its-receiving-face-tolerance.md)
  includes the receiving face's tolerance in the edge image's tolerance.
  The existing endpoint floors carry the increase through assembly.
- Settled in step 6. The maintainer approved the independent volume
  reference for `010860` at the existing limit. Adaptive Open CASCADE
  corroborates the integration and isolates the discrepancy to the
  pinned oracle's default quadrature.
  [Replay and derivation](../../tests/fixtures/regression/benchcad-i-beams.md#pinned-39-row-replay)
