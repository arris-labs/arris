# ADR-0134 — An exact conic orders a section in the cone chart

- Status: accepted (2026-12-06)
- Extends [ADR-0004](0004-booleans-by-general-fuse-over-coedges.md)

## Context

A through keyway ends at the tangent ruling of a chamfered cylindrical
bore. The cutting plane crosses the cone along a hyperbola tangent to its
lower rim at one point. Both incident section blocks have that point as
a pave. The cone pcurve's fitted tangents each point about `4.187e-8`
radians outside the rim. The clockwise arrangement walk reaches a
one-sided rim stub and returns `SplitFault::Turn`.

## Decision

The cone–plane intersector supplies a rational conic when its parabola or
hyperbola needs a spline representation. For a section block in its
owning cone chart, project the spatial conic's endpoint onto the cone.
Use that chart position and the conic's first two spatial derivatives
to compute the angular order and signed curvature of each ray. A whole
period shift leaves these derivatives unchanged. The conic's geometric
tangent and curvature also agree on both sides of an internal knot,
even when the two arcs have different parameter speeds.

The fitted pcurve still carries the trim and the chosen period image.
The existing pcurve direction applies at a singular projection or a
certified endpoint continuation. Sections with a fitted spatial curve
continue to use the written pcurve and the existing support tests.

## Consequences

In the pinned cone chart, the section satisfies
`(2 + v sin(π/4)) cos(u − 3π/2) = 2`. At the lower rim both rays
have the rim tangent, and the chart curvature is `+2√2` toward
increasing `u` and `−2√2` toward decreasing `u`. The latter ray
precedes the west rim stub and the former follows the east rim half.
The same order holds when both stored seams move by half a turn.

The [regression fixture](../../tests/fixtures/boolean/benchcad-bore-wall-keyway/README.md)
and pinned Gym program cut one genus-one shell with one retained far
tool wall and both rim vertices. The Open CASCADE recipe imprints the
ruling between those vertices and splits the far wall in two. The
measures and probes agree at the contact and for the crossing and
clearance controls. The ruling remains a contact in the pave model.

## Alternatives considered

The analytic rim tests in ADR-0104 recover the direction for a crossing
with a fitted spatial curve. Applying that method here would need a new
test for when a plane touches a conical rim within rounding. The rational
conic already supplies derivatives at every regular section endpoint,
including on either side of rim tangency.

## Classification clarification

The spline represents the conic selected by the intersector. A plane
parallel to a cone ruling within the angular tolerance takes the
parabolic branch. When the included angle is nonzero within that
tolerance, the derivatives of the returned parabola approximate the
intersection of the input surfaces.
