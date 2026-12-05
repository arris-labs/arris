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

## Frozen predictions and scoring

The replay used the release-profile wheel from Arris
`88504987c74cb7048220712f26b0653e7e22c658` with SHA-256
`419e9c808213ae096effe3b88517587d73a622c9ab5af63fa2af4da6df6674db`.
Install it in the locked Gym checkout at
`589b500894f398a6bff98b58f9506e1aa216772c` and run the box-and-upright
regression with `pytest --runxfail`. The reduction passes. For scoring,
use `tools/benchcad/vision2code.py replay --record-id` with each record's
original arm bundle and the report's four workers and 60 s score
deadline. The complete arm inputs match the recorded input digests.

| Arm | Input SHA-256 |
| --- | --- |
| Expansion Astra | `3b0cbc5a26f8e022bf80220a267d3b70371bda42f58e7e174db91cf8c8aff413` |
| Matched Sol | `01cfc6d62a66df5bfc3f328b8a134bad231c297cd23a1f9347b22015c7165cc6` |

| Arm | Prefix SHA-256 | Full prediction SHA-256 |
| --- | --- | --- |
| Expansion Astra | `7d1a9cbcb95a376623d3923608e6fe339490f3f270892c69ad4f99600e8d3c22` | `88bd3e2f2e941ec96313c51f31d4320d9cbb23a7570621708f8aa6a967d2e8be` |
| Matched Sol | `550f0608cd5cbf76983cde8e4fdcc739195494c4a04be46a4301470abc8bf6de` | `ed816723fa9d9459751f9de2e0fb0ba22b1b9ad84055dfa5de5eaf57f5d18782` |

Astra's lip union and upright union each yield one Full-clean solid.
The next feature, a rectangular cut, passes Full, as do the second cut
and final translation. The final body passes Full on native read-back.
Sol's upright union yields one Full-clean solid. The next statement,
at line 25, calls `cq.Plane` and raises `UnsupportedApi` before the
opening can be constructed.

| Prediction | Program / score status | Gym reward | Gym geometry IoU | Gym voxel IoU at 64 | Upstream voxel IoU | Pair |
| --- | --- | ---: | ---: | ---: | ---: | --- |
| Expansion Astra `phone_stand_005218_s20260505` | `ok / ok` | 0.20498035323 | 9.7898113202e-7 (exact) | 0.53677326883 | 0.5368 | Useful |
| Matched Sol `phone_stand_005924_s20260505` | `unsupported_api / unsupported_api` | −1.0 | — | — | 0.2832 | Unpaired |

Both rows were unpaired with reward −0.5 in the box-centering report.
The targeted replay adds one useful pair in Expansion Astra. Matched
Sol remains unpaired with the unsupported-call reward.

| Arm | Gym score table digest | Comparison digest |
| --- | --- | --- |
| Expansion Astra | `73bc0e272387a79ce3f0832e325657dcd9ce25c6af118764fcd29d774c6a5c27` | `5e0ce4cdebefbb3e1f81186f7e1c676eb0269e0997c38267e84cfe4bdfecb370` |
| Matched Sol | `e13671e1f00e7ecdc42fec7e59743d2b3f0186c3708fb7a598990911506a7406` | `45d21df23d68eafd8634f7d9b67b431db06259b765b14df4e23db172f939cecc` |

## Continuity

The 23 focused Rust corpus tests pass with `ARRIS_ORACLE_CACHE=off`.
The script corpus builds 70 of 71 stages, with the torus shell
returning `SurfaceCollapses`. The wheel replays use the
[C16 continuity pins](../fuse-pull-handle-cylinder-tangency/README.md#c16-continuity-replay).
All 42 BenchCAD native bodies pass Full with zero violations and zero
unchecked rows. The same 33 agree with the frozen oracle and the same
nine meet the approved comparisons. All source and native body hashes
match the C16 records.
Five bucket bounds deltas are smaller than in C16. The pre-fuse
Arris wheel from `da1c6faa303898c034f0876f2d9a20cac74dbb22` reproduces the
candidate's complete BenchCAD fidelity table and native report.

| BenchCAD replay | SHA-256 |
| --- | --- |
| Fidelity table digest | `1d84edfdd8d2ac6a83def5444098c67b789bfb7a21b5fe554d8b05b9fc96f1a1` |
| Oracle table digest | `7b9ffcd9f558301422ffa0feb98c8b54b52e8dbdda4bb767baa240bea7ce646e` |
| Native report | `e1e42805da4bbb12ba506b7c60670a80d25898bd534cea72295f7ecf721ac8d2` |

CAD-Recode reproduces all 968 C16 rows by stem and source hash. The same
938 programs build, with 916 raw agreements and 22 unclassified outcomes.
The same 30 programs return `OpDegenerateError` with identical refusal
records. The fidelity and oracle archives match C16 byte for byte. The
profile-vertex reduction passes five sandbox runs against its pinned oracle.

| CAD-Recode replay | SHA-256 |
| --- | --- |
| Fidelity archive | `a599ed4e17753847325970fa24eb0ff6f005b4c8bc385597dd1f0c1be6c8ede0` |
| Oracle archive | `023832778e951a7901c1ba1c75d6f11ad0bf83b94266156bec4cbca6b3989bd3` |
