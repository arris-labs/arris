# Tangent-boss arrangement evidence

## C16 second boss baseline

On `b0c220f85e81cdae228f74e6e724bcde1ccd449d`, the 5000-case
[chunk 280 replay](../../../docs/BACKLOG.md#face-arrangement-is-not-a-subdivision-in-split-and-multi-tool-properties)
shrinks to the [saved posed chain](../boolean/fuse-tangent-boss-second-union/fixture.json).
The property and all three explicitly run ignored tests fail at the
second boss's fuse with a dangling section on its cylinder wall. The
recipe encodes the pose as axis and angle. The
[chained test](../../../crates/arris/tests/corpus/tangent_boss_corner.rs)
uses the saved quaternion and runs the second fuse after native read-back.

The posed and identity-pose inputs pass Full with zero unchecked rows.
The first union audits and passes Full after native read-back, retains
the bar's faces, loops, edge ranges and pcurves, and has Euler residual
zero. The model appends a body and shell for that union. The first
boss lies inside the bar and touches its far end. Removing that fuse
and using the bare bar preserves the second fuse's failure in both
poses. The [unposed reduction](../boolean/fuse-tangent-boss-second-union-reduced/fixture.json)
uses a `4 × 2 × 2` bar and a radius-one cylinder of height two at
`(-1, -0.9993, 0)`. The neighboring control changes only the across
coordinate to `-0.999`. That fuse passes Full with zero unchecked rows,
audits and agrees with the closed-form volume.

### First lost incidence

In the saved draw, the cap `f7` and wall `f22` meet in a circle
with four paves. In unposed coordinates, the cap chart uses
`u = x + a, v = y + b`. The top of the near side ruling is
`v1` on cap side trim `e20` at `(2.47908803e-7, 0)` in
that chart. The end tangency is `v5` on cap end trim `e23`
at `(0, 0.0007041431278553834)`. On the cylinder, the same paves
are at `(3.142296796775836, c)` and `(π, c)`, with
`c = 1.0295344025214965` and the seam at `u = 0/2π`.
The end trim has a resolved touch hit at `v5` and the side
trim has a crossing hit at `v1`. No images, common blocks or
shared straight sections participate.

The cap's midpoint for the short block from `v5` to `v1`
lies about `6.20e-8` inside the end trim, within the `1e-7`
band. The cylinder chart classifies it inside. Both cap endpoints
are claimed by their respective trims, so `inside_block` drops
the block. The ordinary long cap block ends at `v5`. The other
short cap block reaches the actual cylinder seam and survives.
The near side ruling starts at `v2` on the lower cylinder rim
where the rim split and the side–boss-bottom section meet. It ends
at `v1` where the cap's trim has a pave and the cylinder has no
continuation. The wall's face walk finds only the incoming ruling's
twin at that node. The same missing block disconnects the long
cap arc at the wall's `v5` node.

[ADR-0116](../../../docs/adr/0116-preserve-the-cap-crossing-beside-a-tangent-end.md)
addresses the loss of a short cap arc at a tangent end. Its recovery
expects three circle paves and a tangent end on a written cylinder
seam. This draw has four paves and the tangent end is an interior
point of the periodic chart. The crossing and tangency are distinct
paves. The planar side and end supports enter through different
pairs. [ADR-0114](../../../docs/adr/0114-order-a-circular-image-at-a-merged-planar-corner.md)
and [ADR-0115](../../../docs/adr/0115-a-tangent-rim-meets-a-planar-section-at-one-point.md)
address merged incidences and circular edge images. The wider-clearance
control's short block midpoint is about `1.25e-7` from the cap's end
trim and the ordinary inside test keeps it.

### Open CASCADE baseline

Open CASCADE 8.0.1 builds both sequential unions. The first union
records volume `162.74582496406728`, area `265.0926391071527`,
centroid `(-50.25362945269696, 39.638615415392934, 43.775111627874736)`,
and `8/12/6/6/1` vertices, edges, faces, loops and shells. The
posed native-read Arris first union agrees through STEP on all those
fields, inertia, and the six probes in the saved recipe with both
extension probes outside. Open CASCADE retains an internal ruling
on the far end from the contained boss. It does not bound a face
or count toward the oracle's STEP topology.

The [saved second union](../boolean/fuse-tangent-boss-second-union/expected.json)
records volume `173.23614549106782`, area `287.15443775320097`
and centroid `(-50.80550942861848, 39.60517911611424, 44.10291723093533)`.
The two extension probes are inside. The other four classes stay
the same. Removing the pose gives the same counts and probe classes.
The [reduction](../boolean/fuse-tangent-boss-second-union-reduced/expected.json)
records volume `20.710988931593363` and area `50.56217085964503`.
Both second fuses record `13/20/9/9/1` and genus zero. Open
CASCADE extends the long cap circle to the near crossing and
uses the bar's side–end edge as the near ruling, at `3.48e-7`
edge tolerance for the saved geometry. The true near side section
lies about `2.48e-7` away from that edge. The far crossing has a
separate ruling and short arc to the actual cylinder seam.

The saved closed-form volume is `173.23614558185784`. For the
round reduction, write `d = 0.0007` for the disk center's inward
offset from the lower side. The overlap disk segment area is
`A = π - acos(d) + d sqrt(1 - d²)`. Its overlap height is one,
so volume is `16 + 2π - A = 20.710988980499025`. The union area
is the box area less the side chord and twice the overlap disk
segment, plus the exposed cylinder wall and two full disks. It is
`50.56217110447357`. The reduction's Open CASCADE volume and
area are below these expressions by about `4.89e-8` and
`2.45e-7`, respectively. These exceed the default relative
comparison for this smaller body. [ADR-0123](../../../docs/adr/0123-preserve-a-cap-crossing-at-an-interior-tangency.md)
records the closed forms used for the reduction and the retained
end tangency in both Arris results. The external analytic STEP
read-back failure is held in the
[reduced STEP regression](fuse-tangent-boss-second-union-occt-step/fixture.json).

The [imprinted cap](../boolean/fuse-tangent-boss-second-union-imprinted/fixture.json)
keeps the saved pose and increases the first boss's height to
`1.6331551012949455`. It reproduced the same missing block after
the contained first boss case passed. The first union is Full-valid
after native read-back and leaves one cap loop with a circular
trim over 20 units from the suspect corner. The remote-circle
clearance test brackets the edge tolerance. The volume added by
the first boss is `π (1.6331551012949455 - c)`.

## C16 candidate replay

Candidate `73b53a94603adf89b30ce2b1085306949dc48339` passes the
exact `tangency_prop` property for each selected chunk with its original
Nightly seed and `ARRIS_PROPTEST_CASES=5000`.

| Property | Nightly chunks |
| --- | --- |
| `a_bar_with_bosses_tangent_to_its_ends_matches_its_closed_forms` | 280 (Dec 3), 311, 421, 123, 223, 107, 592, 233, 359, 617, 277 (Nov 30) |
| `a_column_tangent_to_a_bore_matches_its_closed_forms` | 300 (Dec 1), 444 (Dec 3) |

The Nightly dates, seeds and replay commands are in
[Findings](../../../docs/BACKLOG.md#face-arrangement-is-not-a-subdivision-in-split-and-multi-tool-properties).

All 31 focused corpus tests pass with `ARRIS_ORACLE_CACHE=off`,
covering the tangent-boss and tangent-bore fixtures, the BenchCAD
I-beam fillet seam, dovetail and sprocket. The chained test requires
both fuses to build in the saved pose. After native read-back, each
result passes Full with zero unchecked rows and has one genus-zero
shell with Euler residual zero. Each fuse passes its provenance
audit and the applicable oracle and closed-form comparisons. The
second fuse on the live model writes the same native bytes as the
fuse on the read-back first union. Interrupting the second fuse by
budget or caller poll at the last tick restores the input bytes.

```sh
ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus \
  -E 'test(fuse_tangent_boss) | test(cut_bore_tangent_column)
  | test(benchcad_i_beam_fillet_seam)
  | test(=boolean_benchcad_dovetail_duplicate_curve)
  | test(=blend_benchcad_sprocket_point_contact)'
```

The operation-wide cancellation check passes with the committed
step counts. The saved chain, imprinted cap and bare-bar reduction
use 96, 100 and 66 steps, respectively.

```sh
cargo nextest run -p arris-ops --test cancel \
  -E 'test(a_budget_stops_every_operation)'
```

## Kernel corpus

The three ignored reductions reproduced their arrangement faults on
`02e6dd040e76372eb7e29922b67891b56653ac87`. The candidate
`f5a14c18cade5a1edc412446e809dd63cb0cf284` builds all three through
public `fuse`. Each result passes Full with zero unchecked rows after
native read-back and has one genus-zero shell with Euler residual zero.

| Reduction | Arris vertices / edges / faces / loops | Open CASCADE faces |
| --- | --- | ---: |
| [Coplanar cap corner](../boolean/fuse-tangent-boss-coplanar-cap-corner/fixture.json) | 12 / 21 / 11 / 11 | 11 |
| [Near the bar edge](../boolean/fuse-tangent-boss-near-bar-edge/fixture.json) | 12 / 19 / 9 / 9 | 10 |
| [Past the bar cap](../boolean/fuse-tangent-boss-past-bar-cap/fixture.json) | 13 / 20 / 9 / 9 | 10 |

The three results meet the committed volume, area, centroid and probe
comparisons. Open CASCADE writes a coplanar end imprint in each ten-face
result. The past-cap inertia comparison uses the exact circular-segment
integral. [Corner rule](../../../docs/adr/0114-order-a-circular-image-at-a-merged-planar-corner.md) ·
[Near-edge imprint](../../../docs/adr/0115-a-tangent-rim-meets-a-planar-section-at-one-point.md#evidence) ·
[Past-cap imprint and inertia](../../../docs/adr/0116-preserve-the-cap-crossing-beside-a-tangent-end.md#evidence)

All 258 registered boolean corpus tests passed with the blessed dumps
and `ARRIS_ORACLE_CACHE=off`. All seven saved-draw, short-seam refusal
and fixture-registration checks passed in a separate selection that
includes the module-qualified tests. The `tangency_prop`, `boolean_prop`,
`multi_tool_prop` and `cancel_prop` suites passed all 187 selected tests
with the default `ARRIS_PROPTEST_CASES=256`.

All nine recorded Nightly chunks pass
`a_bar_with_bosses_tangent_to_its_ends_matches_its_closed_forms` with
`ARRIS_PROPTEST_CASES=5000`, the recorded seed and the named chunk.

| Nightly date (UTC) | Chunks |
| --- | --- |
| 2026-11-20 | 311 |
| 2026-11-21 | 421 |
| 2026-11-22 | 123 |
| 2026-11-23 | 223 |
| 2026-11-24 | 107 |
| 2026-11-26 | 592 |
| 2026-11-27 | 233 |
| 2026-11-28 | 359 |
| 2026-11-29 | 617 |

Each saved failing operation also builds in its recorded pose and
matches the closed-form union volume after native read-back. Chunks
233 and 617 exercise both fuses, with the second run on the original
model and on the first union read back from native bytes. The successful
draws audit provenance and check deterministic bytes and rollback on
budget and caller-poll interruption. [Chained input tests](../../../crates/arris/tests/corpus/tangent_boss_corner.rs) ·
[Seeds and replay command](../../../docs/BACKLOG.md#face-arrangement-is-not-a-subdivision-in-split-and-multi-tool-properties)

## Pinned 39-row BenchCAD replay

Arris `f5a14c18cade5a1edc412446e809dd63cb0cf284` built the
`arris-0.13.0.dev0-cp310-abi3-manylinux_2_34_x86_64.whl` candidate.
An isolated import confirmed Arris `0.13.0.dev0` from the locked
arris-gym `fe5a8446823e3e9d144b012dd5b1fc7a4d59708e` environment.
The source dataset is BenchCAD `5919f578ab09ec283603a082fab07c7639ab56eb`
under CC BY 4.0. The 15 arrangement errors and 24 retainer checker
failures selected from `1d577e97620336a122099bce4d01f66d7b4abe82`
match all 39 source SHA-256 values in the pinned fidelity and oracle
rows and in the replay tables. [Pinned input tables](https://github.com/arris-labs/arris-gym/tree/1d577e97620336a122099bce4d01f66d7b4abe82/tests/fixtures/c2/benchcad)

```sh
.venv/bin/python -E -s tools/cq_corpus.py --corpus benchcad \
  --slice "$checkpoint_dir/slice.txt" \
  --replay-oracle-rows "$checkpoint_dir/pinned-oracle.jsonl.gz" \
  --out-dir "$checkpoint_dir/out" --work-dir "$checkpoint_dir/chunks" \
  --workers 4 --timeout 240
```

| Artefact | SHA-256 or runner table digest |
| --- | --- |
| I-beam retirement wheel (`8562d1dbc6fd756d71eddd9f2196e6ff08db7a35`) | `7b95c57b83014796982ba977a6d53a989aa6a7a0550d5e92780aa4745e4b4b15` |
| Tangent-boss candidate wheel | `f97d7a8b88ab57ed7fbd80cd9da3fbc05a42cefa41de37f41d46246f90504967` |
| Selected stems, newline-delimited | `be2ef35b6b8217b5965337107c09680a1d52da34527f52c1194897d2ba870adf` |
| Pinned `fidelity.json.gz` | `1ecd08b9e7134af41ee5ec0e62b4dbfa22c81867f494f372810de3ccdefc6620` |
| Pinned `oracle.jsonl.gz` | `dbe87e0dc897e0d2eaf505a34a26f5503a4f2b1c24a4d5abefff78fc58961a8d` |
| 39-row fidelity digest | `ac827448750ca1ba4690e4e8eb97e738581a52086ac288e639aa5856c50c7b11` |
| 39-row oracle digest | `5b67a88ac5cf6bc0c64e0694b4a8ace28efafafa6d6c1d80a8d08e0f245f5382` |
| Native report with body hashes, counts and measurements | `99e8166abe376e1a854c26f7d084f1827419942f385a107dd09750da55ab1323` |

The candidate's fidelity and oracle tables match the I-beam retirement
replay byte for byte. All 39 built, passed the runner's Full check
after native read-back within the 240 s deadline and returned measures.
A second sandbox run retained the native bytes for all 39 and the six
first bucket unions. The Full rechecks after read-back had zero unchecked
rows. All 45 native SHA-256 values, counts and measurements match the
I-beam retirement replay. [I-beam retirement replay](benchcad-i-beams.md#pinned-39-row-replay)

| Programs | Pinned runner verdict | C14 comparison |
| --- | --- | --- |
| Six buckets | `ok / agree` | Pinned oracle |
| Seven shaft collars | `ok / unclassified` | Source-geometry mass integrals corroborated by adaptive Open CASCADE, with exact extents |
| I-beam `008928` | `ok / agree` | Pinned oracle |
| I-beam `010860` | `ok / unclassified` | Source-geometry volume corroborated by adaptive Open CASCADE, with pinned area, centroid and bounds |
| 24 bearing retainer caps | `ok / agree` | Pinned oracle |

All eight independent comparisons meet the existing limits. The largest
collar deltas are `1.949e-11` for relative volume, `1.892e-11` for
relative area, `1.797e-12` for centroid normalized by the diagonal,
and `3.883e-8` for absolute bounds. The relative volume delta to the
approved reference for `010860` is `3.512e-13`, within the `1e-9`
limit. The pinned oracle's volume yields `1.513e-9` and the runner's
raw `unclassified` verdict. [Collar integration](benchcad-shaft-collars.md#independent-integration-of-the-source-geometry) ·
[I-beam integration](benchcad-i-beams.md#independent-integration-of-the-source-geometry)

### Native topology

Each source stem is the program family, the numeric ID below and the
suffix `s20260505`, separated by underscores. The final six buckets
have three genus-zero lumps with the two isolated rim contacts.
Each I-beam has one outer shell and no voids. All rows have Euler
residual zero.

| Program family | IDs or stage | Vertices | Edges | Faces | Loops | Shells | Genus |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `bucket` | First union, 000109, 000303, 016049 | 13 | 19 | 11 | 12 | 2 | 0 |
| `bucket` | First union, 013450, 015785, 016164 | 12 | 18 | 11 | 12 | 2 | 0 |
| `bucket` | Final union, all six | 21 | 31 | 17 | 18 | 3 | 0 |
| `shaft_collar` | 001810 | 28 | 44 | 17 | 18 | 1 | 1 |
| `shaft_collar` | 003754 | 16 | 26 | 11 | 12 | 1 | 1 |
| `shaft_collar` | 013346 | 24 | 38 | 15 | 16 | 1 | 1 |
| `shaft_collar` | 016133 | 27 | 42 | 16 | 17 | 1 | 1 |
| `shaft_collar` | 017017, 018706 | 14 | 22 | 9 | 10 | 1 | 1 |
| `shaft_collar` | 017799 | 22 | 34 | 13 | 14 | 1 | 1 |
| `i_beam` | 008928, 010860 | 42 | 67 | 27 | 29 | 1 | 1 |
| `bearing_retainer_cap` | 000183, 003250, 005195, 006593, 013380 | 26 | 40 | 16 | 22 | 1 | 3 |
| `bearing_retainer_cap` | 001271, 017991 | 28 | 43 | 18 | 25 | 1 | 3 |
| `bearing_retainer_cap` | 002590, 004656, 009827, 013795, 017480 | 30 | 46 | 20 | 28 | 1 | 3 |
| `bearing_retainer_cap` | 004154, 006460 | 32 | 49 | 22 | 31 | 1 | 3 |
| `bearing_retainer_cap` | 002809, 006881 | 34 | 52 | 20 | 26 | 1 | 3 |
| `bearing_retainer_cap` | 004169, 007918, 012997 | 34 | 52 | 24 | 34 | 1 | 3 |
| `bearing_retainer_cap` | 007380, 013103, 015340, 015370 | 38 | 58 | 24 | 32 | 1 | 3 |
| `bearing_retainer_cap` | 003030 | 42 | 64 | 28 | 38 | 1 | 3 |

## Reviewed-tip acceptance

Arris `585ff65dd928df8b97284c6806ea19c917c19ae3` passes
post-commit verification, all 258 boolean corpus tests, the seven
saved-draw and registration checks, all 187 property tests and all nine
seeded Nightly chunk replays. The affected corpus selection passes
30 tests with the oracle cache disabled. The restored short section's
residual check exercises both sides of the model tolerance ceiling.
The merged short-seam refusal preserves native bytes and names the cap
and rim across the L2 chart gap threshold.

The full workspace gate passes all six stages, including 3,300
nextest tests and the exhaustive cancellation replay. Restoring the
short cap section takes one additional budget step. The original and
clearance fixtures take 53 and 54 steps respectively.

The wheel built at the reviewed SHA is
`arris-0.13.0.dev0-cp310-abi3-manylinux_2_34_x86_64.whl`
with SHA-256
`9c5854d467cdc64f19acda72ac05219629e09f64f946df059072d471aa36486c`.
The locked runner reproduces the 39 source hashes, fidelity table and
oracle rows. The Full rechecks have zero unchecked rows for all 45
native bodies, including the first six bucket unions. The fidelity,
oracle and native reports match the I-beam retirement replay byte for
byte. The seven collars and I-beam `010860` meet the independent
comparisons above. All 24 retainer programs agree with the pinned
oracle.
