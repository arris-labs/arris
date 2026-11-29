# BenchCAD bucket rim contacts

The [pinned BenchCAD corpus](https://github.com/arris-labs/arris-gym/tree/1d577e97620336a122099bce4d01f66d7b4abe82/tests/fixtures/c2/benchcad)
supplies all six source programs. Their SHA-256 values agree with both
the pinned fidelity rows and the pinned oracle rows. The prefix replay
used [runner `fe5a8446`](https://github.com/arris-labs/arris-gym/tree/fe5a8446823e3e9d144b012dd5b1fc7a4d59708e),
the Arris wheel from `2afe0df1` recorded in the
[collar replay](benchcad-shaft-collars.md#final-39-row-replay-and-independent-measurements),
four sandbox workers and a 240 s deadline. The trace used Arris
`0ce5007e` and each prefix's native body bytes.

## First failing union

Every source revolves the profile at lines 4–12. The two box unions
span lines 13–17 and 18–22. The stems are
`bucket_<ID>_s20260505`. The `Hole` face in the table is the original
program ID. Native read-back assigns fresh arena IDs.

| ID | Program SHA-256 | Line 13 union | Line 18 union |
| --- | --- | --- | --- |
| 013450 | `43b7db7607692ab8495728978ac6fa0b1c0328a03e94ae888c500cd4fc1f410d` | −X, Hole `f9` | +X, unreached |
| 000109 | `85927b0b2db78263b841841614b5c8786dddf1fc38c41004b570097fe935b0b5` | +X, passes | −X, Hole `f17` |
| 000303 | `c50827adfaef020247ba3f396fb6ccb96daed21e8ba51542491489fa733acfba` | +X, passes | −X, Hole `f19` |
| 015785 | `d6d1efbf92a5ba35e51d2e93ae96750cd51eb439501225ee065a251352c2fe17` | −X, Hole `f9` | +X, unreached |
| 016049 | `bf00657984ee5c08796c652e7faf538b89548d2ab29346636e0a5cfdbdafd1bc` | +X, passes | −X, Hole `f17` |
| 016164 | `eb78f91833aa04604b0fda73aebb5dfda06269fd001dfaf62fcbf898cec74791` | −X, Hole `f9` | +X, unreached |

After native read-back every operand passes Full with zero unchecked
rows. The cup has 4 vertices, 6 edges, 5 faces and 6 loops. Each box
has 8 vertices, 12 edges, 6 faces and 6 loops. The three passing
first unions have 13 vertices, 19 edges, 11 faces and 12 loops on
two genus-zero shells.

## First wrong incidence

All six negative-X unions show the same sequence in
`boolean::interferences` and the box cap's written chart. The
receiving rectangle has `u ∈ [0, w]`, `v ∈ [0, d]`, where
`w` and `d` are the box's X and Z widths. Its inner edge is
at `u = 0`. The outer rim lies on the circle centered at
`(-R, d/2)` of radius `R`, and the two caps have the same
effective normal. The two edge-on-face hits and the coplanar edge
crossing coincide at `(-R, H, 0)` in space. The tangent is exterior
to both trims, so the hits make no section vertex, pave, section
edge or common block.

The rim block covers `[0, 2π]` from the seam at `+X`. Its
midpoint projects to `(0, d/2)` in the box cap. The domain reports
`Boundary`. The cap polygon's winding rule accepts that boundary
point, and `boolean/pave/coincident.rs::image` admits the entire
rim as a two-sided image. Both quarter parameters report
`Outside`, and the circle lies at `u < 0` except at the isolated
touch. The positive-X controls place the touch at the rim's seam,
with the midpoint away from the box, and have no image. A native
read of the positive-X result still reproduces the negative-X fault.

On the negative-X cap the original rectangle walks once
counterclockwise. The circular image walks in each direction as a
single half-edge with a twin. Both directions start at the seam at
`(-2R, d/2)`; their cycles share that node with each other, and
neither shares a node with the rectangle. The rectangle's winding
about that node is zero. The clockwise cycle has no eligible
outer, so `SplitFault::Hole` reports the invalid subdivision.
The six receiving faces are planar with no periodic translates.

## Oracle and reduction

The pinned runner's Open CASCADE builds pass `BRepCheck_Analyzer`
for all six first unions and original programs. Reading their STEP
back in Open CASCADE gives two solids with 11 faces after the first
union and three solids with 17 faces after the second. Every solid has
one valid shell with Euler characteristic 2. Each final STEP has one
5-face cup shell (5 vertices, 7 edges, 6 loops) and two 6-face box shells
(9 vertices, 13 edges, 6 loops each). The source contacts are within the
touching-lump contract in ADR-0088 and ADR-0090.

The reduction `benchcad-bucket-rim-midpoint` removes the other box and
the cup cavity, then shrinks the lower radius to zero. The round
dimensions give a two-face cone and a unit-radius rim at `y = 2`.
The exact contact is `(-1, 2, 0)`. Both operands pass Full and the same
boundary test admits rim `e2` on box cap `f6`. Moving the box
outward, lowering its cap, or putting it on the rim's seam side
clears the refusal. Putting its underside on the rim plane also
clears it and exercises the opposite-normal point contact instead.
The coincident image pass uses the exterior edge–edge hit to classify
its source block when the midpoint lies in the receiving trim band. The
promoted reduction passes the corpus stages for topology, measures,
probes, provenance and STEP read-back. It also passes Full after native
read-back and replays to the same dump and provenance.
[ADR-0109](../../../docs/adr/0109-an-exterior-trim-touch-places-no-image.md)

The oracle record gives
volume `4.094395102393195`, area `20.16640738463052` and four probe
classes. Its valid two-shell result shares the contact vertex in
memory, giving 11 vertices and 16 edges. STEP writes one copy per
solid, giving 12 vertices and 16 edges. In either representation each
shell has Euler characteristic 2. Keeping the two unchanged Arris
shells gives 10 vertices and 14 edges with the same 8 faces and two
genus-zero lumps.
[Oracle record](../boolean/benchcad-bucket-rim-midpoint/expected.json)

The [offset rim reduction](../boolean/benchcad-bucket-rim-offset/fixture.json)
uses a radius of 20 and turns the cone seam so the midpoint stays in the
trim band at displacements of `5e-8` and `1.5e-7` from the hit. The
larger displacement reproduces the orphan hole under the original
midpoint-to-hit test at an edge tolerance of `1e-7`. Both placements now
match the oracle's two solids and pass Full after native read-back. The
cut retains the cone's trims and common returns `Empty`.
[ADR-0110](../../../docs/adr/0110-an-exterior-trim-touch-decides-its-block.md)

## Chained frustum cases

The frustum reduction keeps the cavity and both boxes. A round profile
gives a base radius of 1, rim radius of 2 and height of 3. It fuses
the positive box first, writes the result to native body bytes and
reads it into a fresh model for the second fuse. The corpus checks
Full, including zero unchecked rows, and compares counts, measures and
probes after the second result's native read-back.

| Second fuse | Rim and box edge tolerances | Gap | Coincident trim result | Final lumps |
| --- | --- | --- | --- | --- |
| [Contact](../boolean/benchcad-bucket-frustum/fixture.json) | Default for both | 0 | One exterior touch, no image | 3 |
| [Clearance above tolerance](../boolean/benchcad-bucket-clearance/fixture.json) | `1e-7` each | `4e-7` | No hit or image | 3 |
| Clearance within both tolerances | `1e-7` each | `5e-8` | One exterior touch, no image | 3 |
| Clearance within only the box tolerance | `1e-7`, `4e-7` | `2e-7` | One exterior touch, no image | 3 |
| [Overlap](../boolean/benchcad-bucket-overlap/fixture.json) | `1e-7` each | `−0.03125` | Two trim crossings and images | 2 |

The contact variants put the seam at either rim contact. Moving the
seam exchanges which box inherits a copy of the rim vertex. A 31° turn
and translation of all three operands preserve the volumes and
contacts. At the seam, provenance records both copies of the rim
vertex. At the opposite midpoint, the exterior trim contributes
neither a section vertex nor an image. In the overlap case, the
cup and negative box share a lump, and both incident edges report
generated section vertices.

The face count and number of lumps agree with Open CASCADE in every
case. Open CASCADE imprints both exact trim contacts and the clearance
within its own tolerance. In the contact and clearance cases, Arris
splits a box edge only at the seam contact and gives each shell its own
rim vertex there.

## Final 39-row replay

The pinned runner `fe5a8446823e3e9d144b012dd5b1fc7a4d59708e` replayed
the slice selected from BenchCAD revision
`1d577e97620336a122099bce4d01f66d7b4abe82` with four workers and a
240 s deadline. The wheel was built from Arris
`c4ace3733f6bdd1f65f25f59768e323d3211e42e`. All 39 stems and source
SHA-256 values agree with the pinned fidelity and oracle rows.

| Replay identity | Digest |
| --- | --- |
| Wheel SHA-256 | `d49af08bc6f348b296a5313410c5af4456b9e2784290682138f7868e5c30c255` |
| Fidelity table digest | `9a98b0e5535e20da20d226658b6721c98a9022fd7564e7d51138ff066734001c` |
| Oracle table digest | `5b67a88ac5cf6bc0c64e0694b4a8ace28efafafa6d6c1d80a8d08e0f245f5382` |

After the seam review fix, the same replay on
`cfe85c975b4f8d403278d999fd57e5cb93151341` used wheel SHA-256
`0467e8dcf525673e07b16de2d7cbbb21d6e5318a0422a19eff5afdd4f87c614f`.
The fidelity and oracle table digests are identical to those above.
All retained bodies, native measures and Open CASCADE prefix records
match the first replay.

| Programs | Count | Pinned runner verdict |
| --- | ---: | --- |
| Buckets | 6 | `ok / agree` |
| Shaft collars | 7 | `ok / unclassified` |
| Bearing retainer caps | 24 | `ok / agree` |
| I-beams | 2 | `arris_refusal / disagree` |

A second `Sandbox.run_many` with the same wheel, four workers and
deadline retained native bytes for both union results in all six
buckets. The first union runs the original program through line 17.
The second runs the complete source. All successful programs and all
six prefixes pass Full with zero unchecked rows after native read-back.

`arris_check::lumps` finds two lumps after the first union and three
after the second, all with one genus-zero outer shell and no voids.
The shells have separate edges and vertices. For each contact
`(±R, H, 0)`, the point classifier returns `On` for the cup and that
box and `Outside` for the opposite box when present. Each box's
nearest X plane is at the corresponding extreme of the rim, met only
at that point. The cup has `(V,E,F,L) = (4,6,5,6)`, the positive-X
box has `(9,13,6,6)` with the seam contact imprinted, and the
negative-X box has `(8,12,6,6)`. The first union therefore has
`13/19/11/12` for a positive first box and `12/18/11/12` for a
negative first box. All finals have `21/31/17/18`. Open CASCADE has
two solids and 11 faces after the first union and three solids and 17
faces after the second.

| ID | First union native SHA-256 | Second union native SHA-256 |
| --- | --- | --- |
| 000109 | `2a18c60eebb65ab8dfc383b9c2e4058d3550e6004e307b3b55fbdeb7489c8871` | `dcc5e29f9a2948e096a0075303dce93ee01fdb9f02407c1d0e4155d3ec57e3db` |
| 000303 | `46fa7ebbc4f95c22502b77fc5db9c59dba14f08fe1a079be8d956c6b840fa1a2` | `06b707fe81e630689c11970a8ebb92f062b1039ddd2ef1b6b4797171e2c7eeef` |
| 013450 | `2d952f1bea67ca86de96faf53dffeec0b8718dfa7dfd93cb4e1d6d088cd747a8` | `c205f92e2a8cfa6ceea8eae062f22b902635dcee4ac298df3453332858278248` |
| 015785 | `86f7035ddc5b612647caf4b92a1b64e18922652d5c76c4ea45a4da7a695c86da` | `33964d09a5ccf7d6a258bfab5e20378dce60750699731de9c72e1de433d30409` |
| 016049 | `928c9536cc3f097f398ca645ae8820c1bb7ce9a3b00f92c85233fae1eaeea33c` | `031c406030ae1485b2d5600f1d2a0c24a713411ad2ddf49839e503a597a01c9a` |
| 016164 | `f35520b5eaaa226e274347e7d4ea68bf7514343d4409809ce6185ff59cb04245` | `a773cf090d6d8ef7ce5bd2dc2181c1a74bb1e0e9a6a42f6c86e40c9af5ea53ac` |

The runner reports the following Arris measures after native read-back.

| ID | Union | Volume | Area | Centroid | Padded bounds |
| --- | ---: | ---: | ---: | --- | --- |
| 000109 | 1 | 817775.379111 | 217099.162472 | (0.5094688386, 74.74552789, -9.786982563e-17) | (-91.3000002, -2e-07, -91.3000002) to (100.3600002, 176.2800002, 91.3000002) |
| 000109 | 2 | 822122.985003 | 218858.534472 | (-2.265652686e-15, 75.21713276, -9.735226385e-17) | (-100.3600002, -2e-07, -91.3000002) to (100.3600002, 176.2800002, 91.3000002) |
| 000303 | 1 | 685888.507501 | 265228.903649 | (0.3393455657, 65.75359949, 5.766815473e-15) | (-109.1000002, -2e-07, -109.1000002) to (115.3700002, 169.9800002, 109.1000002) |
| 000303 | 2 | 687962.310001 | 266355.010649 | (-2.707481387e-15, 66.034547, 5.74943191e-15) | (-115.3700002, -2e-07, -109.1000002) to (115.3700002, 169.9800002, 109.1000002) |
| 013450 | 1 | 616566.186905 | 155186.788038 | (-0.3055505022, 39.86543185, -5.361976234e-16) | (-104.5700002, -2e-07, -97.60000021) to (97.60000021, 105.1700002, 97.60000021) |
| 013450 | 2 | 618429.886841 | 156198.174238 | (-4.141353991e-15, 40.02896352, -5.345817386e-16) | (-104.5700002, -2e-07, -97.60000021) to (104.5700002, 105.1700002, 97.60000021) |
| 015785 | 1 | 155111.957084 | 82725.2115637 | (-1.074771693, 40.58999381, 4.632143311e-16) | (-67.5700002, -2e-07, -63.2000002) to (63.2000002, 95.0800002, 63.2000002) |
| 015785 | 2 | 157661.623533 | 84318.4441637 | (1.476774363e-15, 41.24664835, 4.557233386e-16) | (-67.5700002, -2e-07, -63.2000002) to (67.5700002, 95.0800002, 63.2000002) |
| 016049 | 1 | 344062.36973 | 161992.659478 | (0.7224529018, 52.32783709, -3.608241927e-15) | (-88.3000002, -2e-07, -88.3000002) to (97.4200002, 128.8000002, 88.3000002) |
| 016049 | 2 | 346739.182754 | 163217.532678 | (-4.028918367e-15, 52.83721683, -3.580386439e-15) | (-97.4200002, -2e-07, -88.3000002) to (97.4200002, 128.8000002, 88.3000002) |
| 016164 | 1 | 609038.385156 | 244478.038851 | (-0.7225830218, 90.95349863, 9.118267066e-15) | (-104.3800002, -2e-07, -98.40000021) to (98.40000021, 204.4500002, 98.40000021) |
| 016164 | 2 | 613378.860516 | 246577.097651 | (-1.13876101e-14, 91.6517314, 9.053743137e-15) | (-104.3800002, -2e-07, -98.40000021) to (104.3800002, 204.4500002, 98.40000021) |

For the buckets, compare volume and area relative to the larger
measure, centroid distance over the oracle diagonal, and the largest
absolute difference between corresponding bounds coordinates. Both
unions meet the limits of `1e-9` for the first three and `1e-6`
for bounds. The final deltas use the pinned oracle. The prefix
comparison runs Open CASCADE in the runner's locked oracle environment.
The largest first-union deltas are `2.68e-15` for relative volume,
`3.76e-16` for relative area, `1.95e-15` for centroid distance over
the oracle diagonal and `2.26e-7` for bounds.

| ID | Final relative volume delta | Final relative area delta | Final centroid delta / diagonal | Final bounds delta |
| --- | ---: | ---: | ---: | ---: |
| 000109 | 5.66e-16 | 2.66e-16 | 2.22e-16 | 2.05e-7 |
| 000303 | 1.52e-15 | 0 | 8.11e-17 | 2.25e-7 |
| 013450 | 1.13e-15 | 0 | 7.62e-17 | 2.12e-7 |
| 015785 | 2.22e-15 | 1.73e-16 | 1.45e-16 | 2.00e-7 |
| 016049 | 3.36e-16 | 0 | 5.42e-16 | 2.01e-7 |
| 016164 | 3.80e-16 | 2.36e-16 | 6.47e-16 | 2.13e-7 |

Each collar keeps its recorded Euler counts and one genus-1 shell.
Against the [approved independent measures and tight bounds](benchcad-shaft-collars.md#independent-integration-of-the-source-geometry),
the largest collar deltas are `1.95e-11`, `1.90e-11`, `1.80e-12`
and `3.89e-8`, in the same order as the table. Across the 24 retainer
controls the largest pinned-oracle deltas are `8.02e-16`,
`7.50e-16`, `7.11e-17` and `2.01e-7`.

Both I-beam refusals reproduce the pinned `OpInternalError`:
`kernel bug: the face arrangement is not a subdivision: a cycle of f36's arrangement does not turn once`.
Open CASCADE builds each as one solid with 27 faces.

| I-beam stem | Source SHA-256 |
| --- | --- |
| `i_beam_008928_s20260505` | `e9f6e27daaae05205ab5d38c679441ba9ea57456d835309d1018957e9fdae22e` |
| `i_beam_010860_s20260505` | `43d8d2d196e153b092830e29ff34d359bc56b72036f535690114248b81f3b91d` |

On the wheel's kernel revision, all 242 boolean corpus tests and all
179 tests in `boolean_prop`, `multi_tool_prop` and `cancel_prop` pass
with the default 256 cases per property. The tangent-boss fixtures
and Nightly chunks 359 and 617 reproduce their recorded refusals.
[Tangent-boss control results](../../../docs/BACKLOG.md#face-arrangement-is-not-a-subdivision-in-split-and-multi-tool-properties)
