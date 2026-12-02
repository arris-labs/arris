# ADR-0120 — Solve straight blend contacts with their common normal

- Status: accepted (2026-12-02)
- Extends [ADR-0044](0044-a-miter-of-unequal-dihedrals-is-two-pieces.md)
- Measurement follows [ADR-0015](0015-a-fixture-may-declare-the-oracle-wrong.md)

## Context

Two equal-distance chamfers on nearly collinear cap edges of a right
prism have a unique shared-face contact crossing. The sprocket reduction
puts it inside both edge runs. The normal-equation denominator
`1 − (d₁ · d₂)²` and its numerators lose precision there. The recovered
points disagree by `1.086e-5` at an incident tolerance of `1e-7`.
The miter reports a crossing fault before it can build the trim.

## Decision

For `o₁ + t₁ d₁` and `o₂ + t₂ d₂` set `n = d₁ × d₂` and
`w = o₂ − o₁`. Crossing the difference equation with each direction
and projecting along `n` gives the closest-point parameters
`t₁ = ((w × d₂) · n) / (n · n)` and
`t₂ = ((w × d₁) · n) / (n · n)`. Apply the existing angular test
to `|n|` before dividing. Callers test the solved points against their
incident linear tolerance and use the existing bounded trim checks.

## Consequences

The blend miter, three-stripe corner and stripe end's contact-to-spine
crossing share the solve. The reduction's solved points agree within `4e-11`
in the original cap chart. At the same precision the chamfer keeps
the cap contacts, the ordinary equal-dihedral miter and its provenance.
The collinear control takes the tangent junction, and a chamfer that
outruns the reduced prism returns `BlendTooLarge`.
The edge-dihedral rule of [ADR-0045](0045-a-blended-edges-own-dihedral-is-read-at-the-edges-tolerance.md)
and the public interfaces continue to apply.
[Reduction, oracle and closed forms](../../tests/fixtures/blend/benchcad-sprocket-point-contact/README.md)

## Alternatives considered

- More tolerance would accept separated points and pass the overrun to the
  trim. The common-normal calculation resolves this crossing at the incident
  tolerance.
- A separate cap-chart solve would cover the planar reduction. The
  common-normal calculation also supplies both points for the 3D stripe
  end and skew-line distance tests.
