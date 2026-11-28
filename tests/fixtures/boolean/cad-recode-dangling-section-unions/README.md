# CAD-Recode dangling-section union audit

The [C13 selection](#dangling-section-union-selection)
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

### Cut after the tangent-rim fuse

The [follow-on cut](../cad-recode-dangling-section-union-614-cut/fixture.json)
trims the tool above `z = 2.5`, clear of the two receiving wall pieces.
Rewalking the fitted cusp on either wall could reverse its turn and
return `SplitFault::Turn`. Both wall pieces keep their face IDs. The
cut also builds after an analytic STEP round trip of the union with
healing off. Common and plane split at the same height produce Full
results with zero unchecked pairs.

Direct Open CASCADE 8.0.1 gives one genus-0 shell in all three cases.
The exact case measures volume `280.9246674` and area `275.6093781`,
with counts `9/14/7/7/1`. Shifting the tool along Y by `−0.01` gives
`8/12/6/6/1` and `+0.01` gives `12/18/8/8/1`. Both shifts keep the
new cap at the cut plane. The default cut takes 158 metered steps.

## Deciding union replays

The historical Arris wheel at `7e939363` (SHA-256
`413e28cdae5785eb20267ade55caca673c6201ce53c0d129135ae90779247ef0`)
reproduces the original dangling-section faults in `287`, `453` and
`476` at the spans below. The wheel at `2c626718` (SHA-256
`0dbbebb41f5088ddd1567333776bbc1b01c9f5cd048050dc9eecca715f3f8f92`)
reproduces the two earlier faults in `236` and `370`. Both operands of
each deciding union pass Full with zero unchecked pairs. The original
and its deciding prefix return the same fault in each historical replay.
The `236` and `370` prefixes build on `7e939363` under
[ADR-0095](../../../../docs/adr/0095-planar-edge-images-read-the-two-trims.md).
Both still build on the ADR-0104 wheel at `22c84bcc` (SHA-256
`d3b29e9d6764fc1fbf74db3a252c8445ff36ee7829b412f0626609587156c0fa`).

| Stem | Union and source span | Historical dangling face | Oracle prefix solid volumes in ascending order | Genus by solid |
|---|---|---|---|---|
| `236` | First, `3:2–276` | `f12` | 1592.787475, 2148.849375, 12572.865295 | 0, 0, 1 |
| `287` | First, `3:2–328` | `f5` | 95751.228534 | 0 |
| `370` | First, `3:2–534` | `f6` | 62734.114238 | 1 |
| `453` | First, `4:2–276` | `f16` | 303960.346503 (adaptive) | 2 |
| `476` | Third, `4:2–500` | `f12` | 82400, 95786.186014 | 1, 1 |

All five prefixes pass native Full and Full on every analytic STEP root
with healing off and zero unchecked pairs. Each root has one shell and
matches its fresh oracle solid on genus, volume, area, centroid and
bounds at the pinned fidelity tolerances. The recorded interior,
boundary and exterior probes agree on the native body and distinguish
the imported roots by per-solid membership. The `287` continuation
adds a separate solid. Its full-program oracle digest differs from the
prefix digest. The other four original programs reproduce their
prefixes' normalized oracle STEP digests. Fresh full-program oracle
measures and digests agree exactly with the five frozen rows.

Each ordinary oracle edge has two opposed uses, including seams. The
genus counts for the controls omit the planar `INTERNAL` line and its
wire in each oracle. The `236` line runs from `(16, -9, -4)` to
`(16, -6, -4)` in the largest solid. In `370` it runs from
`(16, -45, 16)` to `(12, -45, 16)` on the wall where both planar trims
recede to the same side.

### Stem 453 integration

The deciding prefix and the original both reproduce the pinned default
measurements. On the same pre-export Open CASCADE boundary, the
`BRepGProp` epsilon overloads give the adaptive rows below. The
partition, genus-2 shell, probe membership and tight bounds agree for
both tolerances. At `1e-11` the relative volume and area differences
against Arris are `1.39e-12` and `1.01e-12`, and the centroid
difference is `5.07e-13` of the box diagonal.

| Integration | Volume | Area | Prefix and full-program fidelity verdict |
|---|---:|---:|---|
| Open CASCADE default | 303960.3505787896 | 38556.11060675511 | `unclassified` |
| Open CASCADE adaptive, epsilon `1e-9` | 303960.3465033584 | 38556.110216019915 | `agree` |
| Open CASCADE adaptive, epsilon `1e-11` | 303960.34650337097 | 38556.11021601991 | `agree` |
| Arris | 303960.346503792 | 38556.11021598082 | — |

## Pinned candidate acceptance

The release wheel built at Arris
`22c84bcc3e669279c7a47730bf6dad2e25b2f4b9` imports as
`0.13.0.dev0` in the fresh, locked arris-gym checkout at
`90051d8c7f3f08ebb36f6a6a1c92ac60a042d84e`. The profile-vertex reduction
passed all five sandbox runs against its pinned oracle.

The frozen and fresh six-program slice runs each produce six `ok` rows
in both kernels, with zero internal errors, checker failures, timeouts
or crashes. The unchanged comparator gives four `agree` rows and two
`unclassified` rows. Fresh Open CASCADE reproduces the frozen measures
and normalized STEP digest for every full program. The two runs have
byte-identical compressed output for both tables.

| Artifact | Digest |
|---|---|
| Candidate wheel SHA-256 | `d3b29e9d6764fc1fbf74db3a252c8445ff36ee7829b412f0626609587156c0fa` |
| Frozen oracle input gzip SHA-256 | `023832778e951a7901c1ba1c75d6f11ad0bf83b94266156bec4cbca6b3989bd3` |
| Fidelity table digest | `3eaaaefc16eca2087cd881877cfcf4f8e65cbb16818c523c08ad48c9e0a13511` |
| Fidelity gzip SHA-256 | `f2f0a5ad718637f969a849086bdc83ed07b22678326ee61bcaa97e895ccbb0c5` |
| Oracle slice digest | `726f558cbe351ba77ec14eb57ad91f434bf28bf4de43054f079782f984ad5b33` |
| Oracle slice gzip SHA-256 | `90e6df4c1bc4ea4fad5723b6f2ea94469d374f640971df502112968725f09f7c` |

Each prefix and full program passes native Full and Full on every
analytic STEP root with healing off and zero unchecked pairs. In each
row, the root count matches the oracle's solid count and each root has
one shell. The fresh per-solid interior, boundary and exterior witnesses
agree on the native body and identify each imported root. Each root
matches its oracle solid on volume, area, centroid and bounds with the
arris-gym fidelity tolerances of `1e-9` for relative volume and area,
`1e-9` of the box diagonal for centroid, and `1e-6` absolute for
bounds. For `453` and `614`, the root comparisons use the adaptive
properties at both epsilons on the same pre-export shape. All 45
material witnesses near the cap and exposed tool wall of `614` agree
before and after STEP for the prefix and the full program. The fresh
pre-export oracle confirms the same single fan at the upper endpoint
and the free lower endpoint of the internal wire in both runs.

| Stem | Default verdict, prefix and full | Adaptive verdict, prefix and full | Prefix root genera | Full root genera |
|---|---|---|---|---|
| `236` | `agree` | — | 0, 0, 1 | 0, 0, 1 |
| `287` | `agree` | — | 0 | 0, 0 |
| `370` | `agree` | — | 1 | 1 |
| `453` | `unclassified` | `agree` at both epsilons | 2 | 2 |
| `476` | `agree` | — | 1, 1 | 1, 1 |
| `614` | `unclassified` | `agree` at both epsilons | 0 | 0 |

The full `287` adds a disjoint solid of oracle volume
`10178.760197630932`. Its two roots independently match their
respective oracle solids, including the original genus-0 solid of
volume `95751.22853414968`. The other five full programs reproduce
all recorded prefix geometry and checks, including the normalized
oracle STEP digests and the exact Arris STEP file hashes.
[The replay records](prefixes.jsonl) hold the pinned default and
adaptive verdicts and the individual STEP read-back evidence.
The `candidate_full` field reuses the prefix record for the five
identical results and holds the separate partition for `287`.

## Reviewed candidate replay

The release wheel at `1d41c71e993e45eeb74d3dfa1c8c91ac37511f86`
includes the untouched-loop closure fix. Its SHA-256 is
`4e61396692cf2785c7dfea661f21b9b424dd9e214141c5429416b6709a6cc5a5`.
The frozen and fresh runs reproduce both table and gzip digests above.
The per-prefix and full-program audits reproduce the exact native
checks, STEP file hashes, root checks, partitions, probes and measures,
including the default and adaptive verdicts.

With work budgets of 256 steps for fuse and 32 steps for the follow-on
cut, the exact, clearance and overlap reductions stop at those step
counts and preserve the operands' STEP bytes. With a budget of 100,000
steps, the same fuse and cut complete and the resulting bodies pass
Full with zero unchecked pairs.

## Reproduce the audit

Use the pinned environments and source span procedure in the
[edge and vertex contact audit](../cad-recode-edge-vertex-contact/README.md#reproduce-the-audit).
For the wheel replay, use `--slice stems.txt` with `236`, `287`, `370`,
`453`, `476` and `614` on separate lines. Run once with `--oracle-rows`
as in the pinned recipe and once without it, using distinct output and
chunk directories. For the detailed checks, run both the prefix and
the original program for each stem and compare fresh oracle results
before writing STEP. For `287`, use its separate full-program oracle
solids and witnesses.

For each historical union, capture the actual `base` and `new` bodies
from the failing `_combined` frame in a fresh process. For `614`, dump
both with `arris_debug::dump_text` and
run `arris_ops::boolean::interferences` on that pair. Trace the
angular order and clockwise predecessor at `f20`'s node for `v11`.
For the oracle incidence, count orientations from the pre-export
Open CASCADE face and wire traversal, including the `INTERNAL` use
and both uses of any seam. Derive each ordinary shell's Euler
characteristic from vertices, edges, faces and wires as
`V − E + 2F − W`. Classify the recorded positions against each solid at
tolerance `1e-7`, in ascending volume order for the deciding union
replays. Match the imported roots by the recorded membership vectors.
For the adaptive measures,
pass the same shape to the epsilon overloads of
`BRepGProp.VolumeProperties_s` and `BRepGProp.SurfaceProperties_s`.

```sh
cargo nextest run --profile fast -p arris --test corpus \
  -E 'test(/^(boolean_cad_recode_dangling_section_union|boolean_fuse_at_profile_vertex|boolean_cad_recode_edge_vertex_contact_(167|670)|boolean_retainer_plate_arc_union|boolean_fuse_bar_end_bosses_tangent)/)'
cargo nextest run --profile fast -p arris-ops --test boolean_prop \
  -E 'test(a_cylinder_tangent_to_a_box_face_fuses_to_touching_lumps)'
cargo nextest run --profile fast --ignore-default-filter -p arris-ops --test cancel \
  -E 'test(a_budget_stops_every_operation_at_the_same_step_and_leaves_the_model_as_it_was)'
tools/py-test.sh tests/test_tangency.py
```

## Dangling-section union selection

The profile-vertex replay left four
internal faults on [`7e939363`](../fuse-at-profile-vertex/README.md#profile-vertex-replay). The reviewed `42821c18` wheel from the
edge and vertex contact replay has the same kernel sources as
`750f1d4b`. On arris-gym `90051d8c`, the six programs return
the same table against frozen and fresh Open CASCADE rows.

| Stems | Result at selection |
|---|---|
| `236`, `287`, `370`, `476` | Build and agree with the oracle. |
| `453` | Builds. The pinned comparator gives `unclassified`; adaptive integration of the same oracle shape agrees with Arris. |
| `614` | The second union (line 4, columns 2–694, exclusive end) returns `OpInternalError`, a cycle of f20's arrangement does not turn once. Both operands pass Full. |

All five built bodies pass Full before and after analytic STEP read-back
with healing off and zero unchecked pairs. For `453`, the default
Open CASCADE volume is `303960.3505787896` and its area is
`38556.11060675511`. At adaptive epsilon `1e-11`, those are
`303960.34650337097` and `38556.11021601991`, against Arris's
`303960.346503792` and `38556.11021598082`. Adaptive centroid and tight
bounds also agree at the pinned comparator's tolerances. For `614`,
Open CASCADE builds one solid, with one nondegenerate `INTERNAL` edge
on a plane at `y = 3`. It runs at `x = -14` from `z = -17` to
`18.37626738159547`. The existence of that wire leaves the material
incidence to be checked against Arris's f20 arrangement.

The wheel SHA-256 is
`16a4db1a301aa2ec36d94ac92e944ac08a6a32631c7d9126c4d3bec05406aa56`.
The candidate table digest is
`1d80e7f578c87c447902005926a5493508a9a1747df1dccec8ab1233877d8a04`
and the six-row oracle digest is
`726f558cbe351ba77ec14eb57ad91f434bf28bf4de43054f079782f984ad5b33`.
