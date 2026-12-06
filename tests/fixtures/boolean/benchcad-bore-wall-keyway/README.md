# Keyway tangent to the cylindrical bore below its rim chamfer

The [Gym program] drills a radius-2 bore in centred 20 × 20 × 10 stock,
chamfers the outer top edges and the bore's top rim by 0.5, then cuts a
through rectangle spanning `x = ±0.5` and `0 ≤ y ≤ extent`. At
`extent = 2.0` the far plane touches the cylindrical bore along
`(0, 2, z)` for `-5 ≤ z ≤ 4.5`. At 1.99 the far plane crosses the
cylinder twice within the width, and at 2.01 the far plane clears it.
The [chamfer-rim keyway] at 2.5 touches the top rim at a single point.

## Reproduction on Arris 43b39183

The [Gym program] is pinned at `abecaa23b8fc61ddcabf0a8d40d081c1c1f07e87`.
Set `.center(0.0, 1.0)` and `.rect(1.0, 2.0)` for the ruling contact.
For the 1.99 and 2.01 controls use centre literals 0.995 and 1.005 and
length literals 1.99 and 2.01. `Sandbox.run(program, dialect="cq",
timeout=60)` returned `ok` for both controls and `arris_refusal` at 2.0
with the message below.

```text
kernel bug: the face arrangement is not a subdivision: a cycle of f22's arrangement does not turn once
```

The locked Gym environment ran the release wheel built from Arris
`43b39183` with SHA-256
`353dbd7cb523b590b1e9a95273b7fc359114a2cae5be91ec062beffc1f13871b`.
All six operands passed Full with zero violations and zero unchecked
rows. The failing public cut left the model's native bytes identical.
The recipe uses a 12-unit box in place of Gym's through extrusion. The
cap placements differ, but both inputs give the same contact interval,
stock chart, section blocks and failing transition. The Rust recipe
operands also passed Full, and its failing cut preserved the native
model bytes.

## Paves and arrangement

The bore face `-f17` is an inward radius-2 cylinder with origin
`(0, 0, 5)`, frame axes `(-X, +Y, -Z)` and axial range `[0.5, 10]`.
The chamfer face `-f22` is the cone with origin `(0, 0, 4.5)`, axes
`(-X, -Y, +Z)`, base radius 2 and half-angle π/4. Both seams are on
the negative X side and written at `u = 0` and `u = 2π`. In the cone
chart, the lower rim `e30` is written at `v = 0` in increasing `u`.
Its upper rim is at `v = 1/√2`. The far tool face `+f27` has positive-Y
normal and the support plane `y = 2`.

`boolean::interferences` reports cylinder–plane contact `t0` on pair
`p10`. Its range is `[0.5, 10]` along the line from `(0, 2, 5)` in
direction `-Z`. The contact contributes no section edge along that
range. The endpoint paves `v8` and `v9` occur on the bottom rim `e17`
and lower chamfer rim `e30`, both at edge parameter π/2. Their
world positions are `(0, 2, -5)` and `(0, 2, 4.5)` to rounding.
The bottom-cap section `c2` has blocks `s1` and `s2` meeting at `v8`.
The cone–plane section `c18` on pair `p14` has blocks `s7` and `s8`
meeting at `v9` at parameter zero. Blocks `s6` and `s9` join its
outside ends to the lower rim along the two tool side faces. On each
stock rim the other two paves, at parameters 1.31811607165 and
1.82347658194, are the side-face crossings at
`(±0.5, √3.75, z)`.

The first invalid decision is the angular order at the cone node
`(3π/2, 0)` for `v9`. With `δ = u − 3π/2` the section satisfies
`(2 + v sin(π/4)) cos(δ) = 2`. Its two rays therefore leave along the
rim tangent and bend into `v > 0`, with `d²v/du² = 2√2` there.
The fitted cone pcurve puts them about `4.187e-8` radians into
`v < 0`, outside the `1e-12` angular tie tolerance. The angular
sort records the following cyclic order.

| Entry | Ray | Recorded angle |
| --- | --- | ---: |
| `Stub(4)` | lower rim toward smaller `u` | π |
| `Out(11)` | `s8` toward smaller `u` | π + 4.187e-8 |
| `Out(10)` | `s7` toward larger `u` | 2π − 4.187e-8 |
| `Out(5)` | lower rim toward larger `u` | 0 |

On the failing tip both section rays sort outside the interior sector of the written rim.
Walking half 12 along `s8` back to the node finds `Out(11)` as its
reverse ray. Its clockwise predecessor is `Stub(4)`. The
`Entry::Stub` arm of `Arrangement::next` returns the fault before
`Arrangement::turns` runs. The native Gym operands have the same node
order and the same branch. The shape can have different entity indices
when other bodies share its arena.

## Exact cone–plane section

The section's 3D curve is an exact rational hyperbola. Its spatial
endpoint and derivatives place the west ray before the west rim stub
and the east ray after the east rim half in increasing angular order.
The `moved-seam` variant turns the drill half a revolution about Z.
Its bore and chamfer seams move from the negative X side to the
positive X side. The tangency and both endpoint incidences stay in
place. [ADR-0134] describes how the arrangement reads the directions.

There is one retained planar far wall through the tangent ruling.
Its bottom and chamfer trims each include a vertex at a contact end.
The Open CASCADE recipe includes a straight edge between those vertices
and splits the far wall into two faces. Both models have one shell
and genus one.

## Oracle records

[The recipe's Open CASCADE record](expected.json) includes the contact
in both charts. [The control recipe](../benchcad-bore-wall-keyway-controls/fixture.json)
keeps the original crossing and clearance count assertions.
[The pinned Gym oracle rows](oracle.json)
come from `python tools/oracle_run.py --workers 2 --timeout 60` with
CadQuery 2.3.0 and Open CASCADE 7.9.3.0. Their source and STEP digests
identify all three runs. The recipe and Gym runs agree on volume, area
and centroid within the fixture tolerances. The Gym programs apply
CadQuery's cleanup and have their own face counts.

| Extent | Arris V/E/F/L/S | Open CASCADE recipe V/E/F/L/S | Gym oracle faces | Probe classes |
| --- | --- | --- | ---: | --- |
| 1.99 | 27/43/18/20/1 | 27/43/18/20/1 | 17 | In / In |
| 2.00 | 25/39/16/18/1 | 25/40/17/19/1 | 15 | In / Out |
| 2.01 | 23/37/16/18/1 | 23/37/16/18/1 | 15 | Out / Out |

## Provenance and interruption

The public Rust cut of the exact recipe records the far wall as generated
from the far tool face. The stock side at `x = -10` is kept with its
original handle. The complete provenance record passes the audit.

The successful cut made 1,027 caller polls. Both the caller poll and the
budget interrupted the cut at step 1,026, leaving the full native model
byte-identical to its input. Retrying on that same model reproduced the
uninterrupted body's handle, provenance and native model bytes.

## Release-wheel acceptance

The release wheel was built with `maturin build --release --locked`
from Arris `a2a9a327bbf60f032720e05cd62ecb2531789997`.

| Wheel | SHA-256 |
| --- | --- |
| `arris-0.14.0.dev0-cp310-abi3-manylinux_2_34_x86_64.whl` | `81dcf0b2681c54f6ccde9990f940149f1717d14a297df128260c0fd4c8350800` |

The [candidate reports](candidate.json) record the source and native
body hashes, Euler counts, Full results, measurements and signed oracle
deltas for each of the three complete Gym sources. All three sandbox
runs built and passed Full before and after native read-back with zero
violations and zero unchecked rows. The maximum absolute deltas were
`4.654e-13` relative volume, `2.583e-12` relative area, `1.773e-12`
per centroid coordinate and `2.001e-7` per padded body bound. A fresh
locked oracle run reproduced all three program and STEP hashes and
measurements in [the pinned rows](oracle.json). Open CASCADE's solid
classifier confirmed all six classes at `(0, 2.005, 0)` and
`(0.25, 1.995, 0)`.

The [42-row C16 BenchCAD replay] used Gym
`fe5a8446823e3e9d144b012dd5b1fc7a4d59708e` and BenchCAD
`5919f578ab09ec283603a082fab07c7639ab56eb`. Every verdict and source
hash matched C16. The 33 agreements and nine independently accepted
rows passed Full after native read-back with zero violations and zero
unchecked rows. The fidelity rows and native reports matched the
previous [chamfer-rim keyway replay] exactly.

| BenchCAD replay input or output | SHA-256 |
| --- | --- |
| 42-row slice | `05ef942843acdc1a147d6266d0ebaad05089fc4cd94f53da007268bed9745c5c` |
| Pinned oracle archive | `dbe87e0dc897e0d2eaf505a34a26f5503a4f2b1c24a4d5abefff78fc58961a8d` |
| Pinned baseline fidelity archive | `1ecd08b9e7134af41ee5ec0e62b4dbfa22c81867f494f372810de3ccdefc6620` |
| Replayed oracle table digest | `7b9ffcd9f558301422ffa0feb98c8b54b52e8dbdda4bb767baa240bea7ce646e` |
| Candidate fidelity table digest | `a62c0699c319ee9be5ef401f4e585dc6f0aa8b74270a1a75344ffd2ecdcc0fec` |
| Native Full reports | `3552910ea84b961d0a46cca050368e8e8b78f4f5c51ee03de17695148978283c` |

The same wheel passed the [pinned CAD-Recode replay] with Gym
`90051d8c7f3f08ebb36f6a6a1c92ac60a042d84e` and the CAD-Recode validation
split at `17d554bbc50a23de6cf6a742a3e0ed867f000153`. All 968 rows
matched C16 by stem and source hash, with the same 938 builds, 916
agreements, 22 unclassified outcomes and 30 `OpDegenerateError`
refusals. The oracle built all 968. The profile-vertex reduction
matched its pinned oracle in all five sandbox runs. Against C16,
25 rows had changes in measured oracle deltas, up to `1.862e-11`
in relative volume, `7.681e-12` in relative area and `2.957e-12` in
normalized centroid.

| CAD-Recode replay input or output | SHA-256 |
| --- | --- |
| Oracle archive, pinned and replayed | `023832778e951a7901c1ba1c75d6f11ad0bf83b94266156bec4cbca6b3989bd3` |
| Replayed oracle table digest | `8d28ce1199f0b98f0878bdd63789fcfed2ee2e2648178b9a7289b17f2c1f195f` |
| Candidate fidelity archive | `1a3d6bd1f2358e91327b0b418e5ce03f9925744a584a2becc75d5bf57210552c` |
| Candidate fidelity table digest | `e95cb43f1f4b7c85e8da6283f6bfbd88797d240d49cde2dfb20514bd614f7697` |

The focused kernel corpus passed all nine tests with the oracle cache
off. The Rust tangency properties and cancellation suite passed all
14 tests at 256 property cases, and the Python tangency suite passed
all 27 tests.

[Gym program]: https://github.com/arris-labs/arris-gym/tree/abecaa23b8fc61ddcabf0a8d40d081c1c1f07e87/tests/fixtures/regression/cq-keyway-tangent-to-bore-chamfer-rim
[chamfer-rim keyway]: ../benchcad-tangent-keyway/README.md
[ADR-0134]: ../../../../docs/adr/0134-an-exact-conic-orders-a-section-in-the-cone-chart.md
[42-row C16 BenchCAD replay]: ../../blend/benchcad-sprocket-point-contact/README.md#pinned-42-row-replay
[chamfer-rim keyway replay]: ../benchcad-tangent-keyway/README.md#c16-continuity
[pinned CAD-Recode replay]: ../fuse-pull-handle-cylinder-tangency/README.md#cad-recode
