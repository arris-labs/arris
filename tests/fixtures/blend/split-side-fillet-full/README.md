# Oblique split rim fillet at the far cap

## Reduction

December 10 Nightly, pinned at `af8a24ec`, reports L5 on `f49` and S5 in
`s12` on `f5/f52`. The extracted JUnit hashes to
`dbd68aeab6b7d78df1a2a59eb8a8290e6a71d6efbe13b659351b5e47f6665bae`.
The same chunk reproduced those IDs at `b4502c69`.

```sh
ARRIS_PROPTEST_SEED=5aa6a647a19bb7850d14659588adcaed41ccab02772c51d4c6d1936c0117cd52 \
ARRIS_PROPTEST_CASES=5000 ARRIS_PROPTEST_CHUNK=5 \
  cargo nextest run -p arris-ops --test split_prop \
  -E 'test(=a_side_is_an_operand_of_every_operation::shard_3)'
```

The reduction keeps the plain cylinder, its 180° pose and the split
frame. Both split sides pass Full with zero unchecked rows before the
fillet. The first stored positive cap coedge is forward on the ellipse,
reversed in the shell's cap use. It has range
`[4.658072533702027, 5.42827408879115]` and midpoint
`(-6.541620373125178, -2.6515761795777695, 2.6059813659981668)`.
The selected arc joins the near original cap to the cylinder seam. Its
tangent mate on the other side of the seam has range
`[5.42827408879115, 7.908298080657]` and reaches the near cap again. The
cylindrical wall also uses the retained seam twice and the far cap's
full-circle trim in the same outer loop. The fillet follows the chosen
contour across the seam.

At `b4502c69` the corpus reduction returns L5 on `f19` and S5 in `s5`
on `f5/f22` at radius `0.05`. Native body read-back of that result
reports the same two violations. The contact fit now detects the
overrun before rebuild. At radii `0.05` and `0.035`, the public operation
returns `BlendTooLarge` naming the second ellipse arc and the cylindrical
wall and leaves the model bytes intact. The `0.0348` control passes Full
live and after native read-back, audits provenance and matches the Open
CASCADE counts, measures and probes. Both outcomes hold after turning
the split plane's chart through a half turn. The control also exercises
budget and cancellation rollback and byte-identical retry.

```sh
ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus \
  -E 'test(=blend_split_side_fillet_full)'
```

## Rolling-ball clearance

In the unposed cylinder frame, take `R` as the cylinder's radius,
`H` as its half-height, `n` as the split unit normal toward the positive
side, `d = n · o` with `o` the split-plane origin, and
`h = hypot(n.x, n.y)`. The far cap is at `z = H`; `n.z > 0`.
A ball of radius `r` touching the inside of the cylindrical wall and
the split plane has centre `c` with `|c.xy| = R - r` and
`n · c = d + r`.
[ADR-0062](../../../../docs/adr/0062-a-blend-with-no-closed-form-is-a-walked-stripe.md)
Its wall contact shares the centre's axial coordinate. Its maximum
height is therefore `(d + r + h * (R - r)) / n.z`, attained at the
horizontal direction opposite `n.xy` on the second ellipse arc. Setting
that height to `H` gives `r = 0.034894831338601`.
At `0.035` the wall contact overruns the far cap by `0.000020328074832`.

At `0.05`, the wall contact exceeds `H` by `0.002919681536405`, while
the ball's planar contact stays below `H`. Its circular stripe section
crosses the far cap at world point
`(-4.632392434745, 5.325728985608, -9.268923850787)`, with
`0.000085318195` of radial clearance inside the cap trim. The evaluated
fitted stripe agrees there within `1.1e-9`. Its cylindrical contact
crosses the retained far rim twice, near
`(-4.729087617711, 5.240170194325, -9.268923850787)` and
`(-4.534259300120, 5.409634548767, -9.268923850787)`. The wall loop
self-intersects, and the stripe crosses the interior of the cap. The
model's spatial tolerance is `1e-7`.

The failed decision was the wall contact fit in `walked_contacts`, after
end trimming and period placement. The largest axial value among its
23 interior samples gives `v = 18.535075574360` in the cylinder chart,
which is inside the far trim at `v = 18.537847701574`. The fitted
contact instead reaches `v = 18.540767375097` at `t = 2π`, outside
the trim by the predicted amount. `crosses_a_loop` skipped the outer loop
because the contact ends meet it. The far circular trim is a different
coedge on that loop from the intended end incidences. The rebuild
received an already invalid retained trim. The cylindrical contact fit
now evaluates the pcurve between detected crossings even on the end loops.
At `0.0348`, the maximum wall contact height clears the far cap by
`0.000018329971322`.

## Oracle runs

Open CASCADE `8.0.1.0.0` finds the selected arc at the saved midpoint
and follows both ellipse arcs on one contour. Exact BRepCheck accepts
both split sides and the control, and rejects the built body at radius
`0.05`. The Dec 7 seam builds and passes exact BRepCheck. The diagnostic record
gives in-memory counts and measures of each body, including diagnostic
measures of the invalid output, and the maximum ball-to-support residual
per stripe on a 16 × 16 grid of the trimmed skin. The expected record
holds the admitted control's corpus expectations.
[Dec 7 seam](../../regression/split-cap-fillet-seam-undecided/README.md) ·
[Diagnostic record](occt-diagnostics.json) · [Expected record](expected.json)

| Open CASCADE case | Volume change from operand | Area change from operand | Maximum plane residual | Maximum wall residual |
| --- | ---: | ---: | ---: | ---: |
| Dec 10, 0.05, invalid | −0.008584733563 | −0.344216142782 | 6.64e-7 | 2.39e-6 |
| Dec 10, 0.0348, valid | −0.004143465748 | −0.238858810410 | 6.41e-7 | 2.13e-6 |
| Dec 7, 0.05, valid | −0.011295237671 | −0.452343541018 | 1.95e-5 | 1.18e-5 |

```sh
fixture=tests/fixtures/blend/split-side-fillet-full
tools/oracle/.venv/bin/python "$fixture/occt_diagnostics.py" > /tmp/split-side-fillet-occt.json
cmp /tmp/split-side-fillet-occt.json "$fixture/occt-diagnostics.json"
tools/oracle/.venv/bin/python tools/oracle/expected.py "$fixture" \
  tests/fixtures/regression/split-cap-fillet-seam-undecided
```

### NX native results

NX 2506 build 9120 found one edge at each selector and followed two
tangent edges. It refused `0.05` on the Dec 10 side with “The blend
rolls across a sharp edge and cannot be trimmed.” It built the `0.0348`
control and the Dec 7 seam, each with one blend face, five total faces
and nine edges. Open CASCADE uses two blend faces in each built case.

The recorded volume and area changes compare each result with its own
imported operand. The residual journal sampled the native NX blend on
a 16 × 16 grid and located the exact supports in the imported body by
the split normal and cylinder radius. Each built body had 256 trimmed
samples. The maximum difference from the expected distance to either
support was `1.14e-14` in fixture units. The corresponding Open CASCADE
maxima were `2.13e-6` on the control and `1.95e-5` on the seam. Under
ADR-0073, those local residuals establish that the sampled NX surfaces
track the rolling-ball law more closely. The volume-change differences
between the oracles are `9.67e-6` on the control and `1.27e-5` on the
seam.
[NX diagnostic record](nx-diagnostics.json) ·
[ADR-0073](../../../../docs/adr/0073-a-fixtures-measure-differs-may-rest-on-a-second-oracles-record.md)

| NX case | Volume change from operand | Area change from operand | Maximum plane residual | Maximum wall residual |
| --- | ---: | ---: | ---: | ---: |
| Dec 10, 0.05, refused | — | — | — | — |
| Dec 10, 0.0348, built | −0.004153131987 | −0.238857825066 | 2.09e-15 | 2.46e-15 |
| Dec 7, 0.05, built | −0.011282519646 | −0.452325204855 | 8.95e-15 | 1.14e-14 |

Run the saved jobs from the Arris checkout root with Bash, Python 3.10
or later, the sibling `nx-distill` checkout at `62c6209` and its saved NX
SSH configuration. The jobs use scale 100 and native mass-property
accuracy 1.0. The first command checks the six input hashes. The second
measures the rolling-ball residuals in memory before STEP export.

```sh
capture=target/split-side-fillet-full-replay
fixture=tests/fixtures/blend/split-side-fillet-full
bash "$capture/run-nx.sh" ../nx-distill
bash "$capture/run-nx-residuals.sh" ../nx-distill "$fixture/nx_diagnostics.py"
python3 "$fixture/nx_record.py" "$capture" > "$capture/nx-diagnostics.regenerated.json"
```
