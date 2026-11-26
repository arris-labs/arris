# Through-cut tangent to the bottom of the sketch

The unposed Arris operand dumps identify the `y = -4` plane as `+f2` and the
radius-2 cylinder wall as `+f7`. The pave model reports a single tangent
contact between them from `(0, -4, 0)` to `(0, -4, 5)`, with the tool caps
coincident with the plate caps. The material on both sides of the contact
connects around the far side of the bore in one lump.

The CAD-Recode stem `119` reduction is
`tests/fixtures/regression/cq-sketch-tangent-cut-from-bottom` at arris-gym
`90051d8c7f3f08ebb36f6a6a1c92ac60a042d84e`. Its program SHA-256 is
`b9839781bd9777939f86542c33badbf46fb53bb5013b3542fad62925ded0eba2`.
CadQuery 2.3.0 with Open CASCADE 7.9.3.0 builds one solid with one shell and
nine faces, and `BRepCheck_Analyzer` passes. Traversing each face's edge uses
with `TopExp_Explorer` finds four uses whose endpoints are on the ruling.
All four are the same edge by `TopoDS_Shape::IsSame`. Two uses are on planar
faces and two on cylindrical faces, with one forward and one reversed use
for each surface kind. Arris requires exactly two coedges per edge in a
solid shell ([S2](../../../../docs/DATA-MODEL.md#invariants)).

| Measure | Pinned CAD-Recode reduction |
|---|---|
| Volume | `337.1681469282041` |
| Surface area | `377.69911184307745` |
| Centroid (rounded) | `(0, 0.3727033745282895, 2.5)` |
| Bounds | `[(-5, -4, 0), (5, 4, 5)]` |

The corpus's `expected.json` records the exact-cap primitive cut on Open
CASCADE 8.0.1.0.0. Both oracle runs agree with the closed forms
`400 - 20 * pi` for volume and `340 + 12 * pi` for area.

Five fresh sandbox executions of the pinned CadQuery reduction on the
Arris wheel from `7e939363c7380074cc811f331f3342c43c1d07ab` returned
`arris_refusal` with `OpDegenerateError` and named `+f2` and `+f8` in
the sketch extrusion's operands. The wheel SHA-256 is
`413e28cdae5785eb20267ade55caca673c6201ce53c0d129135ae90779247ef0`.
