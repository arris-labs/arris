# Plan: rigid-motion-axis-norm-overflow

- Started: 2026-12-04
- Milestone: Rigid-motion axis normalization, beside the cycles
  ([roadmap](../ROADMAP.md#beside-the-cycles))
- Idea: docs/ideas/rigid-motion-axis-norm-overflow.md (absorbed)

## Goal

Python `Model.transform` and `arris.build.Solid.moved` accept every
finite, nonzero axis direction for the normal rigid-motion copy, including
directions whose squared lengths overflow, become subnormal or round to
zero. Positive rescalings that preserve direction give the same placement
within the model's linear tolerance, with Full-valid geometry after native
body read-back. Zero and non-finite axes still return their typed input errors.

## Non-goals

Cylinder, revolve, mirror, frame and path direction handling. Changes to
the Rust `Isometry` API, the transform remap or checker, and the separate
Python edge and vertex provenance lookup and rotated-cap bounds findings.

## Design deltas

- In `crates/arris-py/src/model/ops.rs`, validate all axis components for
  finiteness and reject signed or unsigned all-zero vectors before
  normalizing. Keep the existing normalization for a normal squared
  length to preserve ordinary placements. For other squared lengths, divide
  each component by the largest absolute component before normalizing.
  Direct division also works when the reciprocal of that component would
  overflow. A scaled component has magnitude one and the scaled squared
  length lies in [1, 3].
- `Model.transform(body, translation=…, *, axis=…, angle=…, cancel=None,
  budget=None) -> tuple[Body, Provenance]` and
  `Solid.moved(translation=…, *, axis=…, angle=…) -> Solid` keep their
  signatures. Retain the current input error kinds, validation order,
  rotation-then-translation semantics and provenance. The binding still
  passes its `Isometry` to `arris::ops::transform` through the same
  controlled operation. Keep the normalization local to this binding
  entry point. Document the magnitude contract in Architecture §Operations
  and in the two Python docstrings. The existing rigid-motion convention
  in Data Model §Conventions applies.
- Record the numeric fallback and its compatibility reason in an ADR
  alongside the fix. ADR-0013 governs the crate boundary, ADR-0034 the
  binding, ADR-0030 interruption and ADR-0015 the oracle comparison.

## Steps

Complexity grades also set the tier (`.agents/tiers.md`). **[1]**
routine, the design is specified and tests are mechanical. **[2]**
careful, a geometric or numeric case to get right within a given design.
**[3]** unproven, an algorithm whose robustness or bound must be established.

- [x] Step 1 **[1]** — Pin the three Gym axis magnitudes as strict Python
  expected failures with the desired assertions in `tests/test_operations.py`
  and a unit-axis control. Record the shared unit-axis reference in
  `tests/fixtures/regression/rigid-motion-axis-norm-overflow/` with the
  generated OCCT answer and an ignored Rust corpus row for the reference.
  Run it with `ARRIS_BLESS=1 cargo nextest run -p arris --test corpus
  --run-ignored only -E 'test(=regression_rigid_motion_axis_norm_overflow)'`
  and inspect the local dump. Commit the dump with step 2. Run the Python
  cases with `tools/py-test.sh tests/test_operations.py --runxfail -k
  transform_axis_magnitude` to prove the failures reach the public binding.
- [x] Step 2 **[2]** — Repair normalization in `Model.transform`, enable
  the Python cases and move the reference to `transform/` with its blessed
  dump. Add the signed oblique, representable-limit, input error and
  interruption controls below, plus a `Solid.moved` replay. Record the
  ADR, update the docstrings and add the Unreleased fix bullet in this commit.

## Acceptance

- Gym pin `81815832826fb1b1c13b5d20f80e305209251c98` holds
  `tests/fixtures/regression/arris-rotate-axis-norm-{overflow,subnormal,underflow}`.
  For the box from (2, 3, 4) to (4, 7, 10), +90° about Z gives volume
  48, area 88, centroid (−5, 3, 7), bounds (−7, 2, 4) to (−3, 4, 10),
  one shell, six planar faces and genus zero. The planning probe on OCCT
  8.0.1.0 agrees with the closed forms. Generate the committed reference
  with a unit direction so the oracle builds the same geometric motion.
  Use the standard analytic fixture limits and the model's linear
  tolerance for coordinate and bounds comparisons.
- `tools/py-test.sh tests/test_operations.py tests/test_build_operations.py`
  exercises all three magnitudes through the native binding. Require the
  reference placement, Full with zero unchecked rows before and after
  `write_body` / `read_body`, and one-to-one Modified provenance in the
  bulk mapping. The `Solid.moved` test exercises the public wrapper.
- Exercise a direction with signed, unequal nonzero components at large
  and small scales against the ordinary direction and a nonzero translation.
  Include a largest finite component and a smallest positive subnormal
  component. Check signed zeros, NaN and infinity in axis input, as well as
  non-finite angle and translation. Test an already-set `Cancel` and
  `budget=0` with a valid extreme axis. Assert the existing typed errors
  and unchanged `Model.to_native()` bytes on those exits.
- `ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus -E 'test(/^transform_/)'`
  checks the oracle reference and existing Rust transform cases.
  Run `tools/py-test.sh` for the binding gate including its script corpus,
  docstrings and typing checks.

## Docs to update on completion

- Architecture §Operations, the ADR and `CHANGELOG.md` in step 2.
- Roadmap §Beside the cycles and AGENTS.md Current state at retirement,
  with the replay and its outcome. Existing glossary terms cover the change.

## Open questions

None.
