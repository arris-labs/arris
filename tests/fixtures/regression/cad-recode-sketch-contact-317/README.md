# CAD-Recode sketch contact 317

## Captured second union

The [prefix audit](../../boolean/tangent-sketch-cut-from-bottom/README.md#cad-recode-prefix-audit)
selects line 4, columns `2:623`, of `val/317.py` at CAD-Recode revision
`17d554bbc50a23de6cf6a742a3e0ed867f000153` (CC-BY-NC-4.0). Keep the
preceding lines, assign the expression to `r`, and append a newline.
The resulting prefix and the supplied program run with
`Sandbox.run(program, dialect="cq", timeout=60)` on Gym
`90051d8c7f3f08ebb36f6a6a1c92ac60a042d84e`. Both return
`OpDegenerateError`, `NonManifold (+v44, +v45)`, at the second union.
The `maturin build --release --locked` wheel from Arris
`8aae1ab27e1b4e4f98df5879fe98693bd683dafa` has SHA-256
`50889cc26eae934f6137a2b2a048b9a1702190e2ea8f1e0b6150854d761ab138`.

| Program | Source SHA-256 | Normalized oracle STEP data SHA-256 |
| --- | --- | --- |
| Full | `5cdc9b8ee308633bf799f1055424bd4392ae0fefead22e4f7684e9e080c6e384` | `6820d690f7944d55736e5a34dffc89b9a65314e1a809c20a01f7c7de7e8e4a17` |
| Prefix | `9a8b8566cba63b4f7145c2de0802b0d15e14760adf0c698d9424ac956b9586cb` | `6820d690f7944d55736e5a34dffc89b9a65314e1a809c20a01f7c7de7e8e4a17` |
| Left of second union | `22396174576a5d227f918037474ebb7013e2ac71bd8ab2705b33661fdd6664b8` | `f86b9dbb309119a377dfca78082bce8c987c6e9f5965c6e96ba437674599fc6d` |
| Right of second union | `857d5c9e40349645f09999284bf897e9337657fead695b3b3c083cb07bec1106` | `a905bfc2c65e339ca70a7efffadcdadb3591a12dfbf854b0ed95ed7fcb8cfb87` |

Capture the two Gym `Solid` arguments of the failing fuse before
`Solid.fuse` calls `Model.fuse`. The capture keeps both handles in the
original model. Calling public `Model.fuse` on those handles gives the same
refusal. The captured operands pass Full live and after native read-back,
with zero violations and zero unchecked rows. The left has three outer
shells, for the perforated plate, the large remote cylinder, and the pin.
The right has one outer shell. CadQuery 2.3.0 and Open CASCADE 7.9.3.0
measure the left at volume `48235.37703860992`, area `12162.918389475748`,
and centroid `(-2.202010595284704, -4.548766242313108, -2.166114829814111)`.
The right’s volume is `24084.588141291402`, area `7594.439807631421`,
and centroid `(-14.85043399725196, -3, -3.5188140482143737)`. The operands
meet the plan’s error limits for these measures and padded extents. Their
largest padded extent differences from `BRepBndLib::AddOptimal` with
triangulation disabled and shape tolerances included are below `1.001e-7`.
The left oracle has 28 faces versus Arris’s 24 because the oracle splits
all four hole walls at the contacts. Both right operands have 12 faces.

| Captured native body | SHA-256 |
| --- | --- |
| Left | `8bf357cad83aaa262bf6d4803fb31d158654a732841de59e97ce85392a99c326` |
| Right | `e8e7d9fff73f5209871877559b59fee326f2af20df9e4c9acc50986ad9749e47` |

The published prefix and full oracle rows have two solids and 49 faces,
volume `69415.29031094382`, area `17525.970642851917`, and centroid
`(-6.160883864490804, -4.011361273604792, -2.5154331203380367)`. Their bounds
are `(-33, -50, -26)` to `(33.17658212685354, 50, 26)`.

## First refusing decision

Gym’s `Workplane.union` goes through `_combined` and `Solid.fuse` to
Python `Model.fuse`. The binding resolves the handles and the limits,
then calls Rust `fuse`, which delegates to `fuse_many`. The latter verifies
the operands and builds the pave model, selects pieces and assembles
shells inside `many`’s transaction. `inherited_contact` is the first
refusing decision. The retained face groups from left shells `s7` and
`s9` now lie in the same output lump. Their ordinary boundary edges have
no overlapping trim in both groups. `ContactBoundary::contact` then
finds the distinct exact-coincident retained vertices `v44` and `v45` at
`(-14, -3, 3)`, both with tolerance `1e-7`.

`v44` belongs to the plate. The two halves `e66` and `e67` of the top
edge of the east hole wall join the top cap `+f32` and wall `-f33`.
`v45` belongs to the pin and is common to seam pieces `e68` and `e69`
of `+f34`. The same two shell groups survive in candidate faces `+f60`
and `-f69` for the cap and wall and `+f72` for the lower pin wall. The
seam segment `e133` of `+f72` has two opposite uses at chart coordinates
`u = 0` and `u = 2π`; the wall’s contact lies inside its trim below the
vertex. With only the refusal guards bypassed in a diagnostic build,
V4 independently finds the same vertex pair and Full reports S5 for
`f68/f72`, `f70/f72`, and `f71/f72` at the other three rulings. The
candidate has two outer lumps, and all four contacts are in the larger
one. The other lump is the untouched remote cylinder.

## All four rulings

The live Open CASCADE result has a 46-face main shell and the three-face
remote cylinder. Count wire occurrences by `IsSame` with `TopoDS_Iterator`
to include `INTERNAL` uses. The wire explorer skips those three uses.
Names below are one-based face numbers in the main shell’s
`TopExp_Explorer` order. Orientations are relative to the upward ruling
tangent; directions are `n × t` using outward normal and effective
coedge tangent. For the `INTERNAL` records, cutting the cylindrical trim
along the ruling gives the two indicated limiting boundary uses.

| Ruling `(x, y)` | Wall uses and inward directions | Cylinder `f41` uses and inward directions | Floor faces at `z = −11` |
| --- | --- | --- | --- |
| East `(-14, -3)` | `−f37` toward `−Y`, `+f39` toward `+Y` | Forward toward `−Y` at `2π`, reversed toward `+Y` at `0` | `f44`, `f46` |
| North `(-15, -2)` | `+f38` toward `−X`, `−f40` toward `+X` | `INTERNAL` at `π/2`; forward toward `+X`, reversed toward `−X` | `f45`, `f46` |
| West `(-16, -3)` | `+f34` toward `−Y`, `−f36` toward `+Y` | `INTERNAL` at `π`; forward toward `+Y`, reversed toward `−Y` | `f43`, `f45` |
| South `(-15, -4)` | `−f33` toward `−X`, `+f35` toward `+X` | `INTERNAL` at `3π/2`; forward toward `−X`, reversed toward `+X` | `f43`, `f44` |

The signs in the wall column describe the coedge, independently of the
face orientation. The east seam uses are in the same cylinder loop and
their pcurves agree in height and differ by one period. The other three
oracle rulings have two oriented wall uses and one `INTERNAL` cylinder
record. Their odd count comes from the cylinder trim representation.
Expanding the internal record gives four ordinary boundary uses at each
ruling, with two pairs of coincident tangent rays.

A horizontal section inside `−11 < z < 3` contains the cylinder core and
the frame exterior to its square hole. The two gaps alongside each
ruling separate those material sectors, and both sectors connect through
the second operand immediately below `z = −11`. At the lower end each
corner floor (`f43` through `f46`) joins both neighboring wall halves
through its plane edges and the cylinder through its circular edge.
At the upper end cap `f11` joins the wall halves across their rim, and
the pin wall continues above the rim. The pin also joins the second
operand through its arched ceiling above that rim. The Arris pave
records the bottom circle at `f34 × f56` and both ceiling curves at
`f34 × f53`. Open CASCADE agrees with all 44 local section probes from
`fixture.json` after translating them by `(-15, -3, 0)`.

## Reduced boundary and its vertex links

The reduction replaces the first operand by a square frame and a pin
and removes the remote cylinder. The second operand reduces to a box
joining them at the bottom. The frame and pin together pass Full as two
lumps before the bridge is added. The exact second fuse returns
`InputReason::NonManifold` naming the two seam-end vertices `+v26` and
`+v27` in the fixture’s model. The ignored regression exercises the
public fuse with the desired build and native round-trip assertions.

The Solid probe reconstructs the exact boundary explicitly, with a
planar floor for each of the four gaps and four cylindrical quarter
faces below the rim. It matches Open CASCADE’s area, tight extents and all
45 probe classes. The exact volume is `500 + 19π`, and the first moment
about the XY plane is `−2630 + 56(4 − π) + 27.5π`. These also match the
oracle’s volume and centroid. The reconstruction has `36/61/29/31/1`
vertices, edges, faces, loops and shells. Open CASCADE records
`33/54/25/27/1`; the reconstruction uses four more cylinder faces and
their explicit dividing trims. B1 derives one outer lump with no voids.
Full gives exactly four S2 violations, each for a four-use ruling, and
no unchecked rows. The upper cylinder’s seam satisfies E7, the
reconstruction has no V4 pair, and S3–S5 and B1 accept its explicit
incidence apart from S2.

Removing the shared rulings from face adjacency still reaches every
face through edges with two opposite uses. In each lower endpoint link,
removing the ruling leaves two wall-to-cylinder paths through the corner
floors. In each upper endpoint link, one path joins the walls through
the frame cap and the other joins the cylinder quarters through the pin
above the rim. Pairing across material closes the upper links separately
and leaves a single lower link. Pairing across the corner gaps reverses
that mismatch. Separating the sectors into shells would also have to
break ordinary adjacency through the bridge, placing coincident closure
faces inside the same connected material and violating B1. The exact
boundary has no partition into closed shells under ADR-0088 and ADR-0090.

## Signed radius offsets

Open CASCADE 8.0.1 generates `expected.json` with
`tools/oracle/expected.py`. Stopping the same recipe at `first` or
`bridge` produces the operand references. The reduced clearance
(`r = 0.99`) and overlap (`r = 1.01`) build with one outer lump apiece,
match the oracle counts, volume, area, centroid and all probe classes,
and pass Full live and after native read-back without unchecked rows.
All six padded extents are bitwise equal across each native round trip.
Their maximum absolute padded extent delta from Open CASCADE is `1e-7`.

Changing only the pin’s radius in the captured program also builds both
variants at Full in the Gym sandbox and passes Full after native read-back.
They each have two outer shells and the oracle face counts, 42 for
clearance and 49 for overlap. The `run_many` default quadrature gives
relative volume and area discrepancies around `2e-7` for these long
trimmed cylindrical faces. The independent adaptive
`BRepGProp::VolumeProperties` and `SurfaceProperties` integrals at
`1e-12` agree with Arris to the errors below, both live and after native
read-back. Padded extents use `BRepBndLib::AddOptimal`.

| Radius | Adaptive volume | Adaptive area | Relative volume error | Relative area error | Normalized centroid error | Maximum padded extent delta |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `0.99` | `69413.41711007615` | `17524.21452237964` | `2.53e-13` | `1.12e-13` | `2.99e-14` | `1.001e-7` |
| `1.01` | `69417.10276167406` | `17495.909369934663` | `2.96e-13` | `1.42e-13` | `3.51e-14` | `1.001e-7` |

The published full and prefix records above retain the pinned Gym
quadrature and STEP hashes. Independent adaptive integration of the exact
oracle boundary gives volume `69415.30347705868`, area `17525.967802191164`,
and centroid `(-6.160886350396745, -4.011361146750478, -2.5154309849458723)`.

## Public fuse refusal and interruption

The Solid probe asserts the reduced public fuse's
`NonManifold (+v26, +v27)` refusal. Both named vertices coincide with
the east ruling's upper endpoint in the reconstruction. The incidence
and vertex-link checks tie the refusal to the exact boundary, and the
ignored regression still requires a successful fuse and native round trip.

The public fuse cancellation test exhausts its budget and interrupts its
last poll for the exact reduction and both signed radius offsets.
Each interruption preserves the native bytes of both operands and of
the entire model. An unrestricted retry reproduces the exact refusal or
the offset result and its provenance, with identical model bytes.

On the `maturin build --release --locked` wheel from
`2c5edad526b0235f065d7d9280f58ff2fc8a12e8` with SHA-256
`fb2b2784b139a29cde86392bbe3755af4d1b1e0600205afd8c090bbdf965fefe`,
the pinned Gym sandbox returns `OpDegenerateError`,
`NonManifold (+v44, +v45)`, for the prefix and full stem at the second
union. The independent CadQuery worker reproduces both source hashes,
both normalized oracle STEP hashes and the published measures above.

## Acceptance replay

Both consumer corpora used the wheel pinned above. The step 2 commit
changes only tests and prose after the wheel's source commit. The
captured operands and signed offsets repeated their Full live and
native read-back results with zero violations and zero unchecked rows.
The operand native SHA-256 values, oracle comparisons and extent error
limits held. The prefix and full program reproduced the source hashes,
normalized STEP hashes and published oracle measures listed above.

Open CASCADE 8.0.1 regenerated the reduction and both operand records
byte for byte. Across the exact and signed-offset reductions, both
operands passed Full with zero violations and zero unchecked rows live
and after native read-back. The maximum relative measure or normalized
centroid error was `6.7e-16` and the maximum padded extent error was
`1e-7`. The exact frame and pin have 13 Arris faces and 17 oracle faces
because Open CASCADE splits the four hole walls at the contacts. Both
representations have two shells. The overlap operand has one shell,
with 21 faces in both representations. The bridge has one shell and six
faces in both representations.

The [42-row C16 BenchCAD replay](../../blend/benchcad-sprocket-point-contact/README.md#pinned-42-row-replay)
matched the [contact 71 baseline](../cad-recode-sketch-contact-71/README.md#acceptance-replay)
for every source hash, oracle row, fidelity row and native body hash.
All 42 builds passed Full after native read-back with zero violations
and zero unchecked rows. The 33 agreements and nine unclassified rows
met the pinned acceptance comparisons, including the independent
sprocket calculation.

The [968-program CAD-Recode replay](../../boolean/fuse-pull-handle-cylinder-tangency/README.md#cad-recode)
matched every oracle and fidelity row against the contact 71 baseline
when paired by stem and source SHA-256. It retained 940 builds, 918
agreements, 22 unclassified outcomes and 28 typed refusals, with zero
checker failures, internal errors or timeouts. All 968 oracle programs
built. Stem 317 retained `OpDegenerateError` at the second union,
`InputReason::NonManifold` in `inherited_contact` for `+v44` and `+v45`.
The profile-vertex reduction matched its pinned oracle in five sandbox
runs.

| Replay artifact | SHA-256 |
| --- | --- |
| BenchCAD slice | `05ef942843acdc1a147d6266d0ebaad05089fc4cd94f53da007268bed9745c5c` |
| BenchCAD oracle table | `7b9ffcd9f558301422ffa0feb98c8b54b52e8dbdda4bb767baa240bea7ce646e` |
| BenchCAD fidelity table | `a62c0699c319ee9be5ef401f4e585dc6f0aa8b74270a1a75344ffd2ecdcc0fec` |
| BenchCAD fidelity archive | `111bae05ed6d6503c8a1136437133cf7e2103737ad6eaa79fa8dc3700dfa68e4` |
| BenchCAD native Full report | `3552910ea84b961d0a46cca050368e8e8b78f4f5c51ee03de17695148978283c` |
| CAD-Recode oracle table | `8d28ce1199f0b98f0878bdd63789fcfed2ee2e2648178b9a7289b17f2c1f195f` |
| CAD-Recode oracle archive | `023832778e951a7901c1ba1c75d6f11ad0bf83b94266156bec4cbca6b3989bd3` |
| CAD-Recode fidelity table | `6d2fb62c17c5d90011eaf117055bbada6533ffe4d6fcb7515134f72d5cefa1ec` |
| CAD-Recode fidelity archive | `2d26bcf0936695cfc9d75b49fa7c384b1c1c14d8c7d8abc7d8171e116e0e7981` |

All five planned nextest slices passed. The focused Solid probe passed
against the independent oracle. The corpus controls kept the 394 and 565
separate-lump builds and the 71 and left-edge same-lump refusals. The
B1 and S5 checker tests, touching-lump tests, fixture lint, tangency and
multi-tool properties, and cancellation tests passed.
