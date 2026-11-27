# ADR-0101 — A bounded tangent ruling can separate cut lumps

- Status: accepted (2026-11-27)
- Amends: [ADR-0004](0004-booleans-by-general-fuse-over-coedges.md),
  [ADR-0088](0088-lumps-of-one-solid-may-touch.md) and
  [ADR-0090](0090-a-shared-contact-is-copied-per-shell.md)

## Context

A circular through-bore can touch two walls of a plate and separate the
remaining material into two interiors. In the
[left-edge cut prefix audit](../../tests/fixtures/boolean/tangent-sketch-cut-from-left/README.md#cad-recode-prefix-audit),
Open CASCADE returns two shells for stems 87, 205 and 645. On each contact
ruling, one plane and one cylinder bound each shell. Each pair walks the
ruling in opposite directions. Source faces alone cannot distinguish
these shells because both source faces supply pieces to both of them.
A through-bore touching a single side can reconnect around the other
side of the bore and leave the same two local sectors in one lump.

## Decision

The one-tool cut subdivides a planar target face and an outward circular
tool wall along an interior contact ruling when the cylinder axis is on
the material side of the plane. Require the plane normal and cylinder
axis to be perpendicular to rounding at unit scale. The absolute signed
distance from the cylinder frame's origin to the plane must equal
the radius to rounding. Bound the distance arithmetic at the scale of
the frame-origin difference projected term by term onto the plane normal,
plus the radius. Add half an ulp per stored origin coordinate, projected
term by term onto the plane normal. A shared translation rounds the two
frame origins independently before the subtraction. The surface
intersector's contact verdict uses the entity tolerances and is
insufficient for this subdivision.

Use the contact block only when its two ends each coincide to rounding
with a unique section vertex of a crossing on the tool wall. Both
vertices must already pave or end a target wall edge. The endpoint
comparisons use the world coordinates and the arithmetic scale of the
ruling evaluation. The ruling enters the face arrangements with its
own pcurves and the two shared section vertices. When the cylinder
already uses the ruling as its seam, use the existing straight seam
block and image it on the plane. The two ends of the seam block must
be the same paves and coincide to rounding with the ruling's endpoints.
The operand tolerances continue to govern the pcurves, vertices and
membership of the trimmed faces. Each scan of candidate contacts,
sections, paves and seam uses consumes the operation's work budget.

At either side of the ruling, the plane and cylinder enclose a material
sector whose opening angle tends to zero. Read the effective normal
crossed with the oriented tangent of each kept coedge to find the
direction into its face piece. Require four uses and pair one plane
use with one opposite-oriented cylinder use on each tangent ray. The
angular tolerance checks the agreement of those directions after the
analytic ruling test. The usual connectivity away from the ruling
decides whether the two pairs close into separate lumps. If either pair
is missing, the pairing is ambiguous, or the pairs belong to one lump,
return `TangentContact` naming the two source faces.

The general slit rule still applies to unrepresented contacts, including
contacts that are within the model band yet fail the rounding test. A
multi-tool cut continues to use the surviving-face rule for tangent
contacts.

## Consequences

Each surviving lump carries its own edge and two vertices on each
ruling. The normal assembly and provenance rules apply. Two copies of a
new ruling are generated from the two source faces. Two copies of an
existing seam block are generated from the tool seam. Ordinary section
paves supply the origins of the contact vertices. Full checks the shells
and their nesting under S2, S4, S5 and B1.

Open CASCADE can share edge and vertex identities across the resulting
solids in memory. In each reduction, Arris carries four more vertices
and two more edges. This leaves the audited contact coedges per shell
and both genus-zero interiors intact. Stem 87's original oracle prefix
uses one less cylinder face because it can join arcs across the
original seam. Arris keeps the seam through that surviving region.

## Alternatives considered

Leaving the two faces unsplit makes the cap pieces share the same wall
pieces and hides the separation. Applying the ordinary radial ordering
to the four uses leaves a tie on each ray. Pairing by the tangent rays
of the certified plane and cylinder resolves these ties without
changing the radial ordering for other contacts.
