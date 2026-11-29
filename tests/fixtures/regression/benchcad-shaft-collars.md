# BenchCAD shaft collars at the first transverse cut

The source programs and baseline oracle rows are from the pinned BenchCAD
corpus at `1d577e97620336a122099bce4d01f66d7b4abe82`. The Arris operand
captures use runner `fe5a8446823e3e9d144b012dd5b1fc7a4d59708e` and the
`fcd91c38` wheel whose kernel and binding sources match `f5f0432a`.
[Corpus and oracle rows](https://github.com/arris-labs/arris-gym/tree/1d577e97620336a122099bce4d01f66d7b4abe82/tests/fixtures/c2/benchcad)

| Stem | Source span | Program SHA-256 |
| --- | --- | --- |
| `shaft_collar_003754_s20260505` | Collar 4–12, cut 13–17, drill 14–16 | `dd57a49e3917dcef165b5e923e81d709d1033e1af329c3db0f6370bc01fd5a82` |
| `shaft_collar_017799_s20260505` | Collar 4–9, cut 10–14, drill 11–13 | `77b69c67bc9bb6ec6730f7e9e4c7d270ba89986b564c130be68a22833c013a51` |

Evaluate the receiver and the tool argument of the first `.cut(...)`
in the same Arris model, then run Full on each before invoking the cut.
All four actual operands have zero violations and zero unchecked rows.
Their native model captures retain the operand entity ids. The reductions
extrude an annulus directly in place of drilling the axial bore. They
retain the source dimensions and rounded ends and use an exactly
axis-aligned drill with the source seam placement. The reduced operands
give the same Full counts and genus as the actual operands.

| Case | Operand ids in source capture | Stock V/E/F/L/S, genus | Drill V/E/F/L/S, genus |
| --- | --- | --- | --- |
| Two rims | `b4`, `b5` | 8/14/8/10/1, 1 | 2/3/3/3/1, 0 |
| One rim | `b3`, `b4` | 6/10/6/8/1, 1 | 2/3/3/3/1, 0 |

Dropping all fillets lets each reduced cut build. Dropping only the
opposite-end fillets of the two-rim collar leaves the same failure on
the drill. The two-rim fixture retains those fillets to cover the source
topology. The two-rim drill radius is smaller than the fillet radius
(1.035 versus 1.19), so its section stays on the cap and the tori. The
one-rim drill reaches both straight walls as well (2.215 versus 0.84).

## First incorrect incidence

The drill's wall has one written loop with its seam coedge used twice,
at `u = 0` and `u = 2π`. At each end of a cap ruling, the rim hit and
the seam hit merge into one section vertex. The ruling on the seam has
paves at the same vertices as the seam edge. It becomes two images on
the cap (one on each side of the axial bore), while the opposite ruling
contributes two section edges. The torus sections incident on the seam
reach their expected paves on the drill's high-`u` chart. The first failure follows
`Arrangement::order` into `Arrangement::next`, at the inner fillet on
the positive side of the bore in both cases.

| Case and model | Drill face and seam | Inner torus section at the seam | Chart `v` at failure | Section endpoint `u − 2π` | Section ray angle `θ − π/2` |
| --- | --- | --- | --- | --- | --- |
| Two rims, source | `f21/e27` | `f12`, `s2` at `v0` | 7.773276956 | +9.97e-11 | −3.23e-7 |
| Two rims, reduction | `f16/e24` | `f7`, `s4` at `v7` | 7.773276956 | +9.97e-11 | −3.23e-7 |
| One rim, source | `f16/e19` | `f12`, `s7` at `v5` | 19.204801711 | −4.28e-10 | −8.69e-8 |
| One rim, reduction | `f11/e16` | `f7`, `s10` at `v11` | 19.204801711 | −4.28e-10 | −8.69e-8 |

Both incident faces and each retained section edge carry linear tolerance
`1e-7`. The endpoint gaps fit that band even though they have opposite
signs. In both traces the sorted entries are the incoming seam stub at
`3π/2`, the section ray just below `π/2`, and the outgoing seam ray
at `π/2`. The clockwise predecessor of the arriving section's twin
is therefore the stub, which returns `SplitFault::Turn` before the
cycle's turns are counted.

The exact supports explain the order at this node. Let `r` be the drill
radius, `f` the fillet radius and `R` the radius of the cap's contact
circle with the torus. On the drill, height above the cap is `r sin(u)`.
On the torus it is `−(ρ − R)²/(2f)` to second order, where `ρ` is
distance to the collar axis. Along the drill ruling
`(dρ/dv)² = 1 − (r/R)²` at the cap circle. The two supports give
`du/dv = 0` and `d²u/dv² = −(1 − (r/R)²)/(rf)` at the pave.
Thus the section heading toward increasing `v` has the same tangent
as the seam and bends into the chart. The signed chart curvature for
that ray is positive, about 0.80336 and 0.53468 respectively, compared
with zero for the seam. The fitted section has the right curvature sign
in both traces. Its first derivative puts it on the wrong side of the
seam ray by more than the model's `1e-12` angular tolerance.

## Fresh oracle results

Open CASCADE `8.0.1.0.0` builds each recipe as one solid with one shell
and genus 1. Both results pass `BRepCheck_Analyzer`. Counting oriented
edge uses gives one forward and one reversed use per edge, including
seams. Every vertex has one connected circular fan. The channel probes
are outside, the samples beside and under the channel are inside, and
the cap sample is on the boundary. Each expected record also passed
the oracle's STEP round trip.

| Recipe | Recipe SHA-256 | V/E/F/L/S | Volume | Area |
| --- | --- | --- | --- | --- |
| Two rims | `17c15d1632a8aa1791a40cb981d8d73f6e1602ff4f56922c3cdc25bb4037fe56` | 16/26/11/12/1 | 7297.403058251 | 3070.346929291 |
| One rim | `e5236e6149e3e5fa02669777e64ae30777ac8dba1bcbfcfb4b9152e095ad1f29` | 22/34/13/14/1 | 94374.831842857 | 19221.243655127 |

The pin reports 11 faces for both source programs under CadQuery 2.3.0
and OCP 7.9.3.0. The choices about seams and face counts are held to
the oracle for each reduced recipe. The full-program replay uses the
pinned BenchCAD rows.
[Two-rim oracle](../boolean/benchcad-shaft-collar-two-rims/expected.json) ·
[One-rim oracle](../boolean/benchcad-shaft-collar-one-rim/expected.json)

## Two-rim result

ADR-0107 uses the cylinder and torus supports to order the fitted
section at the shared pave. Both the reduction and the saved first
cut of the source program give Full counts 16/26/11/12/1, genus 1
and zero unchecked rows. The reduction uses the corpus tolerances
with no override. Its five untouched stock faces keep their ids.
Each cap rim keeps three edge pieces with its original edge as their
source, and each modified torus contributes two generated section
edges with the drill wall. A second drill turned a quarter turn around
the collar axis builds two further channels after native body read-back.

Open CASCADE reads back the two-rim cut exported by Arris. Arris
refuses the analytic STEP exported by Open CASCADE itself, reporting
two same-direction uses of an imported edge in solid `#15`. Open
CASCADE reads that file as one solid with the same counts and measures.
[STEP import regression](benchcad-shaft-collar-two-rims-occt-step/fixture.json)

## One-rim result

The one-rim reduction uses the same tangent-ruling order from ADR-0107.
The cap ruling on the drill seam has four shared paves and two images on
the cap. The inner and outer torus sections enter the drill trim at
those paves. They continue to the straight walls, so the only stock
face that keeps its id is the opposite cap. Full reports zero violations
and zero unchecked rows. After native read-back, a second transverse cut
at a quarter turn opens the next channel and the result passes Full again.

The drill wall and both incident tori carry linear tolerance `1e-7`.
The raised and lowered drills move along the collar axis by `±1e-6`,
ten times that tolerance. The raised seam clears the cap and its
fillets. The lowered seam crosses both fillets on both flanks and adds
two drill-wall faces. Neither case images a seam ruling on the cap.
Turning the drill seam by 90° toward the exposed side preserves the
tool's geometric solid and clears the stock. The common rigid pose
rotates both operands 37° about the drill-axis direction and translates
them by `(11, -7, 30)`.

| Variant | V/E/F/L/S | Volume | Area |
| --- | --- | --- | --- |
| Default | 22/34/13/14/1 | 94374.831842857 | 19221.243655127 |
| Common pose | 22/34/13/14/1 | 94374.831842857 | 19221.243655127 |
| Seam above | 22/34/13/14/1 | 94374.831842857 | 19221.243655127 |
| Raised drill | 22/34/13/14/1 | 94374.832002014 | 19221.243601010 |
| Lowered drill | 26/40/15/16/1 | 94374.831683705 | 19221.243709225 |

Open CASCADE gives one genus-1 solid in each variant. The promoted
recipe uses the corpus tolerances without overrides. Volume and area
use `1e-9` relative, centroid and probes use `1e-7` absolute, and
counts and classifications agree exactly with each variant's oracle.
Arris reads Open CASCADE's analytic and B-spline STEP for the five cuts.

### Seam below the cap within tolerance

Lowering the drill by `5e-8` reproduces a separate `SplitFault::Turn`
on the drill wall with both operands clean at Full. A drill that
stops in the bore reproduces it on `f11` with just one flank. The
pave pass puts two torus hits on the seam and images the seam segment
between them on the cap. The supports are separated by half a face
tolerance, so the height check in ADR-0107 cannot certify an exact
tangent. The larger negative offset leaves the seam and cap ruling
distinct and builds.

The regression's two Open CASCADE records use the same solid drill
with different seam placements. With the seam under the cap, Open
CASCADE gives a volume of `94511.969769138`, an area of
`19188.539627055` and a centroid with `x = -1.0021e-5`. The solid
is symmetric about `x = 0`. With the seam on the exposed side it gives
volume `94512.007479198`, area `19188.577823942` and
`x = -8.28e-12`. The desired cut is held to the exposed-seam
measurements and probe classifications and to one genus-1 solid at Full.
[Near-seam regression](benchcad-shaft-collar-seam-within-tolerance/fixture.json)

## Full-program replay

The candidate wheel was built from
`f7a8598be30e5060138a491fbc0d71360e9b2006` with SHA-256
`1ffeca08ef5367120dce1cfb1ebba4b35ea9ec46e6dc207a00930585a5ac4a36`.
Runner `fe5a8446823e3e9d144b012dd5b1fc7a4d59708e` replayed the plan's
39-row slice with four workers and a 240 s deadline, using the pinned
oracle rows. Every returned stem and program SHA-256 matched the
fidelity table and its oracle row. The fidelity digest is
`8edb44ac15ab5b238104c78c53f71f681d19520f000dddf3c54e121d49544d01`
and the oracle digest is
`5b67a88ac5cf6bc0c64e0694b4a8ace28efafafa6d6c1d80a8d08e0f245f5382`.

Five full collars passed Full after native body read-back. Each has one
solid, one shell and genus 1. The topology and measures below come from
a second replay via `Sandbox.run_many` with the same candidate and
deadline. Each pinned oracle row has one solid. IDs in the tables are
the numeric part of `shaft_collar_<id>_s20260505`.

| ID | Program SHA-256 | Arris faces (cylinder / plane / torus) | Oracle faces |
| --- | --- | --- | --- |
| 001810 | `7be5b128e447fc1b9331e4e180d7fb0c6523727b7729b976c7d758e67f252020` | 17 (6 / 3 / 8) | 13 |
| 003754 | `dd57a49e3917dcef165b5e923e81d709d1033e1af329c3db0f6370bc01fd5a82` | 11 (4 / 3 / 4) | 11 |
| 013346 | `84cccb23a634161d0e2662a50449104aadf3fdf5171a25d1f1a85b9430c3a373` | 15 (4 / 3 / 8) | 13 |
| 016133 | `f4d137e0e4b46b7060fda5292f4104d868b6b7813862a95d12fb8a72fd624a8f` | 16 (6 / 3 / 7) | 13 |
| 017017 | `5affee766f592c39c8d84f1a7e7ccc335ce83bcb18a42c4c36a69cfb96904235` | — | 9 |
| 017799 | `77b69c67bc9bb6ec6730f7e9e4c7d270ba89986b564c130be68a22833c013a51` | 13 (4 / 3 / 6) | 11 |
| 018706 | `baf6dab4078cc3dc11ddf37b19ecb753f406f3e63cf41fa8f8cb4c3150185469` | — | 9 |

| ID | Arris volume | Arris area | Arris centroid | Arris bounding box (low, high) |
| --- | ---: | ---: | --- | --- |
| 001810 | 12351.79606 | 4766.452841 | (-7.765521559e-11, -5.455933681e-14, -0.01697981739) | (-20.8400002, -20.8405819, -7.4100002), (20.8400002, 20.8405819, 7.4100002) |
| 003754 | 7297.403058 | 3070.346929 | (-0.01850040995, -3.552713679e-13, 5.515250002e-16) | (-6.9150002, -15.8000002, -15.8000002), (6.9150002, 15.8000002, 15.8000002) |
| 013346 | 13985.1163 | 5071.837337 | (-1.568079e-12, 0.01545301349, 5.309198226e-14) | (-21.7650002, -7.740000202, -21.76537295), (21.7650002, 7.7400002, 21.76537295) |
| 016133 | 3843.003705 | 2044.887291 | (-0.01874379946, 6.842970635e-11, -1.811784898e-14) | (-5.5200002, -12.8850002, -12.88564648), (5.520000201, 12.8850002, 12.88564648) |
| 017799 | 94374.83184 | 19221.24366 | (2.710720537e-12, 6.671260115e-15, -0.03689661613) | (-47.9050002, -47.90600787, -10.7800002), (47.9050002, 47.90600787, 10.7800002) |

All five completed collars are `ok / unclassified`. The existing
fidelity limits are 1e-9 for relative volume, relative area and centroid
distance divided by the oracle bounding-box diagonal, and 1e-6 for the
maximum absolute difference between corresponding bounds coordinates.

| ID | Volume delta | Area delta | Centroid delta | Bounds delta |
| --- | ---: | ---: | ---: | ---: |
| 001810 | 6.853e-09 | 6.6e-09 | 1.535e-09 | 0.0005818 |
| 003754 | 6.93e-09 | 5.338e-08 | 2.458e-09 | 2e-07 |
| 013346 | 1.956e-08 | 1.677e-08 | 2.103e-09 | 0.0003728 |
| 016133 | 2.688e-09 | 1.827e-09 | 3.259e-10 | 0.0006464 |
| 017799 | 6.834e-07 | 5.814e-08 | 7.452e-08 | 0.001008 |

After native read-back, a diagnostic call to `Model.tight_bounds`
reduced the maximum bounds delta to about 1e-7 for each of the five.
The pinned runner uses `Model.bounds`. With tight bounds substituted,
all five still exceed the existing volume and area limits. Four also
exceed the centroid limit. The table digest above comes from the pinned
runner with its original measurement path.

`017017` still returns `SplitFault::Turn` on face `f16` at its only
transverse cut. `018706` now passes its first cut. The prefix ending
there passed Full after native read-back and has one solid, one shell,
genus 1 and nine faces (four cylinders, three planes and two tori).
The full program returns `SplitFault::Turn` on face `f25` at its second
cut.

All 24 retainer controls are `ok / agree`. Their maximum volume, area,
centroid and bounds deltas are 8.012e-16, 7.491e-16, 7.106e-17 and
2.000e-7 respectively. All eight other arrangement rows return the same
refusal as on the pinned baseline.

| Program | Fault | Face |
| --- | --- | --- |
| `bucket_000109_s20260505` | Hole | `f17` |
| `bucket_000303_s20260505` | Hole | `f19` |
| `bucket_013450_s20260505` | Hole | `f9` |
| `bucket_015785_s20260505` | Hole | `f9` |
| `bucket_016049_s20260505` | Hole | `f17` |
| `bucket_016164_s20260505` | Hole | `f9` |
| `i_beam_008928_s20260505` | Turn | `f36` |
| `i_beam_010860_s20260505` | Turn | `f36` |

The corpus replay with `--run-ignored only` still reports a dangling
section on `f3` for `regression_fuse_tangent_boss_near_bar_edge`, a
dangling section on `f7` for `regression_fuse_tangent_boss_past_bar_cap`,
and a turn fault on `f0` for
`regression_fuse_tangent_boss_coplanar_cap_corner`. Nightly chunk 359
still reports a dangling section on `f9` in `fuse(bar, boss)` with
5,000 cases and seed
`4c0d617c974a763f9f8f3bc12947409d1ac8da48216a58e4f2c41d85a0735141`.

## Bore-made rim and repeated drill

| Program | Source span | Stock and drill ids on the ADR-0107 candidate | Stock V/E/F/L/S (genus) | Drill V/E/F/L/S (genus) |
| --- | --- | --- | --- | --- |
| `017017` | Bore 6–8, fillet 9–10, cut 11–15 | `b3`, `b4` | 6/10/6/8/1 (1) | 2/3/3/3/1 (0) |
| `018706` | First cut 10–14, repeat cut 15–19 | `b5`, `b6` | 14/22/9/10/1 (1) | 2/3/3/3/1 (0) |

The four captured operands and the four reduced operands have zero
Full violations and zero unchecked rows. The bore-made rim reduction
keeps the through bore as a cut. Extruding the annulus directly removes
the error. The repeated-drill reduction starts from an extruded annulus
and keeps both transverse cuts. The second drill is the first drill with
its seam rotated by 180° on the same support.

| Case | First fault in source | First fault in reduction | `(u, v)` at the node | Fitted-ray angle error |
| --- | --- | --- | --- | --- |
| Bore-made rim | `f16`, seam `e19`, section `s2` from `f12` | Same entities | (2π, 18.17429487736) | −2.596e-7 rad |
| Repeated drill | `f25`, seam `e37`, image `e33` from `f21` | `f20`, seam `e33`, image `e27` from `f16` | (0, 3.46592837449) | −5.465e-7 rad |

Both faults arise in the clockwise walk when the fitted ray sorts
outside the loop and selects an incoming stub. The relevant faces and
edges carry linear tolerance `1e-7`. In the first source case the
inner torus extremal plane is about `1.62e-14` off the drill ruling
at that node, beyond the certificate's `6.11e-15` rounding bound.
The separate axial bore leaves the circular edge slightly off its cap
plane. The fillet now reads the plane from its support. In the second
source case the seam pave is an end of common block `b0`, which
substitutes `e28` for the seam's incoming piece on the low-`u` chart.
The imaged edge has a torus as its other incident face (`f20`). The
certificate now uses that support and checks both written ruling
pieces after common-block substitution. [ADR-0108](../../../docs/adr/0108-reuse-torus-support-for-a-coincident-cylinder-image.md)

Open CASCADE 8.0.1.0.0 gives one genus-1 solid with 14/22/9/10/1
for each reduction. The fixtures hold those counts, volume, area,
centroid and the six classifications to their own oracles. They
also check the generated torus sections or the preserved origins of
imaged edges. Each result passes Full after native read-back and
opens a fresh channel when drilled at a quarter turn.

| Recipe | Recipe SHA-256 | Volume | Area |
| --- | --- | ---: | ---: |
| Bore-made rim | `88a83ae755c72a0df07bca951d555524c242a3af57dc830b86cc8367da1d419b` | 123392.618211125 | 25314.620593187 |
| Repeated drill | `406d76c52d223b3bdfbcd1b23a142a5f965745b1650bffaf7edc3aacba06add5` | 10777.870488056 | 4323.847987893 |

[Bore-made rim oracle](../boolean/benchcad-shaft-collar-bored-rim/expected.json) ·
[Repeated drill oracle](../boolean/benchcad-shaft-collar-repeated-drill/expected.json)

The two original programs were replayed through the pinned runner's
CadQuery compatibility layer with the ADR-0108 candidate wheel
(SHA-256 `ab2269352f77cae01330c99452d906e3037a5317f26a2af4305638bf15779a0f`).
The program hashes matched the pinned rows above. Both results passed
Full after native body read-back with 14/22/9/10/1 and genus 1.
The repeated cut preserved the first cut's measured volume, area and
centroid. The pinned full-program measurements use CadQuery 2.3.0 and
OCP 7.9.3.0. Their differences remain part of the 39-row replay.

| ID | Measure | Pinned oracle | Arris |
| --- | --- | ---: | ---: |
| 017017 | Volume | 123392.618589733 | 123392.618210967 |
| 017017 | Area | 25314.620611904 | 25314.620593181 |
| 017017 | Centroid | (−0.02358816547, −9.700e-10, −3.812e-9) | (−0.02358819540, −2.487e-14, 1.164e-15) |
| 018706 | Volume | 10777.871603692 | 10777.870488016 |
| 018706 | Area | 4323.847760047 | 4323.847987888 |
| 018706 | Centroid | (−1.294e-7, 0.07175570903, 2.767e-7) | (1.599e-14, 0.07175640391, −2.348e-14) |

| ID | Pinned bounds (low; high) | Arris tight bounds after native read-back (low; high) |
| --- | --- | --- |
| 017017 | (−10.86, −60.8300001, −60.8300001); (10.8600001000, 60.8300001, 60.8300001) | (−10.86, −60.83, −60.83); (10.8600000043, 60.83, 60.83) |
| 018706 | (−19.2250001, −7.6900001, −19.2250001); (19.2250001, 7.69, 19.2250001) | (−19.225, −7.6900000171, −19.225); (19.225, 7.69, 19.225) |
