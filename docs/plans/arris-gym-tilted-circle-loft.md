# Plan — Tilted-circle loft bounds and measure diagnosis

- Started 2026-12-11
- Milestone [Beside the cycles](../ROADMAP.md#tilted-circle-venturi-loft)
- Idea: docs/ideas/arris-gym-tilted-circle-loft.md (absorbed). Gym deferred
  the CadQuery factory and referred the three-circle reduction to Arris.

## Goal

The pinned three-circle Venturi loft with the oracle-derived section
parameter passes Gym's six-side padded bounds limit and Full live and
after native read-back. The fixture records how much of each remaining
measure delta comes from the two stored surfaces and how much comes
from measuring them. The default loft serves as the interpolation control.

## Non-goals

- CadQuery factory admission, eight-section loft parity and Boolean changes.
- A new default loft law, a new circle representation or changes to Gym's
  scoring and agreement limits. Any demonstrated measure defect that
  requires a kernel change becomes a separate finding with its reduction.

## Design deltas

- Follow [Architecture §Operations](../ARCHITECTURE.md#operations) and
  [Data Model §NURBS](../DATA-MODEL.md#nurbs). The three input origins,
  normals and radii come from the published Gym reduction. Verify seam
  phase and winding in each drawing frame. Recompute the middle
  parameter from the oracle side's seam-plane intersection and verify
  the middle isocurve. Gym measured `t = 0.17308586586083582`; the
  oracle uses degree 12 around the ring and degree 2 along the loft.
  Arris uses rational quadratic arcs around the ring. Compare geometric
  sections and traces so equivalent transverse parameterizations can agree.
- Use `ops::loft_with_section_parameters` and Python's
  `Sketch.loft(..., section_parameters=(0.0, t, 1.0))` under ADR-0129.
  Check the stored side, caps, seam rail and cap rims individually.
  Compare `Model.bounds` and `Model.tight_bounds` on each and on
  their body union. Test face and edge eligibility independently since a
  loose boundary box can dominate a certified face.
- Extend eligibility in `crates/arris-py/src/geometry/bounds.rs` only for
  the stored geometry needed by the reduction. Reuse the clipped curve
  and trimmed NURBS certificates (ADR-0093 §§2, 4), including lifted
  pcurves, closure and interior extrema. Set finite per-entity limits from
  measured work. Preserve vertex, edge and face padding and conservative
  fallback under ADR-0130. Amend ADR-0130 with the eligibility and limit
  evidence. The public signatures and crate dependencies stay as specified.
- Reproduce Gym's default `BRepGProp` volume, first moments and area
  on the original oracle body. Compare each kernel's native measures
  against converged integration of its own stored trimmed surfaces,
  using an independent surface/flux integration over the caps and skin.
  Subdivide at knot breaks and record convergence with increased order
  or subdivision. Cross-check Open CASCADE with adaptive GProp. Compare
  the two independent integrals to quantify the geometry contribution.
  A transferred body may corroborate this comparison after checking its
  trims and geometry against the original.

## Steps

**[1]** routine with a specified design and mechanical checks.
**[2]** careful geometry or numerics within an existing design.
**[3]** unproven algorithm or bound. The grade is the execution tier.

- [x] Step 1 **[3]** — Pin the locked oracle and the two- and three-circle
  reductions. Replay the default and explicit lofts from an installed
  candidate wheel and inspect the stored geometry with `/inspect`.
  Re-derive the parameter, verify all three circles, and isolate the box
  excess by entity. Record Full, native hashes, provenance and certificate
  work. Save the failing padded-box assertion as an ignored regression
  with the oracle and the desired six sides.
  [Baseline fixture](../../tests/fixtures/regression/gym-tilted-circle-loft/README.md)
- [x] Step 2 **[3]** — Add the measured bounds eligibility and work limit.
  In the binding tests cover a non-ruled checker-valid side with an
  interior extremum, its shifted seam chart, padded boundary entities with
  unequal tolerances and a budget-exhausted fallback. Exercise cancellation
  and a short budget via public `Model.tight_bounds`. Replay the pinned
  prefix from the changed wheel, enable the passing fixture and bless its
  dump. Amend ADR-0130 and add the bounds changelog bullet.
- [x] Step 3 **[2]** — Run the same-body and cross-body integrations above.
  Publish the error budget for volume, area and each first moment in
  the fixture evidence, with the derived centroid and integration error
  estimates. If estimates overlap a residual, report the unresolved
  interval and the limiting measurement. Preserve the frozen Gym verdict.
- [x] Step 4 **[2]** — Run final acceptance from one wheel. Record the
  hashes, per-entity boxes and work, worker margins, measure attribution
  and continuity comparisons in the fixture README.

## Acceptance

- Extract the `venturi_tube_002867_s20260505` record from
  `tests/fixtures/benchcad-vision2code/matched/gpt-6-luna/predictions.jsonl`
  at Gym `bdf739e772642c2f61211516a9930103efc15127`. Save the decoded
  `program` as UTF-8 bytes with its original final newline state.
  Use the [reduction and locked worker][gym] from Gym
  `dd7df8d1463d7de1773d2d70abee8090736f9c51` (CadQuery 2.3.0 /
  OCP 7.9.3.0). Save the worker's normalized STEP from `DATA;` onward.
  Check these and the following continuity inputs with `sha256sum --check --strict`.

  | Input | SHA-256 |
  | --- | --- |
  | `predictions.jsonl` | `f4043b3ffe0d866090a167fe02cfc20d1b7e6ca98da6e1adeaf1a88e065efe44` |
  | `frozen-prediction.py` | `aec818f15f5bb2bd4a2bbc62678b85d497bb1c80d1bc44c9c525ac1724f98add` |
  | `oracle-step-data` | `2cf21e9854d05f5798b35b6b6fc7083a558691f72737f1224783513c76528613` |
  | `benchcad-slice.txt` | `05ef942843acdc1a147d6266d0ebaad05089fc4cd94f53da007268bed9745c5c` |
  | `benchcad-oracle.jsonl.gz` | `dbe87e0dc897e0d2eaf505a34a26f5503a4f2b1c24a4d5abefff78fc58961a8d` |
  | `benchcad-baseline-fidelity.json.gz` | `1ecd08b9e7134af41ee5ec0e62b4dbfa22c81867f494f372810de3ccdefc6620` |
  | `cadrecode-oracle.jsonl.gz` | `023832778e951a7901c1ba1c75d6f11ad0bf83b94266156bec4cbca6b3989bd3` |

- Run `ARRIS_ORACLE_CACHE=off cargo test -p arris --test corpus loft_`
  and `cargo test -p arris --test corpus_lint`. Exercise the Python
  regression and controls through `tools/py-test.sh tests/test_queries.py`.
  In fresh 5 s Gym workers run the two-circle control and the default and
  explicit three-circle prefixes. Keep the two three-circle native hashes
  from the published baseline. Require one solid, one shell, genus 0
  and complete Full live and on native read-back. Assert enclosure and
  tolerance padding for the side, both caps, the seam and both rims
  against certified per-entity references, then check the body union.
  For the explicit loft all six padded sides must agree within `1e-6`
  of the frozen `BRepBndLib.AddOptimal` box. Record bounds query work
  and runtime for the fixture and the existing ruled and loft controls.
- Compare to frozen Gym figures from default `BRepGProp`: volume
  `0.005282361577924689`, area `0.1632128206476805`, centroid Y
  `−0.08256584871992348`. Report larger-magnitude relative volume and
  area and centroid distance over the oracle box diagonal. Gym's
  `1e-9` limits are reporting thresholds here: the published explicit
  baseline is `2.37e-7`, `2.71e-9` and `9.92e-6` respectively.
  Publish the converged comparison alongside those values. Replay the
  frozen prediction in Gym as the deferred `unsupported_api` control.
- Run the pinned [consumer replays][continuity] with the same wheel.
  Match all 42 BenchCAD verdicts, native hashes and Full reports and
  all 968 CAD-Recode verdicts, including 940 builds, by stem and source
  hash against the [same-domain retirement baseline][baseline].

## Docs to update on completion

- ADR-0130 and Architecture §Operations with the certified bounds route.
  Roadmap, Backlog and AGENTS.md with the fixture and any measured deferral.

## Open questions

- Settled, steps 1–2. The closed biquadratic side alone needs refinement.
  Allow 96 steps for its 73-step explicit and 71-step default certificates.
  A shifted chart can leave the closed knot interval, so a failed certificate
  then falls back to the full support and padded boundary (ADR-0130).
- Settled, step 3. Default GProp on the original oracle solid supplies
  most of the explicit loft's volume and X/Y moment gaps. The converged
  geometry retains the area gap and a smaller volume gap. The Z moment
  difference lies within the integration allowance.
  [Measure error budget](../../tests/fixtures/regression/gym-tilted-circle-loft/README.md#measure-error-budget)

[gym]: https://github.com/arris-labs/arris-gym/blob/dd7df8d1463d7de1773d2d70abee8090736f9c51/docs/reports/arris-0.14.0.md#three-section-luna-prefix
[continuity]: ../../tests/fixtures/blend/split-side-chamfer-full/README.md#consumer-replay
[baseline]: ../../tests/fixtures/boolean/gym-split-cylinder/README.md#consumer-continuity
