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
