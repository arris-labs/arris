# Torsion spring 011508 distance-critical isolation

The full source is `torsion_spring_011508_s20260505.step.gz` in the
BenchCAD compound target bundle at Gym revision
`c9476b1394fdcba2196576f1a3aa933db5daa5d3`. Its decompressed SHA-256 is
`d67b0b0d789b731f52754406b4fe2f441c96d5403b26a8dc528ce5c75d50c06d`.
The original STEP was generated from the reference program at BenchCAD
commit `77fd16a80a4e5fc39964ee23b6cc3225beefac8f`. This reduction adapts
the BenchCAD authors' `code_gen` corpus under CC BY 4.0.
[BenchCAD source](https://huggingface.co/datasets/BenchCAD/BenchCAD/tree/5919f578ab09ec283603a082fab07c7639ab56eb/code_gen) ·
[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)

## Capture

The STEP read, component checks and measures returned. At 512 MiB the
direct interference call reached
`common_probe → decompose → intersect_curve_surface → spline_nurbs
→ common_zeros::<3>` before its 56,544-byte allocation failed. On
starting Arris `d819f7e263a7be188fd7c0be904bb0a78e0dc221`, instrumenting
the unchanged breadth-first search with headroom rediscovered the same
degree `[11, 18, 30]`, one gate, and depth 40 with 790 current and 864
pending cells. Each cell carried 198,024 coefficient bytes, making
327,531,696 bytes live across the two generations at that point.

[span-patch.json](span-patch.json) holds the original homogeneous
control points and weights `[wX, wY, wZ, w]` of the failing Bézier
span and patch, their domains, translation origin, and the linear
tolerance. The patch net is row-major with the last parameter fastest.
`bin_top` is the maximum degree used by the caller when sizing the
binomial table. `critical-system.f64le` is the solver input captured
from that span and patch, before the solver raises the three degrees to
their componentwise maximum. It holds three system floors and the
one-sided gate floor, then the native Bernstein coefficients of the
three polynomials and gate as little-endian binary64 values. Each
polynomial is row-major with the last parameter fastest. The four degree
tuples are in the JSON record in the same order.

With headroom the original solver returns `Continuum` at depth 42 with
1,166 ordered frontier boxes, no found roots or earlier open boxes,
and 4,939 solver ticks. The regression checks every box through the
Bernstein isolation digest and checks interruption on the last tick.
Run from the Arris checkout with blessing disabled.

```sh
env -u ARRIS_BLESS ARRIS_PROPTEST_CASES=16 cargo nextest run --profile fast \
  -p arris-geom -E 'test(torsion_spring_011508_critical_front)'
```

## Geometric oracle

[Open CASCADE 8.0.1.0](occt-pair.json) validates both solids. The pair
has zero distance at a shared witness and zero common volume with an
empty solid common. Its section consists of edges and vertices, with
positive edge lengths and no faces, giving curve contact. Solver
`Continuum` is an isolation outcome. The contact dimension comes from
the frozen solid pair's OCCT section.

Regenerate the oracle from the Arris checkout with the pinned Gym
archive and the OCP environment from `tools/oracle/uv.lock`.

```sh
uv run --project tools/oracle \
  tests/fixtures/regression/torsion-spring-interference/occt_oracle.py \
  <gym-checkout>/tests/fixtures/benchcad-compound-targets/exports/torsion_spring_011508_s20260505.step.gz
```

## Face arrangement

The retained solver reaches the subdivision of face `f0`. Section 0
and trim `e5` have the same endpoints there, but have interior crossings
without paves. The clockwise successor of section half-edge 7 at node
6 is the incoming-only trim 5. The 3D section-to-trim projection gap
reaches 1.75 nm, above the 0.1 nm face tolerance, while the written
section pcurve lifts to its section curve to below 0.005 nm at the
captured checks. Their existing ends cannot represent the subdivision.

[arrangement.json](arrangement.json) records the written pcurves and
the last `v` Bézier patch of `f0`. Both pcurves' control polygons are
strictly decreasing in `u`, so their nonrational splines are graphs
of `v` over `u`. Open CASCADE 8.0.1.0 evaluates the graphs at section
parameters 0.05, 0.14 and 0.22. The equal-`u` differences in `v` are
+1.75526878365e-7, −2.01079501494e-7 and +4.18417755554e-7.
The alternating signs certify at least two interior crossings of the
written curves. The pinned Gym replay returns `OpUnsupportedError`
naming `f0` and `e5`.

```sh
uv run --project tools/oracle \
  tests/fixtures/regression/torsion-spring-interference/arrangement_oracle.py \
  tests/fixtures/regression/torsion-spring-interference/arrangement.json

env -u ARRIS_BLESS ARRIS_PROPTEST_CASES=16 cargo nextest run --profile fast \
  -p arris-ops -E 'test(torsion_spring_011508_section_crosses_trim_between_its_paves)'
```
