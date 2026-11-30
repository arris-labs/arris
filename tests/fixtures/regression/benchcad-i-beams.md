# BenchCAD I-beam bore reductions

The two sources are from BenchCAD `code_gen` at
`5919f578ab09ec283603a082fab07c7639ab56eb`. Their bytes match the oracle
and fidelity rows in arris-gym revision `1d577e97620336a122099bce4d01f66d7b4abe82`.
The spans are one-based and inclusive.

| Source | SHA-256 | Span |
|---|---|---|
| `i_beam_008928_s20260505` | `e9f6e27daaae05205ab5d38c679441ba9ea57456d835309d1018957e9fdae22e` | 14–21, extrusion through `hole(5.92)` |
| `i_beam_010860_s20260505` | `43d8d2d196e153b092830e29ff34d359bc56b72036f535690114248b81f3b91d` | 14–21, extrusion through `hole(5.15)` |
| Consumer `cq-filleted-beam-through-bore/program.py` | `50fbae40073f99e9b659ec81517dcc9ae11a8b3baee3cf8e5a180afd73b7960b` | 14–19, extrusion through `hole(5.92)` |

## Replays

With arris-gym runner `fe5a8446823e3e9d144b012dd5b1fc7a4d59708e` and
Arris wheel `c4ace3733f6bdd1f65f25f59768e323d3211e42e`, both stock
prefixes build. Removing `pushPoints` keeps only the centre point of its
three-point list, at world `(0, 0, H)`. The projected origin places
this point on an end of the beam. In the original list, one other bore
is inboard and one misses the stock. The centre-only cut fails with
`SplitFault::Turn` on `f33` for both stems. Both original three-tool
calls fail with the same fault on `f36`. The consumer's one-bore,
chamfer-free program reaches the same fault on `f24`. Removing the
fillet from each centre-only program gives a successful cut. These
three controls each have one genus-zero lump and pass Full with zero
unchecked rows after native read-back.

The CadQuery 2.3.0 / Open CASCADE 7.9.3.0 results have one solid per
case. The original three-tool measures match the pinned rows.
After STEP read-back in Open CASCADE 8.0.1.0.0, each result has one
shell and passes `BRepCheck_Analyzer`.

| Source | Centre-only faces | Three-tool faces | Unfilleted centre-only faces |
|---|---:|---:|---:|
| `008928` | 26 | 27 | 21 |
| `010860` | 26 | 27 | 21 |
| Consumer reduction | 21 | | 16 |

## First wrong incidence

Read back each pre-cut stock and build the matching down-axis drills
in Arris `fe34950364696ec2419669ef3b38fdb904256cf7`. Each operand
passes Full with zero unchecked rows. The instrumentation uses
`boolean::interferences_many` and follows the half-edge walk on the
centre drill. The IDs below come from that native read-back. Each
pave joins the bottom fillet's end line and the drill ruling to the
same section vertex.

| Case | Drill face | Ruling edge | Pave | Fillet section | Written chart `(u, v)` |
|---|---|---|---|---|---|
| `008928` centre | `f23` | `e53` | `v6` | `s4` | `(2π, 352.93)` |
| `008928` three tools | `f26` | `e56` | `v6` | `s5` | `(2π, 352.93)` |
| `010860` centre | `f23` | `e53` | `v6` | `s4` | `(2π, 181.42)` |
| `010860` three tools | `f26` | `e56` | `v6` | `s5` | `(2π, 181.42)` |
| Consumer reduction | `f19` | `e45` | `v4` | `s2` | `(2π, 352.93)` |
| [Rust reduction](../boolean/benchcad-i-beam-fillet-seam/fixture.json) | `f12` | `e21` | `v3` | `s3` | `(2π, 10)` |

In both full stocks the same ruling block is imaged in the end
plane, and the fillet section remains a separate edge. The two extra
tools add an interior drill and a disjoint operand. There are zero
common blocks at the fault, and the reduction has zero coincident-trim
crossings. The bucket exterior-touch image rule of ADR-0109 and
ADR-0110 does not apply.

In the written drill chart, the two forward rays at the pave are the
boundary ruling and the section. The fitted section ray sorts just
before the forward ruling's angle of `π/2 = 1.570796326794897`.
Its angle is `1.570796279198527` in `008928` and the consumer
reduction, `1.570796282159048` in `010860`, and
`1.570796104705358` in the Rust reduction. The angular tolerance is
`1e-12`. The clockwise successor of a half-edge arriving along the
section is therefore the stub of the incoming ruling, where
`Arrangement::next` returns `SplitFault::Turn`.

The fillet support of radius `r` has transverse axis and section
`(y + r)² + (z − r)² = r²`. For drill radius `R`, `y = R sin(u)`
and `z = H − v` here, with `H` the drill's start height. At
`u = 2π` and `v = H − r`, the analytic section has `du/dv = 0` and
`d²u/dv² = −1/(rR)`. The section bends into the written trim and its
positive signed curvature should order it after the ruling. ADR-0107
supplies this kind of ordering for a torus support. Here the opposite
support is a cylinder, whereas the coincident-cylinder image rule in
ADR-0108 also looks for a torus across the source edge. A diagnostic
replacement of the section direction at this node alone let all five
native-source cuts and the Rust reduction build and pass Full.
The reduction also passed the full corpus comparison with that
diagnostic replacement.

## Smallest failing recipe

A box with one edge rounded at radius 1 and one end-centred drill of
radius 2 retains the incidence. The drill starts one unit above the
top to remove the coincident cap from the case. The other fillets,
chamfer, beam web and second and third tools can all be omitted.
Omitting the final fillet or moving the bore centre 0.1 inboard makes
the cut pass Full. Open CASCADE 8.0.1.0.0 records one solid with one
genus-zero shell and ten faces for the exact Rust recipe, with volume,
area, centroid and point probes in its
[oracle record](../boolean/benchcad-i-beam-fillet-seam/expected.json).

ADR-0111 uses the transverse cylinder supports to order the fitted
section at the tangent ruling. All five cuts on the captured native
stocks build and pass Full with zero unchecked rows under this rule.
The promoted reduction checks the oracle measures and probes, Full,
section provenance and byte-identical native state after budget and
caller-poll interruption.

```sh
cargo nextest run -p arris --test corpus \
  -E 'test(=boolean_benchcad_i_beam_fillet_seam)'
```

## Three-tool cuts and tolerance variants

The [three-bore recipe](../boolean/benchcad-i-beam-three-bores/fixture.json)
rebuilds each beam from its I-section, extrudes it, chamfers the top
perimeter and fillets the bottom perimeter. The three-tool cut leaves an
inboard through bore and an end notch. The outboard drill misses the
stock. Open CASCADE records 42 vertices, 67 edges, 27 faces and 29
loops in one genus-one shell for each beam. The same counts, measures
and probe classes hold after rotating the 008928 end drill's seam by
180 degrees or tilting and translating all its operands together.
Sequential public cuts and a batch cut on a native-read stock each
match the corresponding oracle. The batch result also passes Full with
zero unchecked rows after native read-back.

The [clearance recipe](../boolean/benchcad-i-beam-fillet-seam-clearance/fixture.json)
moves the reduced drill by `1e-4` inboard or outboard of the front
plane. The incident face tolerance is `1e-5`. Both cuts match Open
CASCADE, with eleven faces inboard and ten outboard. At half the
incident tolerance the [near-plane recipe](../boolean/benchcad-i-beam-fillet-seam-near-plane/fixture.json)
exposed a different fault. The front plane and drill wall have two
section lines. At a `5e-6` gap, both paves of the line `c3` merge
with hits on the adjacent seam `e21`. Section line `c3` has no block,
and the front face receives an image of the seam. At a `1e-4` gap the
same line has a block and there is no image of the seam. The inboard
walk fails on `f12` at the smaller gap. The outboard cut builds at
that gap, but its volume differs from Open CASCADE by
`3.23e-8` relative against the fixture's `1e-9` limit.

[ADR-0112](../../../docs/adr/0112-preserve-a-plane-section-beside-a-cylinder-seam.md)
keeps both section lines in each cut. The inboard seam hits the cap
and meets the fillet at `z = 0.996837726293`. These hits have separate
paves from the front-plane section. The outboard seam has no hits on
the stock. The two cuts pass Full and match Open CASCADE's measures
and probes. The inboard cut has 18 vertices, 27 edges and 11 faces.
The outboard cut has 16 vertices, 24 edges and 10 faces. Each is one
genus-zero shell. Public `cut` preserves the model's native bytes when
a budget or a caller poll interrupts piece selection in either case.

The inboard near-plane test also holds the geometry and the incident
face tolerance fixed while varying the parametric tolerance. The
stored strip has chart area `2.232802e-5` and perimeter `18.006327`.
With the drill radius of two these give an L4 limit of `4.960039e-6`
in the model's linear units. At `4.95e-6` the cut passes Full and
matches the inboard oracle. At `4.97e-6` the cut returns
`SplitFault::NoInterior` on the operand drill wall and leaves native
bytes identical. Before the stored-loop check, rotating the coedges
for assembly reduced the sampled area enough for L4 to reject the
output at the latter tolerance.

At the default tolerance of `1e-7`, an inboard gap of `5e-8` resolves
the same paves. The retained cylinder strip falls below the L4 chart
clearance, so public `cut` returns `SplitFault::NoInterior` on the drill
wall and rolls back. Open CASCADE gives one solid with ten faces for
the [narrow-chart reduction](benchcad-i-beam-fillet-seam-narrow-chart/fixture.json).

With the same `5e-8` gap and a parametric tolerance of `4.9e-8`, the
cut passes Full in memory with volume `935.8712429465`. Open CASCADE's
own result has volume `935.8714080355`, one shell and genus zero.
Open CASCADE reads Arris's exported STEP with volume `912.1347160619`,
two shells and genus one. The three probe classifications agree.
The ignored `regression_benchcad_i_beam_fillet_seam_narrow_chart_step`
test overrides only the Arris parametric tolerance and uses the
narrow-chart recipe's existing Open CASCADE record.

With the exact tangent geometry, importing a drill whose face tolerance
is twice the stock's passes Full and matches Open CASCADE. Importing the
stock at twice the drill's face tolerance instead reaches the output
checker with edge `e44` at `1e-7` incident to face `f24` at `2e-7`.
The pave model gives drill seam block `e21#1` an image at `1e-7` on
the stock's front face `f18`, whose tolerance is `2e-7`.
The [unequal-tolerance reduction](../boolean/benchcad-i-beam-fillet-seam-unequal/fixture.json)
holds both orderings to the same oracle topology, measures and probes.
[ADR-0113](../../../docs/adr/0113-bound-an-edge-image-by-its-receiving-face-tolerance.md)
sets the image and its endpoint floors from the larger tolerance. The
retained seam edge `e44` and its two endpoints now carry `2e-7`. The
edge comes from the drill seam and has one use on a piece of the stock
front face and one on the generated bore wall. Both cuts pass Full and
produce one genus-zero shell with 16 vertices, 24 edges and ten faces.
The cut preserves native bytes under budget and caller-poll interruption.

## Pinned 39-row replay

The Arris wheel from `597ec7e469d0284bbf5ab803dd6766edb7ff6696`
ran in the locked arris-gym environment at
`fe5a8446823e3e9d144b012dd5b1fc7a4d59708e`. The slice from
`1d577e97620336a122099bce4d01f66d7b4abe82` matches all 39 stems
and source SHA-256 values in the pinned fidelity and oracle rows.
The runner used four workers and a 240 s deadline. The measured
consumer reduction passed all five fresh sandbox executions and
matched its pinned oracle.

| Replay identity | Digest |
| --- | --- |
| Wheel SHA-256 | `d906af6fd9681bd649e954b803a038d91b9b8fab33d269b3aa46151d0830ecb4` |
| Fidelity table digest | `ac827448750ca1ba4690e4e8eb97e738581a52086ac288e639aa5856c50c7b11` |
| Oracle table digest | `5b67a88ac5cf6bc0c64e0694b4a8ace28efafafa6d6c1d80a8d08e0f245f5382` |
| `008928` native SHA-256 | `bfceae234d71fd5a9f8b991f1e30eeda69497e00a87fa8370a2f70a19f319a7b` |
| `010860` native SHA-256 | `0b43b1b1b48ea4525be2a31b772b77d1fcba837eb59699738499d16e2f498725` |

The replay of `8562d1dbc6fd756d71eddd9f2196e6ff08db7a35` includes
the stored-loop clearance check. Its wheel SHA-256 is
`7b95c57b83014796982ba977a6d53a989aa6a7a0550d5e92780aa4745e4b4b15`.
The fidelity and oracle tables, native comparisons and I-beam body
bytes match the first replay byte for byte. Five fresh runs of the
consumer reduction again match its oracle.

All 39 programs built. The six buckets, seven shaft collars and 24
retainer caps reproduce their bucket retirement rows exactly. The
buckets and retainers meet the pinned limits. Each collar passes
Full after native read-back with zero unchecked rows and meets its
[approved independent comparison](benchcad-shaft-collars.md#independent-integration-of-the-source-geometry).

A second `Sandbox.run_many` using the same wheel, worker count and
deadline retained both native I-beam bodies. Each passes Full after
read-back with zero unchecked rows. `arris_check::lumps` finds one
lump with one outer shell and no voids, with Euler residual zero.
Both bodies have 42 vertices, 67 edges, 27 faces and 29 loops in one
genus-one shell. Open CASCADE reports the same counts in one solid
for each program.

| Beam | Native volume | Native area | Native centroid `(x, y, z)` |
| --- | ---: | ---: | --- |
| 008928 | 24955937.674952857 | 4830399.111693684 | `(0, −1717.966551244662, 177.620330079159)` |
| 010860 | 4206101.175168454 | 1215417.940428473 | `(0, −830.620775579590, 91.557973000045)` |

The native centroid's `x` component has magnitude below `5e-16`
in both results. The native bounds, rounded to six decimals, are
`(−88.825, −3434.59, 0)` to `(88.825, 0, 355.3)` for `008928` and
`(−46.93, −1659.74, 0)` to `(46.93, 0, 183.14)` for `010860`.

| Beam | Pinned verdict | Relative volume delta | Relative area delta | Centroid delta / diagonal | Absolute bounds delta |
| --- | --- | ---: | ---: | ---: | ---: |
| 008928 | `ok / agree` | 2.238e-10 | 3.402e-12 | 8.979e-11 | 2.000e-7 |
| 010860 | `ok / unclassified` | 1.513e-9 | 3.470e-11 | 6.037e-10 | 2.000e-7 |

The pinned Open CASCADE volume for `010860` is `4206101.181531956`.
The relative volume delta exceeds the pinned limit of `1e-9`.

### Independent integration of the source geometry

At height `z`, the stock has half-width `w` from the I-section
and extends from `y = −L` to `y = 0`, with `L` the extrusion
length. The bottom fillet and top chamfer inset the four sides of
a horizontal slice by the same distance `d(z)`. For fillet radius
`f` at `0 ≤ z ≤ f`, this distance is
`f − sqrt(z(2f − z))`. For chamfer width `c` at
`H − c ≤ z ≤ H`, it is `z − (H − c)`. Elsewhere it is zero.
The width changes at the two flange-to-web transitions where there
is no inset.

For drill radius `R`, the inboard bore removes area `πR²` from
every slice. Its centre is at `y = −p` from the end. The end bore
removes the circular segment past `y = −d`. With
`q = sqrt(R² − d²)` and `θ = acos(d/R)`, the removed segment area
is `R²θ − dq` and its signed first moment in `y` is `−2q³/3`.
The outboard bore misses the stock. Thus the remaining slice area is
`A = 2(w − d)(L − 2d) − πR² − (R²θ − dq)` and the first moment in
`y` is `−L(w − d)(L − 2d) + pπR² + 2q³/3`. Integrate both and
`zA` across the height. Mirror symmetry fixes the centroid's `x`
component at zero.

For surface area, integrate the surviving outer perimeter
`2(L − 2d) + 4(w − d) − 2q` along the side profiles and
`2R(π + θ)` along the height for the two bore walls. Add the
top and bottom slice areas and the two exposed flange steps. On the
fillet use the quarter-circle parameter `t` with
`z = f(1 − cos(t))` and side arclength `f dt`. The chamfer
side arclength is `sqrt(2) dz`. The unblended stock still reaches
the source's full width and length, and both caps remain at their
original heights, giving bounds `(−w_flange, −L, 0)` to
`(w_flange, 0, H)`.

| Beam | Integrated volume | Integrated area | Integrated centroid `(x, y, z)` |
| --- | ---: | ---: | --- |
| 008928 | 24955937.674956120 | 4830399.111693688 | `(0, −1717.966551244333, 177.620330079156)` |
| 010860 | 4206101.175169931 | 1215417.940428481 | `(0, −830.620775579174, 91.557973000040)` |

SciPy 1.11.4's quadrature returned the same displayed values at
relative targets of `1e-9`, `1e-11` and `1e-13`, with the
integrals split at the fillet, flange and chamfer boundaries.
Native Arris measures compared with that integration give these
deltas at the existing fidelity limits.

| Beam | Relative volume delta | Relative area delta | Centroid delta / diagonal | Absolute bounds delta |
| --- | ---: | ---: | ---: | ---: |
| 008928 | 1.308e-13 | 7.712e-16 | 9.523e-14 | 2.003e-7 |
| 010860 | 3.512e-13 | 6.705e-15 | 2.489e-13 | 2.004e-7 |

The locked CadQuery 2.3.0 / Open CASCADE 7.9.3.0 environment
reproduced the pinned default measurements and STEP hashes exactly.
On those same shapes the adaptive `VolumePropertiesGK_s` with
centroid enabled and `SurfaceProperties_s` at `Eps = 1e-13`
gave volumes `24955937.674936302` and `4206101.175165284`.
Both kernels agree with the independent integration within the
original limits. The maximum adaptive Open CASCADE deltas are
`1.105e-12` for relative volume, `2.587e-14` for relative area,
`1.297e-13` for normalized centroid and `1.001e-7` for bounds
using its original bounding box.

The maintainer approved the source-geometry volume for `010860` at
the existing relative limit of `1e-9`. Its area, centroid and bounds
meet the limits against the pinned oracle. The replay archive preserves
the raw `ok / unclassified` verdict.

### Kernel checks and tangent-boss controls

On the replay candidate all 250 boolean corpus tests passed. The
`boolean_prop`, `multi_tool_prop` and `cancel_prop` suites passed all
179 selected tests at the default 256 cases per property. The three
ignored tangent-boss fixtures reproduced the recorded faults when run
explicitly. The near-bar-edge and past-bar-cap fixtures each return a
dangling section edge, on `f3` and `f7` respectively. The coplanar cap
corner still returns a cycle that does not turn once on `f0`.

Replaying the [recorded Nightly chunks and seeds](../../../docs/BACKLOG.md#face-arrangement-is-not-a-subdivision-in-split-and-multi-tool-properties)
with `ARRIS_PROPTEST_CASES=5000` returned the same shrunk inputs and
faults as the bucket retirement. Chunk 359 returns a dangling section
edge on `f9` in `fuse(bar, boss)`. Chunk 617 returns a cycle on `f6`
that does not turn once in `fuse(fuse(bar, first), second)`.
