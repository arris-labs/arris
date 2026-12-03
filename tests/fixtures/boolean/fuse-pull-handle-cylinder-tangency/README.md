# Pull-handle cylinder tangency

## Reduction

At `46d60c4fa9ec765f9e3932bd4c562c6c36e5e300` both operands pass
Full with zero violations and zero unchecked rows. The explicitly run
`regression_fuse_pull_handle_cylinder_tangency` test reaches public
`fuse` and fails at `result` with `OpError::Unsupported` for `+f3`
(plane surface) against `+e2` (circle curve).

The upright wall `f1` and near cap `f3` produce the touch ruling
`(-1, 0, z)` over `z ∈ [-1, 0]` (contact `t0`). The upper end
is the touch of upright rim `e2` with `f3`, hit `h2` at
`(-1, 0, 0)`. It stays a touch without a section vertex. The lower end
is both a touch on the near cap's rim `e3` and the crossing `h5` that
paves `e3` at `v3`. Both cylinder–cylinder section blocks `s0` and
`s1` meet at `v3`. The plane–plane crossing of `f2` and `f3`
has no trimmed block, and the pave contains zero images and common blocks.

Face arrangement leaves one disk on `f3`. Its loop has the two pieces
of `e3`. Its interior sample is the center
`(-1, -6.12e-17, 0)`, within the upright rim's band at the upper end of
the contact. Selection classifies it as `On(e2)`. The first unsupported
incidence is here: `tangent_partner` accepts an edge witness when the
tangent face uses the edge twice as a seam, whereas the upright wall
uses the circular rim `e2` once. The existing vertex case does not
apply to a hit in the rim's interior. The cap loop has no crossing
section to drive `transversal_side`, so selection issues the plane–circle
refusal. The adjoining upright wall piece already resolves an `On(f3)`
sample and lies inside the crossbar.
[Piece selection](../../../../crates/arris-ops/src/boolean/result.rs)

| Near cap | Pave and selection at the cap |
| --- | --- |
| `x = -1.1` | No cap contact. The center lies outside the upright's bounds and the cap survives whole. The near ellipse is one continuous section block. |
| `x = -1` | The bounded contact ends on the upright rim; the ellipse has a crossing pave at its lower end. The whole cap's center lies on the upper rim and selection refuses. |
| `x = -0.9` | Two crossing rulings at `y = ±0.4358898943540673` meet the cap's crossing chord on the upright top. Their section blocks split the disk and the middle piece classifies inside. |

The [offset fixture](../fuse-pull-handle-cylinder-tangency-offsets/fixture.json)
keeps both controls and their individual oracle rows. The offsets audit
provenance, survive native read-back with zero Full violations and zero
unchecked rows, and match the Open CASCADE counts and measures within
the recipe's limits.

## First failing BenchCAD prefix

`pull_handle_005424_s20260505` has source SHA-256
`8933c5d49812135f72e316748f5e893d9815e5b3c7d39ad8e5ecd6646d19c227`
in the pinned BenchCAD revision
`5919f578ab09ec283603a082fab07c7639ab56eb`. The C16 wheel from
Arris `bc07c586c9e7eb233745b7872eabcc7859025bab`, SHA-256
`86d36ca44d0e322445ed54ce23191027e20dba04c6d5c944d3af0d52dc38a28b`,
runs the prefix in Gym `fe5a8446823e3e9d144b012dd5b1fc7a4d59708e`.
The first union of the two radius-five uprights at `x = ±40` makes
one body with two shells. The second union takes that body and the
radius-five crossbar along `x` from `-45` to `45` at `z = 31.6`.
Both operands pass Full with zero violations and unchecked rows in the
Gym build and the Rust trace after native read-back.

The first failing cap `f6` and left upright wall `f2` meet in `t0`,
from `(-45, 0, 26.6)` to `(-45, 0, 31.6)` to rounding. The
upper touch `h1` lies inside the upright rim `e1` and is unpaved.
The existing crossbar seam vertex at the lower end becomes section
vertex `v2`. Section blocks `s0` and `s1` meet there. The cap
arrangement has one disk bounded by `e6`, with the lower touch at
the written seam. Its sample at `(-45, 3.06e-16, 31.6)` is
`On(e1)`. The same selection path refuses this ordinary circular
rim, as `no closed form for +f6 (plane surface) against +e1 (circle
curve)`. On the right the upright seam lies on its tangent ruling and
the upper touch is an existing vertex. This is a different written
incidence from the left-hand failure.

## Oracle

[Exact row](expected.json) and
[offset rows](../fuse-pull-handle-cylinder-tangency-offsets/expected.json)
come from `tools/oracle/expected.py` with
Open CASCADE 8.0.1. All three are valid solids by `BRepCheck_Analyzer`.
In the exact case the crossbar wall's outer wire and hole meet at the
lower touch. Counting those wires separately gives characteristic one.
Open CASCADE also leaves the contact ruling as an internal wire on the
near cap, which is outside the oracle's boundary counts. The fixture's
`occt_odd_euler` field retains the raw count and allows the exact row
to be recorded. Its STEP uses two vertices at `(-1, 0, -1)` and
reads with eight vertices where the oracle shape in memory has seven.
The corpus checks the import at Full and compares its measures.

At exact contact the overlap integrates to `8/3`. The union volume is
`V = 7π − 8/3`, area `17π − 8`, centroid
`(4π/V, 0, −33π/(8V))`, and bounds `(-1, -1, -3)` to `(3, 1, 1)`.
The exact oracle row differs from these measures by `1.59e-10` relative
volume, `2.26e-10` relative area and `1.12e-10` absolute centroid.
The control rows keep the far cap fixed, and the probe in the exact
near-cap plane gives `in`, `on` and `out` in the clearance, exact
and penetration recipes, respectively.

## Result incidence

[ADR-0124](../../../../docs/adr/0124-a-tangent-ruling-can-end-on-an-ordinary-rim.md)
lets the whole near cap's ordinary rim witness select the exterior
side. The result has seven vertices, ten edges, five faces and five
loops in one shell, with Euler residual zero. The crossbar wall's loop
visits the lower contact vertex twice. Its two cap-rim coedges and two
elliptic section coedges are the four incidences at that vertex. There
is no ruling edge. The cap rim pieces inherit the source rim and the
ellipses inherit the two crossing walls. The upright top cap leaves the
result. The public test audits provenance and checks the closed forms,
exact bounds and probe classes after native read-back. Late budget and
caller-poll stops leave the input bytes intact. The retry gives the same
ids, provenance and bytes as an uninterrupted fuse.

The chart tests put the upright's seam on and away from the contact
and apply a common rotation and translation, with both operand orders.
Changing the cap by either sign of half the entity tolerance leaves a
bounded touch report but fails the exact support certificate. The fuse
returns the plane–circle refusal and leaves the input model intact.
Offsets of four entity tolerances produce the correct gap and overlap
unions, with the overlap leaving a straight crossing chord on the cap.

Two earlier arrangement failures remain pinned independently of this
selection rule. A [15° turn about y](../../regression/fuse-pull-handle-cylinder-tangency-turned/fixture.json)
loses the lower contact's crossing pave with the primitive charts.
A [penetration of two entity tolerances](../../regression/fuse-pull-handle-cylinder-tangency-narrow/fixture.json)
leaves the upright top cap with a piece below its chart clearance.

## Pinned 176-row replay

Use the locked Gym checkout and environment from the
[42-row replay recipe](../../blend/benchcad-sprocket-point-contact/README.md#pinned-42-row-replay).
The runner, BenchCAD revision and two pinned archives are the C16 pins.
Set `gym` to the absolute path of that checkout. Build the candidate
from its own source with a fresh Cargo target:

```sh
checkout=$(git rev-parse --show-toplevel)
fixture="$checkout/tests/fixtures/boolean/fuse-pull-handle-cylinder-tangency"
candidate=e4476ba8e1d95d54702e60fbdfd6b2ea40beca9d
pin=1d577e97620336a122099bce4d01f66d7b4abe82
replay=$(mktemp -d)
test "$(git -C "$gym" rev-parse HEAD)" = fe5a8446823e3e9d144b012dd5b1fc7a4d59708e
git -C "$checkout" archive "$candidate" | tar -x -C "$replay" --one-top-level=source
git -C "$gym" show "${pin}:tests/fixtures/c2/benchcad/oracle.jsonl.gz" > "$replay/oracle.jsonl.gz"
git -C "$gym" show "${pin}:tests/fixtures/c2/benchcad/fidelity.json.gz" > "$replay/fidelity.json.gz"
(
  cd "$replay/source/crates/arris-py"
  CARGO_TARGET_DIR="$replay/cargo" maturin build --release --locked \
    -o "$replay/wheel" -i "$gym/.venv/bin/python"
)
cd "$gym"
uv pip install --python .venv/bin/python --reinstall --no-deps "$replay"/wheel/*.whl
.venv/bin/python -E -s "$fixture/check_replay.py" --prepare "$replay"
.venv/bin/python -E -s tools/cq_corpus.py --corpus benchcad \
  --slice "$replay/slice.txt" --replay-oracle-rows "$replay/oracle.jsonl.gz" \
  --out-dir "$replay/out" --work-dir "$replay/chunks" --workers 4 --timeout 30
PYTHONPATH=tools .venv/bin/python -s "$fixture/check_replay.py" "$replay"
PYTHONPATH=tools .venv/bin/python -s "$fixture/analytic_handle.py" "$replay"
```

The check compares all 176 source hashes across the locked corpus,
pinned oracle, archive fidelity, candidate fidelity and fresh sandbox
runs. It saves fresh bodies in `native/` and their Full reports,
measures and hashes in `pull-handle-native.json`. It requires raw
`ok / agree` and frozen oracle agreement for 149 rows, and raw
`ok / unclassified` and source integral agreement for the 27
[approved stems and source hashes](analytic-references.json). Both
comparisons apply Gym's pinned limits. The replay retains the raw
Gym rows and the archived oracle. The analytic command records the
diagnostic comparison against the source integrals for all 176 rows.

| Replay identity | SHA-256 |
| --- | --- |
| Candidate wheel (`0.14.0.dev0`, Maturin 1.16.0) | `cc156b4e319b4800615b03fd9d9eb85f0a0028c137f1360d888d0d920a7d7a11` |
| Slice | `3ef6d24b5c189988fbb0e2a9b6e58c01b80ff03137c43a7c22727e776ef4cf0a` |
| Replayed oracle table digest | `00b3eca7294255dcd29f4703b24b7a415d088abe94424c6d4efab3b559f62696` |
| C16 fidelity table digest | `ac03ac6f942a71c4060f96f0a496b1a65f82ee652ab6b7a6376b0b8fe4e7f86d` |
| Candidate fidelity table digest | `010b622fa8a524f68729feebe9665a6be83e982677a2a8e24abbe215a206efc2` |
| Native reports | `7fcbe54aacd909574b40429a1a90d3de8c0fac372f785bf1ec4044f381f211c8` |
| Analytic reports | `0a1bc4333a9af176e78b51224b52e9c32fec738c51fd3f5b570dc6bbcfd4a56f` |

| Construction | Raw `ok / agree` | Raw `ok / unclassified` | Native Full passes |
| --- | ---: | ---: | ---: |
| Three cylinders | 38 | 18 | 56 |
| Three cylinders and two drilled feet | 48 | 9 | 57 |
| Three cylinders, drilled feet and a coaxial grip | 63 | 0 | 63 |
| Total | 149 | 27 | 176 |

All 176 builds finish within the 30 s worker deadline and pass
Full with zero violations and zero unchecked rows on native read-back.
The named Step 1 prefix, `pull_handle_005424_s20260505`, is the entire
three-cylinder program for that row. It builds one solid with ten
vertices, fifteen edges, seven faces and seven loops in one genus-zero
shell. Its native SHA-256 is
`21d0b77a823c1acbe219051911daf014af8438acac19741c5e592b3000b50faf`.

### Independent measures

The pinned oracle misses the volume or area limit on 27 rows. All 176
native bodies agree with the source integrals at the pinned limits,
and the same 27 frozen rows miss the limits against those integrals.
The maximum native deltas are `1.211e-12` relative volume,
`2.097e-12` relative area, `2.464e-13` normalized centroid and
`2.000001e-7` absolute bounds. The diagnostic script parses the source
dimensions and writes each reference and both comparisons to
`pull-handle-analytic.json`.

Each overlap at local transverse coordinate `y` is a rectangle of width
`2√(r² − y²)` and height `√(r² − y²)`. This removes volume `8r³/3`,
the upright's top disk and `4r²` of wall from each cylinder at each join.
For each foot the script adds the part of its rectangular prism outside
the upright, removes its cylindrical bore, and accounts for the shared
top and bottom faces. A central grip adds its annular volume and shoulder
areas outside the crossbar. The script computes first moments in the
workplane, then maps the centroid and extrema into world coordinates.

| Named prefix | Volume | Area | Centroid height |
| --- | ---: | ---: | ---: |
| Native | 11365.633196588782 | 4727.079210648731 | 24.82922919324972 |
| Source integrals | 11365.633196582241 | 4727.079210658542 | 24.829229193232614 |
| Pinned oracle | 11365.633209768816 | 4727.079216460981 | 24.829229200189157 |

The live locked Open CASCADE run reproduces the pinned named prefix.
Adaptive volume and surface integration at `1e-13` on its live result
also gives `11365.633209768785` and `4727.079216460979`. For the nine
unclassified drilled-foot rows, live comparisons of their four earlier
prefixes already miss at the three-cylinder union. At that prefix the
oracle's relative volume deltas against the source integrals span
`1.010e-9` to `1.881e-9`, and the area deltas span `1.059e-9` to
`1.987e-9`. All later features build.

## C16 continuity replay

The continuity replay uses the same wheel as the 176-row replay. Its
source is Arris `e4476ba8e1d95d54702e60fbdfd6b2ea40beca9d` and its
SHA-256 is `cc156b4e319b4800615b03fd9d9eb85f0a0028c137f1360d888d0d920a7d7a11`.
Both corpus runners import `0.14.0.dev0` from fresh locked environments
at the [C16 runner and corpus pins](../../../../docs/ROADMAP.md#c16--tangent-contact-face-arrangements).

### BenchCAD

The [42-row replay](../../blend/benchcad-sprocket-point-contact/README.md#pinned-42-row-replay)
matches every C16 source hash, fidelity row and native body hash. All 42
bodies pass Full after native read-back with zero violations and zero
unchecked rows. The nine unclassified rows meet their approved independent
comparisons.

| Programs | Raw `ok / agree` | Raw `ok / unclassified` | Native Full passes |
| --- | ---: | ---: | ---: |
| Buckets | 6 | 0 | 6 |
| Bearing retainer caps | 24 | 0 | 24 |
| I-beam 008928 | 1 | 0 | 1 |
| I-beam 010860 | 0 | 1 | 1 |
| Shaft collars | 0 | 7 | 7 |
| Cable-routing panel | 1 | 0 | 1 |
| Dovetail slide | 1 | 0 | 1 |
| Double-simplex sprocket | 0 | 1 | 1 |
| Total | 33 | 9 | 42 |

| Replay identity | SHA-256 |
| --- | --- |
| Slice | `05ef942843acdc1a147d6266d0ebaad05089fc4cd94f53da007268bed9745c5c` |
| Fidelity table digest | `5f4c424f92df156adc52c22bf760dd5bd345fdd7bd9653e5f112779bb3dcfcc7` |
| Oracle table digest | `7b9ffcd9f558301422ffa0feb98c8b54b52e8dbdda4bb767baa240bea7ce646e` |
| Native report | `8da5ffd931e3f3b8f3864524bcae86f5d8d5f713004bd925f3f0c5053d1e52e7` |

### CAD-Recode

The [CAD-Recode replay](../../../../.agents/skills/close-cycle/SKILL.md#cad-recode-on-the-c13-candidate)
matches all 968 C16 fidelity rows by stem and source hash. The same 938
programs build, with 916 raw agreements and 22 unclassified outcomes.
The same 30 programs return `OpDegenerateError`. All 968 oracle rows
build. The profile-vertex reduction also matches its pinned oracle in all
five sandbox runs.

| Replay identity | SHA-256 |
| --- | --- |
| Fidelity table digest | `fea2012c39605bf56cd0256eb49de82a175b637975d087449f71cc77b89536ee` |
| Fidelity archive | `a599ed4e17753847325970fa24eb0ff6f005b4c8bc385597dd1f0c1be6c8ede0` |
| Oracle table digest | `8d28ce1199f0b98f0878bdd63789fcfed2ee2e2648178b9a7289b17f2c1f195f` |
| Oracle archive | `023832778e951a7901c1ba1c75d6f11ad0bf83b94266156bec4cbca6b3989bd3` |

### Kernel corpus

Arris `bc4848c366f11436ce73cd854cf8c9c4d84c3d3f` passes the
[C16 tangent replay](../../regression/tangent-boss-arrangements.md#c16-candidate-replay).
All eleven tangent-boss chunks and both tangent-bore chunks pass with their
original Nightly seeds and `ARRIS_PROPTEST_CASES=5000`. All 31 focused
C16 corpus tests and the four pull-handle corpus tests pass with
`ARRIS_ORACLE_CACHE=off`. The two multi-tool tangent-contact tests and the
exhaustive operation cancellation test also pass.
