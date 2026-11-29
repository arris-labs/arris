# Plan: c14-benchcad-bucket-arrangements

- Started: 2026-11-29
- Milestone: [C14 — BenchCAD's boolean arrangements](../ROADMAP.md#c14--benchcads-boolean-arrangements)
- Idea: [BenchCAD's boolean arrangements](../ideas/benchcad-boolean-arrangements.md) (bucket portion of accepted option A absorbed under ADR-0106).

## Goal

The six pinned BenchCAD buckets build through both unions, pass Full
after native read-back within the pinned deadline, and match the pinned
Open CASCADE volume, area, centroid and bounds. Each result is one Arris
solid with three manifold lumps, with one isolated rim contact per box as
in the three-solid oracle. The seven collars and 24 retainers keep their
C14 results.

## Non-goals

- The two I-beam turning faults and three tangent-boss regressions are
  separate C14 work. Replay them as controls for this selection.
- The C14 roadmap's out list and the Nightly split-side blend finding
  stay open for separate selection.

## Design deltas

- Exercise Rust `fuse(&mut Model, Body, Body, &Control<'_>) ->
  Result<(Body, Provenance), OpError>` and arris-gym `Workplane.union`.
  Use the existing public signatures, error variants and crate boundaries.
- [Architecture §Operations](../ARCHITECTURE.md#operations) and ADR-0004
  govern shared paves, face charts, cycle turns and hole assignment.
  Trace `boolean::interferences`, then the corresponding paves, section
  blocks, images, half-edges and hole containment in `boolean/pave/` and
  `boolean/pieces.rs`. `SplitFault::Hole` is the failed postcondition.
  Identify the first stage that violates the subdivision before changing
  its rule. Compare the candidate outer walks and winding in the written
  chart, including shared nodes and periodic translates.
- [Data model §Topology](../DATA-MODEL.md#topology), [§Tolerances](../DATA-MODEL.md#tolerances)
  and [§Provenance](../DATA-MODEL.md#provenance) govern closed oriented
  shells, measured tolerances and origins. Use separate topology at each
  isolated touch per ADR-0088 to ADR-0090 and the glossary's *Touching
  lumps*. Preserve ids for untouched entities and test the origins of
  contact copies or section pieces where produced. Record a new geometric
  rule in an ADR with its implementing commit and update the design there.
- Each source is an outer conical frustum less the inner frustum above
  the floor, plus two boxes. In decimal source dimensions the box inner
  faces lie at `x = ±R` and box tops at `y = H`, where `R` is the upper
  outer radius and `H` the rim height. The intersections are the two
  points `(±R, H, 0)`. The source formulas in the roadmap selection
  cross-check the pinned comparisons. Arris counts lumps via
  `arris_check::lumps` when comparing with the oracle's solid count.

## Steps

**[1]** routine, the design and tests are mechanical. **[2]** careful,
a geometric or numeric case within a given design. **[3]** unproven,
the robustness or bound of an algorithm must be established here.

- [x] Step 1 **[3]** — Find the first failed union in all six source
  chains. Compare the first wrong incidence across the `f9`, `f17` and
  `f19` groups. Start with `013450` and `000109`, which start their
  unions on opposite sides. Use the [inspect skill](../../.agents/skills/inspect/SKILL.md)
  to capture Full operands, the trim and arrangement, and valid oracle
  shells. Commit the smallest ignored fuse fixture for each distinct
  cause with its own oracle and the source stem, hash and operation span.
- [x] Step 2 **[3]** — Fix and promote the first reduction at the stage
  identified in step 1. Add the rule's ADR if needed. Assert Full,
  oracle measures and probes, provenance and deterministic dumps.
  Through public `fuse`, stop in the affected pass by budget and by caller
  poll and assert unchanged native model bytes for both interruptions.
- [x] Step 3 **[3]** — Cover the bucket frustum and the second union on
  a native-read first result. Use equivalent cone seam placements, a
  common rigid pose, and oracle-backed clearance and overlap variants
  on either side of point contact. Include gaps within and above the
  incident tolerance and inputs with unequal tolerances. Give any
  independent cause its own fixture, fix and ADR step.
- [x] Step 4 **[2]** — Run the kernel checks and the pinned 39-row replay.
  Check both unions through the original programs and record Full,
  measures, topology and hashes. Replay the tangent-boss controls and
  record the I-beam outcomes for the next selection.

## Acceptance

- Register the promoted cases as `boolean_benchcad_bucket_*` in
  `crates/arris/tests/corpus.rs`. Match the oracle for each reduction and
  variant on volume, area, centroid, topology and probe classifications.
  Require Full with zero unchecked rows after native read-back. For the
  contact and clear variants require separate manifold lumps. For the
  overlapping variant require the oracle's merged component. Check any
  numerical stopping limit introduced by the fix at its boundary. Use
  measured fixture tolerances when setting the reduction's comparisons.

  ```sh
  cargo nextest run -p arris --test corpus -E 'test(/^boolean_/)'
  cargo nextest run -p arris-ops --test boolean_prop --test multi_tool_prop --test cancel_prop
  cargo nextest run -p arris --test corpus --run-ignored only -E 'test(/^regression_fuse_tangent_boss_/)'
  ```

  Record the three tangent-boss fixture outcomes and replay Nightly
  chunks 359 and 617 with their respective seeds in [Findings](../BACKLOG.md#face-arrangement-is-not-a-subdivision-in-split-and-multi-tool-properties).
- Build the wheel and prepare the locked environments as in the
  [checkpoint recipe](../../.agents/skills/close-cycle/SKILL.md#cad-recode-on-the-c13-candidate),
  using runner `fe5a8446823e3e9d144b012dd5b1fc7a4d59708e`. From that
  checkout derive the slice and oracle from the pinned BenchCAD revision.

  ```sh
  ref=1d577e97620336a122099bce4d01f66d7b4abe82
  root=tests/fixtures/c2/benchcad
  git show "$ref:$root/oracle.jsonl.gz" > "$checkpoint_dir/pinned-oracle.jsonl.gz"
  git show "$ref:$root/fidelity.json.gz" | gzip -dc | .venv/bin/python -c '
  import json, sys
  for e in json.load(sys.stdin)["entries"]:
      row = e["row"]
      refusal = row["refusal"] or {}
      if (refusal.get("kind") == "OpInternalError" and
          refusal["message"].startswith("kernel bug: the face arrangement is not a subdivision")) or (
          e["name"].startswith("bearing_retainer_cap_") and row["status"] == "checker_fail"):
          print(e["name"])
  ' > "$checkpoint_dir/slice.txt"
  .venv/bin/python -E -s tools/cq_corpus.py --corpus benchcad \
    --slice "$checkpoint_dir/slice.txt" --replay-oracle-rows "$checkpoint_dir/pinned-oracle.jsonl.gz" \
    --out-dir "$checkpoint_dir/out" --work-dir "$checkpoint_dir/chunks" --workers 4 --timeout 240
  ```

  Verify the 6/7/2/24 counts and all stems and SHA-256 values against
  the pinned fidelity and oracle rows. Require six bucket `ok / agree`
  results and 24 retainer `ok / agree` results, Full after native read-back,
  and the [approved collar comparison](../../tests/fixtures/regression/benchcad-shaft-collars.md#final-39-row-replay-and-independent-measurements).
  Use `Sandbox.run_many` with the same wheel and deadline to retain bucket
  bodies and verify three genus-zero lumps and their topology. Record the
  oracle's 17 faces and the result's face count. Apply `1e-9` to relative
  volume and area and centroid distance over the oracle diagonal, and
  `1e-6` to absolute bounds. Record the commit, wheel and table digests.

## Docs to update on completion

- `docs/ROADMAP.md` §C14 and `AGENTS.md` current state with the bucket
  replay and outstanding evidence. Retain the reductions' oracle and
  replay records with the fixtures.
- `docs/ARCHITECTURE.md` §Operations and the affected `docs/DATA-MODEL.md`
  sections with the proved rule. Update `GLOSSARY.md` if a term is sharpened.
- `CHANGELOG.md` §Unreleased in the commit that delivers the fix.

## Open questions

- **Settled.** All six faults begin at image placement. An unsplit rim
  block's midpoint is the isolated exterior touch on the box cap. The
  cap's winding verdict there admits the whole rim even though the
  rest is outside. The same cone-and-box reduction covers each failure
  group. Step 3 tests the frustum and chained unions around that cause.
  [ADR-0109](../adr/0109-an-exterior-trim-touch-places-no-image.md)
- **Settled.** The oracle has separate manifold shells with a single
  exterior point contact per box. These are touching lumps under
  ADR-0088 and ADR-0090.
  [Source traces and reduction](../../tests/fixtures/regression/benchcad-buckets.md)
