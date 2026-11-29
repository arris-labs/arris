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
The coincident image pass now uses the exterior edge–edge hit to
classify the midpoint, as described in ADR-0109. The promoted reduction
passes the corpus stages for topology, measures, probes, provenance
and STEP read-back. It also passes Full after native read-back and
replays to the same dump and provenance.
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
