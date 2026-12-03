# ADR-0122 — Keep a tangent bore seam out of the column wall

- Status: accepted (2026-12-03)
- Extends: [ADR-0112](0112-preserve-a-plane-section-beside-a-cylinder-seam.md)

## Context

A square column circumscribes the circular through-bore it replaces.
Near alignment, the bore seam is inside one column wall but within its
tolerance. The line–plane intersector reports coincidence, and the pave
builder synthesizes hits at both seam ends on the wall. The cap–wall
section now has a short block between a projected seam end and the true
rim touch. The cap's rim band claims both ends, so the block is dropped
and the arrangement has a dangling section. The same failure occurs on
either side of the periodic seam.

## Decision

Before collecting edge–face hits, certify the plane's tangent ruling
against an inward-facing circular cylinder. The cylinder axis lies on
the material side of the plane. Its parallelism and distance at the
radius satisfy the rounding bounds of [ADR-0101](0101-a-bounded-tangent-ruling-can-separate-cut-lumps.md).
Check a nearby axial seam with the two written uses of ADR-0112.
If both endpoints of the straight seam are strictly on the plane's
material side beyond projected rounding and the line evaluation's
rounding allowance, its whole range misses the plane. Suppress that
seam–plane coincidence before it produces endpoint hits or an edge
image. A seam coincident to rounding retains its ordinary incidence.

The cap sections meet at the genuine rim touches. The resulting inner
walls remain whole and each cap's square rim is split at the four
contacts. Entity tolerances, work-budget accounting, and provenance
continue through the ordinary hit and assembly rules.

## Evidence

Both signed turns build one genus-one shell with volume
`7.805483399593908` and area `31.25645019878172`. Open CASCADE's sequential
and direct square cuts give the same measures and probe classes. Its
sequential cut imprints four rulings, giving 24 vertices, 36 edges, 14
faces and 16 loops. Its direct cut gives 16 vertices, 24 edges, 10 faces
and 12 loops. Arris follows the aligned convention with 24 vertices,
32 edges, 10 faces and 12 loops. The aligned and signed cuts hold these
incidences under a common rigid pose and native read-back. A budget
interruption leaves the original native model bytes intact.
[Below a quarter turn](../../tests/fixtures/boolean/cut-bore-tangent-column-below-quarter/fixture.json)
and [above three quarters](../../tests/fixtures/boolean/cut-bore-tangent-column-above-three-quarters/fixture.json)
both follow that convention.

## Alternatives considered

Changing the cap's trim classification would keep a short block at the
projected seam endpoint. The column wall would still have an edge image
at a ruling outside its support. Removing the incidence at the hit
stage restores the paves on both charts before their blocks are built.
