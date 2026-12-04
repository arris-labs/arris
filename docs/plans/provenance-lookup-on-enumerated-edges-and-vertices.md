# Plan: provenance-lookup-on-enumerated-edges-and-vertices

- Started: 2026-12-04
- Milestone: Beside the cycles ([selection](../ROADMAP.md#beside-the-cycles))
- Idea: `docs/ideas/provenance-lookup-on-enumerated-edges-and-vertices.md` (absorbed)
- Evidence: [Gym regression](https://github.com/arris-labs/arris-gym/tree/a398d52f39e4163cac909d84425794fa1279d4d7/tests/fixtures/regression/arris-scale-provenance-lookup),
  [inverse face lookup finding](../BACKLOG.md#provenance-origins-misses-a-body-face-read-back-with-its-orientation)

## Goal

Python callers can use an enumerated body, shell, face, edge or vertex
in a `Provenance` lookup and get the same answer as for its equal handle
in the bulk record. This covers `modified_from` after scale and
translation, `generated_from` and `is_deleted` on a consumed edge, and
`origins` on a result face whose use is reversed. The scale report
reproduces on the 0.13.0 wheel and the local development extension, with
9 of 12 edges and 8 of 8 vertices missing on both copy operations.

## Non-goals

Keep this fix in the Python lookup methods. Kernel provenance production,
composition and audit, geometry, enumeration and `arris.build` selection
policies stay outside the implementation scope.

## Design deltas

- Extend `docs/ARCHITECTURE.md` §The model, the arena and handles and
  `docs/DATA-MODEL.md` §Provenance with the binding lookup contract.
  `crates/arris-py/src/provenance.rs` resolves a handle to its typed entity
  id after the existing model-ownership check. Python equality, hashing
  and lookup use that identity. Returned handles carry the orientation
  stored in the record. The existing `_arris.pyi` signatures for
  `generated_from(origin: _Handle | Role) -> list[_Handle]`,
  `modified_from(origin: _Handle | Role) -> list[_Handle]`,
  `is_deleted(entity: _Handle) -> bool` and
  `origins(output: _Handle) -> list[tuple[str, _Handle | Role]]` apply.
- Standard operation records key entities in the forward orientation,
  as used by `arris-topo`'s provenance audit. Read-only lookups also
  cover the reversed key representable in imported records. If both
  keys are present, visit the forward list first, then append distinct
  oriented outputs from the reversed list in recorded order. Deletion
  tests either key. Inverse lookup combines distinct recorded pairs
  in existing origin and relation order. Role lookups use the role key.
  Preserve bulk lists and their stored orientations, split order within
  each key, typed cross-model errors, native encoding and Rust signatures.
  Record this binding decision in the next ADR, following ADR-0034 §6
  and ADR-0009. The change stays inside the `arris-py` boundary.

## Steps

Complexity grades also set the tier (`.agents/tiers.md`). **[1]** routine,
with mechanical checks. **[2]** careful, within a settled design.
**[3]** unproven, with an algorithm or bound to establish.

- [x] Step 1 **[1]** — In `crates/arris-py/tests/test_provenance.py`, pin
  the Gym unit-box scale and the placed-box scale and translation through
  public Python methods. Compare every source handle with its bulk key
  and check output membership, orientation and inverse records. Add the
  blind-hole and edge-chamfer controls below. Run the desired assertions
  to capture the baseline, marking only the failing lookup comparisons
  as strict expected failures. Hold the geometry to the saved oracle
  measures and Full checker.
- [x] Step 2 **[2]** — Apply entity-based lookup to all four Python
  methods and make the regressions pass. Exercise foreign handles,
  unrecorded same-model handles, role queries and both orientations of
  one chamfer edge. Test reversed-only and mixed records through
  `Model.read_body_json` with body data prepared from a valid fixture.
  Run the focused binding suite. Land the ADR, design text, rustdoc and
  `Unreleased` fix in this commit.
- [x] Step 3 **[1]** — Replay the pinned Gym program against the candidate
  and run the full Python suite, including composition, selection and
  face-tag controls. Compare the cut's bulk and inverse results before
  and after native body import using the imported id map. Record command
  results and the candidate identity in the plan.

### Replay evidence

- Candidate binding commit `a864123c07504fdde76a36b1fc10b60fc7714c76`,
  built as `arris 0.14.0.dev0` for CPython 3.13.14.
- The focused `tools/py-test.sh tests/test_provenance.py tests/test_operations.py tests/test_build_solid.py`
  run passed all 132 tests in step 2.
- `PYTEST_WORKERS=8 tools/py-test.sh` passed 344 tests and 589 docstring
  examples. Two wheel-installation tests skipped in the editable
  environment. Strict mypy passed on all five source files.
- `target/py-venv/bin/python` ran the unmodified `program.py` extracted
  from Gym commit `a398d52f39e4163cac909d84425794fa1279d4d7` outside its
  checkout. All lookups passed.
- `ARRIS_PROPTEST_CASES=16 cargo nextest run --profile fast -p arris-io --test body -E 'test(=blind_cut_bulk_and_inverse_records_survive_body_import)'`
  passed. The native body test maps the cut's output ids and compares its
  generated, modified, deleted and inverse records. Full reports zero
  violations and zero unchecked rows on the imported body.
- The uncached Open CASCADE command below passed all three named fixtures.

## Acceptance

- `tools/py-test.sh tests/test_provenance.py tests/test_operations.py tests/test_build_solid.py`
  passes. The Gym unit box scaled by two has volume 8, area 24 and
  centroid `(1, 1, 1)`. For the placed 2 × 4 × 6 box, scale has volume
  384, area 352 and centroid `(10, -6, 4)`. Translation by `(1, 0, 0)`
  keeps volume 48 and area 88 and puts the centroid at `(6, -3, 2)`.
  Both copy records give one image for all 28 source entities, including
  all 12 edges and 8 vertices, in the same order as the corresponding
  bulk list. The edge views of the chamfer agree on generation and
  deletion. The reversed bore wall reports its generated origin and
  the modified cap reports its recorded origin. Full has zero violations
  and zero unchecked rows on the result bodies.
- Replay the established Open CASCADE corpus at its recorded tolerances
  with `ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus
  -E 'test(=transform_scale_placed_box) | test(=boolean_blind_hole) | test(=blend_box_edge_chamfer)'`.
  [Scale](../../tests/fixtures/transform/scale-placed-box/expected.json) ·
  [Blind hole](../../tests/fixtures/boolean/blind-hole/expected.json) ·
  [Chamfer](../../tests/fixtures/blend/box-edge-chamfer/expected.json)
- `tools/py-test.sh` passes. Run the pinned Gym `program.py` with the
  candidate environment's Python and require every lookup assertion to
  pass. Keep the Gym source tree read-only.

## Docs to update on completion

- `docs/ARCHITECTURE.md` §The model, the arena and handles and
  `docs/DATA-MODEL.md` §Provenance carry the lookup rule.
- `docs/BACKLOG.md` records the disposition of the reversed-face finding.
  `docs/ROADMAP.md` §Beside the cycles records the finished contract and
  replay evidence. Update `AGENTS.md` Current state at retirement.

## Open questions

None. The acceptance corpus pins the binding contract and measures.
