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

At the default tolerance of `1e-7`, an inboard gap of `5e-8` resolves
the same paves. The retained cylinder strip falls below the L4 chart
clearance, so public `cut` returns `SplitFault::NoInterior` on the drill
wall and rolls back. Open CASCADE gives one solid with ten faces for
the [narrow-chart reduction](benchcad-i-beam-fillet-seam-narrow-chart/fixture.json).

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
