# Plan: box-checker-thin-face-area

- Started: 2026-12-09
- Milestone: beside C16, [Thin-box checker](../ROADMAP.md#thin-box-checker)
- Idea: docs/ideas/box-checker-thin-face-area.md (absorbed)

## Goal

The public box constructor builds Gym's origin-anchored box at the first
binary64 width admitted by the locked CadQuery oracle. Its six planar
faces retain their signed areas and the box passes Full, live and after
native body read-back. Its topology, measures, tight bounds and box-role
provenance agree with the pinned fixture and analytic box.

## Non-goals

General sliver repair, curved or gapped loop clearance, STEP transfer at
the dimension limit, and expanding the Boolean operand band. Same-domain
cleanup and the tilted-circle loft stay in their own ideas.

## Design deltas

- In `arris-check` L4, the polygon rule compares `2|area|/perimeter` to the
  chart clearance. For a rectangle of sides `h` and `l` it compares
  `h*l/(h+l)`, which is less than `h`. The 0.14.0 candidate gives four
  L4 rows at `h = nextafter(1e-7, +inf)` and the native body reader
  refuses it. At or below `1e-7`, Full also reports S5 on the two
  opposite broad faces. At `2e-7`, Full passes.
- Qualify the exact planar rectangle in the written chart: four
  bounded straight pcurves whose oriented endpoints join exactly
  and traverse four distinct corners of an axis-aligned rectangle in
  order. Compare its shorter side directly with the existing chart
  clearance. Use its winding to retain the signed area and require a
  finite, nonzero area. Inconclusive cases use the sampled polygon
  rule. Test that a tolerance-closed gap cannot qualify by checking
  the original bounded pcurves before polygon closure. Keep the
  ordinary nesting checks for both windings.
- Use the same clearance decision in L4 and `loop_clears_l4`. Its
  production caller checks a cylindrical seam strip under ADR-0112.
  That path continues to require mean width above clearance. Test it
  via the public cut. Record the scope and threshold in an ADR and
  update the Architecture §The checker and Data Model §Invariants
  (L4). Public types, signatures, crate dependencies, model precision
  defaults and native format carry forward.

## Steps

Complexity grades also set the tier (`.agents/tiers.md`). **[1]**
routine, the design and checks are mechanical. **[2]** careful, a
geometric or numeric case within the design. **[3]** unproven, an
algorithm whose robustness or bound must be established.

- [x] Step 1 **[1]** — Save the red regression in
  `tests/fixtures/regression/box-checker-thin-face-area/` with the
  locked oracle and closed forms. Run the pinned Gym fixture on a
  baseline wheel and record the precise live check, native read-back
  result and failing planar widths. Pin the expected boundary in the
  ignored corpus test.
- [x] Step 2 **[2]** — Prove the rectangle decision with the pinned box
  and the focused controls below. Apply it in L4 and its shared loop
  query, bless the passing fixture under `primitive/`, and run the
  public Rust and Gym probes, including native read-back. Write the ADR,
  the design changes and the `Unreleased` changelog in this commit.
- [x] Step 3 **[1]** — Replay the pinned 42 BenchCAD and 968 CAD-Recode
  cases with the same candidate wheel. Record the wheel and input
  digests, verdict totals and comparisons in the fixture README.

## Acceptance

- Run `ARRIS_ORACLE_CACHE=off cargo test -p arris --test corpus box_checker_thin_face_area`.
  Require zero violations and zero unchecked rows live and after native
  read-back. Check one solid and shell, six faces and loops, twelve
  edges, eight vertices, Euler residual zero and all box-role provenance.
  At `h = nextafter(1e-7, +inf)`, check volume `12*h`, area `24+14*h`
  and centroid `(h/2, 1.5, 2)`. Assert the two faces for each normal
  axis have areas `12`, `4*h` and `3*h` respectively through the
  public face surface-properties query. Use relative error `1e-10`
  per positive measure and centroid coordinate. The stored oracle and
  the baseline native measurements already meet this limit. Compare
  all six faces' tight extrema and the body's union to the stored
  min/max coordinates, checking the thin extent with the same relative
  limit. The locked oracle uses Open CASCADE BRepGProp on the CadQuery
  solid for measures. The analytic values and stored Gym record are
  the references for native geometry and Gym scoring respectively.
- Run `cargo test -p arris-check --test fast l4_` and
  `cargo test -p arris --test corpus boolean_benchcad_i_beam_fillet_seam`.
  Bracket the chart clearance with the exact threshold and its
  adjacent floats. Test both loop windings, rotated coedge order,
  exchanged chart axes, and a translated chart whose stored width
  still clears the boundary. Include a collapsed loop, a crossed
  quadrilateral and a tolerance-closed junction. Keep the L4 verdicts
  for the wrong-winding and hole controls. Keep the admitted
  cylindrical seam strip and the typed narrow-chart refusal with
  rollback under ADR-0112.
- Run the pinned Gym test below with the candidate wheel installed in
  an isolated checkout's locked environment (`uv sync --locked` before
  installation, then `uv run --no-sync`). The strict xfail is bypassed
  during replay so pytest must report a pass across all five attempts.

  ```sh
  uv run --no-sync pytest --runxfail tests/test_regression.py -k arris-box-oracle-minimum
  ```

- Follow the [split-side continuity recipes](../../tests/fixtures/blend/split-side-chamfer-full/README.md#consumer-replay)
  for versions, limits and scoring. Match BenchCAD by stem and source
  hash to the 42 native digests and Full read-back reports, with 33
  agreements and nine unclassified outcomes. Match CAD-Recode by stem
  and source hash to 940 builds (918 agreements and 22 unclassified),
  28 typed refusals and zero checker failures, internal errors or
  timeouts. All 968 frozen oracle rows must replay.
- Verify the extracted inputs with `sha256sum --check --strict`. The
  Gym regression is at `5fb13d145d4638c548a1451ba285faf1da2336a9`.
  Extract the BenchCAD slice from Arris `af8a24ec` and its two archives
  from Gym `1d577e97620336a122099bce4d01f66d7b4abe82`. Extract the
  CAD-Recode oracle from Gym `90051d8c7f3f08ebb36f6a6a1c92ac60a042d84e`.
  The continuity recipes name the paths and runner pins.

  | Extracted input | SHA-256 |
  | --- | --- |
  | `program.py` | `865e143d3075d51f4c153a5c7cb7ba8fe8b5db862d125e939b3784f505c0b26b` |
  | `expected.json` | `0866d176c70e36751c6179d0c51722e60e153b3a0d5184d4d93f6a3192abebfe` |
  | `oracle.py` | `8fa38b7cb21cf3c8f3db840191bd809da1e57cf3fe90322d383e722bb08ec876` |
  | `oracle.json` | `f93afb3d1c90c85be8ce85719a643ebd0448392c64a0607cd88e986c5830893a` |
  | `benchcad-slice.txt` | `05ef942843acdc1a147d6266d0ebaad05089fc4cd94f53da007268bed9745c5c` |
  | `benchcad-oracle.jsonl.gz` | `dbe87e0dc897e0d2eaf505a34a26f5503a4f2b1c24a4d5abefff78fc58961a8d` |
  | `benchcad-baseline-fidelity.json.gz` | `1ecd08b9e7134af41ee5ec0e62b4dbfa22c81867f494f372810de3ccdefc6620` |
  | `cadrecode-oracle.jsonl.gz` | `023832778e951a7901c1ba1c75d6f11ad0bf83b94266156bec4cbca6b3989bd3` |

## Docs to update on completion

- `docs/ARCHITECTURE.md` §The checker, `docs/DATA-MODEL.md` §Invariants
  (L4), `GLOSSARY.md` (chart clearance) and the ADR from Step 2.
- `docs/ROADMAP.md` §Thin-box checker and `AGENTS.md` Current state with
  the verified fixture, checker coverage and consumer replay.
- `CHANGELOG.md` under Unreleased with the consumer-visible fix from Step 2.

## Open questions

- Settled in Step 2. At the Gym pin, the scorer requires `shells` and
  `genus` and the frozen fixture omits both. The
  [isolated replay patch](../../tests/fixtures/primitive/box-checker-thin-face-area/gym-expected-measures.patch)
  supplies one shell and genus zero in memory from the analytic box.
  The original files and all scorer assertions are retained. The
  pinned pytest command passes all five attempts with the patch.
