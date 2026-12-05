# Fuse a cylinder across a tangent pair

Each cylinder has radius 0.25, height 0.74 and flush caps. The first
fuse leaves two separately owned lumps. The third cylinder overlaps
each with a lens of area `r²(π/2 − 1)`. The union has volume
`h r²(2π + 2)` and lateral area `4πrh`, from two exposed 270° arcs
of the original walls and the 180° arc of the bridge. The
[corpus oracle](expected.json) records the measures, counts and probes.

## Baseline trace

The first fuse's pave model has one tangent contact `t0` on
`(0, 0, z)` over `[0, 0.74]`, with endpoint hits at the flush rims.
Those hits are contact evidence. There are zero section vertices,
section edges, images and common blocks. The result passes Full with
two lumps, `s3` and `s4`, each with its original three faces, three
edges and two vertices. The contact is interior to the right wall
`f1` at `u = π` and lies on both written trims of the left wall's
seam `e4` at `u = 0` and `2π`.

Both operands of the second fuse pass Full. The coplanar cap pairs
produce the rim-crossing images and share the canonical paves `v1`
and `v3` at the ruling's ends. In the pave dump these paves have
five edge-on-face hits and two planar rim crossings each. The two
wall crossings on the old ruling both run from `v1` to `v3` in
the +Z direction.

| Pair and curve | What the decomposition puts on the ruling |
| --- | --- |
| `p3`, right wall `f1` and bridge wall `f7` | `c3` becomes section edge `s0`. The two charts write `u = π` and `u = 3π/2` with increasing axial parameter. |
| `p10`, left wall `f4` and bridge wall `f7` | `c8` follows the existing seam block `e4#0`. The two seam trims remain a period apart in the left chart. Image `i8` writes `u = 3π/2` with increasing axial parameter in the bridge chart. |

The bounded 3D supports agree to rounding. The section line starts
at `(1.39e-17, 6.94e-17, 0)` and the seam at `(0, 0, 0)`, with
the same +Z direction and range. The image and section arrive at
the same two nodes in the bridge chart with the same affine pcurve.
There is no common block. `edges_by_face` inserts both
`Section(0)` and `Sub(e4, 0)` on `f7`. The arrangement rejects
the two outgoing entries with angle `π/2` and zero chart curvature.

## Material at the ruling

The cross-section inequalities of the right, left and bridge discs
are respectively `x² + y² ≤ 2rx`, `x² + y² ≤ −2rx` and
`x² + y² ≤ 2ry`. Near the origin the bridge covers the +Y sides
of both old walls. The bridge wall on either side of the ruling is
strictly inside the corresponding old disc for sufficiently small
nonzero `x`. The retained boundary uses on the ruling are the
−Y portions of both old walls, sharing one edge with opposite
coedge directions. The coplanar cap trims meet those portions at
the same endpoints.

## Retained trims

Fuse uses the original seam as the representative. The result has
one ruling `e17` with opposite uses in the two old walls.
The right wall writes `u = π` and the left wall writes `u = 2π`.
The bridge wall has no retained use at the ruling. The fixture
checks the seam's modified image and traces all three wall sources
through both fuse records. The native round trip preserves the
second fuse's record and its Full verdict.
[ADR-0133](../../../docs/adr/0133-share-a-cylinder-bridge-ruling-with-an-inherited-seam.md) ·
[Dump](dump.txt)

The corpus and Open CASCADE agree on eight vertices, 20 edges, 14 faces,
14 loops, one shell, one solid and genus zero. The caps retain their
coplanar subdivisions at the lens rims. Four cylindrical faces remain,
including the two chart pieces on the right wall. The mesh check
uses a chord of 0.0001 to resolve the small circular arcs at the
existing relative volume limit.

## Controls

The joint pose rotates all operands by 31° about `(1, 2, 3)` and
translates them by `(0.125, −0.5, 0.75)`. The seam control rotates the
right, left and bridge seams by 19°, 37° and 61° about their own axes.
Both wall pairs then contribute section blocks. Ordinary section sharing
gives them one edge with three chart uses before selection. In the
result the two old walls use that edge in opposite directions. The
reversed case supplies the bridge as the first operand of the second
fuse. Both operand orders also use a native-read pair and bridge in a
fresh model and compare the results with the exact bridge oracle.

Moving the bridge center to `y = 0.24` puts the ruling inside the
bridge and separates the near crossings to either side of `x = 0`.
Moving it to `y = 0.26` again separates the near crossings. The bridge
overlaps both old walls and leaves the ruling on the boundary of the
slit. At mid-height, `(0, 0.005, 0.37)` is outside the union in that
slit. Both signed offsets also build in the baseline.

| Case and oracle | Arris V/E/F/L | Open CASCADE V/E/F/L |
| --- | --- | --- |
| [Joint pose](../fuse-cylinder-bridge-over-tangent-pair-posed/expected.json) | 8/20/14/14 | 8/20/14/14 |
| [Moved seams](../fuse-cylinder-bridge-over-tangent-pair-moved-seams/expected.json) | 12/25/15/15 | 12/25/15/15 |
| [Reversed operands](../fuse-cylinder-bridge-over-tangent-pair-reversed/expected.json) | 8/20/14/14 | 8/20/14/14 |
| [Covered ruling](../fuse-cylinder-bridge-over-tangent-pair-covered/expected.json) | 14/29/17/17 | 14/29/17/17 |
| [Exposed ruling](../fuse-cylinder-bridge-over-tangent-pair-exposed/expected.json) | 14/29/17/17 | 14/31/18/18 |

Each Arris result has one genus-zero shell and one lump. The measures
and probes agree with the oracle before and after native read-back,
with zero Full violations and zero unchecked rows. The exposed
ruling retains two uses on the left cylinder's seam and touches the
interior of the right wall. Full does not report that contact. Open
CASCADE imprints the ruling on both walls, splitting the right wall
and its two cap rims at the existing contact endpoints, and giving the
shared edge four uses. Its single shell has odd Euler
characteristic and Arris's STEP reader reports `not a closed shell`
on the oracle's export. Open CASCADE reads Arris's STEP and confirms
the measures and probes with Arris's trim counts.

The counted budget test exercises all five controls. The caller-poll
test covers both operand orders of the repaired path. Both interruptions
check the input model's native bytes after rollback.

## Frozen Gym prefix

[gym-prefix.py](gym-prefix.py) comes from Matched GPT-6 Luna
`lobed_knob_008476_s20260505` at Gym
`901a1cffee90df1e6acbf6dd4b1e04e9e54bc3e2`. The full program
SHA-256 is `18b9a4a7c331d59f02089fc8851cf2b7d4cf9a0aa399e5dd70d0607270e09bdc`.
The prefix retains all four primitive constructions and fuses only
the first three. Its SHA-256 is
`558b807dfda5ea0b033ce7625af1b95bee154910bab700c66c8c57c43b802cc5`.
[gym-prefix-oracle.json](gym-prefix-oracle.json) records the locked
CadQuery 2.3.0 / OCP 7.9.3.0 run through Gym's oracle worker. The
prefix has the same measures and STEP data hash as the Gym reduction.
[Frozen prediction](https://github.com/arris-labs/arris-gym/blob/901a1cffee90df1e6acbf6dd4b1e04e9e54bc3e2/tests/fixtures/benchcad-vision2code/matched/gpt-6-luna/predictions.jsonl)

The Arris wheel from `3d7cc27e5db8ad155d8a3bfead7352fe2b4ae5a3`
(SHA-256 `aa56c685322dfc859830adaeb16edbb489a29c59639a3d5234660a8bc36043cc`)
reproduces the second-fuse fault on both Gym programs. The native
model captured immediately before the prefix's second public
`Solid.fuse` has the same two section paves, the same written
chart traces and the same arrangement tie on `f16` between section
`s0` and the image of left-wall seam block `e13#0`.

The Step 2 candidate wheel has SHA-256
`533de7c11aff91d24a2ef75357aaba8f2442b173a21eba8c30260ada890971f4`.
The Gym reduction and prefix both build two shells after the first
fuse and one after the second. Both results agree with the locked
oracle before and after native read-back. The relative volume
difference is `2.90e-16`, the area difference is zero, the centroid
difference divided by the bounding-box diagonal is `4.28e-17`, and the
absolute bounds difference is `2.00e-7` from tolerance padding. Full has
zero violations and zero unchecked rows. The three lobe probes are
inside, the ruling probe is on the boundary, and the negative-Y
probe is outside.

At the pinned Gym commit, the regression pytest reaches a successful
body and raises `KeyError: 'area'` in the fixture comparison. Its
expected measures omit area, centroid, shell count and genus. The
same pytest passes in a scratch copy after supplying the locked
oracle's area and centroid, one shell and genus zero.
