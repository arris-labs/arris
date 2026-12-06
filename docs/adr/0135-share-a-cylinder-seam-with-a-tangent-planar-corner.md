# ADR-0135 — Share a cylinder seam with a tangent planar corner

- Status: accepted (2026-12-06)
- Extends [ADR-0004](0004-booleans-by-general-fuse-over-coedges.md) and
  [ADR-0131](0131-share-a-bounded-block-between-transverse-planar-trims.md)
- Preserves [ADR-0055](0055-interference-is-distances-contact-and-commons-volume.md)
  and [ADR-0112](0112-preserve-a-plane-section-beside-a-cylinder-seam.md)

## Context

A polygonal extrusion overlaps a cylinder. One side is tangent to the
cylinder at the corner and the next side crosses it along the same
ruling. The cylinder has its seam on that ruling. The operands each
already carry the bounded line as a trim, and their faces have no
coincident pair to register it. The two edge images repeat the written
trims, so the face arrangement encounters a tie before it can select
pieces for the common or cut.

## Decision

Before placing edge images, recognize a common block between a straight
corner and a straight axial seam of an outward circular cylinder.

1. The planar corner has two straight pcurves on its two incident
   planes and a convex material wedge. One plane is tangent to rounding
   and its material side contains the axis. The other face pair has a
   straight crossing. Both planar trims follow their supporting planes
   to rounding over the block.
2. The seam's two written pcurves are axial and follow its spatial
   ruling to rounding. Both blocks have two distinct canonical paves
   in corresponding order, allowing opposite parameter directions.
   The line supports must agree to rounding. The endpoints must agree
   within both edges' tolerances. The signed orientation and affine
   endpoint comparison establish correspondence over the full block.
   A seam that ADR-0112 certifies as separate from the crossing stays
   separate.
3. Keep the earlier operand's edge block as representative and use the
   existing common-block path to rewrite the other edge's uses. The
   seam retains both written charts, even when its block is the alias.
   Both operands remain sources of the shared edge and the usual
   tolerance floors cover its fitted pcurves.

The existing arrangement and material selection decide which uses
survive. Shell assembly and Full still check edge incidence and face
contacts. The same decomposition supplies the public booleans and the
query's common volume on its scratch clone.

## Evidence

The [CAD-Recode stem 366 fixture](../../tests/fixtures/boolean/cad-recode-sketch-contact-366/README.md)
compares the common and cut to their independent Open CASCADE rows.
Its controls include crossing, clearance and the tangent corner with
the seam moved around the cylinder. The unequal-tolerance controls
translate the tool within the tangent plane by 4 and 256 ulps at world
coordinate 22. At 4 ulps the trims share the common block. At 256 ulps
the crossing resolves from the seam and the query, common and cut name
the seam in a `TangentContact` refusal.
