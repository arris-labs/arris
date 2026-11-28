# CAD-Recode dangling-section union audit

The [C13 selection](../../../../docs/ROADMAP.md#dangling-section-union-selection-2026-11-28)
pins the six programs. The baseline uses CAD-Recode validation
`17d554bbc50a23de6cf6a742a3e0ed867f000153` (CC-BY-NC-4.0), arris-gym
`90051d8c`, and the Arris `42821c18` wheel (SHA-256
`16a4db1a301aa2ec36d94ac92e944ac08a6a32631c7d9126c4d3bec05406aa56`).
[Prefix records](prefixes.jsonl) pin the source span, original and prefix
hashes, operands, and the fresh CadQuery 2.3.0 / Open CASCADE 7.9.3.0
oracle.

## Stem 614 baseline

The second `union` at `4:2–694` fails in the arrangement of cylindrical
wall `f20`. Both actual operands pass Full with zero unchecked pairs.
The first union (`+b2`) has 32 vertices, 51 edges, 21 faces and one
genus-0 shell. The final tool (`+b3`) has 32 vertices, 48 edges, 18 faces
and one genus-0 shell.

The wall `f20` meets its cap `f17` on circular edge `e40`. The tool wall
`f44` touches `f17` on a line parallel to Z at `(x, y) = (-14, 3)`.
The cap makes one touch contact `t0`, with no section along that line.
At the rim, the edge/face hit `h3` is tangent at
`(-14, 3, 18.37626738159547)`. The two cylinder supports cross there.
The touch resolution of ADR-0016 finds `h4`, within `2e-11` of `h3`,
and paves `e40` and fitted section `c9` at vertex `v11`. Its blocks
`s3` and `s4` lie inside both trims and meet the rim at `v11`.
There are no cross-curve paves, coincident images or common blocks.

The first incorrect incidence is the order of the fitted section rays at
`v11` in `f20`'s chart. The cap rim is at `v = 0` and the trim is in
`v ≥ 0`. On `f44` near its tangent line, `y` has a strict maximum
at `x = -14`. In `f20`'s chart `v = 3 − y` and `dx/du ≠ 0`
there. Thus `dv/du = 0` at the rim and both branches of the crossing
turn into positive `v`. The derivative of the fitted pcurve instead
places backward `s3` at `π + 9.65e-8` and forward `s4` at
`2π − 1.36e-7`, outside the trim and farther from the rim rays than
the model's `1e-12` angular tolerance. The clockwise predecessor of
`s3`'s backward ray is then the incoming rim stub. The walk fails
with `SplitFault::Turn` at that predecessor lookup, before it can
count the turns of a cycle. Substituting the support-derived tangent
directions at that node in a diagnostic run gave three one-turn cycles
and a Full, genus-0 result with zero unchecked pairs.

Fresh prefix and original Open CASCADE runs give the same normalized
STEP and measures. Before export, the oracle has one valid solid with
one shell. All 40 faces connect through 107 edges with ordinary opposed
uses. Face 26 is a plane with normal `+Y` and a second wire with one
`INTERNAL` line. Its lower endpoint `(-14, 3, -17)` has no ordinary
edge uses. At the upper endpoint, four opposed edge pairs join faces
17, 20, 26 and 24 in one fan. Taking out the internal line and its
free endpoint gives `V/E/F/L/S = 69/107/40/40/1` and genus 0.

At `z = -16, 0, 10, 17`, the points at `x = -14.1, -14, -13.9`
are on the oracle boundary at `y = 3`, in material at `y = 2.999`
and outside at `y = 3.001`. The two off-line points at `y = 3`
also classify inside face 26's trim. The material layer connects across
the line below the cap. The line records a covered tangency in the
ordinary cap interior. Above the fan, at `z = 19`, the centre
point on `y = 3` lies on the exposed tool wall and the off-line
points on the same plane are outside.

### Two-cylinder reduction

The [two-cylinder recipe](../cad-recode-dangling-section-union-614/fixture.json)
uses two cylinders, each with one wall and two caps. The radius-2
cylinder runs along `−Y` from `y = 0` to `−2`. The radius-5
tool runs along `+Z` from `z = −1` to `3` and is tangent to
the first cap at `(x, y) = (0, 0)`. The tangent rim pave at
`(0, 0, 2)` separates `s2` and `s3`. Their fitted rays are
again outside the rim by about `6.43e-8` radians. The first
invalid clockwise predecessor is on `f1`. Both operands pass
Full with zero unchecked pairs. Shifting the tool along Y by
`−0.01` or `+0.01` gives one Full solid on the baseline, with
zero unchecked pairs on either side of exact contact.

Direct Open CASCADE 8.0.1 gives one genus-0 shell of volume
`320.19457558590494`, area `291.3173413978693` and counts
`9/14/7/7/1`. It represents the same local material and boundary
classes as the original with ordinary opposed edge pairs. The
diagnostic substitution produces those counts, matches volume,
area and centroid within the fixture's tolerances, and leaves the
same three full-turn arrangement regions.

The diagnostic result for the original has the oracle's ordinary
shell counts. Its measures agree at the pinned fidelity tolerances
with adaptive integration of the same pre-export oracle boundary.
The default oracle values remain in the prefix record.

| Integration | Volume | Area |
|---|---:|---:|
| Open CASCADE default | 239756.90261067485 | 31490.98220137901 |
| Open CASCADE adaptive, epsilon `1e-9` | 239756.90876870355 | 31490.982618895578 |
| Open CASCADE adaptive, epsilon `1e-11` | 239756.90876871324 | 31490.982618895585 |
| Arris diagnostic result | 239756.90879592297 | 31490.982621003997 |

## Resolved prefix 614

[ADR-0104](../../../../docs/adr/0104-cylinder-supports-order-a-fitted-rim-crossing.md)
uses the cylindrical supports to order the two fitted rays at the rim.
The candidate prefix gives one shell and one lump with ordinary counts
`69/107/40/40/1`, genus 0, native Full and analytic STEP Full with healing
off and zero unchecked pairs. Its volume `239756.90879592297` and area
`31490.982621003997` match the adaptive verdict above. The prefix retains
the pinned default oracle measurements alongside that comparison.

The promoted reduction passes Full, provenance accounting and analytic
STEP with healing off. Its exact vertex fan contains two section edges
generated from both walls and two rim pieces modified from the original
rim. All four have two coedge uses. The covered ruling lies in a face
interior. The clearance and overlap variants shift the tool by `0.01`
in opposite directions. Their shell counts are `8/12/6/6/1` and
`12/18/8/8/1`. A common rotation of `37°` about X and translation by
`(11, −7, 30)` preserves the exact case's counts and genus.
The default fuse completes in `11229` metered steps. Six smaller
budgets stop at the requested step with byte-identical input models.

The [off-centre reduction](../../regression/fuse-cylinder-rim-pave-off-ruling/fixture.json)
keeps the same support tangency and shifts the receiving cylinder along X.
The resolved rim pave there is about `1.37e-7` from the ruling, outside
both faces' `1e-7` tolerances. It still returns `SplitFault::Turn` on
the cylinder wall. Open CASCADE builds one genus-0 shell with the same
ordinary incidence and volume `321.294142`.

## Reproduce the audit

Use the pinned environments and source span procedure in the
[edge and vertex contact audit](../cad-recode-edge-vertex-contact/README.md#reproduce-the-audit).
Capture the actual `base` and `new` bodies from the failing
`_combined` frame. Dump both with `arris_debug::dump_text`, and
run `arris_ops::boolean::interferences` on that pair. Trace the
angular order and clockwise predecessor at `f20`'s node for `v11`.
For the oracle incidence, count orientations from the pre-export
Open CASCADE face and wire traversal, including the `INTERNAL` use
and both uses of any seam. Classify the recorded positions against
the individual solid at tolerance `1e-7`. For the adaptive measures,
pass the same shape to the epsilon overloads of
`BRepGProp.VolumeProperties_s` and `BRepGProp.SurfaceProperties_s`.

```sh
cargo nextest run --profile fast -p arris --test corpus \
  -E 'test(=boolean_cad_recode_dangling_section_union_614)'
```
