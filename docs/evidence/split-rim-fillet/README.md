# December 12–14 split rim fillets

The five Nightly minima at `af8a24ec` reproduce on `1edf2191` with
the printed units, split charts and first oriented coedges intact.
The [direct calls](../../../crates/arris-ops/tests/split_prop/dec12_14.rs)
share the property's operation order up to the fillet, including the
preceding positive side for negative draws. The probe checked the
reconstructed Case against each full pretty-printed JUnit minimum.
Both halves pass Full live and after native read-back on every draw.
All eight returned bodies audit. At 0.05 all four builds fail Full
both live and on native import. All four 0.025 controls pass both.
The [capture](arris.json) includes the native rejection ids.

## Retained contact and stripe

| December draw | First rim → stripe source | Original → modified plane | Contact × bore trim | Bore × generated stripe | First retained excursion at 0.05 | Radius at tangency |
| --- | --- | --- | --- | --- | --- | --- |
| 13 2/35 | −e104 → e104 | f61 → f123 | e226 × e108 | f57 × f124 | (4.006803834, 4.257666808) | 0.048706370 |
| 12 1/17 | −e98 → e98 | f49 → f84 | e155 × e73 | f54 × f86 | (−15.632998769, −15.098139062) | 0.036179826 |
| 13 0/91 | +e99 → e100 | f52 → f88 | e158 × e75 | f40 × f91 | (−2.427822226, −2.207655254) | 0.046447587 |
| 13 1/110 | +e97 → e97 | f49 → f118 | e214 × e63 | f35 × f122 | (−0.327898856, −0.288508687) | 0.042552014 |

On the drilled box the contact leaves the split cap. On the other
three bodies it leaves a flat stock face. Each bore survives unchanged,
from tool 1 on 2/35 and 1/110 and tool 2 on 1/17 and 0/91.
Only 0/91 starts on a walked edge. Its f90 comes from e99 and the
fault is on the next, straight edge e100. All four offending stripes
are convex plane/plane fillets.

The [witnesses](witnesses.txt) show both ends on the single support
loop and zero exterior samples among the standard 23. In
`stripe::contacts`, `on_side_of_face` supplies no end-loop meter, so
`crosses_a_loop` skips that loop entirely. The line contact crosses
the retained ellipse twice, transversely, away from all vertices.
Solving on the stored pcurves gives spatial gaps below 4e-15 against
1e-7 edge tolerances. The midpoint between roots is outside the original
face. Trimming this interval away would require two new transitions.
Cap transfer requires a concave stripe. ADR-0071 supports rolling
on a line or circle and these four obstructing edges are ellipses.

| Draw | Contact minimum 0.025 / 0.05 | Stripe section minimum 0.025 / 0.05 |
| --- | --- | --- |
| 13 2/35 | +0.020825237 / −0.001136410 | +0.021297040 / −0.000192804 |
| 12 1/17 | +0.025659755 / −0.031719838 | +0.026117047 / −0.030805254 |
| 13 0/91 | +0.019690419 / −0.003261370 | +0.020181799 / −0.002278610 |
| 13 1/110 | +0.002022886 / −0.000858387 | +0.002293333 / −0.000317493 |

Minima are radial distances to the bore axis less its radius. Project
the line origin and direction perpendicular to the bore axis and minimize
the resulting squared length in the line parameter. The minimizing
parameter lies inside each retained contact. The distance between
the two infinite lines is the absolute projection of their separation
onto their common unit normal. The contact translates linearly with
radius on the plane and stays on the same side of the axis, so linear
interpolation of the signed gaps gives the tabulated tangencies.
These are geometric limits before tolerance.

For S5 take a stripe ruling 0.02 radians back from each contact.
At 0.05 the radial gap changes sign twice. Both roots project inside
both stored domains, with UV gaps of at least 0.000003 after chord
deviation and no boundary entity at the point. The two faces share
neither edges nor vertices. The [measurement code](witnesses.rs)
uses the 3D cylinder equation to locate candidates independently of
the loop polygons. At 0.025 even the infinite ruling clears the bore.

Dec 14 1/52 starts on +e44. Both sizes return
`BlendTooLarge(+e45,+f32)` without changing the model bytes.
On e45 the stock ellipse parameter runs from 4.928301 to 7.907028.
At 4.94 take the stock radial direction of the ellipse point,
set the centre radius to stock radius minus fillet radius and solve
for height on the inward offset plane. Move back along the outward
plane normal by the fillet radius to get the cap contact. Its bore
clearance is −0.010019 at 0.025 and −0.048933 at 0.05, beyond
tolerance in both cases. This walked refusal is already covered.

## Oracles

Each blend fixture directory contains the independent recipe, raw counts,
classifications, centroid and measures in `expected.json`, with exact
validity, changes and local residuals in `occt.json`. Default means
0.025 and nominal means 0.05. Open CASCADE 8.0.1 passes exact checks
on all operands and all eight builds corresponding to Arris bodies.
It adds three faces relative to each control at nominal radius.
Both Dec 14 builds fail its exact check. The initial measure pass
stopped at odd Euler counts for 1/17 and 0/91. The first bore reaches
the rounded stock's tangent seam. The recipes preserve those raw
counts with no inferred genus.

| Draw | Control Arris ΔV / ΔA | Control Open CASCADE ΔV / ΔA |
| --- | --- | --- |
| 13 2/35 | −0.001715457 / −0.137636872 | −0.001715380 / −0.137636873 |
| 12 1/17 | −0.012800926 / −1.026081267 | −0.012800930 / −1.026081267 |
| 13 0/91 | −0.001397192 / −0.112033279 | −0.001397186 / −0.112033037 |
| 13 1/110 | −0.000002169 / −0.000177679 | −0.000002167 / −0.000177679 |

All control probes agree and centroid component differences stay below
1.1e-8. For the exact drilled-box control, counts differ by one face, three
edges and two vertices.
The other control counts match. Absolute whole-body comparisons exceed
1e-9 relative for box volume, 0/91 area and both 1/110 measures.
Each in-memory change agrees within 1e-7 in fixture units except
the walked 0/91 area, where the difference is 2.42e-7.

For 0/91 NX 2506 build 9120 found one edge and followed two at scale
100. Its [native record](../../../tests/fixtures/blend/split-side-dec13-0-91/second_oracle.json)
gives ΔV / ΔA of −0.001397200 / −0.112033278 at 0.025 and
−0.005617369 / −0.225738729 at 0.05. The control agrees with Arris
within 8e-9 on both changes. On 256 samples per stripe, native
control residuals on the walked plane and wall are 8.53e-16 and
1.14e-15 against Open CASCADE's 2.71e-7 and 5.50e-7.
At 0.05 NX builds 13 faces and its sampled walked residuals stay below
9e-16, against Open CASCADE's 1.57e-6 and 3.39e-6. Neither result
justifies retaining the crossing in Arris.

## Containment

[ADR-0149](../../adr/0149-check-planar-fillet-contacts-at-elliptical-trims.md)
resolves the four planar contacts before rebuilding. At each tabulated
tangency minus 0.0001 the result passes Full live and after native
read-back. At tangency plus 0.0001 each returns the same pair as at 0.05.

The corpus recipes omit earlier operations and so allocate different
ids. Their control counts match the Open CASCADE recipe counts except
for one extra oracle loop at the tangent seam on 1/17 and 0/91.
The test compares probe classifications, centroid and in-memory changes
at 1e-7 or tighter. For 0/91 it takes both changes from native NX and
sets the area comparison at 3e-10 of the whole (8.2e-8), within the
fixture's 1e-7 absolute budget. The Dec 14 dump
records the selected side before the refused fillet.

## Pose and cancellation replay

The exact calls keep their verdicts after two seeded rigid transforms
of each operand. The transform record identifies the corresponding
oriented rim and both refusal entities. Each successful fillet audits
against its operand and passes Full live and after native read-back
with zero unchecked rows. Both original split halves pass the same
checks at each draw.

| Draw | Radius 0.025 | Radius 0.05 |
| --- | --- | --- |
| 12 1/17 | Builds | `BlendTooLarge(+e98,+e73)` |
| 13 2/35 | Builds | `BlendTooLarge(+e104,+e108)` |
| 13 0/91 | Builds | `BlendTooLarge(+e100,+e75)` |
| 13 1/110 | Builds | `BlendTooLarge(+e97,+e63)` |
| 14 1/52 | `BlendTooLarge(+e45,+f32)` | `BlendTooLarge(+e45,+f32)` |

The [cancellation test](../../../crates/arris-ops/tests/cancel.rs)
uses the corresponding corpus operands at both radii. It interrupts
the public fillet midway and at the last available poll, measuring the
poll count separately for each fixture variant. The corresponding work
budgets exhaust at those same steps. Both interruption modes and all
refusals leave the native model bytes unchanged. The retry
matches the baseline result body, provenance and model bytes on success
and the typed error and both entities on refusal.

All five seeded Nightly chunks, 40 direct tests and 23 selected corpus
tests pass. Regenerating the Open CASCADE and retained NX reports
reproduces the committed records byte for byte.

Run the direct verdicts and cancellation test from the checkout root.

```sh
cargo nextest run -p arris-ops --test split_prop --test cancel -E 'test(/split_side_dec12_14/)'
```

## Replay

Run from the root of the `260434eb` checkout in Bash. Expect exactly
four L5/S5 failures and six passes in the capture test. Use a fresh
temporary test path for the pre-fix witness reader.

```sh
export ARRIS_SPLIT_RIM_CAPTURE=$(mktemp -d)
evidence=docs/evidence/split-rim-fillet
ARRIS_SPLIT_NATIVE_REPLAY=1 cargo test -p arris-ops --test split_prop -- \
  split_side_dec12_14 --include-ignored --test-threads=1
python3 "$evidence/capture.py" | diff -u "$evidence/arris.json" -
cp "$evidence/witnesses.rs" crates/arris-ops/tests/witness_tmp.rs
cargo test -p arris-ops --test witness_tmp -- --nocapture |
  sed -n '/^13_2_35_control$/,/^test witnesses/{/^test witnesses/!p;}' |
  diff -u "$evidence/witnesses.txt" -
rm crates/arris-ops/tests/witness_tmp.rs
```

On current main, run `bash docs/evidence/split-rim-fillet/oracles.sh`
to regenerate the promoted fixture reports and import the retained native
NX results. To regenerate the native results, use the nx-distill checkout
at `62c6209` with its configured NX host and the two captured jobs in a
fresh directory.

```sh
jobs=$(mktemp -d)
cp -R tests/fixtures/blend/split-side-dec13-0-91/nx/* "$jobs/"
NX_HOST="$NX_HOST" "$NX_CHECKOUT/tools/nx_run.sh" "$jobs"/*
```

## Retirement verification

The affected job is `junit-boolean-quadric+split` at
`af8a24ec0ad475fdce94872a9ffc5d90c9468fbb` for all three Nightlies.

| December run | `junit.xml` SHA-256 | Chunks |
| --- | --- | --- |
| [12](https://github.com/arris-labs/arris/actions/runs/49000255494) | `53d67f5384d4072f23fc0713b743ab23c54b602ff53f12539a7c48bbc6239aa0` | 1/17 |
| [13](https://github.com/arris-labs/arris/actions/runs/49130939347) | `0de9e4910baac5651c332216ba6cc6d6b2af8d443e2f53491e5a2b6b9c2fdc11` | 2/35, 0/91, 1/110 |
| [14](https://github.com/arris-labs/arris/actions/runs/49347062677) | `e0e47049c03cc97c7fd6219409f1f83750c17b36d54d5b00fb53652b171283e4` | 1/52 |

For each recorded `shard/chunk`, copy its `ARRIS_PROPTEST_SEED` from
`junit.xml`, set `ARRIS_PROPTEST_CASES=5000`,
`ARRIS_PROPTEST_CHUNK=<chunk>` and `ARRIS_SPLIT_NATIVE_REPLAY=1`, and run
`cargo nextest run -p arris-ops --test split_prop -E 'test(=a_side_is_an_operand_of_every_operation::shard_<shard>)'`.
The direct verdicts above give an independent check for each replay.

On the reviewed `d3cde485` tree on 2026-12-17, all three archived JUnit
hashes match, all five chunks pass, and the 40 direct tests and 23
cache-off corpus tests pass. The parallel operations run passes all
1,158 tests (`f61e9214-55b5-4649-a7dc-63448039047a`). Regenerating
Open CASCADE and retained NX records leaves the five fixture directories
byte-identical to their committed versions.
The tight-bounds corpus uses the shared refusal expectations for the
six variants that have no filleted body and checks the four controls.

The full gate passes on the same tree in 41 minutes. Workspace nextest
passes 3,539 tests with 148 skips (`a836b2a7-849a-45ed-b5c8-6ffb9c441c31`).
The layer check, formatting, Clippy, doctests and rustdoc also pass.
