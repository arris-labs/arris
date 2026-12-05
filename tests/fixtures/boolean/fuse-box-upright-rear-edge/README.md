# Box and upright with a shared rear edge

The box and triangular upright meet along the box's bottom rear edge
and overlap above it. The expected record uses the corpus Open CASCADE
oracle, whose fuse retains the coplanar splits on the end faces. The
pinned Gym oracle runs CadQuery's cleanup and reports seven faces.
Both give volume 6, area `14 + 4√5` and centroid
`(0, 25/18, 13/18)`. [Gym reduction](https://github.com/arris-labs/arris-gym/tree/589b500894f398a6bff98b58f9506e1aa216772c/tests/fixtures/regression/cq-box-upright-planar-fuse)

## Face arrangement trace

Both operands pass Full with zero violations and zero unchecked rows.
On the rear wall `f4`, `p16` is the forward trim of stock block
`e2#0`. It runs from `(0, 0)` to `(2, 0)` over `[0, 2]`.
The pave model's image `i6` introduces upright block `e19#0` onto
the same chart via pair `p15` (`f4 × f8`). Its pcurve `p48`
runs from `(2, 0)` to `(0, 0)` over the same interval. Both blocks
have the same two section vertices, in opposite order. The paired
points in world space are `(1, 2, 0)` and `(-1, 2, 0)`. Because
the pcurves are affine, the endpoint agreement covers the full range.
The image's reverse half-edge and the one-sided trim enter the same
arrangement node with equal angles and zero curvature. The refusal
names the chart, the trim and the image's opposite face
(`+f4, +e2, +f8`).

The two face pairs that cross along the rear edge leave their section
curves paved at both ends with no section edge, since the crossings
lie on the trims. Before the fix the common-block list was empty. The
two coincident end-cap pairs contribute crossings that merge the ends, while the
shared rear ruling belongs to transverse face pairs. The original
edge-pair search records same-curve evidence from coincident face pairs.
Without that evidence, image placement treats the ruling as an
interior image on `f4`.

In the YZ section at an interior point of the ruling, the stock's
material occupies the sector between the bottom-face ray `(-1, 0)`
and the rear-wall ray `(0, 1)`. The upright occupies the sector between
the diagonal ray `(-1, 1)` and its outer-wall ray `(1, 2)`. The
sectors overlap; their union keeps the stock bottom and the upright
outer wall adjacent along the common edge. The rear-wall and diagonal
rays enter the other operand's material.

| Changed endpoint | Baseline result | Rear wall incidence |
| --- | --- | --- |
| Rear at `(1.9, 0)` | Full passes | A crossing section at chart height `0.18181818181818193` enters the interior. |
| Rear at `(2, 0.1)` | Full passes | The upright block images across the interior at chart height `0.1`. |
| Top at `(1, 0.9)` | `TangentContact` | A new top section leaves the identical rear trim and image. |
| Top at `(0.9, 1.1)` | `TangentContact` | A new top section leaves the identical rear trim and image. |

A diagnostic run registering the identified rear blocks as one common
block before image placement passed Full on the reduction, all four
endpoint changes and both consumer prefixes. The reduction produced
`12/21/11/11/1` vertices, edges, faces, loops and shells, matching the
corpus oracle.

The certified common block gives the box bottom and upright outer wall
opposite uses of one edge. Both operand orders preserve the source edges
through the result's provenance and pass Full before and after native
read-back. [Planar incidence rule](../../../../docs/adr/0131-share-a-bounded-block-between-transverse-planar-trims.md)

## Endpoint, clearance and pose checks

The fixture recipes pin Open CASCADE's measurements for the four endpoint moves, upright
translations of ±0.00001 on each of Y and Z, and a joint rigid motion.
Each translation is 100 times the source edges' tolerance. The posed
operands turn 0.6 radians about `[1, 1, 1]` and translate by
`[7, -4, 11]`. In the two rear insets, Open CASCADE retains a dividing
edge along the upright's rear ruling on the stock bottom. Arris keeps
one bottom face there, with the same boundary and measures.
[Rear insets](../fuse-box-upright-rear-inset/fixture.json),
[endpoint and pose variants](../fuse-box-upright-variants/fixture.json)

Both fuse orders agree with the recorded volume, area, centroid and
point classifications, with one shell and one lump and no Full
violations or unchecked rows before and after native read-back. The
edge-touching box control keeps two lumps and the exposed bridge
continues to return `NonManifold`.

## Consumer traces

Both operands pass Full in both prefixes reconstructed from the frozen
programs. Each refusal is a tie between the one-sided `e2#0` trim and the
reverse half-edge of an upright block image. The pcurves agree at both
ends in the `f4` chart once the image's parameter direction is reversed.
The material sectors overlap in the same order as in the reduction.
[Pinned reconstruction instructions](https://github.com/arris-labs/arris-gym/blob/589b500894f398a6bff98b58f9506e1aa216772c/docs/reports/benchcad-vision2code-box-centered.md#changed-records)

| Prefix | Refusal entities | Upright block | Canonical vertices in stock order | Range of each block |
| --- | --- | --- | --- | --- |
| Expansion Astra `phone_stand_005218_s20260505` | `+f4, +e2, +f14` | `e33#0` through `p15` | `(0.41, 0.82, 0)` to `(-0.41, 0.82, 0)` | `[0, 0.82]` |
| Matched Sol `phone_stand_005924_s20260505` | `+f4, +e2, +f8` | `e21#0` through `p15` | `(0.27607361963190186, 0.6625766871165645, 0)` to `(-0.27607361963190186, 0.6625766871165645, 0)` | `[0, 0.5521472392638037]` |

Both prefixes build one solid and pass Full with zero violations and zero
unchecked rows before and after native read-back. The measures agree
with the pinned Gym oracle under the same comparison limits.

| Prefix | Relative volume difference | Relative area difference | Centroid difference / diagonal | Absolute bounds difference |
| --- | ---: | ---: | ---: | ---: |
| Expansion Astra | `4.01e-16` | `7.70e-16` | `1.30e-16` | `2.00e-7` |
| Matched Sol | `1.06e-15` | `2.60e-16` | `8.30e-17` | `2.00e-7` |
