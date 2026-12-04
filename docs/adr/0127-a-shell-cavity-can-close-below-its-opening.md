# ADR-0127 — A shell cavity can close below its opening

- Status: accepted (2026-12-04)
- Amends [ADR-0049](0049-shell-the-offset-of-every-face-but-the-openings.md) §§2–4 and 7

## Context

The sharp inward offset of the chamfered box leaves a cavity whose roof
closes along a ridge below the opening. The topology-preserving offset
reports `Vanishes` when the edge at the opening reverses. The cavity
still has positive volume, and the original cap still bounds material.

## Decision

After `Vanishes`, an inward shell with one opening may construct a sealed
cavity. The input must have one shell of planar faces and straight
edges. Every oriented face plane must support all the body's vertices
within the larger of the model, face and vertex tolerances. The selected
opening must clear the offset's tangent-chain rule.

The cavity is the intersection of the inward-shifted wall half-spaces
and the fixed opening half-space. Solve for extreme vertices at feasible
plane triples in coordinates relative to the opening. Use the model
angular tolerance for triple independence, and allow arithmetic
rounding scaled by the coordinate magnitudes and inverse determinant.
An unresolved candidate preserves the original refusal. Test the
normals' pair directions for a recession ray and require a ball about
the mean of the vertices to fit inside the intersection.

Let the clearance be twice the largest of the model's default linear
tolerance and the stock's face, edge and vertex tolerances, plus the
coordinate roundoff allowance. The ball must have at least that radius,
and every extreme vertex, with its solve allowance, must clear the
opening by more than that distance on the inside. Distinct corners must
also clear that distance when their solve allowances are included.
The two tolerance allowances cover both boundary representations. An
active or ambiguous opening, a collapsed cavity or uncertified stock
keeps the original typed refusal.

Keep the exterior faces by id, including the selected cap. Assemble
the shifted wall facets with shared straight edges and reverse the
cavity shell's boundary uses. The body generates the void shell. The
walls generate their inner faces, and an exterior edge or vertex
generates its copy when its set of incident walls identifies it
uniquely. New inner intersections have their defining walls as
origins. The assembly and Full checker stay under the caller's
transaction. The topology contract of `offset_faces` (ADR-0048 §3)
continues to apply.

## Evidence

The [vanishing-rim fixture](../../tests/fixtures/shell/vanishing-rim/README.md)
uses an independent Open CASCADE reference. The thick-solid driver
returns the original stock, so the reference subtracts a cavity
polyhedron whose sections follow from the offset planes. Its ridge is
below the cap and the result has two shells and genus zero.

Rigid replays straddle the closure at thickness `0.1 / sqrt(2)`. The two
opposing top chamfers have supports `±y + z = 3.1`, which move inward to
`±y + z = 3.1 - sqrt(2) * thickness`.
A narrow positive gap that clears default precision is in-band when
the source carries wider, unequal tolerances. A gap beyond the larger
bound permits the sealed result in all tested poses. At thickness 3
there is no cavity.
