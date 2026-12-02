# BenchCAD dovetail slide duplicate section

The [pinned dovetail slide](../../../../docs/BACKLOG.md#benchcad-internal-faults-outside-the-c14-slice)
passes its chamfer prefix. The bottom workplane has origin `(0, 0, 0)`,
local y along world +Z and normal along world −Y. Its bore sites have
world z coordinates `−14.127`, `−4.709`, `4.709` and `14.127`;
each sends a bore and a counterbore along +Y into one `cut_many` call.
Of the 15 nonempty site subsets, the four containing both middle sites
return `Fault::Invariant { what: "one curve entered twice on a face" }`.
The other 11 build.

The [recipe](fixture.json) keeps the z = 0 stock end and both middle
counterbores. Their walls meet in two rulings on that end. In the stock
at z > 0, the positive-z counterbore contains every point removed by
the negative-z one. The two tools still split the stock end and one
another's walls during decomposition.

## Baseline trace

The Rust reduction's three operands and the nine native operands
exported at the pinned program's bore call all pass Full with zero
unchecked rows. The trace uses `boolean::interferences_many` followed
by the public `cut_many`. Pair and face numbers below are local to
each dump. Original operand indices count the stock at 0 and list the
bore before the counterbore at each site.

| Quantity | Rust reduction | Original four sites |
|---|---|---|
| Stock end, first wall, second wall | f0, f7, f10 on operands 0, 1, 2 | f1, f20, f26 on operands 0, 4, 6 |
| First stock–wall pair and positive ruling section | p1, s0 | p1, s0 |
| Second stock–wall pair, already sharing s0 | p6 | p9 |
| Wall–wall pair and duplicate positive ruling section | p13, s4 | p38, s10 |
| Canonical section paves of the positive ruling | v1 → v4 | v1 → v14 |
| Canonical section paves of the negative ruling | v0 → v5 | v0 → v15 |
| First wall's pcurves for the positive ruling half-edges | p37 and p44 | p97 and p116 |

Both positive entries have analytic line origin
`(3.030729120195337, 0, 0)`, direction `(0, 1, 0)`, and bounded
range `[0, 3.82]`. They run over the same two chart nodes with
`u = 0.5718654446992213` and `v = t` on the first wall, and use
`u = 2.569727208890572` and `v = t` on the second wall. The two
curves' analytic supports and parameter ranges establish equality on
the entire block. The matching negative entries have
`x = −3.030729120195337` and first-wall
`u = 5.711319862480365`. Both cases use incident face and edge
tolerances of `1e-7`. The crossing and hit paves already agree
before either wall receives its sections.

`pave/sections.rs` first emits each ruling for the stock end and
first wall. `shared_section` adds the second wall's pcurve when
processing its stock–wall pair. The wall–wall pair then finds the
same section endpoints and skips the earlier edge because the second
wall already has a shared pcurve. The pair emits a new section for
the same bounded line. Thus the pave model contains two section
edges on each wall before `pave/coincident.rs` installs the images.
The images are rim arcs and stock-edge blocks. Neither trace has a
common block. The face walk sees the two parallel half-edges with
angle π/2 and zero curvature at the same positive-ruling chart node.

## Independent result

`tools/oracle/expected.py` builds the [recorded result](expected.json)
using Open CASCADE 8.0.1.0.0. The raw multi-tool cut passes
`BRepCheck_Analyzer` and gives one genus-zero solid with 15 vertices,
23 edges, 10 faces and 10 loops. Applying
`ShapeUpgrade_UnifySameDomain` yields 12 vertices, 18 edges and 8 faces,
the face count of the cleaned pinned reduction. The unmerged oracle
gives volume `22168.087057974375`, area `6661.535438426881` and
centroid approximately `(0, 4.821831204828, 23.849694646022)`. The
probes include the overlap, the pocket floor and remaining stock behind
and beside it.

On the step 1 commit `33b193df`, the ignored test reproduces the fault.

```sh
ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus \
  --run-ignored only -E 'test(=regression_benchcad_dovetail_duplicate_curve)'
```

## Fixed reduction

[ADR-0118](../../../../docs/adr/0118-reuse-an-existing-straight-section-in-both-face-charts.md)
keeps the first written section and references it from the wall–wall
pair. The result has one genus-zero lump and 15 vertices, 23 edges,
10 faces and 10 loops. Each ruling on the stock's end is generated
from the end and both walls. Arris measures volume `22168.087057974382`,
area `6661.535438426882` and centroid
`(0, 4.821831204827842, 23.849694646022392)` to the shown precision.
The overlap and second pocket probes are outside, the floor probe is on
the boundary, and the probes behind and beside the overlap are inside.
The corpus test checks Full with zero unchecked rows
before and after native read-back. It exercises both tool orders,
determinism, whole-period chart translates, either wall at four times the
original tolerance, and interruption at each preparation tick by both
budget and caller poll. Both rigid poses agree with the Open CASCADE
measurements and transformed probes. One rotates about `(1, 1, 1)` by
`0.2` radians and translates the negative-x ruling to the world origin.
That pose exercises cancellation in the two formulae for the line origin.

Moving both pockets inside the stock end leaves two distinct wall
sections. Separating them removes both wall sections. The
`interior-overlap` and `separated` variants record their own oracle
measurements, counts and probe classifications.

```sh
ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus \
  -E 'test(=boolean_benchcad_dovetail_duplicate_curve)'
```

## Pinned 41-row replay

Arris `6bd69a1ba515659b0a18440f9533d57b71067dcf` builds the
`0.13.0.dev0` wheel with `maturin build --release --locked` from
`crates/arris-py`. Install it in arris-gym
`fe5a8446823e3e9d144b012dd5b1fc7a4d59708e`. Take the oracle and
baseline fidelity files from `1d577e97620336a122099bce4d01f66d7b4abe82`.
The pinned BenchCAD data revision is
`5919f578ab09ec283603a082fab07c7639ab56eb`. The oracle rows were
recorded with CadQuery 2.3.0 and Open CASCADE 7.9.3.0 on Python 3.12.3.

Select the [39 C14 programs](../../regression/benchcad-i-beams.md#pinned-39-row-replay)
plus `cable_routing_panel_010569_s20260505` and
`dovetail_slide_019418_s20260505`. Use a fresh output and chunk directory
in the locked runner.

```sh
.venv/bin/python -E -s tools/cq_corpus.py --corpus benchcad \
  --slice "$replay/slice.txt" --replay-oracle-rows "$replay/oracle.jsonl.gz" \
  --out-dir "$replay/out" --work-dir "$replay/chunks" --workers 4 --timeout 240
```

| Replay identity | SHA-256 |
| --- | --- |
| Candidate wheel | `3022b360f8dfba481d7d506c0479b6f9139e81e0c5e55d6fa477d13bb2cca875` |
| Slice | `8c0c92cba04c23025768e9b9080a6fc7b461bd7650c6e1333dbb1dcc3afe8e7a` |
| Pinned oracle archive | `dbe87e0dc897e0d2eaf505a34a26f5503a4f2b1c24a4d5abefff78fc58961a8d` |
| Pinned baseline fidelity archive | `1ecd08b9e7134af41ee5ec0e62b4dbfa22c81867f494f372810de3ccdefc6620` |
| Replayed oracle table digest | `52a3ca6a92b362c562dd9ad4eef00ad5745d6eba2332fdf4a13ea1682da4e180` |
| Candidate fidelity table digest | `5a45a3c214a43d5167228a365afdd785fe704c3d4fe66eee109a022660f72a7b` |
| Dovetail source | `ac06d30d97ca0f1198036e61732c104f2d668a52f43fb92051467cb6a6aabcfd` |
| Dovetail oracle STEP | `0f82cea77c1c7af97886645ea5e6e9d417fbfb90fc46356fa13da87806010f70` |
| Dovetail native body | `26db0bb7dd4842bd3b4b6a344f7569a2a1f3cf2cecf51d19d805b0012896c2a3` |
| Native reports (JSON) | `e8302f7aa9976ef4d93d07ef75dcb89593eff76a246cea1b4f926521578e935e` |

The reviewed Arris tip `bb37f24f510531f9b22398a7a9dee3abf654ebcc` repeats
the replay with wheel SHA-256
`535078edacc0456dab07ee112a07b25caecafed33fdbc284110f7789faab0cfb`.
Its fidelity and oracle tables, native bodies, and Full reports match
the first replay.

All 41 stems and source hashes match the pinned fidelity and oracle
rows, and the replayed oracle rows match the pinned archive exactly.
All 41 programs build. The 39 C14 fidelity rows match the checkpoint
rows field for field. The cable-routing panel matches its C15 opening row.

A second `Sandbox.run_many` with the same wheel, worker count and
deadline keeps each native body. Reading each into a fresh `Model`
and running Full gives zero violations and zero unchecked rows.
The 39 C14 bodies retain their checkpoint hashes and topology.

| Programs | Pinned runner verdict | Full passes | Shells per body | Genus |
| --- | --- | ---: | ---: | ---: |
| Buckets | `ok / agree` | 6 | 3 | 0 |
| Bearing retainer caps | `ok / agree` | 24 | 1 | 3 |
| I-beam 008928 | `ok / agree` | 1 | 1 | 1 |
| I-beam 010860 | `ok / unclassified` | 1 | 1 | 1 |
| Shaft collars | `ok / unclassified` | 7 | 1 | 1 |
| Cable-routing panel | `ok / agree` | 1 | 1 | 11 |
| Dovetail slide | `ok / agree` | 1 | 1 | 2 |

With tight bounds, the seven collars meet their
[C14 independent reference](../../regression/benchcad-shaft-collars.md#independent-integration-of-the-source-geometry)
with maximum deltas of `1.954e-11` relative volume, `1.890e-11`
relative area, `1.798e-12` normalized centroid and `3.883e-8`
absolute bounds. I-beam 010860 meets its
[independent volume](../../regression/benchcad-i-beams.md#independent-integration-of-the-source-geometry)
at a relative delta of `3.512e-13`. Its area, centroid and bounds
meet the pinned limits.

The dovetail has one solid with 32 vertices, 50 edges, 20 faces and
24 loops in one genus-two shell. Open CASCADE has one solid with
16 faces. Measurements below use the native Arris body's padded bounds
and round the printed values.

| Quantity | Arris | Pinned oracle | Delta | Limit |
| --- | --- | --- | ---: | ---: |
| Volume (relative) | `13981.105426406128` | `13981.10542640613` | `1.301e-16` | `1e-9` |
| Area (relative) | `5851.3451550300715` | `5851.345155030076` | `7.772e-16` | `1e-9` |
| Centroid (distance / box diagonal) | `(0, 4.015145583185705, 24.60635040908546)` | `(0, 4.015145583185704, 24.60635040908545)` | `1.772e-16` | `1e-9` |
| Bounds (largest absolute coordinate difference) | `(−25.0500002, −0.0000002, −0.0000002)` to `(25.0500002, 9.5500002, 47.0900002)` | `(−25.05, 0, 0)` to `(25.05, 9.55, 47.09)` | `2.000e-7` | `1e-6` |

## Kernel checks

All 259 boolean corpus tests and the duplicate-input invariant unit
test pass. The three property suites pass all 179 selected tests at the
default 256 cases per property.

```sh
ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus \
  -E 'test(/^boolean_/)'
cargo nextest run -p arris-ops --lib \
  -E 'test(=boolean::pieces::tests::one_curve_entered_twice_is_a_fault_not_a_contact)'
cargo nextest run -p arris-ops --test boolean_prop --test multi_tool_prop --test cancel_prop
```
