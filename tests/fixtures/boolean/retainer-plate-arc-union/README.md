# Bearing retainer plate arc union

The [recipe](fixture.json) follows arris-gym's
`cq-retainer-plate-arc-loop-intersection/program.py` at
`096137d7005cbac41528f38c62efcf36a0dcc3e7`.
The reduced program's SHA-256 is
`e07d17925eb5ccac95623682d0916f7d71cbf691c28feaf538187e1793055414`.
It preserves the first union of BenchCAD's
`bearing_retainer_cap_013795_s20260505` (`code_gen`, dataset revision
`5919f578ab09ec283603a082fab07c7639ab56eb`, original program SHA-256
`92d2d95fcbb8345b62e55e320c723ea2c6c630710cafba97dc80687e43009fbd`),
with three of the four arcs replaced by straight chords and the later
cuts omitted. [BenchCAD dataset and attribution](https://huggingface.co/datasets/BenchCAD/BenchCAD)
([CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)).

## Oracle

The [independent STEP](../retainer-plate-arc-union-occt-step/operand.step)
is a fresh export from the reduced program via arris-gym's
`tools/oracle/worker.py::run_program` with CadQuery 2.3.0 and Open CASCADE
7.9.3.0. Its DATA digest matches the reduced program's pinned oracle
record, `031bada52537ab39945ea720f0c3f04bc16ca491d4913c94d772cee9f13c0d3d`.
Before export the oracle measures volume `59683.574124586376`, area
`12099.627666532504`, centroid `(0, 0.006353925167984791, -1.3860704551598926)`
and bounds `[(-49.933, -28.19, -10.075), (49.933, 28.19, 9.575)]`.
The workspace's Open CASCADE 8 oracle independently measures the Rust
recipe's construction and the pinned STEP in their respective `expected.json`
files, with matching counts, genus and the six material and void probes.

The native CadQuery result has 24 vertices, 36 edges, 14 faces and 15
wires. The additional edge is an INTERNAL ruling at `(0, 28.19)` from
the cylinder foot to the plate top, with one use in its own wire. The
STEP writer drops that wire and its otherwise unused lower vertex.
Open CASCADE 7.9 validates both STEP exports, including Arris's export
of its raw fuse. Each read has 23 vertices, 35 edges, 14 faces, 14 loops,
one shell and one solid. All 35 edges have one forward and one reversed
effective use. The boundary Euler characteristic is 2, with genus 0.
The raw Arris result and both Arris reads have the same incidence and counts.

## First divergent stage before ADR-0096

The operands pass Fast and Full. Their bounds and measures agree with
the CadQuery operands, with 2/3/3/3/1 (cylinder) and 16/24/10/10/1 (plate)
for V/E/F/L/S. All three Arris result routes pass Fast and agree with the
oracle in measures, bounds and all six probes. Both STEP reads give
identical dumps across healing settings and record empty healing lists.
The first divergence on all three routes is in the Full checker's
polygon L5 on loop 0 of two faces at the plate top, `z = -3.195`.
Tessellation also reports a crossing on the same cap region at the
corpus chord (`0.001`), so promoting the fixtures requires a closed mesh
there. Both operands mesh at that chord.

## L5 candidates

The chart axes on all these faces are world +X/+Y. Their chart origin
is `(0, 0, -3.195)` on the fuse and its read-back, and
`(0, 0.146086265481, -3.195)` on the oracle read. All named edges and
nearest vertices carry tolerance `1e-7`. The following table uses
zero-based coedge ordinals and their loop-walk orientations.

| Route and face | Plate coedge and edge | Cylinder coedge and edge | Shared nearest vertex |
|---|---|---|---|
| Fuse f15, right | 0, +e29 | 1, -e34 | v23 |
| Fuse f16, left | 0, +e30 | 5, -e35 | v23 |
| Arris STEP f4, right (#453) | 5, +e17 (#455) | 6, -e6 (#183) | v5 |
| Arris STEP f5, left (#562) | 1, +e22 (#564) | 0, -e7 (#200) | v5 |
| Oracle STEP f1, right (#234) | 6, +e11 (#324) | 0, -e2 (#79) | v2 |
| Oracle STEP f4, left (#503) | 1, +e18 (#508) | 0, -e3 (#108) | v2 |

The plate trims are `[0, 0.379216030414]` on the right and
`[0.379216030414, 0.758432060827]` on the left. The cylinder trims are
`[0, π/2]` and `[π/2, 4.333149434171]`, respectively. The oracle
ranges agree to about `4e-13` rad after projection. At L5's chart chord
`1e-7`, the walks have 2252 plate segments on each side and 9325 and
16398 cylinder segments on the right and left. The table lists every
candidate, with one-based sampling segments within each coedge's walk.
Its parameter interval is obtained by dividing the trim uniformly in
the specified orientation. The absolute world `x` is also the
approximate distance to the nearest vertex.

| Side | Plate segment | Cylinder segment | Fuse and own STEP x | Oracle STEP x |
|---|---:|---:|---:|---:|
| Right | 2251 | 1 | 0.004748353 | 0.004748352 |
| Right | 2251 | 2 | 0.005227940 | 0.005230307 |
| Left | 2 | 16398 | -0.004748447 | -0.004748446 |
| Left | 2 | 16397 | -0.005340096 | -0.005342256 |
| Left | 3 | 16397 | -0.009497477 | -0.009497476 |
| Left | 3 | 16396 | -0.009612104 | -0.009613419 |

In world XY the exact construction has cylinder radius `r = 28.19`
and plate radius `R = 28.193454318522207`, with centres at `(0, 0)`
and `(0, r - R)`. The difference of their upper branches is
`(r - R) + sqrt(R² - x²) - sqrt(r² - x²)`. It is zero at the shared
vertex and positive off it over the plate trim. At the six chord
crossings it ranges from `4.9e-11` to `2.0e-10`, much less than
the permitted chord deviation. The plate endpoints are `2.4544e-4`
radially outside the cylinder.

The oracle STEP rounds the plate radius to `28.193454318522` and its
centre's world `y` to `-0.003454318522213` (#326/#328). The printed
circles then have a `2.13e-13` reverse gap near `x = 0`. Solving
those circles as exact decimals gives intersections near
`x = ±0.00031307`. Arris rebuilds the pcurves from the 3D edges and
retains that amount of rounding. At all six reported chord crossings
its circle order agrees with the construction, with a positive gap of
`4.88e-11` to `2.01e-10`. Even a curve-based check needs to account for
the file's uncertainty around the shared tangent. The genuine crossing
control in `arris-check/tests/full.rs` must retain its L5 verdict.

## Seam cusp control

In [the seam cusp](../../regression/fuse-cylinder-tangent-inside-seam-cusp/fixture.json),
f6 is in world XY at `z = 0`. The failing candidate joins coedge 0
(`-e12`, radius 0.3, trim `[0, 0.0014]`) and coedge 3 (`+e6`,
radius 1.5, trim `[0, 0.0014]`), with two segments each. Segment 2 on
each crosses about `2.10e-4` from v4 and v6, both at tolerance `1e-7`.
The other four candidates meet v6 within its tolerance. The exact inner
circle is contained by the outer circle to rounding, and the inner
mid-sample is `5.88e-8` inside the exact rim. The outer chord still
crosses the inner walk. This is the same sampling failure with different
trim lengths. Its fuse measures match the oracle, with a separate
topology count difference (Arris 8/13/7/7/1 genus 0, oracle
6/12/8/10/1 genus 1). Both shells have two opposite uses per edge. Open
CASCADE uses the ruling between two outer wall faces and separate
outer and inner loops on each cap. Arris omits the ruling and walks
one cap loop through each touch twice.

## Analytic and converted STEP after ADR-0096

The analytic fuse and both STEP reads pass Full, and the corpus meshes
close at `0.001`. A fresh analytic Open CASCADE 8 export also reads back
at Full, with its shared vertex at `x = 0.000030529188` and a radial
discrepancy of about `2.1e-13`. It falls in the same radial rounding band
as the pinned export. The [all-NURBS conversion](../../regression/retainer-plate-arc-union-nurbs-step/fixture.json)
still gives L5 on f1 and f4. The seam cusp passes Full and the in-memory
geometry and mesh checks. Open CASCADE measures the Arris STEP's volume
as `7.634061487980539` against the closed form `7.634070148223195` after
read-back, so its full corpus test stays open.
