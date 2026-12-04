# ADR-0129 — Explicit parameters place the sections of an open smooth loft

- Status: accepted (2026-12-04)
- Amends: ADR-0065 §5 and §7
- Reference trees read: none. The pinned Gym fixture notes record the
  middle Bézier pole from Open CASCADE STEP for each of the two reductions.

## Context

The three-rectangle and three-tooth-outline lofts in Gym pair their
vertices in drawing order. The middle section lands at a different
parameter in Open CASCADE than with Arris's summed control-net chords.
The independent shoelace volume integral follows that difference.
Changing the chord rule would also change the surfaces built by existing
callers, including the BenchCAD prefixes measured in ADR-0105.

## Decision

`ops::loft_with_section_parameters` builds an open smooth loft through
3 to 9 placed profiles. The caller supplies one finite parameter per
profile. The list is strictly increasing in input order and runs from
exactly 0 to exactly 1. Every matched segment of every loop uses that
list in `interpolate_skin`. Section matching, the interpolation degree
and geometry kinds, caps, rails and provenance follow ADR-0065. The
`loft` entry point retains the control-net chord default.

For n explicit parameters let A be the degree n − 1 Bernstein basis
evaluated at those parameters. Its infinity norm is 1 since each row
sums to 1 with nonnegative entries. The columns of A⁻¹ are the Bernstein
coefficients of the Lagrange cardinal polynomials. Multiplying their
linear factors in Bernstein form gives the absolute coefficients without
cancelling terms of opposite sign. The largest absolute row sum is
the amplification κ = ‖A⁻¹‖∞.

Refuse κ² · ε > 1, with ε the machine epsilon of `f64`. This reserves
half the precision of the inputs against amplification when solving for
the Bézier control points. The bound is dimensionless and independent of
profile size and model tolerance. It checks the interpolation matrix,
while the usual geometry and body checks still apply to the result.
The two reductions have κ about 3.36 and 3.35. Nine well-spaced sections
in the translated polygon test have κ about 459, and the resolvable
three-section list with a gap of 0.0001 has κ about 10,000. A gap of
10⁻¹² with three sections gives κ about 10¹². Nine sections with seven
stations spaced 0.001 apart near 0.5 give κ about 1.6 × 10¹⁵.

`LoftError::SectionParameters` carries a `LoftParameterError` with the
counts or zero-based indices and values involved. For unresolved spacing
it reports the closest pair, choosing the first on a tie. Section count
errors and segment interpolation errors retain their own variants.

## Consequences

- The parameter list is a construction input. The resulting NURBS
  surfaces encode the interpolation in their control points and knots.
- Python exposes the same refusal detail as other `OpLoftError` cases.
- A minimum-gap rule alone misses clusters whose combined amplification
  is large even if each individual gap is representable. The matrix check
  also leaves room for close pairs that interpolate accurately.
