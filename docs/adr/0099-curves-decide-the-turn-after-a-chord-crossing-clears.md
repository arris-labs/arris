# ADR-0099 — Curves decide the turn after a chord crossing clears

- Status: accepted (2026-11-27)
- Amends: [ADR-0097](0097-a-line-inside-a-disc-clears-the-arc-chord.md)

## Context

A loop can be simple along its curves and cross itself along its
minimum polygon. The polygon's lobes can reverse its signed area or
wind around a point outside the sketch. The narrow prism and circular
hole fixtures reproduce both errors.
[Narrow prism](../../tests/fixtures/sweep/notched-arc-orientation/fixture.json),
[circular hole](../../tests/fixtures/sweep/notched-arc-hole/fixture.json)

## Decision

Keep the minimum polygons as the initial width check and as the
source of intersection candidates. When a loop clears a candidate,
compute its signed area from the curves. Twice the area is the
shoelace sum of the evaluated chord ends and their joins, plus the
signed conic segment terms. For a circle or ellipse with axis radii
`a` and `b`, a segment adds `det(X,Y) · a · b · (Δt − sin Δt)`.
The parameter interval's length is `Δt` and the conic frame's axes
`X` and `Y` give its orientation. Divide the absolute doubled area
by a perimeter upper bound from the maximum speed of each curve
and the joining gaps. Require the resulting width bound to exceed the
linear tolerance and a coordinate-scale rounding allowance. An
inconclusive width reports `ZeroArea`.

Check containment involving that loop with a polygon for each
boundary. A curve and its polygon can be joined pointwise within
the chord deviation, the largest gap at an evaluated join and a
rounding allowance. If the distance between polygons exceeds
the sum of these bounds and the linear tolerance, both boundaries
can move to their curves without ever meeting. The winding about a
point on the other boundary stays constant through that motion.
Refine until the test succeeds or the requested chord reaches the
linear tolerance, using the deviation the sampler actually achieved.
An inconclusive separation retains a cleared candidate's
`SelfIntersecting` refusal with its written segment indices.

## Consequences

A narrow circular section can extrude with the correct cap
orientation. A circular hole in a minimum polygon's spurious lobe
is reported outside when the curves are certified separate. The
same check accepts a valid hole in the material past the minimum
chords. Loop pairs without a cleared candidate keep the existing
containment test.
