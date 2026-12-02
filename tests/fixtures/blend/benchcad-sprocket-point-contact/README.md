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
