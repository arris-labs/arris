# ADR-0107 — A torus support orders a section at a cylinder ruling

- Status: accepted (2026-11-29)
- Amends: ADR-0004, ordering the rays at a face arrangement node
- Follows: ADR-0104, ordering a fitted section from its supports

## Context

A transverse cylindrical drill cuts the filleted end of a collar. In
the drill's written chart, each fillet section ends on a seam ruling
at a shared pave. The fitted pcurve meets the pave within the face
tolerances. Its endpoint derivative can point outside the written loop
by more than the angular tolerance. The clockwise walk then selects
an incoming stub and reports a subdivision fault.

## Decision

Read the analytic supports at a node where one fitted section and the
incoming and outgoing pieces of one straight boundary edge meet. The
boundary pieces use the same constant-`u` pcurve on the cylinder.
The cylinder axis and its radial direction at the ruling are both
perpendicular to the torus axis to rounding. The ruling lies in one
of the planes at signed height `±r` from the torus centre, where `r`
is the minor radius. Test this height to coordinate rounding using
frame differences, as in ADR-0102 and ADR-0104.

The ruling must cross the torus's extremal circle in two distinct
points. For major radius `R` and lateral offset `d` from the torus
axis, require `R − |d|` to clear rounding. The half-chord
`h = sqrt((R − |d|)(R + |d|))` must exceed the larger incident
face tolerance. The written pave must be within that same tolerance
of one of the roots along the ruling.

At the root the torus height has zero first derivative and a radial
second derivative of `−sign(height)/r`. With `v` along the cylinder
axis, the radial derivative is `±h/R`. The cylinder's height derivative
in `u` is `n · S_u` for torus axis `n`. The section therefore has
`du/dv = 0` and `d²u/dv² = −sign(height)(h/R)²/(r n · S_u)`.
Check that the bend points into the trim. Use the fitted pcurve's
axial traversal sense to give the section ray its signed chart
curvature and use that same direction for the reverse half-edge's
incoming view of the ray.

The existing angle and curvature order and subdivision checks walk
the region. The rule takes constant work per candidate node within
the metered face split pass. Cases outside its preconditions use the
ordinary direction calculation.

## Consequences

The fit still supplies the positions and ranges of the section edges
and pcurves. Existing paves, tolerance and provenance rules apply.
The two flanks of the cut join the cap at its trimmed rims and leave
the opposite end and cylindrical walls shared with the stock.

The [collar reductions](../../tests/fixtures/regression/benchcad-shaft-collars.md)
record the angular error and the Open CASCADE evidence. The two-rim
result matches the oracle at Full, survives native body read-back and
builds a second transverse cut around the same cap.

## Alternatives considered

Widening the angle tolerance would also tie resolved crossing rays.
A position fit gives no bound on the derivative at this scale.
Snapping or reshaping the fitted pcurve would also change the boundary
used by the checker and classifier.
