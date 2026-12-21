# ADR-0152 — Decode cardinal cylinder trims

- Status: accepted (2026-12-21)
- Preserves ADR-0100 and ADR-0136

## Context

The [native witnesses](../evidence/backlog/cylinder-trim-images.md#cardinal-feasibility-on-01621798)
retain opposite binary64 approximations of π at one generator. Raw
evaluation gives distinct points there. [E4, E7, L2 and S2](../DATA-MODEL.md#invariants)
check sampled agreement, seams, joins and incidence. Full also accepts a
one-step seam perturbation and a gap or overlap smaller than tolerance.
An exact consumer needs an independent contract.

## Decision

For a successful world-space trim query, the following decoded analytic
regions are authoritative. This defines a meaning for stored coefficients
even if several construction histories could have produced them.
Raw radian evaluation, pcurves, checks, tolerances and bytes keep their
current meanings. No construction metadata participates.

Take finite binary64 spatial values as exact dyadics, identifying signed
zeros. Admit only right-handed signed coordinate frames with vertical Z
and positive radii. Project by permutations and sign changes. Require
each spatial sum and difference below to be exactly representable and
finite. For example, check a finite addition with an error-free TwoSum
and require a zero residual under round-to-nearest with gradual underflow.
Reject unsupported arithmetic. Compare every coefficient and both range
ends exactly, regardless of entity tolerances.

### Encoding

Write P for binary64 `0x1.921fb54442d18p+1`. Column k encodes k half
turns as kP for integers −4 through 4 inclusive. This admits either
one-period translate of every pinned wall. P has a 50-bit significand
after removing trailing zeros, so all nine products are exact and
distinct. Require both end columns in bounds. Apply a chart translation
uniformly to all four sides of a wall.

| Stored forward use | Spatial curve, vertices and range | Pcurve |
| --- | --- | --- |
| Rim on a wall | Circle centered on the axis, same radius and Z as wall. Start at center plus radius times circle X. End at antipode for n = 1 or start for n = 2. Range [0,nP]. | Line from (jP,v) with direction (1,0). Circle X equals wall X for even j and its negative for odd j. v is the exact signed axial offset of the circle center from the wall origin. |
| Rim on a cap | Same circle rules. Horizontal plane centered at circle origin with matching Z. | Circle at zero with same radius and both ordered basis vectors expressed in the plane frame. |
| Generator | Line from first vertex along wall Z over [0,h] with exact positive axial separation h. Ends at both rim heights on the wall ray at column k. | Line from (kP,0) with direction (0,1), k = j or j+n. |

Require an outward wall's sole outer loop to trace the rectangle from
(j,0) to (j+n,h) in column and axial coordinates, counterclockwise up to
cyclic start. A cap's sole outer loop traces a disc boundary with joined
endpoints, consistent tangents and total forward width two before face
reversal. Compose body, shell, face and coedge orientations for effective
traversal. Reversing a face reverses loop order as well as use directions.
The material lies on the inward side of each oriented face.

### Uniqueness and scope

The support fixes center, radius and heights. The ordered circle basis
fixes start ray and forward tangent. Distinct positive ranges select
exactly one half or one full turn. Empty and multiple turns have no
encoding. Reversing the axis reverses forward sweep viewed from world
+Z. Thus even complementary arcs with identical directed endpoints
remain distinct. Injective columns and the two generator lines force the
same lifted interval on both rims. The cap total excludes extra winding.
Check vertex incidence around each loop and require exactly two opposing
occurrences of each edge with the same bounded world image, including
both copies of a seam. Edge identity alone supplies no geometric proof.

Visit every shell and face occurrence of the solid in stored order.
Return complete regions with ordered loop roles, support, material side
and paired uses identified by occurrence, including directed intervals,
rays and winding where applicable. A missing, ambiguous or unsupported
match leaves the whole result uncertified with an entity and reason.
Invalid handles and interruption are errors. Recompute on demand.
Callers separately establish validity, coverage across regions and any
shape equality. Planar holes and inward walls need further rules.
