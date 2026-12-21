# A section crossing the outgoing trim at a blocked turn

The STEP originals are from [BenchCAD code generation](https://huggingface.co/datasets/BenchCAD/BenchCAD/tree/5919f578ab09ec283603a082fab07c7639ab56eb/code_gen)
under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0).
Gym `2f0626a56a733decac4deaec9da37a16ab02f434` stores the archives
as `torsion_spring_<id>_s20260505.step.gz`. The numbered reductions pin
the archive and decoded STEP hashes. The decoded hashes come from the
pinned Gym manifest's `export.file_sha256`.

Arris `f7db8cdc0d267f8231cb7c423c6e0df3e8d9b510` yielded the same
failed walk in both `interference` and `common` for every input in STEP
solid order. The reductions record the angular order, both bounded pcurves,
their source uses, the NURBS support, and the original face and trim
tolerances. At 001140, half-edge 8 goes from node 6 to node 5. Its
twin is 7, its clockwise predecessor is stub 4, and e5 leaves node 5
for node 6.

OCCT independently brackets equal axial coordinates on the two
polynomial graphs. Each sign exceeds the local transverse band plus
the maximum trim slope times the axial residual. Each 3D separation
exceeds the larger of the trim and face tolerances. The signed differences
on 001140 are approximately −2.506e−8 and +2.581e−8. The corresponding
separations are 1.402e−7 and 1.444e−7 mm against 1e−7 mm tolerance.
The public calls stop before producing a body.

Both `common` and `interference` give `OpUnsupportedError` on these
input handles within the 512 MiB worker limit.

| NURBS face and trim | STEP IDs |
| --- | --- |
| f0/e5 | 001140, 006412 |
| f1/e7 | 004115, 006394 |
| f4/e11 | 011495 (second solid) |
| f2/e5 | 013325, 015741, 018707 |

On 001140 each call stops twice at budget step 16. The two native input
serializations compare equal after each interruption and after refusal.
Both 014759 controls retain f0/e5. The 004860 control overlaps at
0.07169612753649379 mm³. Its common has the same volume and one unchecked
S5 with no Full violations, live and after native read-back.

From Arris, with `PYTHON` loading the local release extension, run:

```bash
export EXPORTS="$GYM/tests/fixtures/benchcad-compound-targets/exports"
d=tests/fixtures/boolean/torsion-spring-outgoing-trim-containment
tools/oracle/.venv/bin/python -B "$d/crossing.py" | diff "$d/witnesses.json" -
cargo nextest run -p arris-ops -E 'test(torsion_spring)'
for id in 001140 004115 006394 006412 011495 013325 015741 018707; do
  for op in interference common; do
    timeout 600 prlimit --as=536870912 "$PYTHON" "$d/public_calls.py" "$id" "$op"
  done
done
c=tests/fixtures/boolean/torsion-spring-common-containment
for case in control_common control_interference refuse_common refuse_interference; do
  timeout 180 prlimit --as=536870912 "$PYTHON" "$c/public_calls.py" "Spring.test_$case"
done
```
