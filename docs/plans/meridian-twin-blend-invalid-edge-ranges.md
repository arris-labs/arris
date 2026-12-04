# Plan: meridian-twin-blend-invalid-edge-ranges

- Started: 2026-12-04
- Milestone: [Closed walked fillet ranges, beside the cycles](../ROADMAP.md#beside-the-cycles)
- Idea: `docs/ideas/meridian-twin-blend-invalid-edge-ranges.md` (absorbed, Q1 A and Q2 A)

## Goal

Public `fillet` builds the reproduced closed cone–cylinder fillet on
both exact NURBS twins. Both contact edges span exactly the fitted
curve domain and share that parameter interval with their pcurves. The
seam closes at those same endpoints. The result passes the applicable
checker rows, preserves the blend's provenance, and agrees with the
analytic control and its recorded oracle within the fixture's limits.

## Non-goals

The December 1 Nightly shard timeout, general S5 or marcher work, new
blend coverage, and changes to the checker, error or tolerance policy.

## Design deltas

- In `crates/arris-ops/src/blend/walked.rs`, a closed `Spine::skin`
  returns the exact along-stripe endpoints of its fitted domain. The
  reflection still chooses the direction and the seam ball. On
  `45cf66dc`, the reflected lower endpoint is `1.5987211554602254e-14`
  against the fitted `1.6009964071562788e-14`. Both contact curves
  inherit the fitted knots. In `blend/walked_blend.rs`, the ring uses
  one interval for both contacts, their pcurves and the seam pcurves.
  Keep the fitted seam arc's own parameter interval. Open stripes keep
  their individual end trims. The walked chamfer shares the ring
  builder and has its own `Chord::skin` endpoint selection.
- Document the closed-stripe interval in [Architecture §Operations](../ARCHITECTURE.md#operations).
  [Data Model §Invariants](../DATA-MODEL.md#invariants) already defines
  E1, E4 and E7. ADR-0007 and ADR-0036 govern the analytic meridian row,
  ADR-0062 the walked stripe and ADR-0068 the two-offset march. The
  decision implements those contracts. Public `arris::ops::fillet`
  and `chamfer`, their bindings, public types and crate dependencies
  keep their existing contracts. The accepted [meridian row](../../GLOSSARY.md#operations)
  entry is already in the glossary.
- Store the analytic revolve and fillet in the existing recipe format
  for `expected.py`. Use a `custom` corpus row and `corpus::inputs` to
  replay its operand. Reuse `nurbs_twin_faces` on the two incident faces
  and invoke public `fillet` on their shared edge. Use that result for
  the fixture's checker, provenance and blessed dump. Twinning changes
  the representation of the same coaxial supports, so the closed-form
  toroidal fillet supplies an independent geometric reference. Keep
  the Open CASCADE values. Use ADR-0015 for a demonstrated measure
  discrepancy and `analytic.counts_differ` for a proven count convention.
  The closed form and Open CASCADE provide the fixture's references.

## Steps

**[1]** routine with mechanical checks, **[2]** careful work in a given
design, **[3]** unproven algorithm or bound. Grades select
[tiers](../../.agents/tiers.md).

- [x] Step 1 **[2]** — Pin an oracle-backed reduction in
  `tests/fixtures/regression/meridian-twin-blend-invalid-edge-ranges/`.
  Use the draw below if simplification loses E1. Generate `expected.json`
  using `uv run --project tools/oracle tools/oracle/expected.py
  <fixture-dir>`. Register the ignored `regression_meridian_twin_blend_invalid_edge_ranges`
  row in `crates/arris/tests/corpus.rs`. Run it with `--run-ignored only`
  and prove the analytic control builds and the twin reaches the E1
  fault with valid inputs. Record both intervals and the oracle delta.
- [x] Step 2 **[2]** — Source the closed fillet's endpoints from the
  fitted domain and use them consistently through assembly. Unignore and
  promote the passing fixture to `blend/` and use `ARRIS_BLESS=1` for
  its twin dump and `cancel_counts.txt`. Check the endpoint, seam, native
  round-trip and interruption assertions below. Update Architecture
  and add the consumer-facing `Unreleased` fix in this commit.
- [x] Step 3 **[1]** — Run the affected corpus controls and original
  property chunk. Record the pinned SHA, measured oracle deltas, Full
  reports and chunk outcome in the fixture notes. Run the full gate on
  the reviewed tip at retirement.

## Acceptance

- Pin the December 1 seed `50282632e318d12a748762e16b408ef6de64b4e3c2f987ac1e247a27c9314de7`,
  shard 6, chunk 2, first draw, at the 5,000-case setting. The meridian
  profile in `(radius, y)` starts at `(0, 0)`, then runs through
  `(1.861429376623986, 0)`, `(1.861429376623986, 0.9163022493429231)`,
  `(1.3334002742223052, 1.6393856390116794)`,
  `(1.3334002742223052, 2.78551046258875)`, and `(0, 2.78551046258875)`
  back to the start. Revolve a full turn about Y. Fillet corner 3 at
  `0.20010360267069643` after the printed quaternion pose (x, y, z, w)
  `[0.3954429922613625, -0.36155115893635337, 0.10583117705031428, -0.8376785548808714]`
  and translation `[34.987307035295345, 3.656213938068909, 23.131308027878603]`.
  Preserve the printed pose for the twin replay if recipe angle
  conversion changes the rounding branch.
- Require a solid with one shell, genus zero, matching analytic counts,
  and volume and area held to `fitted_rel` against the analytic result.
  Compare the fixture's oracle counts, volume, area, centroid and probes
  at the recorded limits. Check exact domain endpoints on both contact
  edges, same-parameter pcurves and opposite seam uses. Require zero
  Full violations before and after native body read-back. The analytic
  control has zero unchecked rows. The twin may report only explicitly
  recorded undecided S5 face pairs involving a NURBS face under the
  existing allowance. Audit provenance, including the generated stripe,
  contacts and seam, and compare the dump and record on identical replay.
- Exercise late budget and poll interruption through public `fillet` on
  the fixed input. Require matching stop reasons, unchanged native model
  bytes including arena state, and the same result and provenance on retry.

  ```sh
  ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus \
    -E 'test(meridian_twin_blend_invalid_edge_ranges) | test(/^blend_(nurbs_cap_cylinder_rim|nurbs_slot_plate_rim|turned_shoulder)_/) | test(=blend_bicubic_top_box_edge_fillet)'
  cargo nextest run -p arris-ops --test cancel -E 'test(a_budget_stops_every_operation)'
  ARRIS_PROPTEST_SEED=50282632e318d12a748762e16b408ef6de64b4e3c2f987ac1e247a27c9314de7 \
    ARRIS_PROPTEST_CASES=5000 ARRIS_PROPTEST_CHUNK=2 \
    cargo nextest run --profile nightly -p arris-ops --test twin_prop \
    -E 'test(=meridian_rows_blend_as_their_twins::shard_6)'
  ```

  The fixed draw has its own deterministic pass criterion. Record any
  other chunk failure or timeout with its evidence in Findings.

## Docs to update on completion

- Architecture §Operations and `CHANGELOG.md` in step 2.
- `docs/BACKLOG.md` §Findings and `docs/ROADMAP.md` §Beside the cycles
  at retirement. Resolve the E1 fault and retain the separate timeout
  evidence. Add the landed result to `AGENTS.md` Current state.

## Open questions

- Settled in step 1: the fixture holds the standard Open CASCADE counts,
  genus and probes and uses relative limits of `1e-7` for volume, area
  and inertia. The closed form and Open CASCADE agree within those
  limits. Keep the default absolute centroid limit and the separate
  `fitted_rel` agreement with the analytic blend. The fixture's README
  records the derivation and measured deltas.
- Settled in step 2: the twin has three undecided S5 pairs, every pair
  among its trimmed NURBS cone, trimmed NURBS cylinder and fitted
  stripe (f20, f21 and f22). The fixture holds this exact list before
  and after native read-back.
