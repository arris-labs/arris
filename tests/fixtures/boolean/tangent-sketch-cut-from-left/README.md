# Through-cut tangent to the left of the sketch

The exact reduction at arris-gym
`90051d8c7f3f08ebb36f6a6a1c92ac60a042d84e` is
`tests/fixtures/regression/cq-sketch-tangent-cut-from-left`. The program's
SHA-256 is `e0ddeb31e8196829753ba78ecba0606071b7978a826d041f238f8e3e48e579ad`.
CadQuery 2.3.0 with Open CASCADE 7.9.3.0 reports one solid with one shell,
nine faces, volume `337.168146928204`, area `377.6991118430775`,
centroid `(0.5590550617924345, 0, 2.5)` to rounding and bounds
`[(-5, -4, 0), (5, 4, 5)]`. One edge along `(-5, 0, z)`, `0 ≤ z ≤ 5`,
has four uses. The two planar faces have normal `(-1, 0, 0)`, the two
cylindrical faces `(1, 0, 0)` to rounding. Two uses are forward and two
are reversed. Material on both sides connects around the far side of the
bore in one lump. Copying the ruling would leave the same-shell contact
forbidden by [S5](../../../../docs/DATA-MODEL.md#invariants).

Five independent sandbox runs of both this reduction and the stem `11`
prefix returned `OpDegenerateError` for `TangentContact` with the
plate side `+f5` and the bore wall `+f8`. The wheel was built from
`af306aec7d43acdc9b7dc276b6598f4149152996` (Arris `0.13.0.dev0`,
SHA-256 `d8f478bd159d635d696f6472fd9716a641eee730dbaf862bf9fa5af279bfec90`).

## Flush-cap reduction and signed offsets

The [boolean fixture](fixture.json) cuts a 10 × 8 × 5 plate through its
flush caps with a radius-2 cylinder centered at `(-3, 0)`.
[Open CASCADE 8.0.1.0.0](expected.json) reproduces the nine faces and
four-use ruling. Counting edge occurrences on each face wire gives
19 edges with two opposite uses and one with four uses. On the ruling
at `(-5, 0, z)`, each surface kind has one forward and one reversed
use, with the plane normal along `−X` and the bore wall normal along
`+X`. The two material sectors join at every interior height. In the
sketch section, follow `(-4.9, -1)` to `(-4.9, -3)`, then
`(0, -3)`, `(0, 3)`, `(-4.9, 3)` and `(-4.9, 1)`.
The entire path stays in the plate interior and outside the bore.
The Rust public cut names the source plate side and bore wall in
`TangentContact` in the original pose, in an oblique pose, and with
the tool seam placed on the ruling. Native bytes agree before and
after refusal and after budget interruption.

The [signed offsets](../tangent-sketch-cut-from-left-offsets/fixture.json)
move the center by 0.25 in either direction. Open CASCADE reports
one shell and opposite coedge orientations on every edge. The inboard
cut has genus one and 15 edges. The outboard cut has genus zero and
21 edges. Both retain the plate's tight bounds, and the probe at
`(-4.9, 0, 2.5)` is inside the inboard cut and outside the outboard
cut. Rust and Python check both results at Full and read their analytic
STEP with healing off. The signed cases have independent
[oracle measures and probes](../tangent-sketch-cut-from-left-offsets/expected.json).

## CAD-Recode prefix audit

The [selection replay](#left-edge-cut-selection)
pins the 11 stems and original reports. The original programs at CAD-Recode
validation revision `17d554bbc50a23de6cf6a742a3e0ed867f000153` are
CC-BY-NC-4.0. To reproduce the prefixes, replay each pinned program with
`Sandbox.run(..., dialect="cq")` and capture the first raising call's
Python traceback. The span is one-based line and zero-based UTF-8 byte
columns, with an exclusive end. Keep the complete statements before the
assignment. Extract the `extrude` expression at the span and write it
as `r = <expression>\n`. In all eleven cases that expression ends at
the second region of its sketch, a subtraction. An outer union and its
other operands can therefore be left out.

The pinned sketch implementation extrudes the target at the workplane
for the stated signed depth, then builds a tool that starts one depth
before it and extends for three times that depth. It queries
`interference` before calling `cut`. The four builder errors come from
`interference`, which selects the common on a scratch model. The other
seven calls finish that query and refuse at `cut`. The operands checked
below are taken from the first failing `_fold` frame, including its
extended tool. All 22 pass Arris Full with zero unchecked pairs. Each
has one shell and genus zero. The original programs for `11`, `87`
and `280` allocate a preceding operand, so their full-program face
pairs are `+f14, +f17`, `+f10, +f14` and `+f14, +f17` respectively.

| Stem | `extrude` span | Region ends at | Depth | Target V/E/F | Tool V/E/F | Arris first operation and prefix error |
| --- | --- | ---: | ---: | ---: | ---: | --- |
| `11` | `4:184–286` | `circle` 263 | 35 | 8/12/6 | 2/3/3 | `cut`, `TangentContact` `+f5`, `+f8` |
| `87` | `4:125–226` | `circle` 203 | 40 | 8/12/6 | 2/3/3 | `cut`, `TangentContact` `+f4`, `+f8` |
| `205` | `3:2–101` | `circle` 77 | -26 | 8/12/6 | 2/3/3 | `cut`, `TangentContact` `-f3`, `+f8` |
| `229` | `4:140–366` | `face` 343 | -2 | 8/12/6 | 8/12/6 | `interference`, `EdgeUses(e0, 1)` |
| `272` | `3:64–271` | `face` 248 | -2 | 8/12/6 | 10/15/7 | `interference`, `EdgeUses(e5, 1)` |
| `280` | `4:88–185` | `circle` 162 | 16 | 8/12/6 | 2/3/3 | `cut`, `TangentContact` `+f5`, `+f8` |
| `408` | `3:2–86` | `circle` 62 | -33 | 8/12/6 | 2/3/3 | `cut`, `TangentContact` `-f5`, `+f8` |
| `629` | `3:2–209` | `rect` 185 | -71 | 14/21/9 | 8/12/6 | `interference`, `EdgeUses(e0, 1)` |
| `637` | `3:2–144` | `face` 120 | -82 | 8/12/6 | 4/6/4 | `interference`, `EdgeUses(e2, 1)` |
| `645` | `3:2–103` | `circle` 79 | -22 | 8/12/6 | 2/3/3 | `cut`, `TangentContact` `-f3`, `+f8` |
| `935` | `4:2–101` | `circle` 77 | -90 | 2/3/3 | 2/3/3 | `cut`, `TangentContact` `+f2`, `+f5` |

All oracle cut prefixes passed `BRepCheck_Analyzer`. The counts below
are from the original CadQuery result, before STEP export. Iterate each
face wire's edge occurrences with `TopExp_Explorer`, including both uses
of a periodic seam. Group by `IsSame` (`TopTools_IndexedMapOfShape`) per
shell, then across shells. Ignore degenerate edges. All pairs counted
under “two uses” have opposite orientations. There are no disconnected
vertex fans within any shell.

| Stem | Faces / edges with two uses, per shell | Other incidence | Decision |
| --- | --- | --- | --- |
| `11` | 9 / 19 | One four-use edge. | Keep the named refusal. |
| `87` | 7 / 15, 5 / 9 | Two edges shared by both shells. Each has two uses per shell. | Build two touching lumps. |
| `205` | 6 / 12, 6 / 12 | Two edges shared by both shells. Each has two uses per shell. | Build two touching lumps. |
| `229` | 10 / 24 | Every edge uses exactly two coedges. | Build one lump. |
| `272` | 11 / 27 | Every edge uses exactly two coedges. | Build one lump. |
| `280` | 9 / 19 | One four-use edge. | Keep the named refusal. |
| `408` | 9 / 19 | One four-use edge. | Keep the named refusal. |
| `629` | 13 / 33 | Every edge uses exactly two coedges. | Build one lump. |
| `637` | 8 / 18 | Every edge uses exactly two coedges. | Build one lump. |
| `645` | 6 / 12, 6 / 12 | Two edges shared by both shells. Each has two uses per shell. | Build two touching lumps. |
| `935` | 6 / 10 | One four-use edge. | Keep the named refusal. |

### Contacts and interior connectivity

Under [ADR-0004](../../../../docs/adr/0004-booleans-by-general-fuse-over-coedges.md),
[ADR-0088](../../../../docs/adr/0088-lumps-of-one-solid-may-touch.md)
and [ADR-0090](../../../../docs/adr/0090-a-shared-contact-is-copied-per-shell.md),
the counted uses and the material sectors distinguish the decisions.

| Stem | Rulings in world coordinates | Effective normals at each ruling's midpoint |
|---|---|---|
| `11` | `(-33, 11, -33) → (-33, 46, -33)` | Two plane uses along `−Z`, two cylinder uses along `+Z` |
| `280` | `(18, 25, 7) → (18, 25, 23)` | Two plane uses along `−X`, two cylinder uses along `+X` |
| `408` | `(35, 16, -39) → (35, -17, -39)` | Two plane uses along `−Z`, two cylinder uses along `+Z` |
| `935` | `(-29, 39, 50) → (-29, 39, -40)` | Two outer cylinder uses along `−X`, two bore cylinder uses along `+X` |
| `87` | `(10, -25, 20) → (50, -25, 20)` and `(10, -24, 21) → (50, -24, 21)` | Plane `−Y` and cylinder `+Y` per shell on the first. Plane `+Z` and cylinder `−Z` per shell on the second. |
| `205` | `(-3, 46, -9) → (-29, 46, -9)` and `(-3, 50, -9) → (-29, 50, -9)` | Plane `−Y` and cylinder `+Y` per shell on the first. Plane `+Y` and cylinder `−Y` per shell on the second. |
| `645` | `(-50, 12, -17) → (-50, 12, -39)` and `(-48, 12, -17) → (-48, 12, -39)` | Plane `−X` and cylinder `+X` per shell on the first. Plane `+X` and cylinder `−X` per shell on the second. |

The listed normals differ from the unit axes by at most `3e-14`. In
`11`, `280`, `408` and `935` the one four-use edge has one
forward and one reversed occurrence for each pair of parallel normal
vectors. The material sectors on either side meet around the far side
of the bore within the swept section. There is no other contact in the
section that can close off a separate lump. Those cuts require the
named same-lump refusal.

In `87`, `205` and `645`, each contact has one plane and one
cylinder coedge in each shell, with opposite orientations. At the same
ruling the two occurrences on each surface kind have opposite
orientations across shells. The four shared vertices are precisely the
rulings' endpoints. The sections below show why both contact rulings
bound disjoint interiors even though Open CASCADE shares the edge
identities.

- `87` extrudes 40 from `x = 10` in the `YZ` workplane. The
  rectangle spans `y ∈ [-25, -20]` and `z ∈ [14, 21]`. A
  radius-1 bore centered at `(y, z) = (-24, 20)` touches adjacent
  sides. The segment `z - y = 45` inside the rectangle connects
  the two tangencies and its interior lies inside the removed disc.
  The residual corner at `(y, z) = (-25, 21)` and the material deeper
  in the plate lie on opposite sides throughout the extrusion.
- `205` extrudes −26 from `x = -3` in the `YZ` workplane. The
  rectangle spans `y ∈ [46, 50]` and `z ∈ [-33, 14]`. A
  radius-2 bore centered at `(y, z) = (48, -9)` consumes the
  whole width at `z = -9`. The two strips extend away from that
  plane on opposite sides.
- `645` extrudes −22 from `z = -17` in the `XY` workplane. The
  rectangle spans `x ∈ [-50, -48]` and `y ∈ [6, 19]`. A
  radius-1 bore centered at `(x, y) = (-49, 12)` consumes the whole
  width at `y = 12`. The two strips extend away from that plane on
  opposite sides.

These three cuts should build two touching lumps with separate copies
of the contact edges and vertices. The real operands for each can be
reproduced by extruding the rectangle and the disc separately with the
same workplane and signed-depth extension described above. Arris's
pave model already reports the two touch curves, and the cap-circle
sections have paves at both ruling endpoints. The rulings enter the
contact list and are absent as bounding edges of the split side
pieces. The bore wall and the contacted plate walls remain one kept
piece per source face, even though each cap supplies two kept pieces.
`Build::slits` consequently sees one component of nine pieces and
returns `TangentContact`. The periodic classifier experiment below
leaves these three refusals intact.

### Oracle cut measures

| Stem | Volume | Area | Centroid | Bounds |
| --- | ---: | ---: | --- | --- |
| `11` | 49060.398314119 | 9133.185789489 | `(-37.080684358, 28.5, -5.005808307)` | `[(-50, 11, -33), (-24, 46, 22)]` |
| `87` | 1274.336293856 | 1275.04422698 | `(30, -22.352083347, 17.253472245)` | `[(10, -25, 14), (50, -20, 21)]` |
| `205` | 4561.274364027 | 3329.592894745 | `(-16, 48, -9.53581517)` | `[(-29, 46, -33), (-3, 50, 14)]` |
| `229` | 8113.381145256 | 8638.162450683 | `(0.826798494, -13.741574982, 14)` | `[(-34.698434245, -51.271121469, 13), (34.632354949, 36, 15)]` |
| `272` | 878.950379184 | 1143.347094489 | `(-24.916303697, 24, 35.194794869)` | `[(-39, 23, 25), (-12, 25, 44)]` |
| `280` | 333.734517543 | 494.247779608 | `(19.575307587, 25, 15)` | `[(18, 21, 7), (21, 29, 23)]` |
| `408` | 255741.239078905 | 28076.849495633 | `(-0.227013181, -0.5, 0.227013181)` | `[(-50, -17, -39), (50, 16, 39)]` |
| `629` | 367992.530863312 | 37135.284720976 | `(-4.258297175, -0.5, -2.79921325)` | `[(-50.442360169, -36, -38.115655623), (50, 35, 38.342928351)]` |
| `637` | 543508.938069035 | 53565.175127785 | `(0.157811217, -0.060382912, 0)` | `[(-50, -40, -41), (50, 40, 41)]` |
| `645` | 502.884961621 | 843.946891451 | `(-49, 12.568718538, -28)` | `[(-50, 6, -39), (-48, 19, -17)]` |
| `935` | 33929.20065877 | 7539.822368616 | `(-17.916666667, 39, 5)` | `[(-29, 28, -40), (-7, 50, 50)]` |

### First divergence in the four builder faults

The Rust reductions use the two placed, extruded sections only. All
four target profiles enclose the applied tool section with clearance.
Open CASCADE confirms the same cut geometry as the CAD-Recode prefixes
and a regular solid for the common. Its common volumes are `6`,
`147.04962081609756`, `19880` and `112491.06193096496`, in stem
order. The tool extends beyond both caps, and material remains outside
the tool, so neither operand contains the other.

Print `boolean::interferences` on the regression operands. In each
case, every end on a cap and its tool ruling has one section vertex,
and the paves split the tool's longitudinal edges at both caps. All
section edges bound the expected split cap and wall pieces. There are
no contacts, coincident pairs, images or common blocks in any of the
four models. The common selection should keep two cap pieces and all
the tool wall strips between them. Tracing the split pieces, the kept
pieces and their assembly slots gives the following red paths. Edge
labels in this table refer to the two-operand Rust recipes.

| Stem | Paves and section edges | First wrong selection in the common | Effect at assembly |
|---|---|---|---|
| [`229`](../sketch-left-edge-cut-229/fixture.json) | Four tool rulings `e20..e23` each have two paves. Four section segments per cap, `s0..s3` and `s4..s7`. | Both cap pieces kept. The bounded piece of tool face `-f9` at `(1, 12.5, 14)` is classified outside the target and dropped. | Section segments `s1` and `s5` lose the tool coedge. The builder first finds the one-use ruling piece `e21/1` in slot `e0`. |
| [`272`](../sketch-left-edge-cut-272/fixture.json) | Five tool rulings `e22..e26` each have two paves. Five section edges per cap, including arcs `s1` and `s6`. | Five wall strips kept. Both clipped cap pieces at `(x, z) ≈ (-27.59998, 30.66667)` are classified outside the tool and dropped. | All ten section edges have a single use. The first is `s0` in slot `e5`. |
| [`629`](../sketch-left-edge-cut-629/fixture.json) | Four tool rulings `e29..e32` each have two paves. Four section segments per cap. | Both cap pieces kept. The middle strips of tool faces `-f11`, `-f12` and `-f13` are classified outside the target at `(-17, -0.5, 0)`, `(-12, -0.5, 14)` and `(-7, -0.5, 0)`. | Only wall `-f14` remains, and it uses `s3` and `s7`. The first missing coedge is on `e29/1` in slot `e0`. |
| [`637`](../sketch-left-edge-cut-637/fixture.json) | The two tool rulings `e16` and `e17` each have two paves. Two section arcs per cap. | Both wall strips kept. Both clipped cap pieces at `(x, y) ≈ (-0.79673, 0.43718)` are classified outside the tool and dropped. | All four section arcs have a single use. The first is `s0` in slot `e2`. |

The first divergence is the periodic face-domain test in
`arris-check::classify`. For each sample above,
`BRepClass3d_SolidClassifier` independently returns inside. Both
Arris's accelerated and linear classifier return outside. The positive
X ray hits the relevant major-arc cylinder transversely. The hit is
interior to the stored bounds of its ruling direction. In the angular
direction, its hit lies inside the trim only after moving by two
periods. `FaceDomain::side` currently tries only the raw parameter and
one period either way, so the crossing is lost.

| Stem | Cylindrical face | Hit `u` | Trim interval `u` | Hit `u - 4π` |
|---|---|---:|---:|---:|
| `229` | target `+f2` | 5.2866037405 | `[-7.3068930959, -1.5121151282]` | −7.2797668738 |
| `272` | tool `+f9` | 4.7123889804 | `[-8.4827779204, -2.5127963672]` | −7.8539816340 |
| `629` | target `+f2` | 4.7094164814 or 5.0841308111 | `[-7.8831162025, -2.5215764108]` | −7.8569541329 or −7.4822398033 |
| `637` | tool `+f8` | 6.2707264459 | `[-7.3093124045, -1.5325519673]` | −6.2956441685 |

For `629`, two ordinary planar crossings also occur at `z = 0`.
The cylinder crossing is still necessary for odd parity. For the
other samples the cylinder supplies the only positive crossing.
A diagnostic run that also considered two periods gave the expected
overlap and built the cut in all four reductions. The lost crossing
explains the first wrong classification and all four one-use edges.

### SHA-256 of the replayed source

| Stem | Published program | First failing prefix |
| --- | --- | --- |
| `11` | `1a5b663c5e81a4cec85fe31ae24f2d30ca61a77f04b3f2c957567005a1cfab02` | `14d59126ad4d978055a7509c31726634a64e6e97dda3458d0c748e860088fa10` |
| `87` | `dc4c9235553e260c16b619e76e361c749fde093c486be9997eae385b566607b2` | `41fc88ef47a97209cd487d8bd501404e685269cf044c6bc3102d6fca462cda44` |
| `205` | `71ed731f659661e2d23c8578ed7eec7b1127270829cd96e2dbd360a423e71c79` | `4651500aba8d095f424e529b6349b8e2f566d49d225a728ead387beaa9cfe0f1` |
| `229` | `3e8ef8fe82d2b956d55663961fdb8a0252b89f75e8caaab53c22cc6ae19b8cb3` | `c8bcdbc191f374512be0eead417182f6104cd3c889bef11447ace46a61f85544` |
| `272` | `f4019da9619638a634292be0c834c32df2764076f58637948336e56a9ce9a3c4` | `3fd15da118b8da8a7c883d1a93c3660becae512d76d71c2a2f458369ae42287d` |
| `280` | `221fc2b064586ef0fc783e5a526caf7d3c65c442ee43afc20e8374038bd5399c` | `e01c9d7e425330a9e5a4c930a766848da02a2c3d30401a977bc6dddbb6e848b8` |
| `408` | `ce9bac8bb2fa0100db386ec9ccb70c0061eaedc3bba65116569c67469d919bcb` | `7c3b5c340ed64a2cf66d203900702862bf246f153c2c301ac975d2201d43fcb4` |
| `629` | `6ac6de8897c304572189e9bd2e7def1c6e33a528ff931dc52bc320f6cc71b7f1` | `0866066d0b39cf25c8a785de5e32d658626b2974612cc2d7dd5f405e3771dbcf` |
| `637` | `002bd1b4175328e9f04a8eb494a2da5342906ed6bcbc1f66a44cf0c93dc4c0a0` | `5329db85da6e52cd4d39c926ac7b9ee4af6115888c7438978682452dea4c728a` |
| `645` | `71ada4e0b2236738f40383e08cd56de828964addd2bb984ef81227c6c1df0adb` | `71ff8a950dfa45b35ef3952a0e30d24beee03fc9b1ee7e6ebac82d80ca8e7825` |
| `935` | `25d6257247d4480c1cb3db61b04de34b8e69bd4d51775b8d3f86aee252ecd566` | `a6378f0522cd42e05430be704ec626eb3c8dc997d592070f3c620586b992afca` |

### Classifier correction

With [ADR-0100](../../../../docs/adr/0100-period-translates-reach-the-written-trim.md),
stem `229`'s release-wheel prefix builds one genus-1 lump with 16
vertices, 24 edges and 10 faces. It agrees with a fresh oracle run
on volume, area, centroid and tight bounds. Both the result and its
analytic STEP read-back pass Full with zero unchecked pairs and match
the [reduction's inside, outside and boundary probes](../sketch-left-edge-cut-229/expected.json).
The reduction also checks the public interference query's partial
overlap of volume `6` and the cut's provenance.

Stem `272`'s original prefix builds one genus-1 lump with 18 vertices,
27 edges and 11 faces on the same release wheel (SHA-256
`de62ddaa66b1ae1723cb0ba6a7c29c1f791dda89b149f21f6daffdb82c3e570f`).
The fresh oracle agrees on volume, area, centroid and tight bounds.
The result and its analytic STEP read-back pass Full with zero
unchecked pairs and match the [reduction's probes](../sketch-left-edge-cut-272/expected.json).
The reduction checks partial overlap of volume `147.04962081609756`
through public interference and checks the cut's provenance. The prefix
comparison table's digest is
`61596160c1b98b5e05368d9358b45809e51b963d0f0e699775b8eb05f19f5145`.

Stem `629`'s original prefix builds one genus-1 lump with 22 vertices,
33 edges and 13 faces on the same release wheel. The fresh Open CASCADE
oracle agrees on volume, area, centroid and tight bounds. The result and
its analytic STEP read-back pass Full with zero unchecked pairs and match
the [reduction's probes](../sketch-left-edge-cut-629/expected.json).
The reduction checks partial overlap of volume `19880` through public
interference and checks the cut's provenance. The prefix comparison
table's digest is
`3e0d9e24fe7fc7c1f14f1e1a7a94bc35a08b178bbc6dc536c0f4f4c558e82dea`.

Stem `637`'s original prefix builds one genus-1 lump with 12 vertices,
18 edges and 8 faces on the same release wheel. The fresh Open CASCADE
oracle agrees on volume, area, centroid and tight bounds. The result and
its analytic STEP read-back pass Full with zero unchecked pairs and match
the [reduction's probes](../sketch-left-edge-cut-637/expected.json).
The reduction checks partial overlap of volume `112491.06193096496`
through public interference and checks the cut's provenance. The prefix
comparison table's digest is
`c72ce9c43527c891ea7fff2f8adde893b5ab7fdcfbf0aee11ae141cbfbf365c9`.

### Bounded tangent rulings

[ADR-0101](../../../../docs/adr/0101-a-bounded-tangent-ruling-can-separate-cut-lumps.md)
admits both rulings on each of the three cuts proven to have disjoint
interiors. The [87](../sketch-left-edge-cut-87/fixture.json),
[205](../sketch-left-edge-cut-205/fixture.json) and
[645](../sketch-left-edge-cut-645/fixture.json) reductions check the
audited ruling coordinates, a plane and a cylinder coedge of opposite
orientation in each shell, and separate edge and vertex identities
across shells. The created ruling edges come from both source faces
through provenance. The copies of the on-ruling seams in `205` and
`645` come from the corresponding tool seam.

The three original prefixes agree with fresh Open CASCADE 7.9.3.0
oracles on volume, area, centroid and tight bounds using a release
wheel with digest
`b5da3e4c9d62c1b2ff03e7e5b14944322eed3452099a0782ee002ad5bbb62434`.
The prefix comparison table digest is
`46f9a2b17fd71f0b6748700e074d46b4854f5b23940a6d924e23a1985e195e79`.
Each result has two genus-zero lumps and two copies of each contact
ruling and its vertices. The result and both solids read from its
analytic STEP file pass Full with zero unchecked pairs and match the
reduction's inside, outside and boundary probes.

| Stem | Arris V/E/F/L/S | Reason for difference from the prefix oracle |
| --- | --- | --- |
| `87` | 18 / 27 / 13 / 13 / 2 | Separate rulings and endpoints. Arris also keeps the seam through the large lump's cylindrical wall, adding a face, a seam edge and two arc subdivisions. |
| `205` | 16 / 24 / 12 / 12 / 2 | Separate rulings and endpoints. |
| `645` | 16 / 24 / 12 / 12 / 2 | Separate rulings and endpoints. |

### Release-wheel replay

Arris commit `9846df1b8f501fe579025498ac0f06e67e0c3904` was built as a
fresh release wheel and installed in a detached, lockfile-synced
arris-gym checkout at `90051d8c7f3f08ebb36f6a6a1c92ac60a042d84e`.
The replay reconstructed all eleven prefixes and verified both source
hashes for each row. Fresh CadQuery 2.3.0 / Open CASCADE 7.9.3.0 prefix
results reproduced the pinned prefix measurements. The full programs
used the pinned oracle rows, all eleven of which report `ok`.

| Stem | Prefix | Full program |
| --- | --- | --- |
| `11` | Same-lump `TangentContact`, `+f5`, `+f8` | Same-lump `TangentContact`, `+f14`, `+f17` |
| `87` | Two touching lumps | Agrees with oracle |
| `205` | Two touching lumps | Agrees with oracle |
| `229` | One lump | Agrees with oracle |
| `272` | One lump | Agrees with oracle |
| `280` | Same-lump `TangentContact`, `+f5`, `+f8` | Same-lump `TangentContact`, `+f14`, `+f17` |
| `408` | Same-lump `TangentContact`, `-f5`, `+f8` | Same-lump `TangentContact`, `-f5`, `+f8` |
| `629` | One lump | Agrees with oracle |
| `637` | One lump | Agrees with oracle |
| `645` | Two touching lumps | Agrees with oracle |
| `935` | Same-lump `TangentContact`, `+f2`, `+f5` | Same-lump `TangentContact`, `+f2`, `+f5` |

The exact reduction and the stem `11` prefix each returned
`OpDegenerateError` with the audited same-lump reason and the plate side
and bore wall in five fresh sandbox executions. The other three
refusals name the audited faces at the four-use rulings.

All seven successful prefixes agree with their fresh oracles on volume,
area, centroid and tight bounds. Their native bodies and analytic STEP
read-backs with healing off pass Full with zero unchecked pairs and
match the fixture probes. The three two-lump prefixes retain two edges
and four vertices at each audited ruling. All seven successful full
programs pass sandbox Full and agree with their pinned oracle rows on
volume, area, centroid and bounds. The slice has zero internal errors,
checker failures, timeouts or crashes.

| Artifact | Digest |
| --- | --- |
| Arris wheel SHA-256 | `4b99509e5b1cc0442f8f922d32f7d7584573af198be999989dfd6d1c46b45dbe` |
| Prefix agreement table | `06fa660ac92345e6aebe65343ecd8dddcd0b9e094db4f2a62ff028b44a17b023` |
| Fresh prefix oracle JSONL SHA-256 | `ec244b0f221376b03d7da8206eeaaeee2f3648c05f4d532718e779c9f6acc599` |
| Full-program table | `1209a27d44325336bd69e2b638caaebc0b94568979f804d8dd2f305b9f02e7e9` |
| Pinned full-program oracle slice | `2ee6caea7741daa22816a41b679a8ba8b623a2476a18d70e97604b3c66a28315` |

## Left-edge cut selection

The 0.12.0 rescore in arris-gym `096137d` still shows four builder
faults in the eleven programs originally grouped by a one-coedge edge.
The reviewed `af306aec` wheel above reproduces the same split against
the pinned corpus at `90051d8c`. The reduction of stem `11` reports
`OpDegenerateError` for the plate side and bore wall (`+f5`, `+f8`) in
five fresh sandbox runs. Open CASCADE builds it with volume
`337.168146928204`, area `377.6991118430775` and nine faces in one solid.

| Current result on the 11-program slice | Stems |
|---|---|
| `OpInternalError`, one coedge | `229`, `272`, `629`, `637` |
| `OpDegenerateError`, reports tangent contact in one lump | `11`, `87`, `205`, `280`, `408`, `645`, `935` |

All eleven pinned oracle rows are `ok`. The fidelity table digest is
`9e77c266b8368309b8c7d6ed48df2c2d8e766f183f1c30c5c0731bfe5731d819`.
The oracle slice digest is
`2ee6caea7741daa22816a41b679a8ba8b623a2476a18d70e97604b3c66a28315`.
The [prefix audit](#cad-recode-prefix-audit)
traces the four builder faults to periodic face membership. Four cuts
have a tangent ruling within one lump. The other three cut prefixes
have two disjoint interiors that touch along two rulings. These findings
set the scope of the [eleven-row replay](#left-edge-cut-replay), including
the exact left cut and its clearance and opening controls.

## Left-edge cut replay

The reviewed release wheel at `48ca1f4c56606250965e37263b443c3a039d43f3`
(SHA-256 `4b72392d0832a8fe49f9f1f87174708b43c31069e3fbc38f9768871035b6a87c`)
replayed all eleven CAD-Recode programs at arris-gym `90051d8c`.
Seven pass sandbox Full and agree with the pinned Open CASCADE oracles.
Their original prefixes pass Full and analytic STEP read-back with zero
unchecked pairs, match the fixture probes, and agree with fresh oracles.
The other four programs name the audited faces of a same-lump tangent
contact. The exact reduction and stem `11` prefix each name the plate
side and bore wall in five fresh sandbox executions.

| Slice outcome | Stems |
|---|---|
| Build after periodic face membership correction (ADR-0100) | `229`, `272`, `629`, `637` |
| Build after separating the touching lumps at the deciding cut (ADR-0101) | `87`, `205`, `645` |
| Named same-lump tangent refusal | `11`, `280`, `408`, `935` |

The slice has zero internal errors, checker failures, timeouts or crashes.
All eleven oracle rows are `ok`. The full-program table digest is
`1209a27d44325336bd69e2b638caaebc0b94568979f804d8dd2f305b9f02e7e9`.
The pinned oracle slice digest is
`2ee6caea7741daa22816a41b679a8ba8b623a2476a18d70e97604b3c66a28315`.
The [fixture audit](#release-wheel-replay)
records the initial wheel's prefix and full-program decisions. The
reviewed wheel reproduces its prefix agreement and fresh oracle digests.
