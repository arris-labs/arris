# ADR-0124 — A tangent ruling can end on an ordinary rim

- Status: accepted (2026-12-03)
- Extends [ADR-0004](0004-booleans-by-general-fuse-over-coedges.md)
  and uses the rounding certificate of
  [ADR-0101](0101-a-bounded-tangent-ruling-can-separate-cut-lumps.md)

## Context

A crossbar end cap is tangent to an upright cylindrical wall along a
ruling. The cylinders overlap and the wall crossing sections reach the
crossbar's circular rim at one end of the ruling. At the other end the
ruling meets the upright's circular rim inside the crossbar cap. The
arrangement retains the cap whole. Its interior sample can classify
`On` the upright rim, where an edge has one use on the cylindrical wall.
The seam and vertex cases cannot decide an ordinary rim witness.

## Decision

In a binary fuse, at a circular cap piece with only the pieces of its
original rim as boundary, use a bounded touch line of the cap and the
other operand's outward circular cylinder. Certify the plane's distance
at the cylinder radius and its parallelism to the cylinder axis to
coordinate rounding as in ADR-0101, with the axis on the cap's
material side. Require the classifier's rim edge to be a concentric
circle on that cylinder with one use on its wall.

The rim's tangent hit interior to the cap must match an end of the
bounded ruling to coordinate rounding. The other end must match an
existing section vertex through a hit on the cap's rim against the
wall. A section that crosses both cylinder walls must already end at
that vertex.
Charge the contact and incidence scans to the operation's work budget.

The entire cap lies in the tangent plane, exterior to the cylinder
beside the ruling. The classifier can read that rim inside its band
even when the sample is farther from the tangent point along the plane.
The rim verdict identifies the edge, and the exact support and endpoint
comparisons certify the side. The ordinary fuse selection keeps the cap
and drops the cylinder wall piece inside the crossbar. Neither end is
repaved by selection. The lower end joins the two retained cap-rim
coedges and the two retained cylinder section coedges. These keep their
source edge and crossing face origins respectively. The ruling supplies
no edge or vertex of its own.

An offset within the entity band can produce a touch verdict without
satisfying the rounding certificate. When the arrangement and other
selection rules leave the side unresolved, the fuse still returns
`Unsupported` naming the cap and rim. A resolved clearance or overlap
uses the ordinary arrangement and selection.

## Evidence

In the [reduction](../../tests/fixtures/boolean/fuse-pull-handle-cylinder-tangency/README.md)
the upper contact end remains unpaved and both crossing sections meet
at the lower end. The crossbar wall walks one loop through that point
twice. The result has seven vertices, ten edges, five faces and five
loops in one genus-zero shell. Open CASCADE keeps two wires that meet
at the lower contact and reports six loops. Its STEP separates that
vertex into two. Both kernels' geometric measures agree with the
closed forms within the fixture's tolerances.

The exact result survives native read-back with the upright's seam on
the contact or away from it, in the tested rigid pose and with reversed
operands. At a signed half of the rim tolerance the certificate rejects
the offset and the guard cases return the cap and rim refusal.
At four rim tolerances the cap remains whole for a clearance and has
a crossing chord for a penetration. The [larger offsets](../../tests/fixtures/boolean/fuse-pull-handle-cylinder-tangency-offsets/expected.json)
agree with their own Open CASCADE rows.

## Alternatives considered

Treating any rim in a tangent pair as a partner would let a
tolerance-band touch decide the cap even where the plane penetrates the
wall. Paving both contact ends would imprint a ruling surrounded by
retained cap material, although the contacted cylinder wall leaves the
result there.
