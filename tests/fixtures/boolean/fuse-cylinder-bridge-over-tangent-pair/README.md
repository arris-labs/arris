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
[ADR-0133](../../../../docs/adr/0133-share-a-cylinder-bridge-ruling-with-an-inherited-seam.md) ·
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

Each passing control has one genus-zero shell and one lump. The measures
and probes agree with the oracle before and after native read-back,
with zero Full violations and zero unchecked rows.

The exposed offset is an ignored regression for the `TangentContact`
refusal required by ADR-0088 when one lump retains a tangent ruling.
Arris currently builds with 14 vertices, 29 edges, 17 faces and 17 loops
in one genus-zero shell. At the exposed ruling, both coedges use the left
wall's seam, and the contact lies in the right wall's interior. Full
passes with zero violations and zero unchecked rows before and after
native read-back. The measures and probes agree with Open CASCADE in
both builds. Open CASCADE imprints the ruling on both walls, splitting
the right wall and its two cap rims at the existing contact endpoints.
It reports 14 vertices, 31 edges, 18 faces and 18 loops, with four uses
of the ruling and Euler characteristic 1 in a single shell. Arris's STEP
reader reports `not a closed shell` on that export. Open CASCADE reads
Arris's STEP and confirms the measures and probes with Arris's trim counts.
[Regression oracle](../../regression/fuse-cylinder-bridge-over-tangent-pair-exposed/expected.json)

The counted budget test exercises the four passing controls. The exposed
offset has its own budget interruption test. The caller-poll test covers
both operand orders of the repaired path. The interruption tests check the
input model's native bytes after rollback.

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

The acceptance wheel (`0.14.0.dev0`, Maturin 1.16.0) is built from Arris
`9b428dde59d697d8d6c55fec32c82b9244f28ead` and has SHA-256
`926605e316e6622a3cbd8513ebc30d057ea73081cbc291a78abadcffa9b8d513`.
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
oracle's area and centroid, one shell and genus zero. The scratch
checkout's expected record is restored to the pin after the run.

## Frozen Gym prediction

The full Matched GPT-6 Luna replay uses the same wheel, pinned Gym,
and `lobed_knob_008476_s20260505` program. It runs `prepare-matched
--include-api-arms` and then `replay --record-id lobed_knob_008476_s20260505`
against the prepared `gpt-6-luna` bundle. Each built prefix has zero Full
violations and zero unchecked rows before and after native read-back.
Volume, area, centroid and bounds agree with the locked oracle at each
of those stages. The maximum relative volume and area deltas are
`3.83e-16` and `1.43e-16`. The maximum centroid delta divided by the
bounding-box diagonal is `9.94e-17`, and the maximum absolute bounds
delta is `2.00e-7` from tolerance padding.

| Last operation | Arris outcome | Arris / oracle faces | Oracle volume | Oracle area |
| --- | --- | --- | ---: | ---: |
| Fuse the tangent pair | Two separately owned genus-zero shells and lumps | 6 / 7 | 0.29059732045705583 | 3.110176727053895 |
| Fuse the third lobe | One genus-zero shell and lump | 14 / 14 | 0.3830973204570558 | 3.3601767270538963 |
| Fuse the fourth lobe | One genus-zero shell and lump | 21 / 21 | 0.47559732045705577 | 3.6101767270538963 |
| Fuse the boss | One genus-zero shell and lump | 23 / 23 | 0.49329077028207374 | 3.831344849866617 |
| Cut the bore | Gym raises `UnsupportedApi: Solid.cut(Solid)` | — / 24 | 0.4763261699526887 | 4.248391274630662 |

For the tangent pair, Open CASCADE splits the right cylinder's wall at
the contact ruling into two half cylinders. Arris keeps one cylindrical
wall per lump. The later successful stages have the same face counts
as the oracle.

| Stage | Program SHA-256 | Oracle STEP data SHA-256 |
| --- | --- | --- |
| Tangent pair | `7dc805efbd66db0fc936968698058d062d47f842fc538d5322b4ca0e1c7e50cd` | `ad7af73daf679b4074cd9a57ca1a215b240d654c80d8b2c8690978ab9c92b362` |
| Third lobe | `558b807dfda5ea0b033ce7625af1b95bee154910bab700c66c8c57c43b802cc5` | `ae89fdd5dbcc0f75ac31ba0857845e58981df6fb88dc0b0e21108c49226861bc` |
| Fourth lobe | `893e6510eddbadd1b7162e98a6aae46b389068a2ac1fc780311d42b6597f61c6` | `8380848c89bcf3de3a4dcc9d5860786f04e453494cae4d84f990dbc9357c2cd8` |
| Boss | `998961f2a347a84e331ffeecdf0dde2479c80184e2dd58be823c3927fc144a1d` | `c3457313bc252a531347b0ed08275c9e4e9fa278a02b5503f138731e2b1e5b82` |
| Bore | `18b9a4a7c331d59f02089fc8851cf2b7d4cf9a0aa399e5dd70d0607270e09bdc` | `cea5d732d07f0b173654f431bde349ea559ffa8a0542d14d2482bf9b0061123c` |

The bore cylinder builds and the call on line 20 stops program
execution. Gym reports `unsupported_api` for both program and score,
with reward −1.0 and zero paired scores. The upstream row is scored
with voxel IoU 0.0. Gym records no geometry or voxel IoU. The previous
replay reports an `arris_refusal` at the second fuse, with reward −0.5
and zero paired scores.
[Previous Gym replay](https://github.com/arris-labs/arris-gym/blob/901a1cffee90df1e6acbf6dd4b1e04e9e54bc3e2/tests/fixtures/benchcad-vision2code/solid-fuse/replay.json)

| Scoring identity | SHA-256 |
| --- | --- |
| Frozen target STEP file | `92c7cd38557339d48dba694b9f219f60da6c44e0a61de4c358b05970797ba8a2` |
| Gym score table digest | `197f12340848726a94fcd5535367914244e489f5717daaf5d23885adc85a7657` |
| Comparison digest | `f22e5319b42f88ca20aa5928620084679a1b4c6e591a1d885344f3efd70db9d1` |

## Reviewed acceptance

Arris `7dc8ef86b2ab910e0ba64a77670fb075c242d4bd` passes the full gate
including 3,397 workspace tests, all 274 uncached boolean corpus tests,
and all 1,102 `arris-ops` tests with the `parallel` feature. The
exposed-offset test moves to the ignored regression corpus. Running it explicitly still reports
a built body where the test requires `TangentContact`. The reviewed
production source matches the acceptance wheel's source, including the
Rust and Python binding crates.

## C16 continuity

The acceptance wheel replays the
[C16 pins](../fuse-pull-handle-cylinder-tangency/README.md#c16-continuity-replay).
All 42 BenchCAD native bodies pass Full with zero violations and zero
unchecked rows. The same 33 agree with the frozen oracle and the same
nine meet their approved independent comparisons. Source and native body
hashes match C16. Fourteen fidelity rows differ from C16 in their measure
deltas. The fidelity table and native report match the preceding
[wing fillet retirement](../../blend/benchcad-wing-fillet-corner/README.md)
at Arris `3d7cc27e`.

The 968 CAD-Recode rows match C16 by stem and source hash. The same 938
builds give 916 raw agreements and 22 unclassified outcomes. The same 30
`OpDegenerateError` refusals retain identical refusal records. The
profile-vertex reduction passes five sandbox runs against its pinned
oracle. Twenty-five fidelity rows differ from C16 in their measure
deltas. The CAD-Recode archives match the wing fillet replay byte for byte.

The script corpus tree `332f2b894a0f70c8403dd497981bf9c45085ec1a`
builds 70 of 71 stages across 18 parts. The torus shell returns the
same `SurfaceCollapses` refusal. All 22 Python script corpus tests pass
on the acceptance wheel.

All 275 boolean corpus tests pass with `ARRIS_ORACLE_CACHE=off`,
including the equal-height tangent-cylinder fuse, both box joins, the
dovetail and the box-and-upright cases. The boolean and multi-tool
properties and cancellation suite pass all 176 selected tests. The
C16 replay passes all eleven tangent-boss and both tangent-bore Nightly
chunks at 5000 cases with their original seeds, the 31 focused C16
fixtures, all four pull-handle fixtures, the two multi-tool tangent-contact
tests and the exhaustive operation cancellation test.

| Replay identity | SHA-256 |
| --- | --- |
| BenchCAD fidelity table digest | `ba9e15bc3fad0e9607ffed873f58dfbdad2f0beb385be4e2e6a7c47124bee1a8` |
| BenchCAD oracle table digest | `7b9ffcd9f558301422ffa0feb98c8b54b52e8dbdda4bb767baa240bea7ce646e` |
| BenchCAD native report | `dcb7d9db46ed0cba22b9f59ed893873eb768cbcb493b73eafce53b3236ba5aa4` |
| CAD-Recode fidelity archive | `1a3d6bd1f2358e91327b0b418e5ce03f9925744a584a2becc75d5bf57210552c` |
| CAD-Recode oracle archive | `023832778e951a7901c1ba1c75d6f11ad0bf83b94266156bec4cbca6b3989bd3` |
