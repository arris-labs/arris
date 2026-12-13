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

## Public interference

The [000709 edge-image fixture](cylindrical-image.md) and
[015606 closed trim cycle](overlap/README.md) pin two further mechanisms
reached once the solver stays within the worker limit.

The direct public check exercises an unlimited call per export under the
same 512 MiB address-space cap. It verifies the ordered typed entity
fields on each spring and the apart verdict on Gridfinity. For 011508 it
also checks that two calls with a budget of 16 return the same typed stop
and preserve both input bodies' native bytes.

Run from the Arris checkout with a Python environment containing the
tested release build. Set `GYM` to the pinned Gym checkout and `PYTHON`
to its scratch interpreter.

```sh
fixture=tests/fixtures/regression/torsion-spring-interference
exports="$GYM/tests/fixtures/benchcad-compound-targets/exports"
for stem in torsion_spring_011508_s20260505 torsion_spring_000709_s20260505 \
            torsion_spring_015606_s20260505 gridfinity_bin_003403_s20260505
do
  OPENBLAS_NUM_THREADS=1 "$PYTHON" "$fixture/public_interference.py" "$exports" "$stem" || exit
done
```

Add `--budget-only` for 011508 to compare the interruption against the
starting release. The unlimited call on the starting release exceeds
the worker limit.

## Constrained replay

The x86-64 replay with Gym `c9476b1` and Arris `860598e1` verified all
four exports. Each worker used the 512 MiB address-space cap and the
same release extension. The trim crossing witness cap preserves every
target record from `559a0545`.
Times are Gym's target elapsed seconds. Peaks are the largest sampled
worker `VmPeak` values during each target.

| Target | Starting worker | Final worker | Final peak (KiB) |
| --- | --- | --- | ---: |
| Gridfinity 003403 | OK, 0.169 s | OK, 0.163 s | 140,832 |
| Spring 000709 | SIGSEGV after a failed 75,392-byte allocation, 15.348 s | `OpUnsupportedError`, NURBS edge `e5` against cylindrical face `f6`, 19.778 s | 312,716 |
| Spring 011508 | SIGSEGV after a failed 56,544-byte allocation, 45.548 s | `OpUnsupportedError`, NURBS face `f0` against NURBS trim `e5`, 63.900 s | 290,164 |
| Spring 015606 | SIGSEGV after a failed 59,584-byte allocation, 13.207 s | `OpUnsupportedError`, NURBS face `f3` against NURBS trim `e7`, 25.370 s | 278,180 |

The direct calls verify the same typed entities before Gym policy.
The three spring compounds remain refused. Gridfinity's complete
target record, including the native body SHA-256
`926a76c7cb747ac208b1fef3f16f1e35630b6cc31f49c54033ff4b467fbe9b98`
and all measures, equals the starting record. The replay digest is
`01c77070f023eac990747db72710cb965322cbf15ebd37934ede30ac3c707e79`.

The starting tree and reviewed tree each pass 817 corpus tests with
115 ignored and blessing disabled. The reviewed replay uses the oracle
cache off. The named Bernstein, spline intersection, interference and
cancellation tests also pass on both trees. The reviewed full gate
passes 3,483 tests with 147 skipped.

Run from the pinned Gym checkout with its locked dependencies and
`PYTHON` set to the scratch interpreter containing the tested Arris
release build. Check the loaded extension path and the four frozen
archives before starting the workers.

```sh
unset ARRIS_BLESS PYTHONPATH
"$PYTHON" -c 'from importlib.metadata import version; import arris._arris; print(arris._arris.__file__, version("arris"))'
bundle=tests/fixtures/benchcad-compound-targets
(cd "$bundle/exports" && sha256sum --check --strict <<'HASHES'
d1834f1926cbdf092640ce403f6c66419a710c36def826c714b7b8dea9abda46  torsion_spring_011508_s20260505.step.gz
c06a050a8853f44b78534ab0cff341459bc8ea17761c31602c85dc4a2fdf2947  torsion_spring_000709_s20260505.step.gz
f56c039e7035dd0b3871fd545c6677a4961b2bf12b73604ceae303348a4012dd  torsion_spring_015606_s20260505.step.gz
d92edb7b60b97e92e40fcd426889408de346896e9359613a9dfc113642016c20  gridfinity_bin_003403_s20260505.step.gz
HASHES
) || exit 1
"$PYTHON" tools/benchcad/compound_targets.py replay --bundle "$bundle" \
  --out "$(mktemp -d)/replay" --target-timeout 600 \
  --stem torsion_spring_011508_s20260505 --stem torsion_spring_000709_s20260505 \
  --stem torsion_spring_015606_s20260505 --stem gridfinity_bin_003403_s20260505
```
