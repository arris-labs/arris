# CAD-Recode edge and vertex contact audit

The [C13 selection](#edge-and-vertex-contact-selection)
pins the fifteen programs and the full-program replay. The prefix audit uses
CAD-Recode validation `17d554bbc50a23de6cf6a742a3e0ed867f000153`
(CC-BY-NC-4.0), arris-gym `90051d8c`, and the reviewed Arris `48ca1f4c`
wheel (SHA-256
`4b72392d0832a8fe49f9f1f87174708b43c31069e3fbc38f9768871035b6a87c`).
The prefix oracle is CadQuery 2.3.0 with Open CASCADE 7.9.3.0. The reduced
Rust recipes use the repository's Open CASCADE 8.0.1.0.0 oracle.

[Prefix records](prefixes.jsonl) give the original and prefix program
SHA-256, normalized oracle STEP SHA-256, operand Full checks and measures,
and the oracle measures and incidence before export. Each shell has its own
Euler characteristic and coedge histogram, with both uses of a seam counted.
A shell with ordinary incidence has genus `1 − χ/2`. A pinched shell can
have an odd Euler characteristic or a disconnected fan. The component sizes
count connected faces through two-use edges, excluding any four-use edge.
Interior witness probes and contact probes use a tolerance of `1e-7`.

## Deciding operations

Every operand in the table passed Full with zero unchecked pairs. The
seven prefixes the baseline built also passed Full after analytic STEP
read-back with healing off. All sampled point classes agreed for those
seven. The baseline put both of `565`'s interior witnesses in one lump.

| Stem | Source call and span | Arris operand shells | Oracle solids / shells | Oracle volume | Oracle area |
|---|---|---:|---:|---:|---:|
| `670` | `union` `4:2–619` | 2 / 1 | 2 / 2 | 126982.35473 | 27139.819015 |
| `167` | `extrude` `3:64–228` | 1 / 1 | 2 / 2 | 64202.956196 | 12364.025916 |
| `565` | `extrude` `3:2–345` | 1 / 1 | 2 / 2 | 278144 | 46920.32561 |
| `337` | `extrude` `4:91–271` | 1 / 1 | 1 / 1 | 75012 | 11551.661038 |
| `14` | `union` `4:2–557` | 2 / 1 | 2 / 2 | 171089.49801 | 26959.715838 |
| `384` | `union` `3:2–265` | 1 / 1 | 1 / 1 | 90816.991299 | 16138.486077 |
| `447` | `union` `3:2–293` | 1 / 1 | 1 / 1 | 33779.292368 | 10187.291055 |
| `691` | `union` `3:2–595` | 1 / 3 | 3 / 3 | 56080.845834 | 14288.462691 |
| `918` | `union` `4:2–502` | 1 / 1 | 1 / 1 | 23433.409317 | 10188.308147 |
| `987` | `extrude` `4:62–182` | 1 / 1 | 1 / 1 | 1978.8847808 | 2403.4157457 |
| `461` | `union` `3:2–477` | 2 / 1 | 3 / 3 | 22332.773186 | 11271.219656 |
| `487` | `union` `3:2–377` | 1 / 1 | 1 / 1 | 32544.578241 | 7382.187067 |
| `899` | `union` `3:2–513` | 2 / 1 | 2 / 2 | 314486.61846 | 35215.584703 |
| `923` | `union` `3:2–277` | 1 / 1 | 1 / 1 | 101029.13641 | 23249.580946 |
| `925` | `union` `3:2–394` | 1 / 1 | 1 / 1 | 116147.60803 | 22015.323238 |

### Section construction and selection

- **670 baseline.** The final fuse first faults in the arrangement of the large
  box's top cap `f0` at `z = -16`. The right prism's arc walls `f42` and
  `f43` meet along `e103` at `(x, z) = (-24, -16)`. Its portion from
  `y = 22` to `30` lies in the cap. The pave has both endpoints
  (`v9` and `v2`). The wall/cap intersections `c3` and `c5` carry no
  section block there, while coincident image `i0` injects the ruling
  into the cap's split. The cap/cap line `c0` also has `v9` but retains
  only the intervals at `x = [-31, -29]` and `[-9, 6]`, so `i0` is the
  only arrangement edge at `v9`. The oracle keeps a free-ended coedge
  from `(-24, 30, -16)` to `(-24, 22, -16)` on the joined cap. The
  joined material connects around the ruling. The other oracle solid is
  the detached thin prism with two four-use rulings. The
  [two-arc reduction](../cad-recode-edge-vertex-contact-670/fixture.json)
  drops the thin prism and the remote arcs and reproduced the fault.
- **167 baseline.** The second region, a subtractive rectangle, first fails in
  `interference` before its cut. A direct cut reaches the same selection
  error. The extended tool's `e24` lies in the oblique target plane
  `f6` along `(x, z) = (-34, -10)`. The pave records the two in-range
  hits and lists `e24` as coincident with `f6`. It emits zero images, and
  neither of the two boundary section curves `c8` and `c9` emits a block.
  Selection classifies the unsplit piece on `e24` and has no transversal
  section on `f6` to choose a side. The fresh oracle cut leaves two solids
  with distinct interiors, opposite pairs on every edge in each shell,
  and two coedges per shell on the common ruling from `y = -17` to
  `20`. The [triangle reduction](../cad-recode-edge-vertex-contact-167/fixture.json)
  keeps the ruling and reproduced both errors.
- **565 baseline.** The third region cuts a quadrilateral across the entire width
  of the section. Its opposite vertices land at `(x, z) = (-40, 7)` and
  `(40, 10)`, at each level from `y = -32` to `32`. The cut spans
  both caps and both of these side walls, separating the two open
  interior regions. The oracle solids have volumes `155904` and
  `122240`, genus 1 and 0 respectively, and share the two rulings,
  each with one forward and one reversed use in each shell. The shared
  identity in Open CASCADE explains the global Euler count. Arris's
  pave has two endpoint hits per ruling and no retained block or image on
  either side wall. Both walls span the cap contacts in the result,
  joining the sectors into one genus-2 shell. The
  [box reduction](../cad-recode-edge-vertex-contact-565/fixture.json)
  removes the earlier hole and the stepped outline and keeps this
  discrepancy. The reduction's two solids each have genus 0.
- **337 baseline.** The historical contact occurs in the insert sketch's second
  region, a subtractive rhombus with one corner on the rectangle's side
  at `(-6, -22)`. Its four-use ruling is within one shell. The Arris
  prefix agrees on volume, area, centroid, bounds and probes. The pave
  marks the ruling coincident with the rectangular wall and emits no
  image. Arris leaves that wall undivided and reports genus 1. The first
  union covers the notch. Both operands of the last fuse and the result of
  the first fuse also agree. The first geometric measurement delta is
  at that last fuse (`union` `4:2–470`). [The measurement replay](#historical-final-union)
  traces the delta to integration over the trimmed cylindrical faces.

### Resolved prefix `670`

The two trimmed circular walls leave the ruling into the plate. The
section paves already describe the crossing contours, and the direct
coincident edge pass omits the interior image (ADR-0102). Selection removes
both arc-wall pieces along `y = 22…30`. The point on the ruling at `y = 26`
lies in the interior of the surviving plate cap. The source ruling from
`y = 30` to `32` is an ordinary two-use edge with source provenance. The
reduction gives one shell of genus 1 and agrees with Open CASCADE 8.0.1
on counts, measures and probes. The corpus checks the exposed ruling after
a rigid motion and a whole-period shift of the cylindrical pcurves.

The deciding fuse of the audited prefix operands gives two lumps at Full
with zero unchecked pairs. On analytic STEP read-back with healing off,
each solid independently passes Full with zero unchecked pairs, and each
has genus 2. Fresh CadQuery/Open CASCADE agrees on the two solid volumes
(`125002.3547340773` and `1980`), total area `27139.8190148679`, centroid
`(-7.8269064074, 11.6735823815, -14.2120705303)`, bounds and all six probes.
The normalized oracle STEP digest remains
`a67336baca6ebcc72e583766d27b47111bbe21491a51ffee80af4bb113ff8c3b`.
The same Python prefix built in the pinned arris-gym sandbox with the
step 2 wheel. The final candidate stops at an earlier cut in that
program. [Earlier refusal](#earlier-refusal-in-670) Its native body and both STEP roots give the same
Full, probe and partition verdicts.

| Shell | Arris vertices / edges / faces / loops | Oracle vertices / edges / faces / wires |
|---|---:|---:|
| Joined plate and prism | 38 / 58 / 20 / 22 | 39 / 59 / 20 / 23 |
| Thin prism | 24 / 40 / 14 / 14 | 24 / 40 / 16 / 20 |

The oracle's free-ended coedge accounts for the extra vertex, edge and
wire on the joined cap. The detached Arris prism carries through its two
rulings at `(10, 15, z)` and `(27, 15, z)` with two opposed uses each.
The oracle has extra planar face and wire uses there, including both
four-use rulings. Its incidence does not give a manifold genus for either
shell. The STEP partition and the interior probes distinguish the two
closed result lumps.

The [near-cap regression](../../regression/cad-recode-edge-vertex-contact-670-near-cap/fixture.json)
places the cap half a tolerance below the ruling. The trims head toward
the cap there, and the baseline `TangentContact` refusal still reproduces.

### Resolved prefix `167`

The two planar trims bound a convex corner inside the target wall. The
cut paves `e24` at `v0` and `v3`, on the target cap edges `e4` and `e8`.
Two crossing sections, one from each tool trim, reach each end. The
coincident pass now places this block on `f6` under
[ADR-0103](../../../../docs/adr/0103-a-planar-corner-can-span-a-wall.md).
The overlap query measures `3252.9166666666674`. The cut retains two
separate lumps. The dump shows `e35` and `e36`, each used in opposite
directions in one shell, with disjoint endpoint ids `v18, v22` and
`v19, v23`.

The fresh CadQuery/Open CASCADE oracle agrees on volume `64202.9561958413`,
area `12364.025915588862`, centroid `(-2.3047492090154575, 1.5, -1.8207466389938598)`
and bounds `[(-50, -17, -22), (24.440009921303954, 20, 22.072267985820105)]`.
Its normalized STEP digest remains
`d0b9f9857208025e30120ed6caca2985d345e58fc93dfc1f3ef6cb5518c01e8f`.
The Rust cut and the original Python prefix in the pinned sandbox both
pass Full with zero unchecked pairs. Each of their two analytic STEP
roots passes Full with healing off and zero unchecked pairs. Both roots
have 10 vertices, 15 edges, 7 faces, 7 loops and genus 0, as in the
oracle's per-shell incidence. One root has volume `5587` and contains only
the left interior witness. The other has volume `58615.9561958413` and
contains only the right interior witness. The contact probe lies on an
edge of each root and the exterior probe lies outside both. Open CASCADE
shares the two contact vertices and edge between its solids. Arris's
copies account for the global counts of 20 vertices and 30 edges.

The triangle reduction preserves both contact edge copies and all four
endpoint ids in the tool edge's provenance, including after rigid motion.
Displacing the tool four tolerances inward leaves one connected lump.
Moving it four tolerances outward opens a gap between two lumps. The
[half-tolerance offsets](../../regression/cad-recode-edge-vertex-contact-167-near-wall/fixture.json)
lie in the coincidence band without an exact corner. Their plane–line
selection refusal remains a separate regression.

The exact corner still builds after a shared rotation and translation by
`(1e8, 0, 1e8)`. In the [translated offset reduction](../cad-recode-edge-vertex-contact-167-far-wall/fixture.json),
the inward offset at `1e7` spans 27 coordinate ULPs and the outward
offset at `1e8` spans three. Both operands pass Full with zero unchecked
pairs in each case. Neither offset places a ruling image, so the overlap
query and cut report plane–line `Unsupported` on the wall and tool edge.
The Open CASCADE record merges both offsets into a contact at its
confusion precision.

The [three-operand reduction](../cad-recode-edge-vertex-contact-167-shared-sections/fixture.json)
cuts the triangular prism and rectangular tool out of a box. The box
and prism caps coincide. All four crossings that attach the tool corner
to the prism wall are stored first against the box and used again
against the prism. The corner image lets the cut build one solid of
genus 1 with volume `72.45` and area `162.05171906863455`, matching Open
CASCADE 8.0.1. The result keeps the box bounds and passes Full with
analytic STEP read back with healing off.

### Resolved prefix `565`

The cut paves the tool rulings `e57` and `e59` at `y = -32` and
`32`. Each end meets a target cap edge and two crossing sections from
the tool trims. The planar corner rule images the bounded blocks onto
`f4` and `f6`. The overlap query gives `180480`. The cut pairs the
surviving coedges into two shells.
[ADR-0103](../../../../docs/adr/0103-a-planar-corner-can-span-a-wall.md),
[ADR-0090](../../../../docs/adr/0090-a-shared-contact-is-copied-per-shell.md)

At `(x, z) = (-40, 7)`, tool `e57` generates `e88` and `e89`. At
`(40, 10)`, tool `e59` generates `e92` and `e93`. Each copy has one
forward and one reversed use in its own shell. Each source edge's
provenance also lists the four endpoints of its two copies.

The public Rust cut and the original Python prefix in the pinned sandbox
agree with fresh CadQuery/Open CASCADE on volume `278144`, area
`46920.32560985958`, centroid `(-0.2420616659, 0, 2.4194661758)` and
tight bounds `[(-40, -32, -50), (40, 32, 50)]`. The normalized oracle
STEP digest remains
`161ae49ee23bed3a99488993f9d7c3c715992fedb14a63d08700f6d850b1c82f`.
Both native results and all their analytic STEP roots pass Full with
zero unchecked pairs. Each STEP root read with healing off agrees with
its oracle solid on volume, area, centroid, bounds, incidence and probes.
The Python replay used the step 3 wheel with SHA-256
`4ee6b6ab7c93f91b9f5365323e3bc245df045f6ee18ec9013fd48890ad6f0e8d`.

| Shell | Volume | Vertices / edges / faces / loops | Genus | Interior witness |
|---|---:|---:|---:|---|
| Lower, with the earlier through-hole | 155904 | 26 / 39 / 15 / 17 | 1 | `(-3.634, 0, -23.959)` |
| Upper | 122240 | 10 / 15 / 7 / 7 | 0 | `(4.084, 0, 36.063)` |

Each witness is outside the other shell. The two ruling midpoints
`(-40, 0, 7)` and `(40, 0, 10)` lie on each shell, and
`(41, 33, 51)` is outside both. Open CASCADE shares the two rulings
and their four endpoints across its solids. The Arris result owns
36 vertices and 54 edges, with the same per-shell counts as the oracle.

The promoted box reduction retains both contacts. Open CASCADE 8.0.1
gives two genus-0 shells with volumes `180` and `140`. Its compound-wide
counts combine the shared
edges and endpoints. The corpus holds both shell volumes to their own
interior witnesses, checks that both ruling probes lie on distinct edge
copies in the native result and the STEP roots, and checks the source
provenance of the edge and endpoint copies.
[Box reduction](../cad-recode-edge-vertex-contact-565/fixture.json)

### Resolved prefix `337`

The operands pass Full with zero unchecked pairs. In the original
operation trace, tool ruling `e101` runs from `z = 72` to `-99` at
`(x, y) = (-6, -22)`. Paves on target cap edges `e80` and `e84`
bound the image on wall `f40` from `z = 15` to `-42`. The cut returns
`Reason::Input(InputReason::NonManifold)` naming the tool ruling under
ADR-0090 and ADR-0103. The original Python prefix also refuses on that
ruling as `+e21` in its own arena.

Fresh CadQuery/Open CASCADE 7.9.3 on the original prefix and direct Open
CASCADE 8.0.1 on the [cut fixture](../cad-recode-edge-vertex-contact-337-prefix/fixture.json)
each give one solid and one shell. The contact has four coedges on four
faces, two in each orientation. Excluding that edge leaves all eleven
faces connected through 25 opposed pairs. The shell has Euler
characteristic `-1`, so it has no manifold genus. The cut fixture
checks the image endpoints and the exact source edge in the refusal.
Its [oracle record](../cad-recode-edge-vertex-contact-337-prefix/expected.json)
preserves the contact, void and material probes.

#### Historical final union

The notch's XY footprint is within radius 28 of `(-13, 0)`, lies clear
of the channel `x = -17…-9`, and is covered through its entire height
by the first prism. Omitting it leaves the final material set invariant.
The [final-union fixture](../cad-recode-edge-vertex-contact-337/fixture.json)
exercises the two crossing cylindrical walls and their trims with the
covered notch omitted. It passes the corpus at default tolerances,
including Full, the blessed dump and analytic STEP read-back.

| Measurement of the final union | Volume | Area |
|---|---:|---:|
| Frozen and fresh CadQuery 2.3.0 / Open CASCADE 7.9.3 | 253656.0879278194 | 29129.905986308473 |
| Same final union with `clean=False`, default integration | 253656.09069993373 | 29129.905986308473 |
| Fresh 7.9.3, adaptive integration on the original result | 253655.99263285924 | 29129.896436741143 |
| Boundary integral, 128 subdivisions | 253655.9926614038 | 29129.896438260224 |
| Boundary integral, 256 subdivisions | 253655.99259378004 | 29129.896434450213 |
| Direct Open CASCADE 8.0.1, final-union fixture | 253655.9926349281 | 29129.896437008523 |
| Historical Arris replay, before the cut refusal | 253655.9926304772 | 29129.89643655333 |

The frozen centroid is
`(-3.1047300135054674, -2.9469246526653476, -2.3388635796553783)`.
The frozen bounds are
`[(-43.20016296601751, -28.0000001, -50.0000001), (44.00757401921918, 28.0000001, 50)]`.
The frozen result has one solid and 25 faces. The fixture's Arris STEP
reads back with healing off as one genus-1 shell with 28 faces and
zero unchecked pairs, with bounds
`[(-43.20016286601751, -28, -50), (44.00757401921918, 28, 50)]`.
Adaptive integration gives
`(-3.1047273969370552, -2.9469405337568646, -2.338862261083267)`.
At 256 subdivisions the boundary integral gives
`(-3.1047273920025633, -2.9469405334919063, -2.338862260900195)`.
The fresh normalized final STEP digest is
`9d490ceef4ed86df70ec1113de0bf8811ec8f8c78f63ec8b9d272bf5b5707977`.

On the same pre-export B-Rep, switching the two `BRepGProp` calls
from their default overloads to the adaptive overloads closes the
measurement gap. Measuring individual faces localizes the change to four
trimmed cylindrical faces on the two crossing supports. The two boundary
integrals agree within the fixture tolerances and give the same values
with or without the notch and with or without the final cleanup. Under
[ADR-0015](../../../../docs/adr/0015-a-fixture-may-declare-the-oracle-wrong.md),
the frozen figures are evidence of the historical measurement error.
Fresh direct Open CASCADE agrees with the independent integral on the
fixture, so the fixture uses its ordinary `expected.json` comparison.

To reproduce, run the original with CadQuery 2.3.0 and Open CASCADE
7.9.3 in the pinned oracle worker. Use the shape from
`cq.Compound.makeCompound(r.vals())` before STEP export. Compare
`BRepGProp.VolumeProperties_s` and `SurfaceProperties_s` on that same
shape with their default overloads and with `Eps = 1e-11`. For the
independent measurement, append `tools/oracle/sketch_boundary.py` from
arris-gym commit `0fc0547` to the program, followed by
`report_sketch_boundary(r, nodes, subdivisions=(128, 256))` with
`nodes` the 16 node-weight pairs from `numpy.polynomial.legendre.leggauss(16)`.
The integral uses the oriented planar and cylindrical trim curves
directly, so it also works on the program with only the subtractive
rhombus removed. Regenerate the direct 8.0.1 fixture record with
`expected.py` as below.

### Contact refusals

For all six refusals the named entity maps to the contact in the table.
Each contact's incident faces are connected elsewhere through ordinary
two-use edges of the same oracle shell. Where the oracle has additional
solids, they are separate from the refused contact. The reductions
isolate the contact and require `InputReason::NonManifold` with a source
vertex or edge at the audited location.

| Stem | Arris source entity | Incidence and connection away from the contact |
|---|---|---|
| [`14`](../cad-recode-edge-vertex-contact-14/fixture.json) | `+v50` | Two two-face fans at `(5, 11, -2)` in the 16-face shell. The bore rim touches the box's cap edge, and the box and prism join through the adjacent cap area. The other 18-face shell is separate. |
| [`384`](../cad-recode-edge-vertex-contact-384/fixture.json) | `+v26` | Two two-face fans at `(15, 15, 12)` in the 19-face shell. The cover strip joins the plate over the top cap, with its edge tangent to the bore. |
| [`447`](../cad-recode-edge-vertex-contact-447/fixture.json) | `+v18` | Two two-face fans at each of `(-1, 28, 1)` and `(19, 28, 1)`. The box joins both sides of the bore over cap area. The same shell has a separate four-use ruling at `(20, 50, z)` with `z = 1…13`. The reduction isolates the bore contact. |
| [`691`](../cad-recode-edge-vertex-contact-691/fixture.json) | `+v20` | Fans of two and three faces at `(-7, 25, -8)` in the 10-face shell. The arc lens and box join elsewhere over cap area. The other two shells have ordinary incidence. |
| [`918`](../cad-recode-edge-vertex-contact-918/fixture.json) | `+e8` | Four coedges in the 25-face shell on `(-10, 19, -45) → (-4, 19, -45)`, two in each orientation. The footprints overlap where the arc trough extends past `y = 14`, joining the prisms across their common cap. |
| [`987`](../cad-recode-edge-vertex-contact-987/fixture.json) | `+e29` | Four coedges in the nine-face shell on `(-32, 8, -16) → (-32, 49, -16)`, two in each orientation. The third region, a subtractive rectangle, clips the ring along one inner ruling. Material around the rest of the ring connects the sectors. |

#### Vertex refusal replays

The public Rust fuses and the pinned Python sandbox still refuse the
original deciding prefixes `14`, `384` and `691` on `+v50`, `+v26` and
`+v20`, respectively. Both operands of each fuse pass Full with zero
unchecked pairs. Fresh CadQuery/Open CASCADE gives the same prefix STEP
digests and fan incidence as the audit. Each reduced fuse checks the
exact source vertex on the named operand at the audited point. Direct
Open CASCADE 8.0.1 gives one solid and one shell in each reduction.

| Stem | Operand supplying the vertex in the reduction | Faces connected by opposed edge pairs |
|---|---|---|
| `14` | Pierced prism | 16 faces, 36 pairs |
| `384` | Drilled plate | 15 faces, 33 pairs |
| `447` | Drilled plate with the rim exposed at both contacts | 13 faces, 38 pairs |
| `691` | Two-arc prism | 10 faces, 23 pairs |

The original `447` now stops at the cut of the fourth sketch region in
`extrude` `3:64–292`. Its through-triangle tool reaches the plate wall
`f10` on `e44`, running from `(20, 50, -11)` to `(20, 50, 25)`. Both
operands pass Full with zero unchecked pairs. The paves on cap edges
`e14` and `e18` bound the wall image at `z = 1…13` under ADR-0103.
The public Rust cut and the pinned Python replay both refuse on `+e44`.
The replay used the same step 3 wheel as `565` above.

The `447` program truncated at the `extrude` call has SHA-256
`eae88f38bd0d633df7403e2a4be15916ac0e5c67b63ea666c85fde204e7de89c`.
The isolated call names the same tool ruling as `+e32` in its arena.
Fresh CadQuery/Open CASCADE 7.9.3 gives one solid and one shell, volume
`28059.29236831994`, area `8159.268537784137`, centroid
`(9.0005273279, 28.6470848559, 7)` and bounds
`[(-22, 7, 1), (40, 50, 13)]`. Its normalized STEP SHA-256 is
`d34f2c24b61e9beed70b931e513e2f6861a89facd7fd6c3edc61c0f10145dd50`.
Four faces use the contact ruling, twice in each orientation. All 12
faces connect through the other 28 opposed pairs. The material witness
`(9, 17.75, 7)` is inside, `(20, 50, 7)` is on the ruling and
`(41, 51, 14)` is outside. The
[triangle reduction](../cad-recode-edge-vertex-contact-447-prefix/fixture.json)
asserts the imaged interval and the exact ruling in the refusal. In its
Open CASCADE result, all ten faces connect through 22 ordinary pairs.
The [bore-rim reduction](../cad-recode-edge-vertex-contact-447/fixture.json)
still isolates the later vertex contact recorded in the original audit.

#### Edge refusal replays

The Rust operations and the pinned step 3 wheel reproduce both
`NonManifold` refusals. The two operands at each deciding call pass Full
with zero unchecked pairs. Fresh CadQuery/Open CASCADE reproduces the
prefix STEP digests and four-use edges in the audit.

- **918.** The cap pair `f0` and `f27` makes a reversed common block
  between `e8#1` and `e38#1`. It spans `x = -10…-4` at
  `(y, z) = (19, -45)`. The selected caps and walls retain two
  forward uses and two reversed uses. Viewed in a section normal to
  the edge, one sector occupies `y < 19, z < -45` and the other
  `y > 19, z > -45`. The face pieces of both sectors are connected
  through ordinary edges, via the overlap across the caps at the arc
  trough. Both radial pairs fall in one shell, so the fuse names
  `+e8` under [ADR-0090](../../../../docs/adr/0090-a-shared-contact-is-copied-per-shell.md).
- **987.** Paves at the annulus caps bound the image of the notch ruling
  `e29#1` on the inner cylinder `f14` for `y = 8…49`. The image
  retains both sides of the cylinder and both notch walls, with two
  forward and two reversed uses. The cylinder and the plane on
  `x = -32` bound a cusp toward `z > -16`. The cylinder and the
  plane on `z = -16` bound the other sector toward `z < -16`.
  The cusp gives two trims the same ray at the ruling, so ADR-0090's
  radial order refuses the edge. Ordinary edges already connect the
  four pieces around the annulus. The full call names `+e29`. The
  isolated prefix names the same extended tool ruling as `+e17`.

| Reduction | Source contact in the Rust assertion | Open CASCADE faces connected by opposed pairs |
|---|---|---|
| [918](../cad-recode-edge-vertex-contact-918/fixture.json) | Lower prism edge carrying the reversed common block | All 16 faces, 40 pairs |
| [987](../cad-recode-edge-vertex-contact-987/fixture.json) | Tool ruling imaged on the bore over `y = 0…2` | All 9 faces, 19 pairs |

Each Open CASCADE 8.0.1 reduction has one solid, one shell and exactly
one four-use edge with two coedges in each orientation. The corresponding
fresh prefix shells connect all 25 faces of `918` through 67 ordinary
opposed pairs, and all 9 faces of `987` through 19 pairs. The Rust
assertions require the exact source edge of the block or image.

The corner reduction matched its oracle on five candidate sandbox runs.
Each native result has two shells, with distinct edges and four vertex
ids on the common ruling `(0.5, 0.5, 0…2)`. Each copy has two opposed
coedges. Analytic STEP with healing off gives two independently Full
solid roots of volume 2, each with its own contact edge and endpoints.
The Rust edge-contact controls exercised both outcomes of a bridge.
Covering the contact joins the lumps. An exposed part of the ruling
gives a typed same-lump refusal.

### Originally refusing operations that build

The original 0.11.1 contact call defines each of these prefixes. On the
candidate they agree on geometric measures, solid count and probes. The
fresh oracle has ordinary two-use incidence in each shell.

- **461.** Three solids. Two share the ruling `(3, 41, -6) → (3, 41, 11)`;
  the third is disjoint. Open CASCADE splits the wall on `x = 3` at the
  contact, and Arris keeps an extra partition on `y = 42`. Both have
  27 faces overall.
- **487.** The first union has one solid; Arris has two additional
  coplanar pieces on `z = 12`.
- **899.** The final union leaves two solids that share
  `(-17, 23, -6) → (4, 23, -6)` in the oracle. Arris has two
  additional coplanar pieces on `x = 35`.
- **923.** The union has one solid. Arris has one additional coplanar
  piece on `y = 24`.
- **925.** The first union has one solid. Arris has eight additional
  coplanar pieces on the mating plane `x = -6`.

#### Fresh prefix and full-program comparisons

On the step 3 wheel, all ten runs agree with fresh CadQuery/Open CASCADE
at the pinned fidelity tolerances. Full reports zero unchecked pairs
before STEP and for each analytic STEP root with healing off. The roots
match the oracle's shell partition, genus, witness membership, volume,
area, centroid and bounds. The shared-edge witnesses in `461` and
`899` are on both contacting solids after read-back. All oracle shell
edges have two opposed uses, including the two coedges of a seam.

| Stem | Prefix volumes by solid | Full-program volumes by solid | Genus by full-program solid |
|---|---|---|---|
| `461` | 14742, 1782.773186, 5808 | 14742, 1782.773186, 5808 | 0, 1, 0 |
| `487` | 32544.578241 | 8601.344998, 32544.578241 | 1, 0 |
| `899` | 308942.618458, 5544 | 308942.618458, 5544 | 0, 0 |
| `923` | 101029.136408 | 101029.136408 | 0 |
| `925` | 116147.608026 | 128107.651258 | 1 |

The full programs `461`, `899` and `923` give the same normalized
oracle STEP digests as their prefixes. In `487` a disjoint curved prism
with a through-bore adds five faces and genus 1 in both kernels. Its full-program
normalized oracle STEP SHA-256 is
`1df343156fa8e14eb44cf942ccbf88c072365deda364363d8e1e0018521d2594`.
The last union in `925` leaves one genus-1 solid, with an eight-face
difference as in the prefix. Its full-program normalized oracle STEP SHA-256 is
`11b2c3e8299239dda69f0a9d13c744c2d993d044054a6235dcc4218a9f06a17a`.

## Pinned candidate acceptance

Arris `44ff37a68d8c4a298977f7afa7057eb225ce7236`
(`0.13.0.dev0`) was built with `maturin build --release` and installed
in a fresh arris-gym checkout at `90051d8c7f3f08ebb36f6a6a1c92ac60a042d84e`.
The fifteen-program `--slice` returned seven agreements and eight
`arris_refusal` rows against the frozen oracle. All fifteen oracle
rows were `ok`. There were zero internal errors, checker failures,
timeouts or crashes. Independent CadQuery 2.3.0 / Open CASCADE 7.9.3.0
replays reproduced the full-program oracle measures and normalized
STEP digests for all fifteen rows.

| Artifact | Digest |
|---|---|
| Candidate wheel SHA-256 | `1cfbe397decd1e30a00b4fb682a37c3607bb2154f991c6644b6c61ec9efee317` |
| Fidelity table digest | `79d595037f97420a93119a06085ff3331c57cf39b00983d35d6973b808ef3a55` |
| Fidelity gzip SHA-256 | `54b7eaeb0c7a4dac2d691b3750bf3b4064889ab37c12094add45382ed73fe723` |
| Oracle slice digest | `3c0ed9cb5036466b9a62a1a47c9210f832abe06cedf80afe8420361ebd1f3b8d` |
| Oracle slice gzip SHA-256 | `321a9d4781c90424076b37c770debbac055a011d1b88970ad4390cdbac927b30` |
| Frozen oracle input gzip SHA-256 | `023832778e951a7901c1ba1c75d6f11ad0bf83b94266156bec4cbca6b3989bd3` |
| Corner oracle JSON SHA-256 | `ca7b9949312c8acada3b517c01dbaf1107ef38809754e44e1759eeb99c1f0b18` |

The independently evidenced verdicts below use fresh decisive-prefix
and full-program oracles. Every built prefix and full program passed
native Full and analytic STEP read-back with healing off, with zero
unchecked pairs in each root. The root count and genera are listed in
oracle solid order. Each root agrees on volume, area, centroid, bounds
and probe membership. Each refusal names the contact on its source
operand. The affected operations have Full operands and produce no
Arris result body to check or export.

| Stem | Frozen full-program outcome | Fresh evidence for the candidate | Prefix STEP root genera | Full STEP root genera |
|---|---|---|---|---|
| `14` | Disagree, `+v50` | Same-lump bore-rim fan | — | — |
| `167` | Agree | Two lumps across the cut. The full program adds a separate prism of volume `15585.441154459`. | 0, 0 | 0, 0, 0 |
| `337` | Disagree, `+e48` | Same-lump through-rhombus ruling, `+e21` in the isolated prefix | — | — |
| `384` | Disagree, `+v26` | Same-lump bore-rim fan | — | — |
| `447` | Disagree, `+e44` | Earlier same-lump through-triangle ruling, `+e32` in the isolated prefix | — | — |
| `461` | Agree | Two solids share a ruling. The third is disjoint. | 0, 1, 0 | 0, 1, 0 |
| `487` | Agree | The full program adds a separate through-bored prism. | 0 | 1, 0 |
| `565` | Agree | Two rulings are each copied once per shell. | 1, 0 | 1, 0 |
| `670` | Disagree, `+e33` | Earlier same-lump through-diamond ruling in the thin prism | — | — |
| `691` | Disagree, `+v20` | Same-lump fan at the box and arc lens | — | — |
| `899` | Agree | Two solids share one edge. | 0, 0 | 0, 0 |
| `918` | Disagree, `+e8` | Same-lump reversed common block | — | — |
| `923` | Agree | One solid with an extra coplanar face in Arris | 0 | 0 |
| `925` | Agree | The continuation retains one genus-1 solid | 1 | 1 |
| `987` | Disagree, `+e29` | Same-lump notch ruling, `+e17` in the isolated prefix | — | — |

The full `167` oracle STEP SHA-256 is
`d9e2febf74db7cc1dab1cd72e818356aab720cdc1c21c187a5e49562c23eda9e`.
Its three root volumes are `15585.441154459`, `58615.956195841` and
`5587`. The contact witness at `(-34, 1.5, -10)` is on both cut
lumps and outside the new prism. The full `565` oracle STEP digest
matches its prefix.

The historical `337` frozen disagreement compared the built final
union with Open CASCADE's default integration. Fresh default
integration reproduces the frozen values and adaptive integration on
that same boundary resolves the discrepancy, as does the direct
boundary integral. The covered-notch final-union fixture agrees with
direct Open CASCADE 8.0.1 and passes Full and STEP. In the original
program the current refusal occurs earlier, within the insert sketch,
and the fresh prefix confirms the four-use ruling. The fidelity
disagreement for this candidate records that refusal.
[Historical final-union measurements](#historical-final-union)

The candidate corner reduction matched its pinned oracle on five
sandbox runs. Five additional topology replays confirmed two genus-0
lumps at Full with zero unchecked pairs. The common ruling has two
edge ids and four endpoint ids, with two opposed coedges per edge.
Analytic STEP with healing off gives two separate Full solid roots of
volume `2`, each owning its contact edge and endpoints. The pinned
combined volume is `4`, area `20`, centroid `(0.5, 0.5, 1)` and
bounds `[(-0.5, -0.5, 0), (1.5, 1.5, 2)]`.

### Earlier refusal in `670`

The original program first refuses in `face` at `4:2–300`, while
validating the third sketch region by a unit-thickness cut. The first
subtractive diamond touches the thin prism's outer wall at
`(10, 15)`. The extended tool ruling `+e33` runs from `z = -1` to
`2`, with image from `z = 0` to `1`. Both operands pass Full with
zero unchecked pairs.

The unit-thickness deciding prefix has program SHA-256
`e10dd5359be97fedf5c758b16101b51338388d5fae04d415015bb26f39059631` and
fresh normalized oracle STEP SHA-256
`29c5fe36c3db7d936580c0ce287e94fa0c4b9a0ae1e30bbb0273153054cd6844`.
Open CASCADE gives two solids. The affected prism has volume `67`,
area `191.65685424949237` and four coedges on four faces at the ruling,
two in each orientation. Its eleven faces connect through 25 ordinary
opposed pairs, including through material beyond the diamond. The
large rectangle's prism is separate. The reduction uses the exact
unit-thickness thin prism and diamond, and its direct Open CASCADE
8.0.1 oracle reproduces that shell. The Rust corpus asserts the
imaged interval and `NonManifold` on the source tool edge.
[Thin prism reduction](../cad-recode-edge-vertex-contact-670-prefix/fixture.json)

The audited later fuse still builds from its captured operands and
exercises the independent cap arrangement fix. Its detached prism is
the same part with both subtractive diamonds applied and extruded to
`z = -46…-16` in the historical oracle, with a four-use ruling at
each diamond. [Later fuse](#resolved-prefix-670)

The Rust acceptance filter and corpus lint passed all 38 tests,
including the reduced `670` prefix. The cylinder–box touching-lump
property passed, as did all 16 Python tangency tests.

## Reviewed candidate replay

Arris `42821c1878322e6e471c2266fcbef09d4424e2af` builds the release wheel with
SHA-256 `16a4db1a301aa2ec36d94ac92e944ac08a6a32631c7d9126c4d3bec05406aa56`.
The frozen and fresh full-program replay tables both give seven
agreements and eight named same-lump refusals, with zero internal
errors, checker failures, timeouts or crashes. The tables share the
fidelity digest `79d595037f97420a93119a06085ff3331c57cf39b00983d35d6973b808ef3a55`.
Fresh Open CASCADE reproduces the pinned normalized STEP digests
for all fifteen audit prefixes and the two earlier deciding prefixes.
Fresh measures and digests also agree for all fifteen full programs.
Direct Open CASCADE reproduces all seventeen pinned fixture records.
The seven successful prefixes and full programs pass Full natively
and on every analytic STEP root with
healing off, with the oracle solid volumes and genera. Five corner
replays match the oracle measures and confirm two distinct edge ids
and four endpoint ids along the common ruling before and after STEP.
The Rust corpus and touching-lump property, public-operation budget
tests, Python tangency slice, workspace full gate and parallel-feature
`arris-ops` suite pass on this tip.

## Reproduce the audit

Use the pinned environment in the
[candidate-wheel recipe](../../../../.agents/skills/close-cycle/SKILL.md#cad-recode-on-the-c13-candidate).
Run each original with `Sandbox.run(..., dialect="cq")`. The source span
selects the call expression with one-based lines and zero-based UTF-8 byte
columns, end exclusive. Keep the source text before that statement. For
a union, write `r=` followed by the indicated call and a line feed.
For an extrusion with a listed region, count region calls along the
sketch receiver chain (excluding calls inside arguments). Truncate that
chain after the indicated region and append `.finalize().extrude(distance)`
with the original distance. For `670`'s earlier `face` call, use
the selected expression beginning with `cq.Workplane("XY").sketch()`
and append `.finalize().extrude(1)`. The hash identifies the resulting
text with one trailing line feed.

For the Arris trace, check the actual target and extended tool at the
exiting `_fold` or `_combined` frame. Use the result of the arrangement
inspection in [inspect](../../../../.agents/skills/inspect/SKILL.md#where-does-a-boolean-go-wrong--the-pave-model).
For the oracle, pass the programs to arris-gym `tools/oracle_run.py`
`run_many`. Inspect the pre-export result by walking each shell's faces
and wires with `TopExp_Explorer(…, TopAbs_EDGE)`; group edge and vertex
identities with `TopTools_IndexedMapOfShape`. For vertex fans, join
incident faces across the edges at the vertex. For a four-use edge,
check connectivity with that edge excluded. Classify witnesses against
each `TopoDS_Solid` separately with `BRepClass3d_SolidClassifier`.
For each built row, run both the prefix and the unmodified program
through `run_many`. Repeat the shell and probe checks on the full output.
Read the sandbox result's native body, write analytic STEP and read it
back with healing off. Match each root to the oracle solid by its probe
membership vector, then compare genus and measures at arris-gym's
fidelity tolerances.
The repository reduction expectations are regenerated with
`uv run --project tools/oracle tools/oracle/expected.py <fixture-dir>`.

```sh
ARRIS_PROPTEST_CASES=16 cargo nextest run --profile fast -p arris --test corpus \
  -E 'test(/^boolean_cad_recode_edge_vertex_contact_/)'
ARRIS_PROPTEST_CASES=16 cargo nextest run --profile fast -p arris --test corpus \
  -E 'test(/^regression_cad_recode_edge_vertex_contact_/)' --run-ignored only --no-fail-fast
```

## Edge and vertex contact selection

The 0.11.1 baseline grouped fifteen rows by the edge or vertex contact
diagnostic. The same program hashes in the 0.12.0 rescore gave four
agreements and eleven contact refusals. The sketch lift in arris-gym
ADR-0023 surfaced the original refusals. C13 selected the prefix audit
against the touching-lump contract in ADR-0088 through ADR-0090.
The CAD-Recode validation pin is `17d554bbc50a23de6cf6a742a3e0ed867f000153`
(CC-BY-NC-4.0), with CadQuery 2.3.0 and Open CASCADE 7.9.3.0 as the oracle.

The reviewed `48ca1f4c` wheel from the left-edge replay has the same
kernel and binding sources as `18d3a811`. On arris-gym `90051d8c`, the
corner reduction of two prisms touching along one vertical edge passed
five fresh sandbox runs and matched its pinned oracle. The full-program
slice has fifteen `ok` oracle rows.

| Selection replay result | Stems |
|---|---|
| Builds and agrees | `461`, `487`, `899`, `923`, `925` |
| Builds with measure discrepancies | `337` |
| Builds with one Arris shell and two Open CASCADE solids | `565` |
| `OpInternalError`, dangling section of f0 | `670` |
| `OpUnsupportedError`, plane f6 against line e24 | `167` |
| `OpDegenerateError`, names a vertex | `14`, `384`, `447`, `691` |
| `OpDegenerateError`, names an edge | `918`, `987` |

The fidelity table digest is
`38fb445e369f4bff52bbd976929ce9445da8189f056735ef8dd974569cfcbc8a`.
The oracle slice digest is
`3c0ed9cb5036466b9a62a1a47c9210f832abe06cedf80afe8420361ebd1f3b8d`.
The replay produced zero checker failures, timeouts or crashes. At `337`,
the relative volume and area deltas are `3.76e-7` and `3.28e-7`, and the
centroid delta scaled by the bounds diagonal is `1.12e-7`. At `565`,
all four geometric measures agree. The audited material connectivity will
decide the solid count. Both bodies passed Full with zero unchecked pairs
after native read-back. Stem `167` agreed on 0.12.0. Stem `14` first
refuses at its second union on 0.11.1. The
[prefix audit](#deciding-operations)
records the deciding operation and incidence for each candidate result.
