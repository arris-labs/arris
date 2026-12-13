# 015606 closed trim cycle

The frozen Gym export is `torsion_spring_015606_s20260505.step.gz` at
Gym `c9476b1394fdcba2196576f1a3aa933db5daa5d3`. Its gzip SHA-256 is
`f56c039e7035dd0b3871fd545c6677a4961b2bf12b73604ceae303348a4012dd`.
The original STEP is generated from the [BenchCAD code generation corpus](https://huggingface.co/datasets/BenchCAD/BenchCAD/tree/5919f578ab09ec283603a082fab07c7639ab56eb/code_gen)
under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).

`arrangement.json` captures the pcurves and NURBS chart of face f3 at
Arris `36dceaf9`. Section 2 and trim e7 share their paves. They close a
two-edge walk that turns once but crosses itself inside the paves.
Section 2 and the image of e7 similarly form a two-edge walk in the
cylinder chart of f6. The baseline selected that piece of f6 into the
common as f14, which fails Full checks L4 and L5. It returned
0.10917208730352168 mm³ of overlap. An independent OCCT comparison of
the exported common found its full volume outside the second operand.

The pair's `occt-pair.json` records distance within model tolerance, zero
common volume and positive-length section edges. Regenerate it with the
oracle environment from the repository root:

```sh
tools/oracle/.venv/bin/python \
  tests/fixtures/regression/torsion-spring-interference/occt_oracle.py \
  "$GYM/tests/fixtures/benchcad-compound-targets/exports/torsion_spring_015606_s20260505.step.gz" \
  --step-sha256 2aa8aa58e8f2e6034919fbfa38a54bf62a54cc36b7b82dd6d33fa57f48198505
```

OCCT evaluation of the captured curves gives the following differences
in v at shared u:

| Section parameter | Section v minus trim v |
| --- | ---: |
| 0.05 | −6.66061520604e−7 |
| 0.14 | +6.66689654594e−7 |
| 0.22 | −1.33601820096e−6 |

Regenerate these values from the same directory:

```sh
tools/oracle/.venv/bin/python \
  tests/fixtures/regression/torsion-spring-interference/arrangement_oracle.py \
  tests/fixtures/regression/torsion-spring-interference/overlap/arrangement.json
```

The measured order reversals certify interior crossings. Arrangement
refuses the NURBS surface f3 against the NURBS curve e7 before the walk
can be selected. The regression checks the captured geometry and the
pinned Gym replay checks the public refusal.
