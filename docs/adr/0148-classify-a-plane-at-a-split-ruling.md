# ADR-0148 — Classify a plane at a split ruling

- Status: accepted (2026-12-16)
- First use: STEP hinge plate and middle tube
- Follows: ADR-0055 §2 and ADR-0147

## Context

A planar piece's interior sample can lie on the straight edge joining
two cylinder faces at their tangent to the plane. Neither face spans
the edge. ADR-0147 proves contact dimension for an empty common, but
the common must first classify this sample.

## Decision

For a binary common, after the existing partner and transverse rules,
allow an exterior classification at a straight edge only when the sample
projects strictly inside its range, agrees with that projection to
rounding and clears both vertex tolerance balls. Require exactly two
uses in distinct faces of the other operand. Both must be outward
cylinders with a touching intersection curve against the plate.
Each axis must be parallel to the plane and one radius away on the
plate's exterior side to rounding.

Both written pcurves must be axial lines. Compare each spatial endpoint
to both its pcurve image and the point at the same axial coordinate
on the tangent ruling, to coordinate rounding. The three maps are
affine, so the agreement extends over the whole edge. At the interior
sample the two oriented uses of the solid bound opposite patches.
Each bends away from the plane toward its axis. Thus the planar piece
is locally outside on both sides. As in the seam rule, a crossing
elsewhere would have split the piece.

## Consequences

The ordinary selection table uses that exterior classification in
both public and scratch common. Cut and fuse are unchanged. Missing
evidence leaves the original refusal. Contact dimension still requires
its own bounded witness under ADR-0147.

## Alternatives considered

Treating either single use as a seam would assume the material side
of the other patch. Retrying off the edge alone could miss a change
of side across a crease.
