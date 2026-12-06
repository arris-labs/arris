# Plan — BenchCAD tangent keyway

- Started 2026-12-06
- Milestone beside the cycles, [roadmap selection](../ROADMAP.md#benchcad-tangent-keyway)
- Idea `docs/ideas/benchcad-through-cut-follow-ups.md` (remaining work from option A absorbed)

## Goal

Pin the existing successful cut of a keyway tangent to the circular top
rim of a chamfered through bore. The exact Gym reduction, its longer
control and cuts on either side of rim tangency build one genus-one shell,
agree with Open CASCADE and pass Full before and after native read-back.
The test holds the Rust cut through Python's public binding, and the
release-mode replay holds the whole consumer program through Gym.

## Non-goals

- Boolean or chamfer algorithm changes and a wider tangent-contact policy.
- The [keyway tangent to the cylindrical bore wall](../BACKLOG.md#keyway-tangent-to-the-cylindrical-bore-wall)
  at `y = 2.0`, which touches along a ruling below the chamfer.
- Gym verdict changes and release preparation.

## Design deltas

- Test `Model.cut(target, tool, *, cancel=None, budget=None)` and the existing
  Rust `ops::cut(&mut Model, Body, Body, &Control) -> Result<(Body, Provenance), OpError>`
  in `crates/arris-py/tests/test_tangency.py`. Use the 20 × 20 × 10
  centred stock, radius-2 bore, and 0.5 chamfer on the four outer top
  edges and the bore's top rim. Select the rims by the top face and
  verify the stored radius-2.5 circle in the plane `z = 5`. Use a
  through-tool spanning `x = ±0.5` and `0 ≤ y ≤ extent`. Confirm its
  far face and the actual rim select the same contact as the Gym
  solid before calling `cut`.
- At `y = 2.5`, the far plane is tangent to the top rim at `(0, 2.5, 5)`.
  At `2.49`, it crosses the top rim within the width of the tool. At
  `2.51` and `3.0`, it clears the rim. Use the existing definitions of
  section edge, pave and provenance. Relevant contracts are
  [Architecture §Operations](../ARCHITECTURE.md#operations) and
  [Data Model §Provenance](../DATA-MODEL.md#provenance), with ADR-0004's
  General Fuse stages and ADR-0115's distinction between a tangent
  point and a common block. This test plan changes no public type,
  signature or crate boundary and requires no ADR.

## Steps

Complexity grades also set the tier. **[1]** routine with mechanical
checks. **[2]** careful geometric or numerical work within the design.
**[3]** a robustness or bounding argument to establish.

- [x] Step 1 **[2]** — Pin the exact cut and the `2.49`, `2.51` and `3.0`
  controls in the public Python tangency tests. Document the operand
  geometry, oracle records and Arris counts under
  `tests/fixtures/boolean/benchcad-tangent-keyway/`. Run the test slice
  with Full, native read-back, provenance and interruption checks.
- [x] Step 2 **[1]** — Replay the complete Gym reduction and its three
  controls on a release-mode candidate wheel. Record the runner and wheel
  identities, program and native body digests, Full reports and oracle
  deltas. Replay the pinned C16 BenchCAD slice as a continuity control.

## Acceptance

- Run `tools/py-test.sh tests/test_tangency.py`. Assert Full on both
  cut operands. On each result assert one shell, genus one and zero
  violations or unchecked rows on both the built body and its native
  read-back. Record the Arris topology separately from Open CASCADE's
  face count. Hold volume and area at the Python test suite's relative
  tolerance of `1e-9` and each centroid coordinate at `1e-7` absolute.
  Hold the six padded body bounds within `1e-6` of
  `[-10, -10, -5] .. [10, 10, 5]`.
- At `z = 4.9`, probe `(0, y, 4.9)` at `y = 2.495` and `2.505`.
  Expect `In/In` for `2.49`, `Out/In` for `2.5` and `Out/Out` for
  `2.51` and `3.0`. In the exact cut, audit that the retained far
  wall has the far tool face as an origin and an untouched outer side
  face follows the existing identity convention. Call
  the exact cut with a set cancellation token and an exhausted budget
  and assert `Interrupted` and byte-identical `Model.to_native()`.
- Use Gym `abecaa23b8fc61ddcabf0a8d40d081c1c1f07e87` and the
  [pinned fixture][gym]. Verify `program.py` SHA-256
  `d17878d71cfcb4a609c1dd958b4f8a0c470553931e0d6b64ca631d08dc96112a`.
  For each control, set `.center(0.0, extent / 2)` and
  `.rect(1.0, extent)` with literal coordinates in a temporary copy.
  Retain the exact source's frozen `oracle.json`. Capture the three
  control rows with Gym's locked CadQuery 2.3.0 / Open CASCADE 7.9.3.0
  runner and reproduce the recorded volume and area below. Use the
  pinned rows for centroid and bounds.

  | Keyway extent | Oracle volume | Oracle area |
  | ---: | ---: | ---: |
  | 2.49 | `3857.8170684502156` | `1683.3086450978817` |
  | 2.50 | `3857.7170803639747` | `1683.4903881398077` |
  | 2.51 | `3857.6170803639743` | `1683.6703881398075` |
  | 3.00 | `3852.7170803639738` | `1692.4903881398077` |

  Build with `maturin build --release --locked` from `crates/arris-py`.
  Install the wheel in a locked Gym replay environment and run there:

  ```sh
  python -m pytest tests/test_regression.py -k cq-keyway-tangent-to-bore-chamfer-rim
  python tools/oracle_run.py --workers 2 --timeout 60 \
    --out "$out/oracle.jsonl" "$controls"/*.py
  ```

  Run the three sources through `Sandbox.run(..., dialect="cq", timeout=60)`.
  Run the exact source through the sandbox once more without test comments
  to verify its hash. Check the four returned native bodies with
  `Model.read_body` and `Model.check(..., "full")` and compare their
  measures and topology to the direct tests. Preserve the existing
  verdicts of the [42-row C16 BenchCAD replay][c16].

## Docs to update on completion

- Put the oracle and replay evidence with the boolean fixture. Record
  the result in the roadmap, replace its plan link with the fixture
  link and update `AGENTS.md` Current state at retirement.

## Open questions

None. The 2.5 and 3.0 programs already pass Full and agree with Open
CASCADE on the development wheel; the separate bore-wall fault has its
own replay and oracle record in Findings.

[gym]: https://github.com/arris-labs/arris-gym/tree/abecaa23b8fc61ddcabf0a8d40d081c1c1f07e87/tests/fixtures/regression/cq-keyway-tangent-to-bore-chamfer-rim
[c16]: ../../tests/fixtures/blend/benchcad-sprocket-point-contact/README.md#pinned-42-row-replay
