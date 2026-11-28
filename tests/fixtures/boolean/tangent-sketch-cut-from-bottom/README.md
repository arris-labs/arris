# Through-cut tangent to the bottom of the sketch

The unposed Arris operand dumps identify the `y = -4` plane as `+f2` and the
radius-2 cylinder wall as `+f7`. The pave model reports a single tangent
contact between them from `(0, -4, 0)` to `(0, -4, 5)`, with the tool caps
coincident with the plate caps. The material on both sides of the contact
connects around the far side of the bore in one lump.

The CAD-Recode stem `119` reduction is
`tests/fixtures/regression/cq-sketch-tangent-cut-from-bottom` at arris-gym
`90051d8c7f3f08ebb36f6a6a1c92ac60a042d84e`. Its program SHA-256 is
`b9839781bd9777939f86542c33badbf46fb53bb5013b3542fad62925ded0eba2`.
CadQuery 2.3.0 with Open CASCADE 7.9.3.0 builds one solid with one shell and
nine faces, and `BRepCheck_Analyzer` passes. Traversing each face's edge uses
with `TopExp_Explorer` finds four uses whose endpoints are on the ruling.
All four are the same edge by `TopoDS_Shape::IsSame`. Two uses are on planar
faces and two on cylindrical faces, with one forward and one reversed use
for each surface kind. Arris requires exactly two coedges per edge in a
solid shell ([S2](../../../../docs/DATA-MODEL.md#invariants)).

| Measure | Pinned CAD-Recode reduction |
|---|---|
| Volume | `337.1681469282041` |
| Surface area | `377.69911184307745` |
| Centroid (rounded) | `(0, 0.3727033745282895, 2.5)` |
| Bounds | `[(-5, -4, 0), (5, 4, 5)]` |

The corpus's `expected.json` records the exact-cap primitive cut on Open
CASCADE 8.0.1.0.0. Both oracle runs agree with the closed forms
`400 - 20 * pi` for volume and `340 + 12 * pi` for area.

Five fresh sandbox executions of the pinned CadQuery reduction on the
Arris wheel from `7e939363c7380074cc811f331f3342c43c1d07ab` returned
`arris_refusal` with `OpDegenerateError` and named `+f2` and `+f8` in
the sketch extrusion's operands. The wheel SHA-256 is
`413e28cdae5785eb20267ade55caca673c6201ce53c0d129135ae90779247ef0`.

## CAD-Recode prefix audit

The [C13 replay](#bottom-edge-cut-replay) pins the
wheel, corpus revision and oracle. The original CAD-Recode validation
programs are CC-BY-NC-4.0. This audit names their source spans and hashes.

For the [candidate-wheel recipe](../../../../.agents/skills/close-cycle/SKILL.md#cad-recode-on-the-c13-candidate),
generate the slice from the pinned arris-gym baseline table and pass
`--slice stems.txt` to `tools/cq_corpus.py`.

```sh
gzip -dc tests/fixtures/c2/cadrecode/fidelity.json.gz |
  jq -r '.entries[] | select((.row.refusal.message // "") |
    contains("the faces touch along a curve interior to both result faces")) | .name' > stems.txt
```

In stem `119`, the left extrusion succeeds. The right extrusion first
refuses while subtracting a radius-2 disc centered at `(-2, 28)` in the
`YZ` sketch from the 16 × 5 rectangle centered at `(-2, 28.5)`. End the
sketch after that subtraction and extrude 68 from `x = -34`. The later
45 × 17 rectangle and the outer union are outside this prefix. Five
fresh sandbox runs of this prefix and five of the reduction above returned
`arris_refusal`, `OpDegenerateError`, `TangentContact`, naming the
plate side `+f2` and the cylinder wall `+f8` each time. The full program
names `+f8` and `+f14` after the left operand has allocated its entities.

The pinned oracle passes the prefix with one solid, one shell and nine
faces. Its volume is `4585.486798223576` (`68 * (80 - 4 * pi)`) and its
area is `3845.3804605477053`. Its centroid is approximately
`(0, -2, 28.593175843632075)` and its bounds are
`[(-34, -10, 26), (34, 6, 31)]`. One edge along `z = 26, y = -2`
has two forward and two reversed coedges across four faces.

### First refusing operations

Replay each original in `Sandbox.run(..., dialect="cq")`. The span
selects the first call that raises, using a one-based line and zero-based
UTF-8 byte columns with an exclusive end. Keep preceding statements.
For a sketch extrusion, walk the receiver chain from its start through
the indicated region call. Count `assemble`, `rect`, `circle` and `face`
on the receiver chain, excluding their arguments' calls. Stop after that
region and append `.finalize().extrude(distance)`, using the original
distance. Where a later sketch edit triggers a local section check, use
its receiver, place the sketch on `cq.Workplane('XY')`, and extrude 1.
Assign the resulting call to `r`. For `317`, use the second union
expression as-is. The immediately preceding sketch regions passed the
Arris sandbox's body checker. Both operands of the second union in
`317` passed separately.

Measure the prefix with arris-gym's `tools/oracle_run.py` `run_many`.
For incidence, traverse face wires and their edge occurrences directly
in the oracle process before STEP export. Group by `IsSame` using
`TopTools_IndexedMapOfShape`, first per shell and then across shells.
Count coedges including both uses of a seam. Compare unit face normals
at the midpoint of each multiple-use ruling.

All oracle prefixes below passed `BRepCheck_Analyzer`. The 14 confirmed
cuts each have one solid with one shell and a straight edge with four
coedges, two in each orientation. At the ruling's midpoint, the cross
product of each unit face normal with the first has magnitude below
`1e-10`. Results marked open also have a typed refusal in Arris.

| Stem | First source call and span | Refusing kernel operation and sketch region | Full-program entities | Oracle prefix solids / faces | Edge incidence in the prefix |
|---|---|---|---|---:|---|
| `47` | `face` `4:65–405` | `interference`, region 2 `face` (s), local | `+f9`, `+e23`, `+f12` | 1 / 12 | Open. Four uses with nonparallel normals, `(19, 39, 0) → (19, 39, 1)`. |
| `71` | `extrude` `3:2–728` | `interference`, region 2 `face` (s) | `+f12`, `+e49`, `+f23` | 1 / 34 | Open. Four uses with nonparallel normals, `(5, 18, 28) → (5, 18, -29)`. |
| `83` | `rect` `3:2–113` | `cut`, region 2 `circle` (s), local | `+f2`, `+f8` | 1 / 9 | plane–cylinder, `(1, -1, 0) → (1, -1, 1)` |
| `86` | `rect` `3:2–294` | `cut`, region 2 `circle` (s), local | `+f2`, `+f16` | 1 / 17 | plane–cylinder, `(-47, -6, 0) → (-47, -6, 1)` |
| `119` | `extrude` `3:128–259` | `cut`, region 2 `circle` (s) | `+f8`, `+f14` | 1 / 9 | plane–cylinder, `(-34, -2, 26) → (34, -2, 26)` |
| `121` | `extrude` `3:66–206` | `cut`, region 3 `circle` (s) | `+f9`, `+f20` | 1 / 9 | plane–cylinder, `(2, 12, -39) → (45, 12, -39)` (3 faces, one seam) |
| `195` | `extrude` `3:2–101` | `cut`, region 2 `circle` (s) | `-f4`, `+f8` | 1 / 9 | plane–cylinder, `(29, -15, -39) → (29, -24, -39)` |
| `199` | `extrude` `3:2–123` | `cut`, region 3 `rect` (s) | `-f11`, `-f14` | 1 / 13 | plane–cylinder, `(-2, -3, -12) → (-49, -3, -12)` |
| `317` | `union` `4:2–623` | `fuse`, second union | `+v44`, `+v45` | 2 / 49 | Open. Three three-use edges and a four-use edge within the larger shell. |
| `322` | `extrude` `3:115–284` | `cut`, region 2 `circle` (s) | `-f19`, `+f24` | 2 / 13 | Open. Two shells share `(50, 46, 40) → (50, 46, -25)` with two uses each. |
| `366` | `extrude` `3:65–233` | `interference`, region 2 `face` (s) | `+f5`, `+e5`, `+f9` | 1 / 6 | Open. One shell, two uses for each edge. |
| `394` | `extrude` `3:127–261` | `interference`, region 2 `rect` (s) | `+f11`, `+e19`, `+f17` | 2 / 10 | Open. Two shells share `(24, 17, -9) → (24, 17, 17)` with two uses each. |
| `451` | `extrude` `3:2–361` | `cut`, region 3 `circle` (s) | `+f3`, `+f29` | 1 / 18 | plane–cylinder, `(-25, -16, 19) → (-25, 8, 19)` |
| `506` | `extrude` `3:110–206` | `cut`, region 2 `circle` (s) | `+f6`, `+f9` | 1 / 6 | cylinder–cylinder, `(-5, -38, 30) → (-5, 38, 30)` |
| `591` | `extrude` `3:67–523` | `cut`, region 4 `circle` (s) | `-f16`, `+f46` | 1 / 25 | plane–cylinder, `(9, -17, 4) → (-3, -17, 4)` |
| `662` | `extrude` `3:2–177` | `cut`, region 2 `circle` (s) | `+f3`, `+f8` | 1 / 9 | plane–cylinder, `(-17, -16, -22) → (-15, -16, -22)` |
| `701` | `extrude` `3:2–190` | `cut`, region 2 `circle` (s) | `-f6`, `+f10` | 1 / 11 | plane–cylinder, `(50, 13, 5) → (-50, 13, 5)` |
| `791` | `extrude` `4:2–261` | `fuse`, region 2 `face` (a) | `+f6`, `+e20`, `+f2` | 2 / 13 | Open. Two shells share `(8, 9, 18) → (-50, 9, 18)` with two uses each. |
| `835` | `extrude` `4:2–99` | `cut`, region 2 `circle` (s) | `+f2`, `+f5` | 1 / 6 | cylinder–cylinder, `(37, -20, -28) → (37, -8, -28)` |
| `947` | `circle` `4:109–228` | `cut`, region 2 `circle` (s), local | `+f4`, `+f8` | 1 / 9 | plane–cylinder, `(-35, -9, 0) → (-35, -9, 1)` |
| `958` | `circle` `3:2–93` | `cut`, region 2 `circle` (s), local | `+f4`, `+f8` | 1 / 9 | plane–cylinder, `(2, 14, 0) → (2, 14, 1)` |

In `317` the first union's oracle has three solids. A cylinder of
radius 1 at `(-15, -3)` meets the four walls of the square hole along
four shared rulings from `z = -12` to `3`. After the second union the
oracle has two solids, one with 46 faces and the other with three.
The four rulings are in the 46-face shell and span `z = -11` to `3`.
The ruling at `(x, y) = (-14, -3)` is used twice by the cylinder seam
and once by each of two planar faces. The other three have three
coedges each. The Arris refusal is `NonManifold` naming `+v44` and
`+v45`. The incidence identifies where to trace the second fuse,
with the specific cause of its vertex refusal still open.

### Replay keys for the open cases and stem 119

The original program SHA-256 selects the full oracle record in
`tests/fixtures/c2/cadrecode/oracle.jsonl.gz` in the pinned arris-gym
checkout. The prefix STEP SHA-256 identifies the measured oracle result
using the worker's normalized data section.

| Stem | Original program SHA-256 | Prefix STEP SHA-256 | Prefix volume |
|---|---|---|---:|
| `47` | `b9b21e91a8ed74489ef683cce7b6ecc52512fc1109df3022a188d78a79368d6f` | `1ac3d01fa73778d5e1b2a08923fa61e80edf009814307c6198cee90fbedb4139` | 102.13802200676 |
| `71` | `57315c973d75d7a658a697e29eb684eaa69a9c0a5b011569073acb94c90bda78` | `64d149e0d11f7f89fd5b4a229fbbd94bf98eef52a80f31f9a48adda0a9fb160a` | 169356.34139579 |
| `119` | `bd7f78808c720a9af8bd001f4e15a9bc567081bd2d71d8667366ed2b4fab5efd` | `413b644d2bda842d82028184ef2472d0152aa19ce18280aa4cc353bf57fcc2e8` | 4585.4867982236 |
| `317` | `5cdc9b8ee308633bf799f1055424bd4392ae0fefead22e4f7684e9e080c6e384` | `6820d690f7944d55736e5a34dffc89b9a65314e1a809c20a01f7c7de7e8e4a17` | 69415.290310944 |
| `322` | `fbba7df6af782f95bf9e1703e20c3ef38bbc05b88bb9b0b0713db0db3b7cfe3d` | `cd5c56d5a8960b8a31b005f91f0b92e8c2a2ffd55e559596794c3223ced2353c` | 495.72793022414 |
| `366` | `bc218df4a066d82f611c40d6426130643db3efbddd9c0f7776cde7219aa8f4d8` | `bed88a48df77b81a6d5dfed37d1e7fb504621c0cdcbaa27bee8dbe14186e7b92` | 491.79601799408 |
| `394` | `0588039fe62c87ffc403b33cb051243920e367912d73f469287e0b2cdec64fe4` | `d80a76164e55ef1ba6bc40b765912e530183fb1cf6815de11470fac70bfe668f` | 6291.075563874 |
| `791` | `70984a53ac73b04871bbebc0cb74b6da74e8c6322678b1a37e84d5b13c66944f` | `9a829e52faccbb26efb9c2cfc78b9dc8179b155925cf6ce3d6e3c9bf1b855529` | 11519.85942357 |

## Bottom-edge cut replay

The Arris release wheel at `fccfca953ea72184beb211f30dbd1313e1db7d90`
imports as `0.13.0.dev0`. Its SHA-256 is
`3ef6393d8620c85726c98681e72d9bd4e3b5717fdf4a628d1ded63f3d6f90af1`.
The pinned arris-gym checkout is
`90051d8c7f3f08ebb36f6a6a1c92ac60a042d84e`, with CAD-Recode validation
`17d554bbc50a23de6cf6a742a3e0ed867f000153` and the CadQuery 2.3.0 /
Open CASCADE 7.9.3.0 oracle. The fresh replay selects the original 36
interior-touch message rows from the baseline table.

The raw Arris statuses are `ok: 15` and `arris_refusal: 21`, with zero
syntax, runtime, unsupported API, checker, timeout or crash statuses.
Every refusal is an `OpDegenerateError`. All 36 pinned oracle statuses
are `ok`. The same fifteen programs pass the checker and agree with the
oracle within the fidelity tolerances. The table and oracle slice
digests reproduce the selection run:

- Table: `8c17d21710c4eaa19be4795e86cefec7c52be487f4a7eb3c47c7ecec83bfea86`.
- Oracle slice: `ee9bfdeb783c92e51ac62f2254a3313c228a78b54e89f7d8ffb8dc74cc368123`.

The release wheel at `301a6247c48e62e74998057acb037fb7f697d8e9`
reproduces both digests. Its SHA-256 is
`a10df385f8759fd8af461262fa331a3c6f9ef686f1bdafd2a611552d1d4684cf`.
Five runs each of the reduction and cut prefix name the plate side and
cylinder wall in the `OpDegenerateError`.

[The prefix audit](#cad-recode-prefix-audit)
locates the first refusal in all 21 refusing rows. The cut in `119`
refuses before the added rectangle and outer union. Fourteen prefixes,
including `119`, show a four-use tangent ruling within one shell. Twelve are
plane–cylinder contacts and two are cylinder–cylinder contacts. The
[seven remaining rows](../../../../docs/BACKLOG.md#cad-recode-sketch-contacts-after-the-bottom-edge-cut-audit)
stay open with their measured incidence, including `317`'s separate
vertex-named refusal at the second union.
