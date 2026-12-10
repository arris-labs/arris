# ADR-0141 — Unify circular cylinder trims and their consecutive cap arcs

- Status: accepted (2026-12-10)
- Related: [ADR-0002](0002-euler-operators-explicit-pcurves-role-provenance.md),
  [ADR-0030](0030-cancellation.md),
  [ADR-0060](0060-max-tolerance-bounds-what-an-operation-grows-not-what-a-body-holds.md),
  [ADR-0084](0084-a-cusp-of-two-blended-edges-ends-both-stripes-on-one-ball.md) and
  [ADR-0113](0113-bound-an-edge-image-by-its-receiving-face-tolerance.md)

## Context

A planar cut leaves two trims of one circular cylinder on opposite sides
of the stock's old seam. Each cap's circular boundary has a junction at
the end of that divider. Gym's cleanup program expects one cylindrical
face, so its positive-X edge selector can chamfer the joined arc and the
chord on that cap in one call.

## Decision

1. Examine divider edges in source-id order. Admit two single-loop
   circular cylinder faces in one shell when their supports coincide
   to arithmetic rounding and their material sides agree. Retain the
   lower-id face's surface as the chart. Rotate, reflect and lift the
   other bounded pcurves into that chart, and remove opposed uses of
   their divider. The analytic ruling and circle pcurves give residual
   bounds over each full interval. Require one simple loop whose width
   in the periodic parameter is smaller than one turn. That rules out
   overlap with a period translate and preserves true seams.
2. At each former divider endpoint with two remaining incident edges,
   admit two bounded arcs of the same circle when they occur
   consecutively on the same two faces. Use the lower-id arc's parameter
   to check their order and orientation. Retain the external endpoints
   and rebuild the pcurves using the circle on the plane and the
   constant-height line on the cylinder. Bound residuals with the
   analytic coefficients. Retain source tolerance floors and raise
   edge and vertex floors to satisfy incidence ordering within the
   model's growth cap. The greatest tolerance of the contributing source
   entities is inherited, including a tolerance already above the cap.
   Recheck any growth from the rebuild's final pcurve-gap measurements
   against that cap before creating new topology.
3. Meter traversal, chart work, assembly preparation and final pcurve-gap
   samples. Assemble the draft once with the topology builder and require
   Full with zero unchecked rows before committing the model transaction.
   With no admitted face pair, return the original body and empty provenance.
   Both faces and both arcs are `Modified` to their corresponding common image.
   Changed caps and entities rebuilt for tolerance retain their own
   origins. Deleted dividers and orphan vertices have no image.
4. A convex chamfer of an arc and a chord on a shared planar cap can
   use the existing mutual trim at either sharp corner when the walls
   are square to the cap and their convex spine is axial. The two cap
   contacts meet on the branch nearest the corner. The other contacts
   meet on the shortened spine. The existing cone–plane section trims
   the two chamfer faces between those points.

## Evidence

The [Gym split-cylinder fixture](../../tests/fixtures/regression/gym-split-cylinder/README.md)
checks the four-face cleanup and six-face positive-X cap chamfer against
CadQuery and Open CASCADE. Both pass Full and preserve the measures after
native read-back. The controls include posed and reversed charts, distinct
nearby supports on either side of the tolerance band, unequal tolerances,
a true seam, separate shells and interruption after assembly.

## Alternatives considered

A tolerance or tangent-dihedral test alone can erase a real crease. The
support test uses rounding and the checker still validates the assembled
body. Running the rewrite inside each Boolean would change existing
selectors and ids. Cleanup remains explicit.
