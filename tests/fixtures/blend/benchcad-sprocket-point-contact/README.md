# BenchCAD sprocket chamfer contact

On the two pre-fix revisions, the pinned
`double_simplex_sprocket_006913_s20260505` program first fails at line 13,
`.edges(">Y").chamfer(1.155)` on the first 7.7-deep
sprocket plate. Gym passes all 252 cap edges to `Solid.chamfer`, which
calls `Model.chamfer` and the public Rust `ops::chamfer`. The two
extrusions before this call build. The second chamfer and the first union
are still pending when this call returns `OpInternalError` with
“the contacts on the shared face through one point was not found”.

## Pinned prefix

Both traces use Gym `fe5a8446823e3e9d144b012dd5b1fc7a4d59708e`
and BenchCAD `5919f578ab09ec283603a082fab07c7639ab56eb`. The
decoded program's SHA-256 is
`6bbf8daa9497bf7315cd776eecd76a8bb21c68d9101d97918acebda24dfe5d9f`.
Each Arris revision was built with `maturin build --release --locked`
and trace prints on failure in `blend/miter.rs`. Wrapping Gym's
`Workplane._blended` callback records the native operand and runs Full
before forwarding the same operation, selection and distance.

| Arris revision | Input at Full | Chamfer |
|---|---|---|
| Opening `263156f1829bb8138973d1eb23c06f9a3869924d` | 0 violations, 0 unchecked | Shared-face crossing fault |
| Starting tip `dbdf0798c2126129ce726637e43cea0e44d0412a` | 0 violations, 0 unchecked | Shared-face crossing fault |

The native operands match byte for byte with SHA-256
`3f48858be3f0d3ab1e38e1b8cf6b6cc4b75d9d12f2f9f19fbcb99d4d2500a8e4`.
In the live model the failing stripes are on e40 and e41 at
v40 = `(20.8659, 0, 19.7707)`. Both border cap f3 and their other
faces are f42 and f43, joined by e545, the third edge. The cap chart is
`(u, v) ↦ (u, 0, v)` with origin `(0, 0, 0)`. The edges, vertex,
and incident faces carry linear tolerance `1e-7`. The stripe crossing
uses linear tolerance `1e-7` and angular tolerance `1e-12`.

## Contact trace

`blend/miter.rs::read_miter` asks `cross_lines` for the two straight
cap contacts before it builds the corner trim. The 3D contacts below lie
in the cap chart, so each uses its original edge's parameter.

|  | e40 contact | e41 contact |
|---|---|---|
| Origin `(u, v)` | `(25.208808884899316, 20.394597930324014)` | `(21.325316275567666, 18.711001134404906)` |
| Unit direction `(du, dv)` | `(-0.9174909694164383, -0.3977566103024368)` | `(-0.9174881953204294, -0.3977630091494955)` |
| Original edge range | `[0, 4.23273920883392]` | `[0, 0.7215351689280296]` |
| Parameter returned by `lines_cross` | `4.232760273534863` | `1.8260004199800966e-5` |
| Parameter from the cap chart at 65 decimal digits | `4.232735181176010` | `4.027657910368406e-6` |

The two directions have cross product norm `6.974299416151464e-6`.
The crossing is unique, at
`(21.325312580239076, 0, 18.710999532351572)` inside both ranges.
The first incorrect decision is the parameter solve in
`blend/stripe.rs::lines_cross`. It forms `1 - (d1 · d2)^2` and
subtracts nearly equal projected distances in both numerators. The
returned points are `1.0860012567548298e-5` apart and the first
parameter overruns its edge. `cross_lines` turns that gap into the
invariant fault. Solving with the two directions' cross product and the
same binary64 contacts gives parameters `4.232735181320862` and
`4.027768424167645e-6`, with a gap of `3.4342667641217476e-11`.
The geometry has equal cap-edge dihedrals. Both far contacts meet e545
at `(20.8659, -1.155, 19.7707)`, giving the other end of the miter.

## Reduction and oracle

The [recipe](fixture.json) keeps the two selected cap edges and replaces
the remaining cap perimeter by two segments through `(24.5, 16)` in
its chart. The prism has 8 vertices, 12 edges and 6 faces. It passes
Full with zero unchecked rows before calling the public chamfer.
Removing the fourth profile point gives a thin triangle that triggers the
same pre-fix arithmetic fault. Open CASCADE cannot chamfer that triangle
at the original distance. Keeping only one selected edge on the prism
returns `BlendTooLarge` because its trim leaves the face through the
adjacent edge. Moving the joint to `(20.86, 19.78)` widens the turn
and the chamfer already builds. Placing the joint three quarters of the
way from the first to the third tooth point gives the collinear control.
Its chamfer builds with no unique crossing of the two cap supports.

Open CASCADE 8.0.1.0.0 independently extrudes and chamfers the profile.
Its result passes `BRepCheck_Analyzer` and has one genus-zero solid
with **11 vertices, 17 edges, 8 faces and 8 loops**. The volume is
`90.51395304377479`, area `141.9545129035836`, and centroid
`(23.168674125418462, -3.9662980631328284, 18.940515690228448)`.
Its STEP read-back places the cap vertex of the miter about
`4.03e-6` along the contact from the analytic crossing. The cap
contacts there agree within `3e-11`. The midpoint of the analytic
miter classifies on the oracle's boundary. At the same `x, z`,
moving it by 0.01 along −Y classifies inside, and along +Y outside.
The [oracle record](expected.json) includes those three probes.

## Fixed crossing

The line solve projects each cross product of the contact origins'
displacement and a stripe direction onto the directions' common normal.
The same angular test selects parallel lines and the same incident
linear tolerance checks the gap. The common-normal solve recovers the
crossing inside both runs and the resulting miter passes Full.
[ADR-0120](../../../../docs/adr/0120-solve-straight-blend-contacts-with-their-common-normal.md)

Open CASCADE's cap vertex is `(21.325308884899, 0, 18.710997930324)`,
the end of the first edge's inset run before the miter trim. It differs
from the intersection of the two inset supports. For the exact solid,
write the counterclockwise or clockwise profile in `(x,z)`. At depth
`h = −y`, shift the two selected supports inward by `max(1.155 − h, 0)`
and keep the other two fixed. Intersect consecutive supports to obtain
the section polygon. Its vertices are affine in `h` over `[0, 1.155]`
and constant over `[1.155, 7.7]`.

Join corresponding vertices at the ends of those intervals to form
planar faces. A signed triangle fan gives each face's vector area.
For each oriented fan triangle `(a,b,c)`, set `V = a · (b × c) / 6`
and `s = a + b + c`. Its signed tetrahedron contributes `V` to volume,
`V s / 4` to the first moment and
`V (sᵢsⱼ + aᵢaⱼ + bᵢbⱼ + cᵢcⱼ) / 20` to the second moments.
Sum them and shift the second moments to the centroid. Evaluating with
65-digit arithmetic gives volume `90.51394863612202`, area
`141.95450667657977`, and centroid
`(23.16867420695441, −3.9662982038501595, 18.940515681553187)`.
The direct Open CASCADE build exceeds these by `4.41e-6` in volume and
`6.23e-6` in area. The corpus uses the closed forms for mass properties
and holds the counts and boundary probes to Open CASCADE. Open CASCADE
also reads Arris's STEP and confirms the closed forms.
[ADR-0015](../../../../docs/adr/0015-a-fixture-may-declare-the-oracle-wrong.md)

The reduction checks Full before chamfer and after native read-back,
including a rotation and translation of the stock. Each selected edge
generates its own cap contact, the miter and its endpoints have both
origins, and the retained cap is `Modified`. Reversing the selection
produces byte-identical model state and identical provenance. Budget and
caller poll interrupt at each of the 11 metered ticks and leave the input
and next IDs unchanged. The wider-turn control takes the same miter solve and the
collinear control takes the tangent junction. An oversized chamfer is
`BlendTooLarge`.

The unequal-dihedral miter and the three-chamfer box corner exercise
the crossing solve at an ordinary turn. The spandrel's straight-edge
cusp fillet exercises the contact-to-spine call. The roof fan chamfer
and overhang-tip chamfer exercise the fan and circular-end routes. The
point-touch bucket and dovetail are boolean controls.

```sh
uv run --project tools/oracle tools/oracle/expected.py \
  tests/fixtures/blend/benchcad-sprocket-point-contact
ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus \
  -E 'test(=blend_benchcad_sprocket_point_contact)'
```

The ignored test at `296c7358` reaches `result` and reproduces the
pinned shared-face crossing fault after its Full input check.

## Independent integration of the full program

The source extrudes the same 252-edge polygon into two plates of
thickness `h = 7.7` with equal chamfers of width `w = 1.155` at each
end. The far plate starts at depth `26.99`, so the overall length
`L = 34.69` and the gap `g = L − 2h = 19.29`. The hub of radius
`R = 14.59` fills the gap. It ends inside the far plate at depth
`34.68`. The axial through-bore has radius `r = 5.2`.

Shift each polygon edge support inward by distance `s` and intersect
adjacent supports to get the section vertices. Their coordinates are
affine in `s`. The directed edge lengths stay positive through the
inset and each edge keeps the same inward side at the axis. The
source profile winds once about the axis. Its minimum boundary radius
less the largest inset vertex displacement is `24.3956`, so the
hub and bore disks fit inside every section.

Write `A(s)` for the section's shoelace area and `P(s)` for its
perimeter. Area is quadratic and perimeter is affine over `[0,w]`.
One chamfer ramp therefore contributes volume
`I = w (A(0) + 4A(w/2) + A(w)) / 6`. The two-chamfer plate has
volume `Vₚ = (h − 2w) A(0) + 2I` and surface area
`Sₚ = (h − 2w) P(0) + 2A(w) + w√2 (P(0) + P(w))`. The ramp's
slanted height gives the `√2` factor. Both plates, the exposed hub
and the through-bore give

```text
V = 2Vₚ + πR²g − πr²L
S = 2Sₚ − 2πR² + 2πRg − 2πr² + 2πrL
```

The two inside plate faces lose the hub disks and the two outside
faces lose the bore disks. The transverse half-turn symmetry of the
source polygon fixes `x = z = 0` for the centroid, and reflection
through the axial midplane fixes `y = −17.345`.

The [integration script](analytic_sprocket.py) reads the hash-checked
source without running it and evaluates these expressions with
55 decimal digits. The plateau reaches the full bounds of the source
polygon. The locked Open CASCADE run matches those bounds. The
maintainer approved the analytic volume, area and centroid for this
replay at the original limits. The pinned values are retained below.

## Pinned 42-row replay

Use the [42-row slice](replay-slice.txt), which appends the sprocket to
the [41 prior rows](../../boolean/benchcad-dovetail-duplicate-curve/README.md#pinned-41-row-replay).
Run with Gym `fe5a8446823e3e9d144b012dd5b1fc7a4d59708e` and BenchCAD
`5919f578ab09ec283603a082fab07c7639ab56eb`. The oracle and baseline
fidelity archives come from Gym `1d577e97620336a122099bce4d01f66d7b4abe82`,
recorded using CadQuery 2.3.0 and Open CASCADE 7.9.3.0 on Python 3.12.3.

From the candidate Arris checkout with `maturin` on PATH and
`gym` set to the absolute path of the locked checkout, build with a
fresh Cargo target and use fresh output and chunk directories.

```sh
checkout=$(git rev-parse --show-toplevel)
fixture="$checkout/tests/fixtures/blend/benchcad-sprocket-point-contact"
replay=$(mktemp -d)
pin=1d577e97620336a122099bce4d01f66d7b4abe82
test "$(git -C "$gym" rev-parse HEAD)" = fe5a8446823e3e9d144b012dd5b1fc7a4d59708e
git -C "$checkout" rev-parse HEAD > "$replay/arris.sha"
cp "$fixture/replay-slice.txt" "$replay/slice.txt"
git -C "$gym" show "$pin:tests/fixtures/c2/benchcad/oracle.jsonl.gz" > "$replay/oracle.jsonl.gz"
git -C "$gym" show "$pin:tests/fixtures/c2/benchcad/fidelity.json.gz" > "$replay/fidelity.json.gz"
(
  cd "$checkout/crates/arris-py"
  CARGO_TARGET_DIR="$replay/cargo" maturin build --release --locked \
    -o "$replay/wheel" -i "$gym/.venv/bin/python"
)
cd "$gym"
uv pip install --python .venv/bin/python --reinstall --no-deps "$replay"/wheel/*.whl
.venv/bin/python -E -s tools/cq_corpus.py --corpus benchcad \
  --slice "$replay/slice.txt" --replay-oracle-rows "$replay/oracle.jsonl.gz" \
  --out-dir "$replay/out" --work-dir "$replay/chunks" --workers 4 --timeout 240
PYTHONPATH=tools .venv/bin/python -s "$fixture/check_replay.py" "$replay"
python3 "$fixture/analytic_sprocket.py" "$replay/sprocket.py"
```

The replay writes its fidelity and oracle tables to `out/`. The second
sandbox run writes the retained bodies to `native/`, the native Full
and measurement results to `benchcad-native.json`, and the sprocket
STEP to `sprocket.step`.

Arris `9cabf51936827cd6a1b6328c38318095bb07c1fd` built the
`0.13.0.dev0` wheel used in this replay.

| Replay identity | SHA-256 |
| --- | --- |
| Candidate wheel | `3bff3aceb144ece8fd962f6aa8dae76c4ec37f1e0837481e3d237fb531b978d6` |
| Slice | `05ef942843acdc1a147d6266d0ebaad05089fc4cd94f53da007268bed9745c5c` |
| Pinned oracle archive | `dbe87e0dc897e0d2eaf505a34a26f5503a4f2b1c24a4d5abefff78fc58961a8d` |
| Pinned baseline fidelity archive | `1ecd08b9e7134af41ee5ec0e62b4dbfa22c81867f494f372810de3ccdefc6620` |
| Replayed oracle table digest | `7b9ffcd9f558301422ffa0feb98c8b54b52e8dbdda4bb767baa240bea7ce646e` |
| Candidate fidelity table digest | `11aa25699f38f3706900751172fb8050effb7663da7a942875766ace6d7628ae` |
| Sprocket source | `6bbf8daa9497bf7315cd776eecd76a8bb21c68d9101d97918acebda24dfe5d9f` |
| Pinned sprocket oracle STEP | `22ab82ca7762c830773cc4e6d946eaef0d3d120233f251e587cc525bb8472c56` |
| Sprocket native body | `085f64811b08274ce5ae5c7510447b7439f988ffeb872d9d7cb8c4e4ac687a44` |
| Sprocket Arris STEP | `3cdf0013546abf2daf99b6254def52d93f2a44ead0f7bea4e1d17c3a9a3ca193` |
| Native reports (JSON) | `8da5ffd931e3f3b8f3864524bcae86f5d8d5f713004bd925f3f0c5053d1e52e7` |

All 42 programs build and match the pinned source hashes and oracle
rows. All 42 pass Full after native read-back with zero violations and
zero unchecked rows.

| Programs | Raw Gym status and outcome | Full passes |
| --- | --- | ---: |
| Buckets | `ok / agree` | 6 |
| Bearing retainer caps | `ok / agree` | 24 |
| I-beam 008928 | `ok / agree` | 1 |
| I-beam 010860 | `ok / unclassified` | 1 |
| Shaft collars | `ok / unclassified` | 7 |
| Cable-routing panel | `ok / agree` | 1 |
| Dovetail slide | `ok / agree` | 1 |
| Double-simplex sprocket | `ok / unclassified` | 1 |

All 41 prior fidelity rows and native topology lines match the
reviewed dovetail replay. Forty control body hashes match. The
dovetail body serialization has 24 changed numeric fields in line
directions and parameter ranges with a largest change of
`1.066e-14`. Its verdict and Full report match. The seven collars
meet their independent values with maximum deltas of `1.954e-11`
relative volume, `1.890e-11` relative area, `1.798e-12` normalized
centroid and `3.883e-8` absolute bounds. I-beam 010860 has an
independent relative volume delta of `3.512e-13`. Its area, centroid
and bounds meet the pinned limits.

### Sprocket result

Arris builds one solid with 2021 vertices, 3535 edges, 1519 faces
and 1524 loops in one genus-one shell. The oracle reports one solid
with 1518 faces. Arris keeps the hub annulus and plate cap as two
coplanar faces at `y = 0`, of areas `583.7961937905495` and
`1573.148008433154`. Open CASCADE has one cap there. The other
three cap positions and both cylindrical faces occur in both bodies.

| Quantity | Arris native | Approved reference | Delta | Limit |
| --- | --- | --- | ---: | ---: |
| Volume (relative) | `48864.34385134507` | `48864.3438513468918` | `3.737e-14` | `1e-9` |
| Area (relative) | `15467.475758087028` | `15467.4757580886633` | `1.057e-13` | `1e-9` |
| Centroid (distance / box diagonal) | `(−6.282e-16, −17.34500000000102, 3.263e-16)` | `(0, −17.345, 0)` | `1.038e-14` | `1e-9` |
| Bounds (largest absolute coordinate difference) | `(−32.2046002, −34.6900002, −32.7539002)` to `(32.2046002, 0.0000002, 32.7539002)` | `(−32.2046, −34.69, −32.7539)` to `(32.2046, 4.6629367034256575e-15, 32.7539)` | `2.000e-7` | `1e-6` |

The locked Open CASCADE live result reproduces the pinned volume
`48936.358448752086`, area `15511.632133944937` and centroid
`(4.073023113021723e-6, −17.345000000000105, 1.0454205951655115e-17)`.
These give the raw Gym deltas `1.472e-3` relative volume,
`2.847e-3` relative area and `4.148e-8` normalized centroid.
Adaptive Gauss–Kronrod volume integration and adaptive surface
integration at `1e-13` reproduce the live values, including the
transverse centroid offset.

The two kernels agree at the unchamfered plate. Open CASCADE first
diverges at the first chamfer. Writing and reading its first and
second chamfer bodies through STEP moves the mass properties toward
the analytic values. The final body also shifts after STEP read-back.

| Solid | Independent volume / area | Live OCCT volume / area | OCCT reread of own STEP volume / area |
| --- | --- | --- | --- |
| First chamfer | `19650.89862089711 / 7241.22053613794` | `19664.992935729344 / 7252.259630101983` | `19650.801759711725 / 7241.212484020035` |
| Second chamfer | `19455.56235978222 / 7036.55249576703` | `19491.569658484896 / 7058.630683695144` | `19455.46568269772 / 7036.548387583748` |
| Full sprocket | `48864.34385134689 / 15467.47575808866` | `48936.358448752086 / 15511.632133944937` | `48864.150504326964 / 15467.467541722066` |

The locked Open CASCADE environment reads Arris's STEP as one valid
solid with volume `48864.34385134694`, area `15467.47575808875`
and centroid `(1.825e-15, −17.345000000000006, 5.035e-16)`,
agreeing with the independent integration.
