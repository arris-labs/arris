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
no reference measures. At `0.04970` Open CASCADE builds a valid solid
but its fitted contacts can depart from the requested chord by more
than the excess over the exact limit. The limit follows from the
closed-form witness above.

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

## Historical cases

The same property on `87f1b425` reproduced both earlier chunks at 5000
cases. Direct inspection of the saved cases exposed the same decision to
skip an outer loop because an end of the contact lies on it. The crossed
incidence differs for the drilled Dec 5 operand.

| Nightly | Seed | Shard / chunk | Full rows | Crossed trim |
| --- | --- | --- | --- | --- |
| [Dec 5](https://github.com/arris-labs/arris/actions/runs/47510597776) | `5f535dda81b1c5d00e384fc73c76a75f4ceab01ca4fe99733eeab8ff91e41496` | 1 / 2 | L5 `f81`, S5 `s14` `f32/f84` | A drill intersection on the wall's outer loop, around `(5.5148, -2.3776, -1.4556)` and `(5.3358, -2.7561, -1.2132)` |
| [Nov 30](https://github.com/arris-labs/arris/actions/runs/46410379211) | `e0b7c44611a45c9d5d063bcbe6cd59728fd22547b001f20631d3fa8a6a18af17` | 3 / 5 | L5 `f55`, S5 `s14` `f5/f58` | The far cap rim, on the second seam arc. The exact axial clearance is `0.049775426946` |
