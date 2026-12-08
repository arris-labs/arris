# Split-side chamfer at the far cap

## Replay

The [Dec 7 split JUnit](https://github.com/arris-labs/arris/actions/runs/47810941546/artifacts/16072575622)
is from `f13c1f8513e0f177adc7463d321636e7fc304951`. The extracted
`junit.xml` hashes to
`15c6dc2f6c63594102f5e24e2df3f93e8669a3ff4620490e4aac6d8651b47e34`.
Run the following from the repository root, and repeat under the pinned
revision with `tools/replay-in-worktree.sh`. Both that revision and
`87f1b425cc327ac29867c29ed832e704a76a3695` report L5 on `f55` and S5 in
`s13` between `f5` and `f57`. With the chamfer corrected, the chunk
reaches a [separate fillet failure](../../regression/split-cap-fillet-seam-undecided/README.md),
`S5? s12` on NURBS faces `f52/f53`.

```sh
ARRIS_PROPTEST_SEED=b90a0e1b6b84f3d973436d87e3c61bf96bc1e26f0580b07a028a91a1a1325a3d \
ARRIS_PROPTEST_CASES=5000 ARRIS_PROPTEST_CHUNK=33 \
  cargo nextest run -p arris-ops --test split_prop \
  -E 'test(=a_side_is_an_operand_of_every_operation::shard_3)'
```

The direct test keeps the saved `Case`, including its cylinder pose,
plane rotation and origin fractions. It audits both split sides and
selects the first cap coedge through the positive cap's role. The
reduction removes the unused drills and the property's unrelated
operations. Before the fix it gave the same L5 and S5 violations, with
IDs assigned by the shorter build. Native read-back rejected the same two
violations.

```sh
cargo nextest run -p arris-ops --test split_prop \
  -E 'test(=split_side_chamfer_full_nightly_case)'
cargo nextest run -p arris --test corpus \
  -E 'test(=blend_split_side_chamfer_full)'
```

## Contact and trim

Both split sides pass Full with zero unchecked rows. The positive cap is
`f26` in the direct build. Its first stored coedge is forward on `e34`,
reversed in the shell's cap use. It shares the ellipse interval
`[4.382661896611573, 6.682175923006823]` with cylindrical wall `f25`. Its
midpoint is `(-3.246280417450, -7.249078973083, -3.007633028717)`. The
rim ends at the near original cap and at the cylinder seam. The chamfer
walks across that seam onto the second ellipse arc and trims each stripe
against the near original cap at its outer end. The periodic wall
retains the two coedges of the shorter seam in translates one period
apart. The far cap `f5` and its full-circle trim `e5` are untouched.

Let `r` be the cylinder radius, `n` the split unit normal, `o` the split
origin, and `h = hypot(n.x, n.y)`. The minimum rim height is
`(n · o + r * h) / n.z = -5.081698887455` since `n.z < 0`. It occurs on
the selected arc at `t = 2π`, where the tangent is circumferential. By
[ADR-0062 §4](../../../../docs/adr/0062-a-blend-with-no-closed-form-is-a-walked-stripe.md#decision)
the inward wall chord at this parameter goes straight down, reaching
`z = -5.131698887455` at distance `0.05`. This is `0.000331556862` past
the far cap at `z = -5.131367330594`. The planar contact of the same
chord row is at `z = -5.046861407814`. The ruled stripe therefore meets
the far cap at `(-7.318758290392, -3.085617112647, -5.131367330594)`,
`0.000140168311` inside the circular trim. The evaluated fitted stripe
agrees there within `2e-9`. The rebuilt wall's contact crosses the far
rim twice, near `(-7.289877171, -3.153596889, -5.131367331)` and
`(-7.347264753, -3.017479603, -5.131367331)` in the L5 polygon. These
witnesses are outside the entity tolerance of `1e-7`.

The first bad decision was the wall contact's fit test in `walked_contacts`.
After the end trims and period placement, `on_side_of_face` missed the
excursion between its fixed interior samples. Its second check,
`crosses_a_loop`, skipped the entire outer loop because a contact end was on
it. The end coedges and the crossed coedge are distinct incidences on
that loop. `rebuild::rewrite` received an already invalid retained trim.
Changing only the split cap chart by a half turn reproduced the failure.

The exact axial clearance is `0.049668443138394`. A chord can move down
by at most its length, so the control at `0.04965` stays above the far cap
all along the rim. It builds and passes Full live and after native
read-back in both cap charts. Distances `0.04970` and `0.05` exceed the
clearance by more than the model tolerance. Both charts now return
`BlendTooLarge` naming the selected rim and its cylindrical wall.
The admitted chamfer's final tick can be stopped by budget or by polling.
Both interruptions preserve the model bytes, and retry reproduces the
body, provenance and model bytes.

## Open CASCADE reference

The locked Open CASCADE `8.0.1.0.0` splitter returns valid sides. The
unique ellipse at the saved midpoint has the same parameter interval
and forward orientation. `BRepFilletAPI_MakeChamfer` takes both seam
arcs on contour 1 in both charts. At `0.05` it reports done and exact
`BRepCheck_Analyzer` rejects the retained cylinder. The invalid solid has
no reference measures. At `0.04970` Open CASCADE builds a valid solid.
Intersect its cylindrical face's fitted wall edge with the axial
plane through the lowest rim point. In both charts the fitted contact
is at `z = -5.1312860067812`, which is `8.1323812e-5` above the far cap
and `1.1288067e-4` above the exact chord endpoint. The exact chord
extends `3.1556862e-5` past the far cap.

At `0.04965` exact `BRepCheck_Analyzer` accepts the result in both charts.
`expected.json` and `operand-expected.json` record the counts, probes and
BRepGProp measures of the chamfer and the positive operand. At
200 normal sections of the selected ellipse the maximum chord errors on
wall and cap are `1.41e-4` and `2.02e-4` for Open CASCADE and `1.22e-9`
and `1.49e-9` for Arris. The admitted control uses ADR-0062's allowance for
the measured oracle drift. At the original chart the relative volume,
area and largest inertia component differences are `1.93e-8`, `7.31e-8`
and `3.13e-7`. The centroid separation is `1.09e-7`.

```sh
fixture=tests/fixtures/blend/split-side-chamfer-full
operand=$(mktemp -d)
tools/oracle/.venv/bin/python - "$fixture" "$operand" <<'PY'
import json
import sys
from pathlib import Path

fixture, operand = map(Path, sys.argv[1:])
recipe = json.loads((fixture / "fixture.json").read_text())
recipe["steps"].pop()
recipe["result"] = "side"
for probe in recipe["probes"]:
    if probe["label"] == "rim_removed":
        probe.update(label="rim", expect="on")
(operand / "fixture.json").write_text(json.dumps(recipe) + "\n")
PY
tools/oracle/.venv/bin/python tools/oracle/expected.py "$fixture" "$operand"
cmp "$operand/expected.json" "$fixture/operand-expected.json"
```

## Independent NX comparison

NX 2506 build 9120 imports the positive operand at scale 100, with
optional STEP repair disabled. Its in-memory operand volume and area
agree with Arris to relative differences below `3.1e-10` and
`3.7e-10`, respectively. The saved selector finds one edge and NX's
tangent rule follows both rim arcs with no update warnings. The
comparison uses symmetric offsets and mass-property accuracy `1.0`.
The default method reproduces explicit Edges Along Faces, with the same
results in both cap charts.

The wall contact comes from evaluating the native edge between the
cylinder and the chamfer in the axial plane through the lowest rim
point. Volume and area come from NX's in-memory solid. The table gives
fixture units.

| NX method | Distance | Wall contact Z | Clearance to far cap | Volume | Area |
| --- | ---: | ---: | ---: | ---: | ---: |
| Edges Along Faces | 0.04965 | −5.113737729855 | 0.017629600738 | 1411.357956704210 | 771.102131887965 |
| Edges Along Faces | 0.04970 | −5.113770003274 | 0.017597327319 | 1411.357830428308 | 771.101153505701 |
| Edges Along Faces | 0.05000 | −5.113963643647 | 0.017403686946 | 1411.357070056443 | 771.095282449265 |
| Faces and Trim | 0.04965 | −5.102679676046 | 0.028687654548 | 1411.393636965489 | 771.435232389408 |

At `0.04965`, Edges Along Faces reduces the wall height at the witness
by `0.032038842400`. Its centroid is `9.39838e-5` from Arris's and
its largest component-relative inertia difference is `2.80314e-4`.
Faces and Trim reduces the same height by `0.020980788591`. At
`0.05` the default NX offset still clears the far cap by
`0.017403686946`, while the ADR-0062 chord reaches `0.000331556862`
past it. The imported operand and selected contour agree, so the
contact construction explains the different fit verdicts and measures.

The exported NX STEP differs from its in-memory volume by `0.8–1.0%`
when Open CASCADE reads it. The comparison uses the journal's
in-memory properties and native edge evaluations. The Open CASCADE
control and the closed-form clearance witness remain the fixture gates.
The default runs use journal revision `62c6209`. The two method controls
set the builder's offset method explicitly. The native contact report
has SHA-256
`ed68e3590e50232b5835f0d48c7504ea9aeb70e8699c0696123083888af75454`.

## Replay on the corrected revision

The saved Dec 7 chamfer case returns `BlendTooLarge` on
`c1f3dbe72bb974b219cc31caf08c6ca60f9f0a7a`. Both split sides and the
admitted control in both cap charts have zero Full violations and zero
unchecked rows. The admitted control also passes Full after native
read-back. The fixture and exact-case checks passed with the near-hole,
disc and sprocket chamfers and walked split-cap fillets. The L5 and S5
checker tests, fixture lint and cancellation checks passed. The fast
profile passed 182 split and blend tests at 16 property cases.
The retirement gate on `e684ccb4c8289e7f2191b596293263c80f560709`
passes layers, formatting, Clippy, all 3,422 workspace tests, doctests
and rustdoc. All eight uncached chamfer and fillet controls pass on the
same revision.

The locked Open CASCADE run of `tools/oracle/expected.py` reproduces the
chamfer, split operand and separate fillet records byte for byte. On
both the corrected and retirement revisions, the Dec 5 and Nov 30
chunks pass, and the Dec 7 chunk reaches the separate positive-side
fillet `S5? s12` on `f52/f53`. Its reduced recipe still reports
`S5? s2g1` on `f9g1/f10g1`.

## Consumer replay

Both replays used the same `maturin build --release --locked` wheel
from `c1f3dbe72bb974b219cc31caf08c6ca60f9f0a7a`. Its SHA-256 is
`15ee40452f1c9dbb8e791a7530c10205d4703ab31d66101c74cb879862a01082`.
The retirement wheel from `e684ccb4c8289e7f2191b596293263c80f560709`
repeats both oracle and fidelity tables and all 42 native body hashes
with the cancellation checkpoints in place. Its SHA-256 is
`05880e19528cd8d85cbedb0d85f6981ab67bcf9329d74273a9dc37497622d756`.

The [42-row BenchCAD recipe](../benchcad-sprocket-point-contact/README.md#pinned-42-row-replay)
uses Gym `fe5a8446823e3e9d144b012dd5b1fc7a4d59708e` and BenchCAD
`5919f578ab09ec283603a082fab07c7639ab56eb`. The
[968-program CAD-Recode recipe](../../boolean/fuse-pull-handle-cylinder-tangency/README.md#cad-recode)
uses Gym `90051d8c7f3f08ebb36f6a6a1c92ac60a042d84e`. Both recipes
replay frozen CadQuery 2.3.0 and Open CASCADE 7.9.3.0 oracle rows.
The local CAD-Recode sources were matched to the oracle archive by stem
and source SHA-256 before running the pinned scorer. Two stems, 99 and
146, share one source hash and identical oracle reports.

Each extracted input passed `sha256sum --check --strict`.

| Extracted input | SHA-256 |
| --- | --- |
| `junit.xml` | `15c6dc2f6c63594102f5e24e2df3f93e8669a3ff4620490e4aac6d8651b47e34` |
| `benchcad-slice.txt` | `05ef942843acdc1a147d6266d0ebaad05089fc4cd94f53da007268bed9745c5c` |
| `benchcad-oracle.jsonl.gz` | `dbe87e0dc897e0d2eaf505a34a26f5503a4f2b1c24a4d5abefff78fc58961a8d` |
| `benchcad-baseline-fidelity.json.gz` | `1ecd08b9e7134af41ee5ec0e62b4dbfa22c81867f494f372810de3ccdefc6620` |
| `cadrecode-oracle.jsonl.gz` | `023832778e951a7901c1ba1c75d6f11ad0bf83b94266156bec4cbca6b3989bd3` |

Against the [contact 317 baseline](../../regression/cad-recode-sketch-contact-317/README.md#acceptance-replay),
all 42 BenchCAD verdicts and native body digests matched by stem and
source SHA-256. The 33 agreements and nine unclassified outcomes held.
Every body passed Full after native read-back with zero violations and
zero unchecked rows. The scorer also repeated the independent sprocket
calculation.

All 968 CAD-Recode verdicts matched that baseline, with 940 builds,
918 agreements, 22 unclassified outcomes and 28 typed refusals. There
were zero checker failures, internal errors or timeouts. All 968 oracle
programs built. Stem 317 retained its `OpDegenerateError` on `+v44`
and `+v45`. Both corpora reproduced every oracle and fidelity row.

| Replay output | SHA-256 |
| --- | --- |
| BenchCAD oracle table | `7b9ffcd9f558301422ffa0feb98c8b54b52e8dbdda4bb767baa240bea7ce646e` |
| BenchCAD fidelity table | `a62c0699c319ee9be5ef401f4e585dc6f0aa8b74270a1a75344ffd2ecdcc0fec` |
| BenchCAD fidelity archive | `111bae05ed6d6503c8a1136437133cf7e2103737ad6eaa79fa8dc3700dfa68e4` |
| BenchCAD native Full report | `3552910ea84b961d0a46cca050368e8e8b78f4f5c51ee03de17695148978283c` |
| CAD-Recode oracle table | `8d28ce1199f0b98f0878bdd63789fcfed2ee2e2648178b9a7289b17f2c1f195f` |
| CAD-Recode fidelity table | `6d2fb62c17c5d90011eaf117055bbada6533ffe4d6fcb7515134f72d5cefa1ec` |
| CAD-Recode fidelity archive | `2d26bcf0936695cfc9d75b49fa7c384b1c1c14d8c7d8abc7d8171e116e0e7981` |

## Historical cases

The same property on `87f1b425` reproduced both earlier chunks at 5000
cases. Direct inspection of the saved cases exposed the same decision to
skip an outer loop because an end of the contact lies on it. The crossed
incidence differs for the drilled Dec 5 operand.

| Nightly | Seed | Shard / chunk | Full rows | Crossed trim |
| --- | --- | --- | --- | --- |
| [Dec 5](https://github.com/arris-labs/arris/actions/runs/47510597776) | `5f535dda81b1c5d00e384fc73c76a75f4ceab01ca4fe99733eeab8ff91e41496` | 1 / 2 | L5 `f81`, S5 `s14` `f32/f84` | A drill intersection on the wall's outer loop, around `(5.5148, -2.3776, -1.4556)` and `(5.3358, -2.7561, -1.2132)` |
| [Nov 30](https://github.com/arris-labs/arris/actions/runs/46410379211) | `e0b7c44611a45c9d5d063bcbe6cd59728fd22547b001f20631d3fa8a6a18af17` | 3 / 5 | L5 `f55`, S5 `s14` `f5/f58` | The far cap rim, on the second seam arc. The exact axial clearance is `0.049775426946` |
