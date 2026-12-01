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
determinism, a rigid pose, whole-period chart translates, either wall
at four times the original tolerance, and an interruption at each
preparation tick by both budget and caller poll.

Moving both pockets inside the stock end leaves two distinct wall
sections. Separating them removes both wall sections. The
`interior-overlap` and `separated` variants record their own oracle
measurements, counts and probe classifications.

```sh
ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus \
  -E 'test(=boolean_benchcad_dovetail_duplicate_curve)'
```
