# Torsion spring 000709 edge image on a cylinder

The frozen source is `torsion_spring_000709_s20260505.step.gz` in the
BenchCAD compound target bundle at Gym revision
`c9476b1394fdcba2196576f1a3aa933db5daa5d3`. Its decompressed SHA-256 is
`d408152aa1e30454afb4378bb30a7fa01e2e73778f8aa310330209a2f69ba5b3`.
The original STEP is generated from the [BenchCAD code generation corpus](https://huggingface.co/datasets/BenchCAD/BenchCAD/tree/5919f578ab09ec283603a082fab07c7639ab56eb/code_gen)
under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).

The boolean pave model keeps a block of the imported spline edge
(STEP edge #893, geometry #895) as an image on cylindrical face `f6`.
The new pcurve would use the same spatial edge and parameterization.
The coincident faces' individual tolerances are 1e-7 mm. The existing
image-fit request is 3.920042852462606e-7 mm, which includes the edge
tolerance, and its acceptance margin is half of that. At parameter
0.6015625, Open CASCADE independently projects the original spline on
the receiving cylinder and measures 2.776685735738831e-7 mm. The radial
miss is a lower bound on the residual of any pcurve there and exceeds the
fit margin. Refining the projected chart fit from 3,869 spans cannot
remove the 3D miss.

[cylindrical-image.json](cylindrical-image.json) preserves the degree,
expanded knots, weighted control points, range, receiver, fit tolerance
and witness parameter from the failing call. The [witness oracle](cylindrical-image-oracle.json)
records the projection independently. The [solid-pair oracle](occt-pair-000709.json)
finds both solids valid, zero distance and common volume, and curve
contact. The unit test holds the witness to the oracle and reproduces
the original fit divergence. The operation refuses the named edge and
receiving face when the witness shows that fitting the image cannot
meet the existing margin.

Run from the Arris checkout with the pinned Gym archive and the Open
CASCADE environment from `tools/oracle/uv.lock`.

```sh
uv run --project tools/oracle \
  tests/fixtures/regression/torsion-spring-interference/cylindrical_image_oracle.py

uv run --project tools/oracle \
  tests/fixtures/regression/torsion-spring-interference/occt_oracle.py \
  <gym-checkout>/tests/fixtures/benchcad-compound-targets/exports/torsion_spring_000709_s20260505.step.gz \
  --step-sha256 d408152aa1e30454afb4378bb30a7fa01e2e73778f8aa310330209a2f69ba5b3

env -u ARRIS_BLESS ARRIS_PROPTEST_CASES=16 cargo nextest run --profile fast \
  -p arris-ops --lib -E 'test(cylindrical_image_witness_exceeds_the_fit_margin)'
```
