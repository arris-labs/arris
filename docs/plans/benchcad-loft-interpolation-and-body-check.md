# Plan: benchcad-loft-interpolation-and-body-check

- Started: 2026-12-04
- Milestone: Beside the cycles (ADR-0020, after C16)
- Idea: docs/ideas/benchcad-loft-interpolation-and-body-check.md (absorbed)
- Consumer reference: [arris-gym ADR-0026 and its fixtures][gym-adr]
- Worker continuity: [ADR-0105](../adr/0105-s5-reuses-bounds-of-spline-trim-cells.md)

## Goal

A caller can supply section parameters for an open smooth loft. With
the parameters recovered from the pinned Open CASCADE lofts, the Gym
rectangle and tooth reductions reproduce the reference geometry through
Rust and Python and pass Full before and after native read-back. Existing
calls retain the control-net chord default, including the three BenchCAD
first-loft bodies previously brought under the Gym worker deadline.

## Non-goals

- CadQuery wire rephasing or automatic inference of its parameters. The 93
  guarded three-section gear programs remain a consumer replay follow-up.
- Gear bounds tightening and changes to the checker, measurement worker,
  section matching, loft degree, or smooth-loft section limit.

## Design deltas

- **Architecture §Operations and §Errors.** Add
  `ops::loft_with_section_parameters(m: &mut Model, sections: &[Profile],
  section_parameters: &[f64], control: &Control<'_>) ->
  Result<(Body, Provenance), OpError>` in `arris-ops`, through the existing
  `arris::ops` re-export. This entry point always builds an open smooth
  loft with 3 through 9 sections. Both entry points share loft assembly.
- **Data model §Profiles.** Section parameter means the common dimensionless
  skin coordinate `v` of a placed loft section, shared by every matched
  segment of every loop. The explicit list has one finite value per section,
  strictly increasing from exactly 0 to exactly 1. Input order and cap,
  rail, and `Role::Loft` rules follow ADR-0065. There is no stored option
  in topology or the native format. Pass the validated list to the existing
  `arris-geom::interpolate_skin`; the crate dependency direction stays the same.
- **Typed errors.** Extend the exhaustive `arris_geom::LoftError` with
  `SectionParameters(LoftParameterError)`. The new fault distinguishes
  count, nonfinite value, endpoint, order and numerically unusable spacing,
  with the counts or section indices and values involved. Reuse section
  count errors and per-segment `LoftError::Smooth` for their existing roles.
  Record the exhaustive-match migration under Unreleased Breaking.
- **Fixture recipe.** Add `section_parameters: Option<Vec<Num>>` to
  `arris_debug::fixtures::Step::Loft`. Omission retains chord parameters
  and existing JSON recipes. The `drawn_polygon` oracle accepts an explicit
  list for three polygons.
- **Python binding and modelling layer.** Add keyword-only
  `section_parameters: Sequence[float] | None = None` to `Model.loft`
  and `Sketch.loft`. Explicit parameters with ruled or closed mode
  raise `ValueError`; bad lists on open smooth lofts raise
  `OpLoftError` with the kernel detail. Existing arguments, return values
  and `Model.loft` controls keep their signatures and behavior.
- **Reference.** For middle Bézier pole height `h`, recover `t` from
  `2 = 2h·t·(1−t) + 6t²`. Use the recorded heights in the [Gym fixture
  notes][gym-notes], giving about 0.355915061024906 and 0.358771114796746.
  Independent shoelace integration gives volumes 56.7126142675 and
  137.2058237113. Chord defaults give 56.6497601440 and 137.1106266943.
  Quadratic rail extrema agree with the recorded bounds within about
  1.0e-7 per coordinate, consistent with the oracle's padding.

## Steps

**[1]** routine, with mechanical checks. **[2]** careful, with a geometric
or numeric case within a given design. **[3]** unproven, with an algorithm
whose robustness or bound must be established. Grades give execution tiers.

- [x] Step 1 **[3]** — Prove the explicit skin on the two reduced polygon
  fixtures via the new Rust entry point. Check intermediate isolines,
  independent volumes, and Full. Compare the chord defaults. Exercise
  clustered parameters, a well-spaced nine-section translated polygon
  with volume equal to section area times normal travel, input refusals,
  and cancelled or exhausted control with model rollback. Cover the new
  fault in the binding error mapping and document its detail in the stub
  in this commit. Record the parameter contract and numeric decision in
  an ADR amending ADR-0065.
- [x] Step 2 **[2]** — Register both reductions as loft corpus fixtures.
  Add an optional field on the dev-only fixture recipe, with omission
  reading as the chord default. Extend the independent Open CASCADE
  `drawn_polygon` recipe to sew the caps and Bézier sides through the
  three rings at their prescribed parameters. Compare the pinned Gym
  measures and workspace oracle through Full, native and STEP replay.
- [x] Step 3 **[1]** — Wire Model and Sketch, their docs and the Python stub.
  Test the two reductions through the public Python entry points, the
  omitted and explicit `None` defaults, typed refusal details, and
  cancellation or budget exhaustion at Model with rollback.
- [ ] Step 4 **[1]** — Replay the two reduced programs with the explicit
  keyword in a release wheel and the three original BenchCAD prefixes
  with the same wheel. Record the Gym comparisons, Full reports,
  provenance and fresh-worker deadline results beside the baseline.

## Acceptance

- `cargo test -p arris-ops --test loft --test loft_prop` exercises the
  Rust boundary, rejection and rollback cases, repeated construction
  and the existing ruled, mixed-weight and closed loft controls.
- `ARRIS_ORACLE_CACHE=off cargo test --release -p arris --test corpus loft_`
  runs the loft fixtures and tight-bounds controls. The new polygon
  fixtures agree with the pinned volumes above and Open CASCADE area,
  centroid and topology. Require zero Full violations or unchecked rows
  before and after native read-back. Inspect the new bodies using `/inspect`.
- `tools/py-test.sh` exercises both Python entry points, script controls,
  docstrings and the stub. Compare the two adapted Gym sources through
  `benchcad_loft_probe.py` against their pinned `expected.json` measures
  using Gym `figures_agree` (1e-9 relative volume and area, 1e-9 centroid
  distance per diagonal, 1e-6 absolute bounds). Both have one solid,
  one shell, genus 0, and a clean Full report after native read-back.
- In the same installed wheel and Gym environment, run
  `python tests/fixtures/benchcad_loft_probe.py --repeat 5 tests/fixtures/loft/benchcad-*-gear-*`
  and the per-fixture `--stages` replay in the [baseline instructions][gears].
  Require 15 successful workers within 30 s at the original 512 MiB limit,
  clean Full reports, and the baseline drawing-order measures, face kinds
  and provenance fingerprints. Retire on the full gate.

## Docs to update on completion

- `docs/ARCHITECTURE.md` §Operations and §Errors, and
  `docs/DATA-MODEL.md` §Profiles, for parameters and typed refusals.
- `docs/adr/README.md`, `GLOSSARY.md` (Loft section parameter),
  `CHANGELOG.md` in the consumer-visible steps.
- `docs/ROADMAP.md` §Beside the cycles for results and removal of the
  active plan link, `docs/BACKLOG.md` for remaining correspondence,
  bounds and guard work, and `AGENTS.md` current state.

## Open questions

- *Settled.* For explicit parameters, refuse Bernstein collocation when
  the squared infinity-norm condition number times machine epsilon
  exceeds one (ADR-0129). The existing chord path skips the check.
  Step 2 raises any measured miss at the existing oracle limits before
  changing an acceptance threshold.

[gym-adr]: https://github.com/arris-labs/arris-gym/blob/ba2c8496c328b3d7ca205958bc486b1a50a43346/docs/adr/0026-a-cq-loft-pairs-world-placed-sections-before-smoothing.md
[gym-notes]: https://github.com/arris-labs/arris-gym/blob/ba2c8496c328b3d7ca205958bc486b1a50a43346/tests/fixtures/lofts/README.md#three-section-regressions
[gears]: ../../tests/fixtures/loft/benchcad-gear-loft-validation.md#replay
