# ADR-0111 — A transverse cylinder orders a section at a ruling

- Status: accepted (2026-11-30)
- Extends: ADR-0107, ordering a fitted section at a cylinder ruling

## Context

The drill at a beam's end crosses the rounded edge below it. The drill's
seam is tangent to the cylindrical fillet at the fillet's end line. The
section and the ruling share a pave. The endpoint derivative of the fitted
pcurve puts the section ray outside the drill's written loop. The clockwise
walk selects an incoming stub and reports `SplitFault::Turn`.

## Decision

Use ADR-0107's arrangement guard when one fitted section meets the two
pieces of the same straight edge on a written cylinder ruling. The
receiving cylinder and the opposite cylinder have perpendicular axes
to rounding. Let `P` project perpendicular to the opposite axis. The
unit common normal of the ruling and the opposite axis gives their
signed distance. Its magnitude must agree with the opposite cylinder's
radius to coordinate rounding, using the frame difference and the
projected rounding of the two origins. The signed distance must be
resolved. The written pave must be within the larger incident face
tolerance along the ruling of its closest point to the opposite axis.

For the receiving chart `S(u, v)` and opposite axis origin `o`, let
`q = P(S − o)`. The section satisfies `q · q = r²`, where `r` is the
opposite cylinder's radius. The closest point on the ruling satisfies
`q · P(S_v) = 0`. With `q · S_u` resolved, implicit differentiation gives
`du/dv = 0` and `d²u/dv² = −‖P(S_v)‖²/(q · S_u)`. Use this bend when
it points into the trim. The fitted pcurve supplies the axial traversal
sense. The outgoing ray and its twin's incoming view use the same
direction in the existing angle and curvature order.

The test takes constant work at each candidate node in the metered
face split. The fitted curve and pcurves supply the section's positions
and ranges under the existing pave, tolerance and provenance rules.

## Evidence

The written pave lies at the closest point to the fillet axis. In the
drill chart, `d²u/dv² = −1/(rR)` for drill radius `R`.
[I-beam traces](../../tests/fixtures/regression/benchcad-i-beams.md).

The one-edge reduction holds the cut to Full validation and Open CASCADE's
topology, measures and probe classes. Both fillet section edges have
origins on the two cylinder faces. Public `cut` gives deterministic
native bytes and provenance and rolls back after each interruption at
piece selection.
[Reduction recipe](../../tests/fixtures/boolean/benchcad-i-beam-fillet-seam/fixture.json).

## Alternatives considered

Using the face tolerance to decide tangency would also treat nearby
crossings or misses as tangent. Widening the angular tolerance would
order resolved crossings as ties. The support test supplies derivatives
while preserving the measured positions of the fitted section.
