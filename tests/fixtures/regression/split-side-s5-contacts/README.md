# Dec 9 split-side fillet against a plane

The Dec 9 Nightly JUnit for revision `af8a24ec` reports S5? on the
first positive rim fillet of the rounded box, shard 2, chunk 10. Its
SHA-256 is `93a8b274ea5cf6985f08d032b28861ebf7279cabae0bc69b721baa6d0a6fa90e`.
The same chunk at `50635a4f` builds the fillet at radius `0.05`.
The positive and negative split bodies pass Full. The result has one
unchecked row in shell `s12`, plane `f82` against NURBS `f85`.
Native read-back gives the same row in shell `s0` on `f9/f12`.
The native body capture hashes to
`c76a478518b6f358c1aba2fa1935179d7ce6d1baa9abcb220385a617b75fdc4b`.

The direct replay keeps the printed quaternions, the rounded target, the
split chart, and the preceding cut and fuse so the entity IDs agree.
The first positive cap coedge is `e82`. It selects the cylinder–plane
stripe, and the tangent chain also consumes `e83` and `e85`. Provenance
generates `f85`, `f86` and `f87` from those edges, respectively, and
modifies the cap and three supports. The public test audits provenance and
checks the oracle's counts and probes before requiring both Full reports.
The [oracle recipe](fixture.json) uses the same dimensions, plane and
rim selector. Its independently rebuilt result also gives S5? in the
corpus runner, on `f23g1/f43`; the bounds below use the exact direct replay.

```sh
ARRIS_PROPTEST_SEED=772ec56887c924a0c593d07bcd7c9d20fc8a2278eb8ee3aa860c285145720df5 \
ARRIS_PROPTEST_CASES=5000 ARRIS_PROPTEST_CHUNK=10 \
cargo nextest run -p arris-ops --test split_prop \
  -E 'test(=a_side_is_an_operand_of_every_operation::shard_2)'
cargo nextest run -p arris-ops --test split_prop --run-ignored only \
  -E 'test(=split_side_s5_contacts_dec09)'
cargo nextest run -p arris --test corpus --run-ignored only \
  -E 'test(=regression_split_side_s5_contacts)'
```

## Contact bounds

`trace_section` returns `DegenerateSection { fault: UnresolvedTurning }`.
`nurbs_pair_meets` drops the fault detail when it reports the pair of
surface kinds. The patch-box fallback in `faces_meet` cannot separate
the pair. The two-spline cover does not apply to a mixed pair.
[ADR-0061](../../../../docs/adr/0061-a-nurbs-section-is-traced-in-the-nurbs-surfaces-parameters.md) ·
[ADR-0105](../../../../docs/adr/0105-s5-reuses-bounds-of-spline-trim-cells.md)

The saved [geometry](pair.json) records the exact stored plane frame,
stripe knots and weighted poles, pcurves, edge ranges, endpoint
positions and tolerances. The signed plane distance over all 64
rational Bézier spans lies between `-0.889746` and `4.913e-5`.
The weights lie between `0.9205183302166986` and
`1.0000000000000027`, so the rational hull encloses every span. Only
`u = [0, 0.5], v = [5.36522428801897, 5.388687102881358]` survives
the initial plane test in the stripe chart.

The plane trim is one convex loop with four straight pcurves. Its
consecutive ends differ by up to `7.381e-10` in chart coordinates.
The proof verifies that the ends lie inside all four oriented
halfspaces expanded by `1e-9`. Their connecting segments and the
interior stay in those halfspaces by convexity. In the stripe chart,
the proof covers the entire bounded surface, including every point of
its four-edge trim and any area cut away by its end pcurves. The two
faces share no edge and their only common vertex is `v93`, with
tolerance `1e-7`.

[The calculation](contact_bounds.py) converts round-trippable decimals
back to their stored binary values and uses exact rational knot
insertion and subdivision. The `1e-9` guard also expands the signed
plane distance and each coordinate in the vertex distance box. The
[result](contact-bounds.txt) accounts for every leaf:

- 83 exclude the plane, with at least `2.291e-9` signed separation
  before the guard.
- 20 lie outside the plane trim. Nine are beyond `e157` and eleven
  beyond `e163`, with at least `2.901e-8` halfspace clearance before
  the guard.
- The remaining cell reaches `u ≤ 4.769e-7` and
  `v ≥ 5.388687080505473`. Every point in it is within
  `9.444e-8` of `v93` after the guard. The maximum halving depth is 40.

Thus the possible contacts are outside the plane trim or within the
shared vertex tolerance. S5 can admit this body by proving the residual
contact in the trimmed pair.

## Oracle results

Open CASCADE `8.0.1.0.0` selects one rim edge and follows three
tangent edges. Exact BRepCheck accepts both halves and the fillet.
Open CASCADE and Arris both give 24 vertices, 37 edges, 15 faces,
15 loops and one shell, with the positive-side probe inside and the
negative-side and original rim probes outside. NX v2506 build 9120
also selects one edge, follows three tangent edges and returns one
solid with 37 edges and 15 faces.

| In-memory kernel | Volume change | Area change | Centroid displacement |
| --- | ---: | ---: | --- |
| Arris | −0.0026705728919 | −0.1086457424834 | `(-3.24166271e-5, -3.62368895e-5, -1.43494889e-5)` |
| Open CASCADE | −0.0026732762000 | −0.1085998219294 | `(-3.24241050e-5, -3.62110263e-5, -1.43217144e-5)` |
| NX | −0.0026705623656 | −0.1086457306547 | `(-3.24165728e-5, -3.62367366e-5, -1.43494143e-5)` |

Each kernel measures its own result and operand. The Arris and Open
CASCADE result centroids differ by less than `4e-8`. Their absolute
volume and area differences, `2.710e-6` and `4.592e-5`, exceed the
default relative corpus tolerances of `1e-9`. The two walked OCCT
stripes have sampled ball-to-support residuals up to `4.905e-6` and
`3.831e-4`. NX's 16 × 16 trimmed grids give a maximum residual of
`6.822e-15` across the three stripes in fixture units. Arris's changes
differ from NX by at most `1.053e-8` in volume and `1.183e-8` in
area. The local residuals support the NX changes as the measurement
oracle under ADR-0073. The [expected record](expected.json) retains
Open CASCADE's counts, probes and measures. The
[diagnostic record](oracle-diagnostics.json) carries both kernel
reports and the [capture](nx-capture) holds the native inputs and
original report.
[ADR-0073](../../../../docs/adr/0073-a-fixtures-measure-differs-may-rest-on-a-second-oracles-record.md)

From the repository root with Python 3 and the Open CASCADE interpreter
in `tools/oracle/.venv`:

```sh
fixture=tests/fixtures/regression/split-side-s5-contacts
(cd "$fixture" && sha256sum --check --strict inputs.sha256)
python3 "$fixture/contact_bounds.py" "$fixture/pair.json" | diff -u "$fixture/contact-bounds.txt" -
PYTHONPATH=tools/oracle tools/oracle/.venv/bin/python "$fixture/oracle_diagnostics.py" |
  diff -u "$fixture/oracle-diagnostics.json" -
tools/oracle/.venv/bin/python tools/oracle/expected.py "$fixture"
```

For a fresh native run from the repository root, use `nx-distill`
`62c6209`, Bash, and the NX SSH alias configured as `NX_HOST`:

```sh
fixture=tests/fixtures/regression/split-side-s5-contacts
nx_case=target/split-side-s5-contacts-nx/arris-split-side-s5-dec09-x100
mkdir -p "$nx_case"
cp "$fixture/nx-capture/"{job.json,operand.step} "$nx_case/"
../nx-distill/tools/nx_run.sh "$nx_case"
```
