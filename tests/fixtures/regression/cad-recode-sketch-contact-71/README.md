# CAD-Recode sketch contact 71

## Captured operands and first refusal

The [prefix audit](../../boolean/tangent-sketch-cut-from-bottom/README.md#cad-recode-prefix-audit)
isolates the extrusion at source span `3:2–728` through subtractive region 2.
In the pinned Gym sketch fold, capture the bodies from `_prism` just before
`model.interference`. The stock occupies `z = 28` to `−29`. The extended
tool occupies `z = 85` to `−86`. Both capture bodies pass Full with zero
violations and zero unchecked rows. The fixture's profiles and sweeps
reproduce the capture byte for byte in the native model format.

| Operand | Faces / edges / vertices | Volume | Axial edge | Incident faces |
| --- | --- | ---: | --- | --- |
| Stock | 21 / 57 / 38 | 203651.60263708743 | `e49 [0, 57]` | cylinder `f12`, plane `f13` |
| Tool | 15 / 39 / 26 | 102885.78372388212 | `e83 [0, 171]` | plane `f23`, cylinder `f35` |

The edge `e83#1 [57, 114]` reaches the same pave vertices `v0` and `v1`
as `e49#0`, at `(5, 18, 28)` and `(5, 18, −29)`. The curves both run
along `−Z`. The four supporting face pairs cross along this line,
and each of the four written pcurves uses the line as an axial boundary.
The 34 hits produce 26 section vertices and 26 section edges. The pave
records four coincident edge–face pairs and one image. Its
`e83#1` image from pair `f12 × f23` repeats the `e49` boundary on
`f12` without a common block. Both chart lines are axial at
`u = 1.63471578249493`.

The distance query reaches the contact. Rust `interference` and Python
`Model.interference` reach `common_probe` on a scratch model
([ADR-0055](../../../../docs/adr/0055-interference-is-distances-contact-and-commons-volume.md)).
Public `common` and `cut` go through the same pave and piece construction.
The first refusal is the direction and curvature tie in the arrangement
of `f12` before material selection, reported by all three operations as
`TangentContact (+f12, +e49, +f23)`. Each axial edge joins one plane and
one cylinder. The stock cylinder faces outward and the tool cylinder
faces inward. The seam and planar corner of
[ADR-0135](../../../../docs/adr/0135-share-a-cylinder-seam-with-a-tangent-planar-corner.md)
and the two cylinder trims and planar corner of
[ADR-0136](../../../../docs/adr/0136-share-the-axial-join-of-two-cylinder-trims.md)
cover different operand incidence.

## Common and cut verdicts

The common is the tool clipped to the stock's cap planes. Open CASCADE
traverses one closed shell with 15 faces, 39 edges and 26 vertices.
Every edge has two opposite uses. The stock retains material outside the
tool, and the extended tool has material past both stock caps, so both
containment flags are false. The Full probe extrudes the tool profile
at the stock heights and confirms the oracle measures and classifications.
The clipped prism passes Full before and after native read-back.

The cut has one shell with 34 faces and one four-use edge. This table
uses one-based face numbers from the in-memory CadQuery cut and angles
in the normal plane about the forward edge tangent `−Z`. At the
midpoint of the edge, each ray is the outward face normal crossed
with the oriented coedge tangent. Each material sector runs from a
reversed use to the next forward use
([ADR-0090](../../../../docs/adr/0090-a-shared-contact-is-copied-per-shell.md)).

| In-memory face | Cut boundary | Effective coedge | Angle (degrees) | Material sector |
| --- | --- | --- | ---: | --- |
| 8 | Stock arc | Reversed | −176.337684960 | North |
| 34 | Tool arc | Forward | −4.727987819 | North |
| 22 | Tool line | Reversed | 75.963756532 | South |
| 6 | Stock line | Forward | 108.434948823 | South |

The two cap faces, 4 at `z = 28` and 5 at `z = −29`, each meet all four
of these faces along ordinary two-use rim edges. The upper cap connects
faces 8 and 22 through edges 25 and 27. The lower cap connects them
through edges 41 and 56. Both caps thus reconnect the two material
sectors when the four-use ruling is omitted from the shell adjacency.
Each cap's outer boundary and its hole meet at the endpoint of the ruling.
The stock walls and the reversed tool walls also each form a connected
run away from the contact. The two radial pairs belong to one shell and
one lump. Copying their edge and endpoints into distinct shells as in
[ADR-0088](../../../../docs/adr/0088-lumps-of-one-solid-may-touch.md)
and ADR-0090 would require splitting material or leaving open rims.

The Full probe reconstructs this boundary independently from the stock
walls, reversed clipped tool walls and stock caps trimmed by the tool
rims. It finds the same radial directions and rim adjacency at each cap.
S2 reports the four coedges on `e49`. All other Full rows, including S5
and B1, are decided and pass for this reconstruction, with one outer
shell and no voids. The boundary has the oracle's 62 vertices, 95 edges,
34 faces and 36 loops. Volume and centroid from stock minus clipped tool,
area from the reconstructed faces, and all six padded extents agree with
the oracle. The classifier places `(5, 19, 0)` and `(5, 17, 0)` inside
the two sectors, `(6, 18, 0)` outside in removed material,
`(5, 18, 0)` on the contact, and `(4, 17.5, 0)` outside the stock.

## Offset controls and oracle regeneration

The common recipe's `opening` variant translates the tool by `−0.01`
along X. The tool opens the pocket through the stock wall, with material
still connected around the other side. The cut cap has one loop. The
`clearance` variant translates the tool by `+0.01`, leaving a bridge
of stock between the two sector interiors near the former contact.
The pocket closes within the stock boundary and the cut cap has two
loops. The baseline builds both offset commons and cuts with clean Full
reports.

The default and both offsets are in `expected.json` for the common
and `cut-expected.json` for the cut. The latter is generated with the
same profiles and sweeps, the final step
`{"name":"result","op":"cut","target":"stock","tool":"tool"}`, both material
probes set to `in`, the removed probe set to `out`, and
`analytic.occt_odd_euler` set to
`Open CASCADE uses the contact ruling four times in the one outer shell.`.
Generate each oracle with `tools/oracle/expected.py` on its recipe.

| Tool position | Common volume | Cut volume | Cut area | Cut contact probe |
| --- | ---: | ---: | ---: | --- |
| Exact contact | 34295.261241294036 | 169356.34139579334 | 35766.005530011425 | On |
| Opening | 34295.25625259246 | 169356.34638449486 | 35763.39697729068 | Outside |
| Clearance | 34295.261241294036 | 169356.3413957933 | 35766.00553001142 | On |

## Pinned baseline replay

The [CAD-Recode replay](../../boolean/fuse-pull-handle-cylinder-tangency/README.md#cad-recode)
uses Arris `e46b0d7973f00d13e67e8106c2781e0befe6f74a`, whose
`maturin build --release --locked` wheel has SHA-256
`46c5653581f1bd744c83cd0ddc5697e2359d1abe1e1c725a0399679c5c54acc9`.
Replay stem 71 from CAD-Recode validation revision
`17d554bbc50a23de6cf6a742a3e0ed867f000153` (CC-BY-NC-4.0)
in Gym `90051d8c7f3f08ebb36f6a6a1c92ac60a042d84e`.
The original and prefix both reproduce the typed query refusal in
`Sandbox.run(program, dialect="cq", timeout=60)`. The independent
CadQuery 2.3.0 and Open CASCADE 7.9.3.0 worker reproduces both pinned
oracle records. To measure the isolated common and cut, extrude the
stock at `z = 28` by `−57` and the separate tool at `z = 85` by `−171`
before intersecting or subtracting. Traverse each resulting solid's
shell faces and count oriented wire edge occurrences by `IsSame`.
This retains the in-memory contact incidence through both caps.

| Program | Program SHA-256 | Oracle STEP data SHA-256 | Solids / faces | Volume |
| --- | --- | --- | --- | ---: |
| Prefix | `4750723adfcf7fb43d9fd44836d55e63571114c44508a3fb4d37cf35107e8c31` | `64d149e0d11f7f89fd5b4a229fbbd94bf98eef52a80f31f9a48adda0a9fb160a` | 1 / 34 | 169356.34139579334 |
| Full | `57315c973d75d7a658a697e29eb684eaa69a9c0a5b011569073acb94c90bda78` | `cb05228937e2fc040645ebb21159668371e84096e1d7c38ccb21239a718f54d2` | 2 / 38 | 178400.76176622068 |
| Common | `01471c3b9dc6aaf7b898f4e6a91771766eb3f1f90e87902bde83488875f36ca2` | `e2f3f9cbc4a8d60c99457810fb9f44093b5599b957f8d0bc62ff1ce691be9abe` | 1 / 15 | 34295.261241294036 |
| Cut | `7423efec46f88de386d411a03dc98e8ee47692a43bc476e5ea487ec1d00ad19a` | `999edf05ad9e0bf4d05a3aa7dacd5b54aff4cb65d6dfb732f55048ababc55a1d` | 1 / 34 | 169356.34139579334 |

## Shared ruling and replay

[ADR-0137](../../../../docs/adr/0137-share-the-ruling-of-two-plane-cylinder-joins.md)
registers one common block between `e49#0` and `e83#1` before edge image
placement. Both source edges contribute to the resulting ruling. The common
has the oracle's 15 faces, 39 edges and 26 vertices and passes Full live and
after native read-back. The query returns `Overlapping` with volume
`34295.26124129404` and both containment flags false. The query volume and
its public common volume are bitwise equal in each operand order. The
common also matches the oracle after moving each incident cylinder chart
by one period.

The replay on the `maturin build --release --locked` wheel with SHA-256
`58dfc8361a0e660b439b794944f13dafa1a4bd9ab4c71d8f4afa07903652bd0b`
matches both program and normalized oracle STEP hashes above. Through
`Sandbox.run(program, dialect="cq", timeout=60)`, the prefix and full stem
both pass the region 2 interference query and reach the cut. The cut
reports `NonManifold (+e49)` when the two material sectors reconnect.

The Full probe asserts the public cut's named refusal alongside the
reconstructed incidence. A focused cut test exhausts its budget and
interrupts its last poll before the refusal. Both interruptions leave
the native model bytes unchanged. The unrestricted retry returns the
same `NonManifold (+e49)` refusal with the same model bytes. The ignored
`regression_cad_recode_sketch_contact_71` still asks for the exact cut
with its oracle geometry and a clean Full report.

At the signed offsets, both the common and the cut pass Full live and
after native read-back, agree with their oracle counts, measures, probes
and bounds, and partition the stock volume. Open CASCADE
`BRepBndLib::AddOptimal` with triangulation and shape tolerances disabled
gives common X extents of `[4.994285714285714, 29.99]` at the opening and
`[5.01, 30.01]` at the clearance. The common's Y and Z limits stay
`[−18, 24]` and `[−29, 28]`. Both offset cuts have the stock bounds.

## Acceptance replay

Both locked Gym environments use the same `maturin build --release --locked`
wheel from Arris `741e5fda39777e0ed9eef93390c25129f1775b64`.
The wheel `arris-0.14.0.dev0-cp310-abi3-manylinux_2_34_x86_64.whl` has
SHA-256 `39b767f80fb1f5702d471ec62cefbff93ab8236f0a59c4ad01a92d19d5e096b2`.

The reviewed Arris tip `cf446dee122e61006fdb40aa29c43fef05945b33`
reproduces the same stem, corpus and native Full results with wheel
SHA-256 `04964047ea4407481785770a2071e9388b006d60ecb0ac79983d15e355d7f320`.
The cache-off focused checks and full workspace gate pass on that tip.

The isolated prefix, full stem, independent common and independent cut
reproduce all four source and normalized oracle STEP hashes in
[Pinned baseline replay](#pinned-baseline-replay). The prefix and stem
reach region 2's cut in `Sandbox.run(program, dialect="cq", timeout=60)`
and return `OpDegenerateError` with `NonManifold (+e49)`. The direct
cut of the captured operands returns the same refusal.

Both operands and the public common pass Full live and after native
read-back with zero violations and zero unchecked rows. The common has
one shell, 15 faces, 39 edges and 26 vertices. Both operand orders report
overlap with both containment flags false. The query volume is bitwise
equal to the public common volume for the corresponding order. Swapping
the operands changes the volume by one ULP
(`34295.26124129404` to `34295.261241294036`).

| Common comparison with Open CASCADE | Error |
| --- | ---: |
| Relative volume | `2.221e-16` |
| Relative area | `4.441e-16` |
| Centroid distance divided by bounds diagonal | `1.117e-16` |
| Maximum absolute delta across all six padded extents | `2.001e-7` |

### Padded extents of the signed offsets

Read both captured native bodies into one `Model` on the same wheel.
For each offset in `fixture.json`, translate the extended tool along X with
`Model.transform` and run the public common and cut. Build each oracle
variant in memory with `tools/oracle/oracle/recipe.py` and Open CASCADE
8.0.1.0, using the final recipe step for the corresponding boolean.
Compare all six coordinates of `Model.bounds` against
`BRepBndLib.AddOptimal_s(shape, box, False, True)`, with triangulation
disabled and shape tolerances included.

| Tool position | Result | Maximum absolute padded extent delta |
| --- | --- | ---: |
| Opening | Common | `5.00000024e-8` |
| Opening | Cut | `5.00000041e-8` |
| Clearance | Common | `5.00000006e-8` |
| Clearance | Cut | `5.00000041e-8` |

All four results meet the `1e-6` absolute limit. They each pass Full
before and after native read-back with zero violations and zero unchecked
rows. All six padded extents are bitwise equal across each round trip.

### C16 continuity

The [42-row BenchCAD replay](../../blend/benchcad-sprocket-point-contact/README.md#pinned-42-row-replay)
uses Gym `fe5a8446823e3e9d144b012dd5b1fc7a4d59708e` and BenchCAD
`5919f578ab09ec283603a082fab07c7639ab56eb`. The 33 agreements and nine
independently accepted rows all pass Full after native read-back with
zero violations and zero unchecked rows. The fidelity table and native
Full reports match the [394 retirement baseline](../../boolean/cad-recode-sketch-contact-394/README.md#c16-continuity)
byte for byte.

| BenchCAD input or output | SHA-256 |
| --- | --- |
| Slice | `05ef942843acdc1a147d6266d0ebaad05089fc4cd94f53da007268bed9745c5c` |
| Pinned oracle archive | `dbe87e0dc897e0d2eaf505a34a26f5503a4f2b1c24a4d5abefff78fc58961a8d` |
| Pinned baseline fidelity archive | `1ecd08b9e7134af41ee5ec0e62b4dbfa22c81867f494f372810de3ccdefc6620` |
| Oracle table digest | `7b9ffcd9f558301422ffa0feb98c8b54b52e8dbdda4bb767baa240bea7ce646e` |
| Candidate fidelity table digest | `a62c0699c319ee9be5ef401f4e585dc6f0aa8b74270a1a75344ffd2ecdcc0fec` |
| Candidate fidelity archive | `111bae05ed6d6503c8a1136437133cf7e2103737ad6eaa79fa8dc3700dfa68e4` |
| Native Full reports | `3552910ea84b961d0a46cca050368e8e8b78f4f5c51ee03de17695148978283c` |

The [968-program CAD-Recode replay](../../boolean/fuse-pull-handle-cylinder-tangency/README.md#cad-recode)
uses the Gym and CAD-Recode revisions in
[Pinned baseline replay](#pinned-baseline-replay). All 968 verdicts match
the 394 retirement baseline when rows are paired by stem and program
SHA-256. Stem 71's `OpDegenerateError` moves from the interference query's
tangent contact
(`+f12, +e49, +f23`) to the cut's same-lump refusal (`+e49`). The
other 967 fidelity rows match exactly. There are 940 builds with 918
agreements, 22 unclassified outcomes and 28 typed refusals. The replay
records zero checker failures, internal errors or timeouts. All 968 oracle
rows build and match the baseline. The profile-vertex reduction also
matches its pinned oracle in five sandbox runs.

| CAD-Recode input or output | SHA-256 |
| --- | --- |
| Oracle archive, pinned and replayed | `023832778e951a7901c1ba1c75d6f11ad0bf83b94266156bec4cbca6b3989bd3` |
| Oracle table digest | `8d28ce1199f0b98f0878bdd63789fcfed2ee2e2648178b9a7289b17f2c1f195f` |
| 394 retirement fidelity archive | `51aa5ed4dcd02d64ec00dfb07a6d59a5c91e710904ba070fb8fd2fea71224eef` |
| 394 retirement fidelity table digest | `35e10b931394d210c9580ad5c5e52d69599ba10fad50b7ab27017b1265a0aaae` |
| Candidate fidelity archive | `2d26bcf0936695cfc9d75b49fa7c384b1c1c14d8c7d8abc7d8171e116e0e7981` |
| Candidate fidelity table digest | `6d2fb62c17c5d90011eaf117055bbada6533ffe4d6fcb7515134f72d5cefa1ec` |
