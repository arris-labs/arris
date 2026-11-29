# ADR-0112 — Preserve a plane section beside a cylinder seam

- Status: accepted (2026-11-30)
- Extends: [ADR-0004](0004-booleans-by-general-fuse-over-coedges.md)

## Context

The front plane of a filleted beam crosses the drill cylinder in two
straight lines. One line can lie in the band of the cylinder's axial
seam. Tolerance-based edge–face coincidence makes that seam a candidate
image of the plane. At the cap, the seam's intersection and the plane
section's endpoint merge. At the fillet, a tolerance-based tangent hit
on the seam joins the section's other endpoint. The pave model replaces
the section with the seam block. The inboard cut gives a cycle that
fails the one-turn check. The outboard cut loses volume.

## Decision

Certify the separation for a planar crossing of a circular cylinder.
The cylinder axis is parallel to the plane to coordinate rounding. A
straight axial edge with two constant-`u` uses agrees with both written
pcurves at its endpoints to rounding. Its line lies within the larger
incident tolerance of the plane and precisely one of the crossing
lines. Its signed offset from the plane clears projected coordinate
rounding.
Where the seam reaches a trim shared with another stock face, that
neighbor must have a plane or circular-cylinder support. These are
the supports for which the hit stage resolves the separate incidences.

- Keep that seam out of the coincident edge–face list for the crossing
  plane. Re-evaluate a seam's tolerance-only touch on an adjacent
  cylindrical face against the rounding of its distance to the axis.
  This lets the existing line–cylinder intersector recover the crossings
  or the miss. The original incident tolerance still belongs to each
  accepted hit.
- For a hit or section sample in a trim's boundary band, use the
  winding in the written chart if the edge named by the band is the
  seam or a shared trim of the plane and the displacement from it is
  resolved. Nearby candidate points on opposite sides of the bisector
  between the plane and the seam's parallel plane are distinct for
  the proximity test in vertex merging.
- Only admit nearby paves on the crossing plane when they lie there to
  rounding. A section of this plane and cylinder retains its block
  when the seam satisfies the ordinary whole-curve or block overlap
  test. It uses the analytic section line and its plane and cylinder
  pcurves.
- If a cylinder loop bounded by the seam and an axial section survives
  selection, apply the checker's L4 mean-width rule to the stored loop
  after assembly. Assembly can rotate the coedges. At a pcurve junction
  that closes within tolerance, rotation can change the sampled area
  by changing which endpoint closes the polygon. The coarse pass uses
  L4's margin for area error and growth of the perimeter at a finer
  chord. A selected piece at or below the clearance returns
  `SplitFault::NoInterior` naming the operand face and rolls back.

The exact tangent ruling in [ADR-0111](0111-a-transverse-cylinder-orders-a-section-at-a-ruling.md)
uses its existing incidence and support order. The separation rule
leaves the face, edge and vertex tolerances in the result to their
ordinary growth and incidence rules.

## Evidence

At half the incident tolerance the inboard seam has distinct paves on
the stock's cap and fillet. The outboard seam misses both trims. Both
crossing lines survive in each cut. Both solids pass Full and match Open
CASCADE's topology, measures and probe classifications. The exact
tangent cut and the ten-tolerance clearance cuts also pass.
[Signed reductions and controls](../../tests/fixtures/regression/benchcad-i-beams.md#three-tool-cuts-and-tolerance-variants).
At the same inboard geometry, changing only the model's parametric
tolerance brackets the L4 limit near `4.960039e-6`. At `4.95e-6`, public
`cut` passes Full and matches Open CASCADE. At `4.97e-6`, it returns the
drill wall's named refusal and preserves the model's native bytes.
An inboard cut at half the default face tolerance resolves the paves
but leaves a strip below the chart clearance. It returns the named
refusal and leaves native model bytes identical. Open CASCADE records
its own valid solid at this offset.
[Narrow-chart reduction](../../tests/fixtures/regression/benchcad-i-beam-fillet-seam-narrow-chart/fixture.json).
Applying this rule without the adjacent-support condition leaves a
self-intersecting loop at the torus in the existing near-cap collar
reduction. That case still reaches its typed refusal and remains open.
[Collar reduction](../../tests/fixtures/regression/benchcad-shaft-collar-seam-within-tolerance/fixture.json).

## Alternatives considered

Suppressing the seam image alone leaves the false seam paves and their
merged endpoint identities. A uniformly tighter tolerance would also
affect unrelated incidences and could discard the assembly's measured
gaps. The certificate ties the additional resolution to the local
section, seam and neighboring trims.
