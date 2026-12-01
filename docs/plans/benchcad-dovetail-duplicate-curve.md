# Plan — benchcad-dovetail-duplicate-curve

- Started 2026-12-02
- Milestone [C15 — BenchCAD's remaining pinned boolean faults](../ROADMAP.md#c15--benchcads-remaining-pinned-boolean-faults)
- Requested as `benchcad-dovetail-duplicate-curve` under [ADR-0117](../adr/0117-extend-continuous-flow-through-c15.md)

## Goal

The pinned BenchCAD dovetail slide and an oracle-backed reduction build
through `cut_many`, pass Full with zero unchecked rows after native
read-back, and agree with Open CASCADE. The 40 BenchCAD controls retain
their C15 acceptance verdicts.

## Non-goals

- The sprocket's single-point shared-face contact, the measured C15
  deferrals, and unrelated Nightly findings. The 968 CAD-Recode programs
  and the real-part and script corpora run at the shared checkpoint.

## Design deltas

- Use `cut_many(&mut Model, Body, &[Body], &Control<'_>) -> Result<(Body,
  Provenance), OpError>`. The planned change is internal to `arris-ops`.
  The existing public types, signatures, crate boundaries and formats apply.
- `Arrangement::sorted`'s direction/curvature tie and `same_curve` midpoint test
  report the symptom. In `crates/arris-ops/src/boolean/pieces.rs`, trace both
  entries at the failing node back to `pave/{hits,sections,coincident}.rs`
  and the face's section, image or common block inputs. Record source
  operands and faces, analytic supports, bounded ranges, canonical paves
  and chart locations. Identify which producer first emits the extra
  incidence, or whether distinct branches reach the same node and trigger
  the diagnostic. [Architecture §Operations](../ARCHITECTURE.md#operations) ·
  [ADR-0004](../adr/0004-booleans-by-general-fuse-over-coedges.md) ·
  [ADR-0050](../adr/0050-the-multi-tool-boolean-is-one-decomposition-over-n-operands.md)
- If two contributions represent one bounded edge in the receiving chart,
  apply the proved rule where the pave model places it, with deterministic
  ownership and all source incidences needed by assembly and provenance.
  If the traces are distinct, preserve them and repair the first incorrect
  incidence or ordering decision. Shared endpoints and a midpoint sample
  alone cannot certify overlap. Keep both seam uses, true common blocks,
  and the invariant for duplicate input to the face walk. Use incident
  tolerances and the written chart, including equivalent period translates.
  [Data model §Tolerances](../DATA-MODEL.md#tolerances) ·
  [Provenance](../DATA-MODEL.md#provenance) ·
  [ADR-0115](../adr/0115-a-tangent-rim-meets-a-planar-section-at-one-point.md)

## Steps

**[1]** routine, the design and tests are mechanical. **[2]** careful,
a geometric or numeric case within a given design. **[3]** unproven,
the robustness or bound of an algorithm must be established here.

- [x] Step 1 **[3]** — Use [inspect](../../.agents/skills/inspect/SKILL.md)
  to trace the first wrong incidence from Full operands. Reduce the box
  and two cylinders through the public operation and compare the trace
  against the original four sites. Commit the ignored fixture under
  `regression/benchcad-dovetail-duplicate-curve` with the desired result,
  its independently built oracle and the baseline invariant reproduction.
- [x] Step 2 **[3]** — Fix the proved incidence and promote the fixture
  to `boolean/` with its blessed dump. Run the decisive controls below
  and exercise deterministic provenance, native read-back and interruption
  through `cut_many`. Record the rule and its limits in an ADR in this commit
  and write the consumer-visible Unreleased bullet.
- [ ] Step 3 **[2]** — Run the boolean and property suites and replay the
  pinned dovetail plus all 40 controls on a fresh candidate wheel. Record
  the source, wheel and oracle identities, Full reports and verdicts in
  the fixture README, and update the finding with the results.

## Acceptance

- On Arris `263156f1` and locked Gym `fe5a8446`, the chamfer-only prefix
  succeeds. The `cboreHole` call sends two cylinders per site to `cut_many`.
  Of all nonempty site subsets, precisely those with both middle sites
  (`−4.709`, `+4.709`) reproduce the invariant. Replacing the stock with a
  `50.1 × 9.55 × 47.09` rectangular extrusion and keeping only the middle
  two counterbores (diameter `11.2`, depth `3.82`) also reproduces it. That
  Open CASCADE result builds one solid with 8 faces, volume
  `22168.08705797438` and area `6661.535438426887` (STEP digest
  `f73e1b0530843b90619c80b7e5e0f9027b4e77d997448a1f7dd3ad3a551b1c79`).
  Record volume, area, centroid, counts and probes for the actual Rust
  reduction, including points inside the pocket overlap and in the remaining
  stock. If its recipe changes, generate its own expectations.
- Require Full with zero unchecked rows on the operands and result,
  including result native read-back. Reverse tool order and compare the
  geometry and source provenance with the operand correspondence. Repeat
  the same order for deterministic output. Use a rigid pose, equivalent
  period translates and both directions of unequal incident tolerances.
  Compare against an oracle-backed separated pair and an interior overlap.
  If the fix adds an overlap certificate, include a distinct branch with
  shared paves and bracket any new stopping or distance decision with
  model or entity tolerances. Interrupt the changed path by budget and
  caller poll and compare model bytes before and after each refusal.

  ```sh
  ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus \
    --run-ignored only -E 'test(=regression_benchcad_dovetail_duplicate_curve)'
  ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus \
    -E 'test(/^boolean_/)'
  cargo nextest run -p arris-ops --lib -E 'test(=boolean::pieces::tests::one_curve_entered_twice_is_a_fault_not_a_contact)'
  cargo nextest run -p arris-ops --test boolean_prop --test multi_tool_prop --test cancel_prop
  ```

  The first command must expose the invariant on the baseline. The
  ordinary corpus includes the promoted row and the `cut-many` controls
  for overlapping pockets, pockets touching an edge, tangent holes and
  a repeated hole.
- Build the wheel and install it in the locked `fe5a8446` Gym runner.
  Build `slice.txt` from the [C14 selection of 39](../../tests/fixtures/regression/benchcad-i-beams.md#pinned-39-row-replay),
  `cable_routing_panel_010569_s20260505` and `dovetail_slide_019418_s20260505`.
  Take `oracle.jsonl.gz` and the baseline fidelity rows from `1d577e976`.

  ```sh
  .venv/bin/python -E -s tools/cq_corpus.py --corpus benchcad \
    --slice "$replay/slice.txt" --replay-oracle-rows "$replay/oracle.jsonl.gz" \
    --out-dir "$replay/out" --work-dir "$replay/chunks" --workers 4 --timeout 240
  ```

  Match all 41 program hashes and rerun with `Sandbox.run_many` to keep
  the native bodies for Full with zero unchecked rows. Use the pinned
  fidelity comparisons and the C14 independent references for the seven
  collars and I-beam `010860`. The dovetail's pinned hash is
  `ac06d30d97ca0f1198036e61732c104f2d668a52f43fb92051467cb6a6aabcfd`.
  Require one solid and agreement with pinned volume `13981.10542640613`,
  area `5851.345155030076`, centroid and bounds. Apply the pinned limits
  of `1e-9` for relative volume, relative area and centroid distance over
  the box diagonal, and `1e-6` for absolute bounds. Record the face count
  alongside the oracle's 16 faces.

## Docs to update on completion

- `docs/ARCHITECTURE.md` §Operations and the fixing ADR for the proved
  incidence rule. Update `docs/DATA-MODEL.md` §Tolerances or §Provenance
  and the existing glossary entry if the rule changes their guarantees.
- Fixture README and `docs/BACKLOG.md` finding for the reduction and replay.
  Replace the active plan links in the backlog and roadmap at retirement.
- `CHANGELOG.md` Unreleased in the fixing commit. Record results and the
  release opportunity in C15's roadmap at retirement. Update `AGENTS.md`
  current state to the next selection supported by the evidence.

## Settled in the trace

The two entries describe one bounded line in each receiving wall chart.
The stock–wall pairs already share that section between all three faces
when the wall–wall pair arrives. `shared_section` skips the existing
block because its other face already has a chart incidence, and the
wall–wall pair emits a second section edge. Preserve the wall–wall pair's
source relation while reusing the existing chart incidences.
[ADR-0118](../adr/0118-reuse-an-existing-straight-section-in-both-face-charts.md)
records the rule and its tolerance and chart limits.
