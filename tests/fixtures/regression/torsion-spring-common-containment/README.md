# A section crossing a split trim

The two original exports are from [BenchCAD code generation](https://huggingface.co/datasets/BenchCAD/BenchCAD/tree/5919f578ab09ec283603a082fab07c7639ab56eb/code_gen)
under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
Gym `c9476b1394fdcba2196576f1a3aa933db5daa5d3` stores
`torsion_spring_<id>_s20260505.step.gz`. The two numbered JSON files pin
the decompressed hashes. The reduction extracts fitted chart geometry
from Arris `c210cded27d8af64b9cb8a42fee3fccd70fe6c49`.

## Trace

On 014759 in file order, the third cycle of f0 at `pieces.rs` → `regions`
has this path. The nodes are local to the NURBS chart.

| Nodes | Use | Pcurve | Parameter interval |
| --- | --- | --- | --- |
| 5 → 6 | e5 subedge 0 forward | 5 | [0, 0.52957442217245] |
| 6 → 7 | e5 subedge 1 forward | 5 | [0.52957442217245, 1] |
| 7 → 5 | section 0 reversed | 32 | [0, 0.18037347727883168] |

`arrangement.json` stores the f0 surface, those two pcurves, their
bounded ranges and the face and edge tolerances at that walk. The
first missed decision is the two-use pattern in `regions`. Unlike
[015606](../torsion-spring-interference/overlap/README.md), a pave
inside e5 splits the trim. Neither piece shares both section endpoints.
The three-use cycle turns once. In `result.rs`, `split_faces` keeps
it as piece 1 and assembly produces f11. Full reports L4 and L5,
native import rejects renumbered f1 and both public calls give
2.534297467303131 mm³. In 004860, f0 has only two cycles, with eight
and five uses. It has no such split trim or third selected region.

Both polynomial control polygons strictly decrease in u, so each
bounded curve is a continuous graph over u. OCCT evaluates the section
at 0.06 and 0.14 against e5 on opposite sides of its pave. The v
differences of −1.194e−6 and +2.023e−6 exceed the local bands of
2.29e−8 in magnitude. The u residual is at most 3.47e−18 and the
largest absolute control slope of the trim is below 1.02, so matching
u exactly preserves the signs. Both 3D separations exceed the larger
tolerance of 1.470e−7 mm. This proves an interior crossing by continuity.
`witnesses.json` records the brackets. The existing bounded search finds
the reversal over the joined interval and misses it on either part.

Both OCCT commons are empty. Each fixed point, chosen from the centroid
of the corresponding baseline common export, is inside **both original
solids** with over 0.057 mm face clearance. Neither volume is a reference
measure. The control pins the baseline bit pattern and one undecided S5.

## Reproduction

From Arris with the pinned Gym tree and a release extension in `PYTHON`,
run each public call in its own process. The two desired refusals are
skipped pending the guard. Remove the skip decorators to reproduce the
two failing assertions at baseline.

```bash
set -e
fixture=tests/fixtures/regression/torsion-spring-common-containment
export EXPORTS="$GYM/tests/fixtures/benchcad-compound-targets/exports"
for id in 004860 014759; do
  timeout 45 prlimit --as=2147483648 tools/oracle/.venv/bin/python -B \
    "$fixture/interior.py" "$EXPORTS/torsion_spring_${id}_s20260505.step.gz" \
    | diff "$fixture/$id.json" -
done
tools/oracle/.venv/bin/python -B "$fixture/crossing.py" | diff "$fixture/witnesses.json" -
cargo nextest run -p arris-ops -E 'test(torsion_spring_014759)'
for case in control_common control_interference refuse_common refuse_interference; do
  timeout 180 prlimit --as=536870912 "$PYTHON" "$fixture/public_calls.py" "Spring.test_$case"
done
```
