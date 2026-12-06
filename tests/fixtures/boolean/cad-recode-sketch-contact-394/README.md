# CAD-Recode sketch contact 394

## Captured pair and first refusal

The [prefix audit](../tangent-sketch-cut-from-bottom/README.md#cad-recode-prefix-audit)
isolates the right-hand extrusion of stem 394 at source span
`3:127–261`. Capture the two prisms made by the sketch fold immediately
before its interference query. The stock has arcs from `(24, 17)` through
`(28, -3)` to `(25, 17)`, then through `(25, 18)` to `(24, 17)`.
It runs from `z = -9` to `17`. The rectangle is
`[24, 29] × [-2, 17]`, extruded from `z = -35` to `43`.
The reduced recipe reproduces the captured operands and their paves with
the same entity ids. Both operands pass Full with zero unchecked rows.

| Stock face | Axis origin | Radius | Angular trim | Height trim |
| --- | --- | ---: | --- | --- |
| `f2` | `(24.5, 6.7, -9)` | 10.312128781197 | `[1.619301939035, 7.805476021734]` | `[0, 26]` |
| `f3` | `(24.5, 17.5, -9)` | 0.707106781187 | `[-0.785398163397, 3.926990816987]` | `[0, 26]` |

Both charts use the world axes. At the arc join the same stock edge
`e4 [0, 26]` has a pcurve on the low angular boundary of `f2` and
the high angular boundary of `f3`. Tool walls `f8` (`y = 17`) and
`f9` (`x = 24`) share `e17 [0, 78]`. Its paves at `26` and
`52` are the same section vertices as the two ends of `e4`. All four
plane–cylinder pairs cross along that ruling on their supports, and it
falls on the written boundary in all four trims.

The pave has 20 hits, 10 section vertices and nine section edges.
It records five coincident edge–face pairs and zero common blocks.
At `(25, 17)`, the other stock join `e5` is imaged on `f8`.
At `(24, 17)`, the image of `e17#1 [26, 52]` enters the
arrangement of `f2` on its `e4` boundary pcurve. The two entries
tie in direction and curvature at a node. `pieces::split_face` refuses
with `TangentContact (+f2, +e4, +f8)` before selection can choose
pieces. Public common and cut hit the same refusal.
`query::interference` reaches the arrangement through
`boolean::common_probe` after the distance query puts the operands
within the model's tolerance. The scratch model never receives a common.

## Oracle results and independent shell probe

The common has one solid with seven faces, 15 edges and 10 vertices.
Its clipped major cylinder occupies the upper-right part of the tool
footprint between the caps. The small cylinder is outside the tool
interior. Neither operand contains the other.

The cut has two shells touching along `(24, 17, -9) → (24, 17, 17)`.
The six-face region keeps the major arc up to the upper intersection
with `x = 29` and follows the three surviving rectangle sides back
to the join. The four-face region keeps the full small arc and the
chord at `y = 17`. Their separate volumes measured from the pinned
oracle STEP are `6253.945035500779` and `37.130528372545896`.
The oracle's STEP carries two opposite uses of every edge in each
shell. Its in-memory cut shares the contact edge and its endpoints
across the two solids.

The Full probe extrudes these regions independently, checks the two
rulings' separate edge and vertex ids, and inserts both shells into
one Solid. Each shell passes S2 and S5, and the Solid passes B1 with
two lumps and no voids. The whole body matches the cut oracle and
passes Full with zero violations and zero unchecked rows before and
after native read-back.

`expected.json` holds the independent Open CASCADE common rows.
`cut-expected.json` is generated with the same recipe and
`{"name":"result","op":"cut","target":"stock","tool":"tool"}`
as the final step. For that oracle, mark `analytic.occt_odd_euler`
with `Open CASCADE shares the contact ruling and its two vertices between the two solids.`.
The cut probe expectations are `in` for both lump interiors and
`out` for `removed` and `outside`. Neither recipe preassigns a
class to the ruling in the offset variants. Shifting the rectangle by
`(offset, -offset, 0)` puts the join inside or outside the tool.
Open CASCADE finds two separated cut solids for `offset = -0.01`
and a connected cut for `offset = 0.01`. A chart shifted by an integer
period leaves the default row's geometry and probe classes unchanged.

## Pinned baseline replay

The [pinned CAD-Recode replay](../fuse-pull-handle-cylinder-tangency/README.md#cad-recode)
uses Arris `0aff9ab90ebee6e3ef9bbe8a6f048715c3abfd23`, wheel SHA-256
`8a2fcd36f31dcdb4af8ac6a35edbf6acb56e137306f1687dcc87ba35f8c5c75b`,
and arris-gym `90051d8c7f3f08ebb36f6a6a1c92ac60a042d84e`.
Read stem 394 from CAD-Recode validation revision
`17d554bbc50a23de6cf6a742a3e0ed867f000153` (CC-BY-NC-4.0).
Both programs reproduced the typed Arris refusal in
`Sandbox.run(program, dialect="cq", timeout=60)`.
For the independent common, extrude the same stock and the extended
rectangle separately and intersect them in the CadQuery oracle.

| Program | Program SHA-256 | Oracle STEP data SHA-256 | Oracle volume |
| --- | --- | --- | ---: |
| Prefix | `a99f343cde6b0e61c76464dbbf3c487eac1942f2fe36e1f1156e93c7d10671a3` | `d80a76164e55ef1ba6bc40b765912e530183fb1cf6815de11470fac70bfe668f` | 6291.0755638739565 |
| Full | `0588039fe62c87ffc403b33cb051243920e367912d73f469287e0b2cdec64fe4` | `6b784521efa6a0f484b00dd5b8ad0394da0a61a5b13a0d9201035e47eb8aff21` | 15755.942581490403 |
| Common | `f8fc6a4c5a8319611de2cf15777870e7abfeb5f2cce11e832770ae16ea096a39` | `8bc2aa2d7433e1b5555debf8ffbbcac8e39afcfcdcb164aea0f9495bf3e1331f` | 2431.8457399030603 |

## Shared block and wheel replay

[ADR-0136](../../../../docs/adr/0136-share-the-axial-join-of-two-cylinder-trims.md)
records one common block between `e4#0` and `e17#1`. The independent
`e5#0` image remains on `f8`. The common has seven faces, 15 edges
and 10 vertices, and it records both source edges for the ruling.
The query reports overlap with both containment flags false. Its
volume, `2431.845739903061`, agrees bit for bit with the common.
Reversing the operands and shifting each cylinder's chart by one
period both preserve the oracle result. The common passes Full live
and after native body read-back on the exact pair and both offset
controls.

A box cut leaves a notched stock in the same model with an additional
face using `e4`. The stock, tool and notched stock pass Full. The public
interference, common and cut on the original pair still match the
default oracle rows with the notched stock retained.

The unequal-tolerance control doubles the tool's entity tolerances.
Displacing the tool along `x` by ±4 ulps at world coordinate 24
shares the block and the common passes Full. At ±256 ulps the two
supports remain distinct, even though the displacement is within both
edge tolerances. The positive displacement builds a Full-clean common.
The negative displacement returns `TangentContact` naming the stock
join in both query and common.

The Step 2 `maturin build --release --locked` wheel has SHA-256
`579fb13ca502c137867fca7d960371c3031fc821efcd2095f82730ef138e80fc`.
The pinned prefix and full stem both return `ok` in
`Sandbox.run(program, dialect="cq", timeout=60)`, with the source
and oracle STEP hashes above. Their native body SHA-256 values are
`538ec417bdc6558e620ac4ed0573ee1732ec1cdef341140c8b4b645ee085a1bb`
and `f5d85b9b8cd0460e2d7b3578e595a810fce0e657e287ed3bf83cece77982fdfb`.
Full reports zero violations and zero unchecked rows on both sandbox
bodies and on their native read-back. Running each program directly in
its own process also passes Full on the live body and gives identical
native bytes to the sandbox. The bounds differ from the oracle by at
most `2.001e-7` absolute.

| Program | Arris shells / faces | Arris volume | Arris area | Relative volume / area error | Normalized centroid error |
| --- | --- | ---: | ---: | --- | ---: |
| Prefix | 2 / 10 | 6291.0755638739465 | 3238.545596952704 | `1.555e-15 / 1.777e-15` | `1.443e-15` |
| Full | 4 / 19 | 15755.94258149041 | 7126.386211016312 | `4.441e-16 / 6.662e-16` | `2.154e-16` |

## Cut incidence and provenance

The public cut matches the independent cut measurements and probe
classes on all three rectangle positions and with the cylinder charts
shifted by one period. The default cut keeps two
lumps with a separate edge and two separate vertices per shell at
`(24, 17, -9) → (24, 17, 17)`. Its counts are 12 vertices, 18 edges,
10 faces and two genus-zero shells. Open CASCADE's in-memory compound
counts one fewer edge and two fewer vertices because it shares the
ruling across the shells.

The common records its one ruling as modified from both `e4` and
`e17`. The cut records both copies as modified from `e4` and generated
from `e17`. In the common, each endpoint of `e4` maps to the
corresponding endpoint of the ruling. In the cut, each maps to the
corresponding endpoint in both shells. Both results preserve their
provenance records through native body read-back.

The pinned prefix has contact edges `e23` and `e24` live and `e5`
and `e6` after native read-back. The live endpoint ids at the lower
and upper cap are `(v18, v21)` and `(v19, v22)`. After native
read-back they are `(v6, v9)` and `(v7, v10)`. Each edge has two
opposite coedge uses in its own shell. The direct cut of the pinned
operands produces the same native body as the prefix, with both
source edges and both source vertices mapped to their copies.
The [stem 565 control](../cad-recode-edge-vertex-contact-565/fixture.json)
keeps its two lumps. The
[left-edge cut](../tangent-sketch-cut-from-left/README.md) still gives
the typed same-lump refusal at the two source faces.

## Acceptance replay

The acceptance wheel pins Arris `78159b3ec584b3d1d7e4ddc45c9f754082d2c045`.
It repeats the replay from `2a0a5b50fd3cd28a04bd63780bb4acb37776d08a`
with the operand-local edge incidence fix. Both fidelity tables, the
oracle rows and the BenchCAD Full native reports are identical.
Both locked Gym environments install the same
`maturin build --release --locked` wheel,
`arris-0.14.0.dev0-cp310-abi3-manylinux_2_34_x86_64.whl`, with SHA-256
`ba16d4713b6e5031b24173d4922a4f285704fe0b40fd1495ff16422bce860f52`.

The prefix and full stem run via `Sandbox.run(program, dialect="cq", timeout=60)`
at the program hashes in [Pinned baseline replay](#pinned-baseline-replay).
CadQuery 2.3.0 with Open CASCADE 7.9.3.0 reproduces the pinned STEP
hashes for both programs and the independent common. The direct programs
produce the same prefix and full native body bytes as the sandbox, with
the hashes in [Shared block and wheel replay](#shared-block-and-wheel-replay).
The direct cut of the pinned operands produces the prefix's native bytes.
Both inputs and all four results pass Full live and after native read-back
with zero violations and zero unchecked rows.

| Result | Arris shells / edges / faces | Relative volume error | Relative area error | Normalized centroid error | Max. absolute padded bound delta |
| --- | --- | ---: | ---: | ---: | ---: |
| Common | 1 / 15 / 7 | `2.221e-16` | `4.441e-16` | `1.091e-16` | `2.001e-7` |
| Cut and prefix | 2 / 18 / 10 | `1.555e-15` | `1.777e-15` | `1.443e-15` | `2.001e-7` |
| Full stem | 4 / 33 / 19 | `4.441e-16` | `6.662e-16` | `2.154e-16` | `2.001e-7` |

Both orders of the interference query return `Overlapping` with both
containment flags false and volume `0x1.2ffb104d21123p+11`, bitwise equal
to the common's volume. The common and cut volumes sum to the stock
volume within `3.638e-12`. The cache-off reduction checks classification
on the contact ruling, in both lump interiors, and outside, as well as
the signed offsets, periodic chart, unequal-tolerance gaps, provenance,
and interruption with unchanged input bytes and deterministic retry.

### C16 continuity

The [42-row BenchCAD replay](../../blend/benchcad-sprocket-point-contact/README.md#pinned-42-row-replay)
uses Gym `fe5a8446823e3e9d144b012dd5b1fc7a4d59708e` and BenchCAD
`5919f578ab09ec283603a082fab07c7639ab56eb`. The candidate reproduces all
42 C16 source hashes and verdicts. The 33 agreements and nine independently
accepted rows pass Full after native read-back with zero violations and
zero unchecked rows. The fidelity table and native reports also match
the [366 retirement replay](../cad-recode-sketch-contact-366/README.md#c16-continuity)
byte for byte.

| BenchCAD input or output | SHA-256 |
| --- | --- |
| Slice | `05ef942843acdc1a147d6266d0ebaad05089fc4cd94f53da007268bed9745c5c` |
| Pinned oracle archive | `dbe87e0dc897e0d2eaf505a34a26f5503a4f2b1c24a4d5abefff78fc58961a8d` |
| Pinned baseline fidelity archive | `1ecd08b9e7134af41ee5ec0e62b4dbfa22c81867f494f372810de3ccdefc6620` |
| Oracle table digest | `7b9ffcd9f558301422ffa0feb98c8b54b52e8dbdda4bb767baa240bea7ce646e` |
| Candidate fidelity table digest | `a62c0699c319ee9be5ef401f4e585dc6f0aa8b74270a1a75344ffd2ecdcc0fec` |
| Native Full reports | `3552910ea84b961d0a46cca050368e8e8b78f4f5c51ee03de17695148978283c` |

The [968-program CAD-Recode replay](../fuse-pull-handle-cylinder-tangency/README.md#cad-recode)
uses the same wheel with the Gym and CAD-Recode revisions in
[Pinned baseline replay](#pinned-baseline-replay). Matching fidelity rows
to the 366 retirement baseline by stem and program SHA-256, stem `394`
changes from `OpDegenerateError` to an agreement. The other 967 fidelity
rows match exactly. The candidate builds 940 programs, with 918 agreements,
22 unclassified outcomes and 28 typed refusals. It reports zero checker
failures, internal errors or timeouts. All 968 oracle rows build and match
the baseline. The profile-vertex reduction matches its pinned oracle in
all five sandbox runs.

| CAD-Recode input or output | SHA-256 |
| --- | --- |
| Oracle archive, pinned and replayed | `023832778e951a7901c1ba1c75d6f11ad0bf83b94266156bec4cbca6b3989bd3` |
| Oracle table digest | `8d28ce1199f0b98f0878bdd63789fcfed2ee2e2648178b9a7289b17f2c1f195f` |
| 366 retirement fidelity archive | `a2686170f9cfee80798f89de25b0c1b622d070f7cb6323285b3ffdff3f681b91` |
| 366 retirement fidelity table digest | `edc5cd47b5435a2d3964ea645bfe25012c6adccbefd57193b95dd8dbf1f84fe2` |
| Candidate fidelity archive | `51aa5ed4dcd02d64ec00dfb07a6d59a5c91e710904ba070fb8fd2fea71224eef` |
| Candidate fidelity table digest | `35e10b931394d210c9580ad5c5e52d69599ba10fad50b7ab27017b1265a0aaae` |

The independent shell probe and all 13 focused cache-off corpus tests pass.
The B1 and touching-lump suites pass 17 and eight tests, respectively.
The Rust interference, tangency and cancellation suites pass all 53
tests, including exhaustive cancellation. The Python query suite passes
all 86 tests.
The full workspace gate passes on the same pin.
