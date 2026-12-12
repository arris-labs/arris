# Split-side blend residuals

## Pinned baseline

All seven [input hashes](#input-hashes) checked with
`sha256sum --check --strict`. The three property commands
ran on a detached worktree at the planned start `17dd56a17bf4`.
The intervening commits through `7149ed15` leave the workspace crates
and fixtures identical. Each direct case checks both halves live
and after native read-back, with zero Full violations and zero unchecked
rows. The two invalid results are also rejected by the native reader
with the same violation kinds.

| Nightly draw | Start-revision replay | Direct public call at 0.05 |
| --- | --- | --- |
| Dec 1 shard 0 / chunk 102 | Fails in 54.85 s, E8 `e159`, L5 `f88` | [Reduced box](../../../tests/fixtures/blend/split-side-bore-chamfer-fold/fixture.json) returns E8 and L5 |
| Dec 8 shard 1 / chunk 13 | Fails in 428.67 s, L5 `f87`, S5 `f44/f88` | [Three-bores reduction](../../../tests/fixtures/blend/split-side-bore-fillet-crossing/fixture.json) returns L5 and S5 |
| Dec 9 shard 3 / chunk 59 | Passes in 11.43 s | [Drilled-cylinder reduction](../../../tests/fixtures/blend/split-side-far-cap-fillet/fixture.json) refuses with `BlendTooLarge` |

The reductions remove the probe boolean and unrelated operations in
the property and use points on the selected rims to retain its choice.
The original cap chart and the chart turned by a half turn give the
same baseline Full outcomes on both residuals and all three controls.

## Dec 8 positive fillet

The first cap coedge selects the ellipse on bore 1, interval
`[5.4661713077691, 10.1837960244909]` in the direct draw and midpoint
`(0.475854900757, 1.547004826139, 0.287506679380)`. The blend follows
one edge. Dropping bore 2 preserves the selected rim and makes the blend
pass. Dropping bore 3 changes the endpoint of the ellipse and leads to a
`VertexBlend` refusal, so the reduction retains all three bores.

Let `n` point into the positive side and let `o` be the split-frame
origin. The concave rolling ball on bore 1 of radius `R` has centre
`c` at radial distance `R + r` from its axis and `n · (c − o) = r`.
Its planar contact is `c − r n`. Minimise the signed radial distance
of this contact to bore 2 over the ellipse. The minimum clears the
second bore by `0.002777758555` at radius `0.04`, is zero at
`0.044339419545`, and is `−0.003621534969` at `0.05`.
The two exact planar contact crossings at `0.05` are near
`(0.026763490720, 1.354348686836, 0.361648731067)` and
`(0.229803461805, 1.460174194070, 0.301373350284)`.

The fitted stripe at `(u, v) = (0.950000030711, 7.907938040188)`
meets the cylindrical surface of bore 2 at
`(0.185466335630, 1.435417744875, 0.317168521288)` with a radial
residual of `4.4e-16`. Both trimmed domains classify the point inside.
The stripe and bore 2 have no shared edge. The original cylinder caps
are at world `z = ±4.189571169032`, clear of this witness. The same
outer loop of the split cap contains both the contact's end incidences and
the two retained arcs of bore 2. At the start revision,
[`walked_contacts`](../../../crates/arris-ops/src/blend/walked_blend.rs#L597)
sampled 23 interior points on the plane and skipped crossing the loop
that held an end. The out-of-face interval between stripe
parameters `v ≈ 7.891714` and `7.964172` lies between successive
samples. The fit is already out of bounds before rebuild.

Open CASCADE builds a body at `0.05` and exact BRepCheck rejects it.
NX builds a one-stripe blend at the same radius with a residual of
`5.58e-15` to the rolling-ball law. Its exported body passes exact
BRepCheck and has one more planar face than its admitted control. The
additional face lies on the split plane and divides the retained cap
trim into pieces with areas `35.89148` and `44.66462`. The current
single-stripe rebuild would need that additional subdivision to admit
this size. [Open CASCADE](occt-dec08.json) · [NX at 0.05](nx/dec08-0p05.json) ·
[NX local residuals](nx/dec08-0p05-contact.json)

An open walked plane–cylinder fillet now uses the trim-loop query for
both contacts. The operation reports `BlendTooLarge` with the selected
rim and split cap at `0.05` and
`0.045`. The admitted `0.044` case passes Full in both charts, and
the `0.04` control meets the independent measurements below.

## Dec 9 negative fillet

The bore divides the outer-wall ellipse into two tangent arcs and
keeps the historical selector at
`(-4.644717685105, 1.144943898284, 5.622390613606)`. In the direct
draw the selected arc is `e48`, range
`[3.928422618017744, 4.411794822835375]`, and the mate is `e49`.
The fitted contact on the mate would leave the original cylindrical
wall `f31` through the far cap. The public call returns
`Degenerate { reason: Blend(TooLarge), entities: [e49, f31] }`.
Removing the drill also refuses and merges the selected arc and its mate
into one. The reduction keeps the drill and the two-arc chain.

Use world `z` toward the far cap and set `n` to the negated split
normal, `d = n · o`, `h = hypot(n.x, n.y)` and `R` to the outer
radius. The inside of the cylindrical wall puts the ball centre at radial
distance `R − r`. The maximum wall contact height is
`(d + r + h * (R − r)) / n.z`. It lies on the tangent mate, whose
rim interval `[4.648140495083, 10.211607925197]` contains the direction
of maximum height at `3π`. At `0.05` the exact wall contact there is
`(-3.377777928506, -3.387464416085, 10.010523835312)`. The far cap is at
`z = 9.998286146607`. The unblended rim clears it by
`0.000173270532`. The contact reaches it at `r = 0.000698054553`,
crosses by `0.012237688705` at `0.05`, and clears it by
`0.00000199929` at `0.00069`. This is the same far-cap geometry that
the existing cylindrical contact fit checks for the
[Dec 10 fillet](../../../tests/fixtures/blend/split-side-fillet-full/README.md#rolling-ball-clearance).

Open CASCADE fails the build at `0.05` and NX refuses it with “The
blend rolls across a sharp edge and cannot be trimmed.” All three
kernels build the control. Arris keeps two stripes, Open CASCADE
has three, and NX uses one. The corresponding body counts are
`9/14/6/7/1` for Arris and `10/16/7/8/1` for Open CASCADE
(`V/E/F/L/S`, genus 1). NX has five faces and 12 edges. At radius
`0.00069`, the maximum support residual is `1.79e-7` for
Open CASCADE and `2.19e-15` for NX. [Open CASCADE](occt-dec09.json) ·
[NX at 0.05](nx/dec09-0p05.json) · [NX local residuals](nx/dec09-0p00069-contact.json)

Both Dec 8 and Dec 9 overrun an existing support trim. Dec 8 overruns
the split-plane trim at the second bore. Dec 9 overruns the cylindrical
trim at the far cap, so the existing cylindrical branch of
[`walked_contacts`](../../../crates/arris-ops/src/blend/walked_blend.rs#L597)
already catches it before rebuild. With the new planar contact check,
the reduced Dec 9 call still refuses `0.05` on the tangent mate `e40`
and cylindrical wall `f22` in both cap charts. Its `0.00069` control
and both split bodies pass Full live and after native read-back. The
pinned Dec 9 shard also passes in 11.37 s on `af01bc89`.

## Dec 1 positive chamfer

Replacing the rounded block with a box drops four corner faces while
preserving the drilled wall, the split ellipse interval
`[2.1388210378920274, 4.261070576757857]`, and the E8 parameter pair.
The archived E8 witness on `e159` uses parameters
`3.0422980451935624` and `3.2408874992173033`.
The historical first coedge is now the same geometric ellipse selected
at `(-3.531054770217, -0.326358673134, -0.289906373261)`. Removing the
drill removes that rim and the failure. The chamfer follows one edge.

The 3D contact on the bore is a degree-three NURBS over
`[2.130280429372939, 4.260191089740131]`. Its first E8 parameters are
`3.042298045194` and `3.240887499217`. Direct evaluation reports
`8.98e-8` separation at edge tolerance `1e-7`, with unit tangent
dot product `−0.04645`. On the bore, both pcurve lifts are within
`7.42e-9` of the 3D points and are `9.38e-8` apart. The stripe
pcurve is its `u = 0` isocurve and reproduces the 3D points exactly.
The UV in the stripe remains separated along `v`, while the bore's
pcurve returns to the same part of the cylinder.

For an independent check, let `p` and `T` be the exact ellipse
point and unit tangent, `b` the bore axis and `e` its radial unit
vector at `p`. A candidate bore-wall chord can be written
`v = R * ((cos θ − 1) * e + sin θ * (b × e)) + z * b`.
Solve `v · T = 0`, `|v| = distance`, on the side into the retained
face. For unique local solves the two variables can be reduced to the
angle `a` with `θ = 2 asin(distance * sin a / (2 R))` and
`z = distance * cos a`. At distance `0.05` the exact locus
returns to `(-3.519783603895, -0.341655458557, -0.242018554967)`
at `t = 3.042297714926` and `3.240887592254`. At distance
`0.025` the two original E8 parameters are `0.036215519352`
apart on the same law. The fold is present in the contact construction
that feeds the pcurve fit and precedes rebuild.

Exact BRepCheck rejects Open CASCADE's result at `0.05` and accepts
its control at `0.025`. NX's symmetric-offset mode builds both
sizes on the original rounded operand, with changes at `0.025` of
`−0.001167344968` in volume and `−0.017574724126` in area.
The Dec 7 measurements also established that this NX mode uses a
different wall chord. The exact construction and the Open CASCADE
control give the reference values for the box reduction.
[Open CASCADE](occt-dec01.json) · [NX at 0.025](nx/dec01-0p025.json) ·
[NX at 0.05](nx/dec01-0p05.json) ·
[Dec 7 NX chord comparison](../../../tests/fixtures/blend/split-side-chamfer-full/README.md#independent-nx-comparison)

At the ellipse's axial extremum the wall chord runs along the bore
axis. With `tilt = acos(|n · b|)` the contact's angular speed there is
`1 − d tan(tilt) / R` times the rim's, giving a fold limit of
`0.034502000358`. At `0.035` the exact contact meets itself at rim
parameters `3.125456677390` and `3.157728629789`, with a midpoint
`3.594047e-6` from the crossing. Open CASCADE accepts `0.034` and
rejects `0.035` at exact BRepCheck. The 3D guard checks the retained
contact against the ellipse's major-axis meridian. The reduced
`0.035` and `0.05` calls now return `BlendTooLarge` with the selected
rim and wall. Both admitted controls and the split halves pass Full,
including native read-back, in both cap charts. The pinned Dec 1
chunk passes in 9.78 s with the guard. The Dec 7 exact-draw chamfer
and its separate far-cap fixture also pass their scope checks. The
[pinned Dec 7 chunk](../../../tests/fixtures/blend/split-side-chamfer-full/README.md#replay)
passes in 38.87 s.

### Whole-body STEP comparison

At `0.025`, Open CASCADE's default stripe fit differs from its reading
of Arris's STEP by `1.17e-9` in relative volume and `2.15e-9` in
inertia, normalized by the tensor's largest absolute entry. The fixture
requests a finer `1e-7` approximation from Open CASCADE's chamfer builder.
The refined fit passes exact BRepCheck and brings both gaps below `3e-11`.
The same chamfer built by the default builder at 100 times the scale and
mapped back confirms the refined measures and chord residuals. The
corpus compares both cap charts at the default `1e-9` relative volume
and inertia tolerances. The direct in-memory change checks use the
original oracle values in the table below.

The [chord diagnostic](chord_residuals.py) takes 200 normal sections in
the middle 95% of the original rim. At each section it uses the nearest
intersection of each contact to measure the chord from the rim.
Run the named corpus case first to generate Arris's STEP in `target/inspect`.
Then replay the [recorded result](chord-residuals.json) from the checkout
root with the locked oracle Python.

```sh
fixture=tests/fixtures/blend/split-side-bore-chamfer-fold
evidence=docs/evidence/split-side-blend-residuals
ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus \
  -E 'test(=blend_split_side_bore_chamfer_fold)'
tools/oracle/.venv/bin/python "$evidence/chord_residuals.py" "$fixture" \
  target/inspect/blend-split-side-bore-chamfer-fold-default.step \
  > target/inspect/split-side-bore-chamfer-fold-chord-residuals.json
diff -u "$evidence/chord-residuals.json" \
  target/inspect/split-side-bore-chamfer-fold-chord-residuals.json
```

## Controls and independent measures

Each entry is a result-minus-operand change from that kernel's own
in-memory shapes in fixture units. The admitted fixture comparisons
use an absolute tolerance of `1e-6` on each change. The corpus checks
for `BlendTooLarge` and unchanged native model bytes. The controls
check probes against Open CASCADE, reconcile stripe counts where the
kernels differ and check provenance and native read-back.

| Control and source | Volume change | Area change |
| --- | ---: | ---: |
| Dec 1 `0.025`, Arris | −0.000744843016 | −0.013097321520 |
| Dec 1 `0.025`, Open CASCADE | −0.000744757526 | −0.013097411022 |
| Dec 8 `0.04`, Arris | −0.007571697605 | −0.381842243968 |
| Dec 8 `0.04`, Open CASCADE | −0.007574440375 | −0.381884377320 |
| Dec 8 `0.04`, NX | −0.007572075213 | −0.381842089086 |
| Dec 9 `0.00069`, Arris | −0.000012206395 | −0.035400657349 |
| Dec 9 `0.00069`, Open CASCADE | −0.000012165516 | −0.035400707008 |
| Dec 9 `0.00069`, NX | −0.000012172850 | −0.035401112554 |

At the admitted Dec 8 size Open CASCADE's wall residual is
`5.19e-6` and NX's is `2.84e-15`. These local measurements support
using the NX changes for the fillet controls under ADR-0073. The
[Dec 8 native report](nx/dec08-0p04.json) and
[local residuals](nx/dec08-0p04-contact.json) retain the two runs.

## Candidate acceptance

The candidate is `f3a17035afdabb91bd7e5c30beb06d30013c91da`. All seven
input hashes passed `sha256sum --check --strict`. Regenerating the
three exact Open CASCADE diagnostics and fixture expectations from
the index reproduced the checked-in records byte for byte. The two
fillet fixtures use their measured NX rolling-ball residuals and
native result-minus-operand changes for the in-memory comparison.

All three target Nightly chunks and the four prior split chunks
passed. The six corpus cases ran with the oracle cache off. The
three direct continuity tests and the checker test for a genuine
crossing beside a shared isocurve also passed.

| Nightly draw | Chunk verdict | Public call or checker outcome |
| --- | --- | --- |
| Dec 8 shard 1 / chunk 13 | Pass | Reduced positive fillet refuses with `BlendTooLarge` on the selected rim and split cap |
| Dec 9 shard 3 / chunk 59 | Pass | Reduced negative fillet refuses with `BlendTooLarge` on the tangent mate and outer cylindrical wall |
| Dec 1 shard 0 / chunk 102 | Pass | Reduced positive chamfer refuses with `BlendTooLarge` on the selected rim and drilled wall |
| Dec 7 shard 3 / chunk 33 | Pass | Exact chamfer still refuses by name and the seam fillet passes Full |
| Dec 10 shards 0 / 91, 1 / 117 and 3 / 5 | Pass | Both seam fillets pass Full and the far-cap overrun still refuses by name |
| Dec 9 shard 1 / chunk 58 | Pass | The archived negative fillet builds and passes Full live and after native read-back |
| Dec 9 shard 2 / chunk 10 | Fails as archived | The positive fillet returns a body with plane `f82` against NURBS `f85` still undecided at S5 |

Both split halves and the admitted controls pass Full live and
after native read-back with zero violations and zero unchecked
rows. The open Dec 9 shard 2 draw and other independent draws
remain covered by the existing Nightly triage keys.

Both consumers used the locked Python 3.12.3 wheel built from the same
candidate, SHA-256
`8d50c2f3986a05fdd873938f9f219d508ece3ae454b48b0a444c24fc18420485`.
The [pinned recipes](../../../tests/fixtures/blend/split-side-chamfer-full/README.md#consumer-replay)
matched the [reviewed split-fillet baseline](../../../tests/fixtures/blend/split-side-fillet-full/README.md#consumer-replay)
by stem and source SHA-256. BenchCAD matched all 42 verdicts and native
body digests, with 33 agreements and nine unclassified builds. All 42
bodies passed Full after native read-back with zero violations and zero
unchecked rows. The independent sprocket comparison passed its volume,
area, centroid and bounds limits. CAD-Recode matched all 968 verdicts,
with 940 builds, 28 typed refusals and zero checker failures, internal
errors or timeouts. Its builds comprise 918 agreements and 22
unclassified outcomes. Both oracle archives, both fidelity archives and
the BenchCAD native Full report match the reviewed baseline byte for byte.

| Output | SHA-256 |
| --- | --- |
| BenchCAD oracle archive | `20d861f8d4b34de5565564dc31840242e4ebd6421022b3f1bc932e7bdaf7dcbb` |
| BenchCAD fidelity archive | `c926c9892c5da830204ebeee29ebfa0e8db4f0063e7ac8ad71af14b53d27fc93` |
| BenchCAD native Full report | `3552910ea84b961d0a46cca050368e8e8b78f4f5c51ee03de17695148978283c` |
| CAD-Recode oracle archive | `023832778e951a7901c1ba1c75d6f11ad0bf83b94266156bec4cbca6b3989bd3` |
| CAD-Recode fidelity archive | `cd3a749553af54ec73db87d3033e898ef41679d1b88df5d290adf820076b133b` |

### Retirement acceptance

Reviewed source `0adab7b0d3335b19ec5346a327f998b07a7ec07c` passes
verification and the full workspace gate, with 3,449 nextest passes and
147 skips. The seven target and continuity chunks, shared-isocurve checker
control, six uncached corpus cases and named direct tests pass. Both
charts of all three reductions pass staged STEP read-back. On the
default chart of each reduction, a work budget and a poll stop the blend
at the middle and final checkpoints. Each interrupted model preserves
its bytes, and retry reproduces the admitted result byte for byte.
The three Open CASCADE diagnostics, fixture expectations, Dec 1 chord
report and Dec 8 NX import regenerate byte for byte. The seven
acceptance inputs and twelve archived NX inputs match their hashes.

The Dec 9 shard 1/chunk 58 direct replay asserts Full live and
after native read-back. Shard 2/chunk 10 still reports an undecided
plane `f82` and NURBS `f85` pair in shell `s12`.

The locked Python 3.12.3 wheel has SHA-256 `4f1dadb037fb67fb29044bd0220bc717aa00cc3b96322032121556a6984a71e0`.
BenchCAD reproduces all 42 baseline verdicts, native body digests and
Full read-back rows, including the independent sprocket comparison.
CAD-Recode reproduces 940 builds and 28 typed refusals. Both consumer
oracle and fidelity archives and the BenchCAD native report match the
baseline bytes listed above.

### Input hashes

Check the three extracted Nightly JUnits and four frozen consumer inputs
from their common directory.

```sh
sha256sum --check --strict <<'SHA256SUMS'
53ebf9b4b2ca935c05cdf398e950e4c7e913377bf6e3f53f48d6727a652f57c5  dec01/junit.xml
a8d123a93e31ae5b5511edfe97893809a657a263450e733824163e589ff59304  dec08/junit.xml
93a8b274ea5cf6985f08d032b28861ebf7279cabae0bc69b721baa6d0a6fa90e  dec09/junit.xml
05ef942843acdc1a147d6266d0ebaad05089fc4cd94f53da007268bed9745c5c  benchcad-slice.txt
dbe87e0dc897e0d2eaf505a34a26f5503a4f2b1c24a4d5abefff78fc58961a8d  benchcad-oracle.jsonl.gz
1ecd08b9e7134af41ee5ec0e62b4dbfa22c81867f494f372810de3ccdefc6620  benchcad-baseline-fidelity.json.gz
023832778e951a7901c1ba1c75d6f11ad0bf83b94266156bec4cbca6b3989bd3  cadrecode-oracle.jsonl.gz
SHA256SUMS
```

## Replay

Run from the Arris checkout root with the pinned oracle environment in
`tools/oracle/.venv`. The corpus checks the public calls in both cap
charts, including the refusal reason and its entities, unchanged model
bytes, Full live and native read-back, provenance, and admission on the
other side of each reach limit. Budget and poll interruption checks
require rollback and a byte-identical retry. The checker control still
reports a genuine interior crossing beside a shared isocurve.

```sh
dec01=50282632e318d12a748762e16b408ef6de64b4e3c2f987ac1e247a27c9314de7
dec07=b90a0e1b6b84f3d973436d87e3c61bf96bc1e26f0580b07a028a91a1a1325a3d
dec08=83c79fdf587a2227a38a1156b9493155ace8c65f62d1294ae99dff196b8d8bc6
dec09=772ec56887c924a0c593d07bcd7c9d20fc8a2278eb8ee3aa860c285145720df5
dec10=5aa6a647a19bb7850d14659588adcaed41ccab02772c51d4c6d1936c0117cd52
replay_split() {
  ARRIS_PROPTEST_SEED="$1" ARRIS_PROPTEST_CASES=5000 ARRIS_PROPTEST_CHUNK="$3" \
    cargo nextest run -p arris-ops --test split_prop \
    -E "test(=a_side_is_an_operand_of_every_operation::shard_$2)"
}
replay_split "$dec08" 1 13
replay_split "$dec09" 3 59
replay_split "$dec01" 0 102
replay_split "$dec07" 3 33
replay_split "$dec10" 0 91
replay_split "$dec10" 1 117
replay_split "$dec10" 3 5
replay_split "$dec09" 1 58

cargo nextest run -p arris-check \
  -E 'test(=full::s5::tests::s5_reports_an_interior_crossing_beside_a_shared_nurbs_isocurve)'
ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus \
  -E 'test(/blend_split_side_|blend_split_cap_fillet_seam/)'
cargo nextest run -p arris-ops --test split_prop \
  -E 'test(/split_side_(chamfer_full_nightly_case|fillet_full_dec10_)/)'
```

Run `replay_split "$dec09" 2 10` with the same shell function to
reproduce the unchecked plane–NURBS pair at `0adab7b0`. The
[Dec 9 reduction](../../../tests/fixtures/blend/split-side-s5-contacts/README.md)
now passes Full.

To reproduce the historical Dec 1 E8/L5 and Dec 8 L5/S5 reports,
check out step 1 (`47a5ec8d`) and run the ignored corpus cases with
`--run-ignored ignored-only -E 'test(/^regression_split_bore_/)'`.
Regenerate the candidate's oracle records with the locked oracle Python.

```sh
evidence=docs/evidence/split-side-blend-residuals
chamfer=tests/fixtures/blend/split-side-bore-chamfer-fold
bore=tests/fixtures/blend/split-side-bore-fillet-crossing
far_cap=tests/fixtures/blend/split-side-far-cap-fillet
oracle=tools/oracle/.venv/bin/python
export PYTHONPATH="$PWD/tools/oracle"
"$oracle" "$evidence/occt_diagnostics.py" "$chamfer" 0.05 0.025 0.034 0.035
"$oracle" "$evidence/occt_diagnostics.py" "$bore" 0.05 0.04 0.045
"$oracle" "$evidence/occt_diagnostics.py" "$far_cap" 0.05 0.00069
"$oracle" tools/oracle/expected.py "$chamfer" "$bore" "$far_cap"
```

The original NX inputs in the step's capture tree have
[SHA-256 hashes](nx-inputs.sha256) relative to its root. To generate
fresh native inputs, pass `--nx-cases "$replay/nx" --label dec08`
or `--label dec09` to the corresponding diagnostic command.
At step 1 and step 2, the Dec 9 recipe is at
`"$evidence/split-cylinder-far-cap-fillet"`. Use the
[original rounded recipe](dec01-rounded-fixture.json) as
`fixture.json` in a temporary directory to stage the two chamfer
comparisons with `--label dec01`. Use a new absolute `replay`
directory. The script builds the independently checked Open CASCADE
operand, scales it by 100, and exports it for NX import. The NX
launcher uses the pinned `nx-distill` checkout at `62c6209` and
`NX_HOST` from that checkout's local machine notes.

```sh
../nx-distill/tools/nx_run.sh "$replay"/nx/arris-split-residual-*-x100
case_dir="$replay/nx/arris-split-residual-dec08-0p04-x100"
bash "$evidence/replay-nx-contacts.sh" ../nx-distill "$case_dir" "$bore" \
  "$replay/dec08-control-contact"
```

Repeat the contact command for `dec08-0p05` with `"$bore"` and
`dec09-0p00069` with `"$far_cap"`. The journal samples a 16 × 16
grid on the imported operand's native blend before STEP export and
writes `nx.json`. Its support selector verifies that duplicated planar
faces share the same underlying plane.
