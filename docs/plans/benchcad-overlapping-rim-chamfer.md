# Plan — BenchCAD overlapping rim chamfer

- Started: 2026-12-05
- Milestone: beside the cycles, [roadmap selection](../ROADMAP.md#benchcad-overlapping-rim-chamfer)
- Idea: [benchcad-through-cut-follow-ups](../ideas/benchcad-through-cut-follow-ups.md) (overlapping rim chamfers absorbed from option A)

## Goal

Pin the existing refusal at chamfer construction for the Gym ring
reduction and BenchCAD `cam_000896_s20260505`. The two 1.51 chamfers on
the annulus between radii 1.635 and 3.84 consume 3.02 of its 2.205 width.
Both programs return `OpDegenerateError` before the keyway cut, with the
two selected rims and their shared face in the error. A chamfer that
leaves a band of the annulus builds a Full-valid solid.

## Non-goals

Constructing a solid from crossing bevels, extending the guard to other
geometry, changing the downstream boolean, and production code changes.
The [remaining idea](../ideas/benchcad-through-cut-follow-ups.md) holds
the four sprocket body-worker timeouts, two rounded-rim bounds cases
and the tangent keyway.

## Design deltas

- The existing meridian-band check in `crates/arris-ops/src/blend/crowd.rs`
  refuses closed coaxial rim contacts that overlap or meet within the
  model tolerance before rebuilding the body.
  [Architecture, Operations](../ARCHITECTURE.md#operations)
- Verify the existing Rust `ops::chamfer(m, body, edges, distance, control)`
  and Python `Model.chamfer(body, edges, distance, ...)` contracts.
  Test code belongs in `crates/arris-py/tests/test_tangency.py` and uses
  the existing Rust blend fixtures as controls. Public types, signatures
  and crate boundaries require no changes or ADR.
- The frozen CadQuery 2.3.0 / Open CASCADE 7.9.3.0 reports classify the
  full cam and Gym reduction as `invalid`. Preserve the reports as the
  oracle for the refusal. Use closed forms for the unchamfered and
  smaller-chamfer ring, with radii and height from the pinned reduction.

## Steps

Complexity grades also set the tier. **[1]** routine with mechanical
checks. **[2]** careful geometric or numerical work within the design.
**[3]** a robustness or bounding argument to establish.

- [x] Step 1 **[1]** — Extend the public Python overlap tests with the
  Gym ring dimensions and rectangular keyway. Verify the input, the
  fitting and touching controls, and refusal with and without the later
  cut. Rerun the pinned Gym fixture and its chamfer-only prefix. Record
  the oracle and analytic controls beside the existing blend fixtures.
- [ ] Step 2 **[1]** — Replay the full, hash-checked cam and its stock
  and chamfer prefixes on the pinned Gym runner with a release-mode
  Arris wheel. Run the ten-row cohort sharing the frozen overlap verdict.
  Record source, runner, wheel and report digests and the first failing
  operation on the cam.

## Acceptance

- Run `tools/py-test.sh tests/test_tangency.py` and
  `ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus -E 'test(blend_chamfer_two_rims_use_up_face)'`.
  The reduction stock has height 8, one shell, genus one, volume
  `303.4118768910486`, area `351.056485677228` and centroid `(0, 0, 4)`.
  At distance 1.0 the top annulus remains 0.205 wide. By Pappus,
  the pair removes volume `π d² (R + r)` at axial height `8 − d/3`,
  and reduces area by `2π (R + r) d (2 − √2)`. Require volume
  `286.2116571126445`, area `330.90517473644564` and centroid
  `(0, 0, 3.779647435897436)` at the existing test tolerances, one shell
  and genus one. Both bodies pass Full before and after native read-back
  with zero violations or unchecked rows.
- Distance 1.1025 makes the contacts meet, and 1.51 makes them overlap by
  0.815. Both requests return the existing blend-too-large reason and
  name the two rim edges and annular face in either selection order.
  Assert operand bytes are identical across a refusal. In the chain with
  the 1.55 × 0.93 keyway centred at `(0, 1.635)`, assert the chamfer
  refuses before the cut is called.
- Use Gym runner `fe5a8446823e3e9d144b012dd5b1fc7a4d59708e` with BenchCAD
  `code_gen` `5919f578ab09ec283603a082fab07c7639ab56eb`. In the Gym checkout
  run `python -m pytest tests/test_regression.py -k cq-through-keyway-after-overlapping-chamfers --runxfail`.
  Verify the reduction program SHA-256
  `bf8c15b5d89bcb29e32a312a8bdc48cbb8a361039012e64e8dec0949e4e04c93`
  and the full cam SHA-256
  `0c2db522b3e03ce595f421d471b9dfa93e7422c2770fa440463589555168b44f`.
  Through the Gym sandbox check that the cam ending after `.hole(3.27)`
  builds and passes Full after native read-back. Both sources ending at
  `.chamfer(1.51)` and both complete programs must give the same refusal
  per source, with no result body. Preserve the frozen invalid oracle
  statuses for the complete programs.
- Extract `fidelity.json.gz`, `oracle.jsonl.gz`, and `verdicts.json`
  from `tests/fixtures/c2/benchcad/` at Gym
  `1d577e97620336a122099bce4d01f66d7b4abe82`. Select the ten stems in
  the fidelity table with verdict evidence path
  `tests/fixtures/regression/cq-chamfers-overlap-on-a-face`. From the
  locked Gym checkout, run with fresh output and chunk directories:

  ```sh
  gzip -dc "$fidelity" | jq -r '.entries[] |
    select(.row.verdict.evidence.path == "tests/fixtures/regression/cq-chamfers-overlap-on-a-face") |
    .name' > "$slice"
  .venv/bin/python -E -s tools/cq_corpus.py --corpus benchcad \
    --slice "$slice" --replay-oracle-rows "$oracle" --verdicts "$verdicts" \
    --out-dir "$out" --work-dir "$chunks" --workers 4 --timeout 30
  ```

  Require ten matching source hashes and frozen `invalid` oracle
  statuses. Each row returns `arris_refusal` with `OpDegenerateError`,
  the blend-too-large reason and the two rims and face from its frozen
  refusal. Compare the reason and entity handles rather than the
  full message, which gained another trim case after the pin.

## Docs to update on completion

- `docs/ROADMAP.md` under BenchCAD overlapping rim chamfer records the
  first failing operation and cohort results with links to the fixture
  evidence. Update `AGENTS.md` Current state after retirement.
- Remove the active-plan reference from the retained idea on retirement.

## Open questions

None. The development replay already confirms the desired outcome for
the full cam and its Gym reduction.
