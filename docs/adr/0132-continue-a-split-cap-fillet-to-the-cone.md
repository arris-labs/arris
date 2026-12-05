# ADR-0132 — Continue a split cap fillet to the cone

- Status: accepted (2026-12-05)
- Extends [ADR-0007](0007-blends-as-rolling-ball-stripes-on-analytic-pairs.md) and [ADR-0037](0037-a-blend-end-is-traced-and-fitted-the-surface-exact.md)

## Context

A straight wing root is tangent to the circular cap rim of a tapered hub.
The tangency divides the selected line into two edges. Each has the same
inclined support and its own cap sliver. Both slivers lie in the cap plane.
The two stripes have one rolling-ball cylinder, with no change of tangent
plane at the split. Their usual end construction has no third edge there.

## Decision

Use one convex cylindrical face when the two selected straight edges
meet end to end on a common cylinder, share a plane, and each has a
triangular cap sliver whose rim arc meets the same cap partition at the
split. Each wing wall is perpendicular to the cylinder axis. Away from the
wing, each sliver meets a cone–wall edge, a circular cone rim and a cap
partition edge. Match these incidences before considering the trim.

Read the section from the cap contact toward the inclined contact.
In the plane normal to the stripe axis, write the radial and axial
coordinates of the cylinder as `x = x_c + r sin θ` and
`h = r(1 − cos θ)`. The cone's section at height `h` has radius
`R − k h`. Its intersection with the stripe's ruling is
`y = ±sqrt((R − k h)² − x²)`, with the signed ordinate measured from
the cone axis. Require positive `x_c` and cone radius over the band,
nonnegative taper toward the inclined contact, and a band strictly
between zero and a quarter turn. The radicand then decreases through
each squared wall ordinate. Require an interior crossing with a
positive radicand and a positive retained range on both trims. The
cylinder meets the cone between the cap and that crossing, and the
wall beyond it.

Bracket and bisect the wall crossing inside the contact band. Charge
the operation's meter at each refinement. Fit the cone branch at the
cylinder angle with the section fit's degree and tolerance fraction.
Fit its pcurves in the retained charts and use exact circles on the
walls. Check the contacts and the two end pieces against their face
domains, and require every cut to land within the operand edge's
tolerance and retained range. A failed bound returns a typed blend
refusal naming the selected edges or the failed incidence.

Remove the two slivers and their boundary arcs at the split. Shorten
the cone rim, the two cone–wall and inclined–wall edges and the cap
partition edges where they meet the new trims. Preserve the cap's
separate face pieces. Its contact with the cylinder has one edge on
each piece. A rim shared by two such joins keeps its intervening range.
Build this through the same rewrite as the other selected fillets.
Record the cylinder and its generated boundary entities against both
selected edges. The rewrite records the modified trims and deleted
slivers, edges and vertices.

The concave root at the opposite cap can have a smooth cap partition
collinear with the wing wall's rim. At a four-edge vertex the partition
connects coplanar supports, the rim lies on the same line in the opposite
direction and the perpendicular wall meets the inclined face convexly.
The ordinary wall arc ends on the shortened partition and the inclined
edge. Keep the piece of the partition between the arc and the old vertex
as the boundary between the extended wall and the neighboring cap face.
Both pieces are modified from the partition edge. This reuses the tail
construction of [ADR-0082](0082-a-concave-blend-ends-on-a-fan-of-flush-pieces-in-their-plane.md).

An unsplit concave root can also have its cap contact cross a circular
partition between two coplanar faces. Require an original straight edge
outside the circle and a cap loop bounded by that edge, the two transverse
wall edges and one circular rim arc or two arcs of the same circle. Each
wall must retain a positive trim range. Require two transverse crossings
strictly between the wall trims and strictly inside the rim arcs. Two
crossed arcs must be consecutive on the same neighboring face and their
shared vertex must have no other edges.

Keep the exact cylinder and its ordinary wall end sections. The two outer
contact segments stay on the original cap, each closing a face with its
shortened wall edge and retained rim arc. The middle segment must lie on
the neighboring cap and clear its other boundaries. It replaces the rim
between the crossings on that cap. The rewrite records both cap pieces
and retained rim arcs as `Modified` and the contact pieces and crossing
vertices as `Generated` from the selected root.

## Evidence

The pinned Open CASCADE section agrees with both measured branches
within the original edge tolerance. See the [fixture record](../../tests/fixtures/blend/benchcad-wing-fillet-corner/README.md)
for the reference bounds and residuals.
The one-arc and seam-split upper contacts agree with the Open CASCADE
measures and probes on the [wing reductions](../../tests/fixtures/blend/benchcad-wing-fillet-corner/README.md#upper-contacts-crossing-the-cap-partition).
