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
[Dec 7 seam](../split-cap-fillet-seam/README.md) ·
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
  tests/fixtures/blend/split-cap-fillet-seam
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

The [capture](nx-capture) holds the two scale-100 STEP operands, the
three jobs and the original native NX reports. To regenerate the
committed record from those reports, run from the Arris checkout root
with Python 3.10 or later.

```sh
fixture=tests/fixtures/blend/split-side-fillet-full
(cd "$fixture/nx-capture" && sha256sum --check nx-inputs.sha256)
python3 "$fixture/nx_record.py" "$fixture/nx-capture" | diff -u "$fixture/nx-diagnostics.json" -
```

For a fresh run, use Bash, the sibling `nx-distill` checkout at `62c6209`
and the NX SSH alias in its local `docs/notes/machine.md`. The script
checks the six input hashes, runs the three native jobs and measures
rolling-ball residuals for the two built cases before export. It writes
the reports and regenerated record to the new output directory. NX's
mass properties can vary by a few last-place bits between runs.

```sh
fixture=tests/fixtures/blend/split-side-fillet-full
mkdir -p target
bash "$fixture/replay-nx.sh" ../nx-distill target/split-side-fillet-nx
```

## Candidate acceptance

All four [pinned Nightly chunks](../split-cap-fillet-seam/README.md#pinned-draws)
pass on the candidate. At the public operation, the Dec 10 overrun at
`0.05` and `0.035` returns `BlendTooLarge` with `e22` and `f13` in
both chart placements and leaves the model bytes intact. The admitted
`0.0348` control and the Dec 7 seam pass Full in both charts, live and
after native read-back, with zero violations and zero unchecked rows.
For each admitted blend, provenance generates one stripe from each
rim arc, removes both arcs and modifies both support faces. On each
default chart, budget and poll stops at the halfway and final
checkpoints leave the model byte-identical. An unrestricted retry
matches the uninterrupted body, provenance and model bytes.

The two other Dec 10 reductions both build at `0.05` and pass Full
with zero violations and zero unchecked rows live and after native
read-back. Each produces two stripes, removes both rim arcs and modifies
both support faces. The shared isocurve is confined to the common
trimmed arc. Budget and poll stops at step 182980 of 365961 for shard 0,
chunk 91 and at step 123420 of 246840 for shard 1, chunk 117 leave the
model bytes intact. Each retry matches the uninterrupted body,
provenance and model bytes. The Open CASCADE expectations and
diagnostics and the retained NX report regenerate byte for byte.
All seven focused oracle corpus tests and all 1,227 checker and
operations tests in the 16-case fast profile pass.

The two committed Dec 10 seam regressions rebuild the reduced cylinders,
select the saved split side and its first cap coedge, and require the
public fillet to build at radius `0.05`. They require Full live and after
native read-back, audit the provenance of both rim arcs and their
supports, and exercise both rollback paths and a byte-identical retry.

```sh
cargo nextest run -p arris-ops --test split_prop \
  -E 'test(/^split_side_fillet_full_dec10_/)'
```

| Admitted case | Chart | Native body SHA-256 |
| --- | --- | --- |
| Dec 10 shard 3, chunk 5 control | Default | `abe6652222ae3d7c0769868f3d06f2f32686e37fa5dba398e2cc84b768336872` |
| Dec 10 shard 3, chunk 5 control | Turned | `9dfd609923caad50d4918d7e7eb2dc0d38d73e14c37d477c01db292c3728c51a` |
| Dec 7 shard 3, chunk 33 seam | Default | `aca5620c84dc892a9832b27c665b8fcfb3bce592ec7b9ee02b7d686299c03fda` |
| Dec 7 shard 3, chunk 33 seam | Turned | `d83a5f87282192feb08991cce4b50bf08dd4603580ee786b266938c569dadbbe` |
| Dec 10 shard 0, chunk 91 seam | Default | `163fab2e93b9a0d37960b49782f03f34554947eea0ea9758277a2fb50fefdb7f` |
| Dec 10 shard 1, chunk 117 seam | Default | `5513fc8d0a7c4ddce84bad0317176b818f74e6a3d1b43fbfbc0b30b5d06a869e` |

### Consumer replay

Arris `767f6ccee1c64b393de64ad0ef1c8956f742030f` built the
`0.15.0.dev0` wheel with `maturin build --release --locked` and Python
3.12.3. Both consumers ran with that wheel. The input archives and
consumer revisions are pinned by the [consumer replay recipes](../split-side-chamfer-full/README.md#consumer-replay).

Against the [Venturi baseline](../../query/gym-tilted-circle-loft/README.md#consumer-continuity),
all 42 BenchCAD verdicts and native body digests match by stem and
source SHA-256. All 42 pass Full after native read-back with zero
violations and zero unchecked rows. The independent sprocket comparison
passes the pinned volume, area, centroid and bounds limits. There are
33 agreements and nine unclassified builds.

All 968 CAD-Recode verdicts match by stem and source SHA-256. There are
940 builds with 918 agreements and 22 unclassified outcomes, and 28
`OpDegenerateError` refusals. There are zero checker failures,
internal errors and timeouts. Both oracle archives, both fidelity
archives and the BenchCAD native report match the baseline byte for byte.

| Candidate output | SHA-256 |
| --- | --- |
| Locked wheel | `04106129985e7e6dc392cebaae4e3dcc8ee3f518a9561885bc6162919141b97d` |
| BenchCAD oracle archive | `20d861f8d4b34de5565564dc31840242e4ebd6421022b3f1bc932e7bdaf7dcbb` |
| BenchCAD fidelity archive | `c926c9892c5da830204ebeee29ebfa0e8db4f0063e7ac8ad71af14b53d27fc93` |
| BenchCAD native Full report | `3552910ea84b961d0a46cca050368e8e8b78f4f5c51ee03de17695148978283c` |
| CAD-Recode oracle archive | `023832778e951a7901c1ba1c75d6f11ad0bf83b94266156bec4cbca6b3989bd3` |
| CAD-Recode fidelity archive | `cd3a749553af54ec73db87d3033e898ef41679d1b88df5d290adf820076b133b` |

The reviewed source `00640e4219c7f318300834f286c8d82f9c4adf34` repeats
both consumer replays with one locked wheel, SHA-256
`7e72a6bdf118e9587fd9b4f4fa7657d87d743de1a7e575d2f0dc7ae3477b3fb8`.
The oracle and fidelity archives and native Full report keep the hashes
above. The fixture-local NX runner also reproduces both builds and the
sharp-edge refusal, with identical sampled contact residuals in both
built cases. The native volume deltas vary by at most 4.77 × 10⁻¹³ in
fixture units between NX runs.
