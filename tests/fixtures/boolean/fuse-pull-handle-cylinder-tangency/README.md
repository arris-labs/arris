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
