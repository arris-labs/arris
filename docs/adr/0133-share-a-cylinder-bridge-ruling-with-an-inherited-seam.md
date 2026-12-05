# ADR-0133 — Share a cylinder bridge ruling with an inherited seam

- Status: accepted (2026-12-05)
- Extends [ADR-0004](0004-booleans-by-general-fuse-over-coedges.md)
- Applies the bounded comparison of [ADR-0118](0118-reuse-an-existing-straight-section-in-both-face-charts.md)
- Preserves [ADR-0088](0088-lumps-of-one-solid-may-touch.md) and [ADR-0090](0090-a-shared-contact-is-copied-per-shell.md)

## Context

A fuse can leave two externally tangent cylinders in separate lumps.
A third cylinder with flush caps can overlap both and cross both walls
at their contact ruling. If the ruling is a seam of one old wall, the
bridge chart receives an image of the seam and a section edge from the
other wall. The two entries have the same endpoints, angle and
curvature, so the arrangement cannot order them.

## Decision

When placing incidences for a binary fuse, use the seam as the
representative if all of these conditions hold.

- The seam block spans a straight, two-use circular cylinder seam, with
  opposite orientations and affine axial pcurves one period apart. The
  section joins the same distinct canonical paves, allowing reversed
  parameter order. Both old walls belong to separate shells of the
  same operand.
- The three outward cylindrical walls have an axial ruling on the
  seam support to rounding. The old normals oppose there. The bridge
  normal is transverse to them by the model's angular tolerance. These
  normals are constant along the ruling. On each side of the ruling
  in the bridge wall one old cylinder has strictly interior material
  next to the ruling. On each old wall the bridge covers one side.
- The straight spatial supports agree to rounding and their bounded
  ends agree within the largest incident edge tolerance. On the bridge
  the two affine traces agree within chart bands at both corresponding
  paves, with the face tolerance capped by the model's parametric
  tolerance. Both old rims cross the bridge rim in coincident face pairs
  at each pave, so the cap arrangements use the same endpoints.

Keep the seam's two written uses and the one image on the bridge.
Place the section only on its old wall, using the seam's parameter
and preserving its trace in the written chart. The replacement must
fit the seam at the incident tolerance. Meter each candidate comparison
in pave order. A common block keeps its existing representative.

The ordinary face selection removes the two covered sides of the
bridge wall at the ruling and keeps one use from each old wall. Shell
assembly requires opposite uses and checks inherited contacts on the
result. The seam's images remain in its edge history, and the ruling
records all three walls as generators. The face walk still rejects a
tie between distinct half-edges.

## Evidence

The [cylinder bridge](../../tests/fixtures/boolean/fuse-cylinder-bridge-over-tangent-pair/README.md)
retains one ruling shared by the old walls and agrees with the Open
CASCADE oracle. The first fuse keeps two separately owned lumps. The
second yields one genus-zero lump and passes Full before and after
native read-back.
