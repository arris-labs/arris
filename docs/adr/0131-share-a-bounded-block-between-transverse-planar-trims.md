# ADR-0131 — Share a bounded block between transverse planar trims

- Status: accepted (2026-12-05)
- Extends [ADR-0004](0004-booleans-by-general-fuse-over-coedges.md)
- Uses the straight-block proof of [ADR-0118](0118-reuse-an-existing-straight-section-in-both-face-charts.md)
- Preserves [ADR-0088](0088-lumps-of-one-solid-may-touch.md) and [ADR-0090](0090-a-shared-contact-is-copied-per-shell.md)

## Context

A full-width triangular upright overlaps a box. Its diagonal meets the
box's top face at one end and its bottom rear edge at the other. The
upright's rear block lies in the box's rear wall and repeats the wall's
own trim. Both blocks have the same canonical paves. Their supporting
faces cross, so no coincident face pair identifies the two blocks. If the
upright block enters the rear wall's arrangement as an edge image, its
half-edge ties the existing trim in angle and curvature.

## Decision

Before placing an edge image on a transverse plane, test whether the
edge block repeats a trim already written in that chart.

1. Require two distinct canonical section vertices in corresponding
   order, allowing the two parameter directions to be opposite. The
   two straight supports must agree to coordinate and direction
   rounding, and both world endpoints must agree within the larger
   edge tolerance. In the receiving chart, the line's planar
   projection and the written affine trim must agree at the ends
   within the face tolerance capped by the model's parametric tolerance.
   Affine differences bound the agreement over the full interval.
2. Read the two planar coedges of each edge to identify its material
   sector in the plane normal to the block. Each trim must be affine
   and track the straight line in its written chart. The line lies in
   each incident plane to rounding over the block. Use the coedge
   directions to find the interior trim rays and the oriented face
   normals to identify the two material half-planes. Each ray must
   enter the opposite half-plane of its own convex wedge. A trim ray
   from each operand must also lie strictly within the other wedge by
   the model's angular tolerance. These incidences remain constant
   over the open block.
3. Use the earlier operand's block as the representative, with the
   second operand's uses rewritten by the existing common-block path.
   Both operands remain sources of the shared edge and the usual
   tolerance floors cover its fitted pcurves. Use the existing trim
   wherever the match would repeat it as an image. This path adds direct
   aliases and leaves existing alias groups intact.

Face selection and assembly still decide which uses survive. Edge-only
contacts keep their existing separate topology per lump and exposed
contacts in a single lump still return their typed refusal. The
arrangement's angular and curvature tie check still applies to distinct
half-edges.

## Evidence

The [box-and-upright reduction](../../tests/fixtures/boolean/fuse-box-upright-rear-edge/README.md)
has one rear edge used oppositely by the retained bottom and upright wall.
Both operand orders match the Open CASCADE corpus oracle and pass Full
before and after native read-back. The two frozen Vision2Code prefixes
have the same incidence and agree with CadQuery's pinned volume, area,
centroid and bounds.
