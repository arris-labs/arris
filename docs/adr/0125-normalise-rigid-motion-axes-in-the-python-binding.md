# ADR-0125 — Normalise rigid-motion axes in the Python binding

- Status: accepted (2026-12-04)
- Follows [ADR-0034](0034-the-python-binding.md) and
  [ADR-0030](0030-cancellation.md)

## Context

A rotation axis specifies a direction. Its magnitude has no effect on
the motion. When Python callers supply an extreme magnitude, squaring
the components can produce an infinite, subnormal or zero squared
length. Normalising with that length can lose the rotation, distort
the copy or reject a valid direction.

## Decision

`Model.transform` checks that all axis components are finite and that
the largest absolute component is positive. For a normal squared
length it uses the usual normalisation to preserve ordinary placements
and their rounding. Otherwise it divides each component by the largest
absolute component before normalising. One of the scaled components
has magnitude one, so the scaled squared length lies in [1, 3].
Direct division also handles a subnormal divisor whose reciprocal
overflows.

`Solid.moved` uses the same binding entry point. The binding passes the
rotation and translation to `ops::transform` as an `Isometry` and uses
the existing controls and input errors.

## Evidence

The [unit-axis fixture](../../tests/fixtures/transform/rigid-motion-axis-norm-overflow/fixture.json)
agrees with Open CASCADE and the closed forms for a box rotated 90°
about world Z. The Python cases replay that placement at magnitudes
whose squares overflow, become subnormal or round to zero, including
the finite representable limits. They check one-to-one Modified
provenance and Full validation with zero unchecked rows before and
after native body read-back. Signed oblique cases compare placements
with a translation against the ordinary direction.
