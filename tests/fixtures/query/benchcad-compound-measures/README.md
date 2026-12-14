# BenchCAD compound measurement regressions

The four archives are byte-for-byte copies of the frozen exports in
Arris Gym `e9659b886354243a2042271335a1b11eaf122727`. They were generated
by BenchCAD `77fd16a80a4e5fc39964ee23b6cc3225beefac8f` from the BenchCAD
authors' `code_gen` corpus at revision
`5919f578ab09ec283603a082fab07c7639ab56eb`. The inputs are distributed
under CC BY 4.0.
[BenchCAD source](https://huggingface.co/datasets/BenchCAD/BenchCAD/tree/5919f578ab09ec283603a082fab07c7639ab56eb/code_gen) ·
[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) ·
[Archive hashes](../../../../docs/evidence/benchcad-compound-measures/SHA256SUMS)

[The Rust fixture test](../../../../crates/arris/tests/benchcad_compound_measures.rs)
checks the compressed and decompressed hashes, reads the original solids
in STEP order and requires Full with zero unchecked rows. All pairs
must be apart. The test calls `fuse_many`, writes native body bytes and
reads into a fresh model. Both combined and readback must preserve the
volume, area, volume-weighted centroid, first moments, shifted inertia,
and exact material and shell counts. The linked Gym replay exercises
the exact padded-bounds query and the production admission path.
[ADR-0144](../../../../docs/adr/0144-measure-volume-and-moments-in-shell-local-frames.md)
[Baseline and replay](../../../../docs/evidence/benchcad-compound-measures/README.md)

Each `*.dump.txt.gz` holds the checked combined topology. The fixture
test compares its decompressed dump after the oracle assertions. Use
`gzip -dc hollow_tube_013566.dump.txt.gz` to inspect the two original
plates and their effective face uses, including the linear spline trims
that reach the cap planes within tolerance.

## Oracle and tolerances

[measures.json](measures.json) records the unmodified Open CASCADE
8.0.1.0.0 answers for each solid, including counts, and their independently
reduced totals. The volume and area are summed. The first moments are
`q = Σ(mᵢ cᵢ)`, the common centroid is `q / Σmᵢ`, and the inertia is
`Σ(Iᵢ + mᵢ(‖dᵢ‖² Id − dᵢ dᵢᵀ))` with `dᵢ = cᵢ − q / Σmᵢ`.
The inertia tensor is about the centroid at unit density.

For reader-to-reader comparisons use the existing oracle's
[own-geometry bound](../../../../tools/oracle/oracle/measure.py), with each
solid's stored OCCT vertex tolerance `t`, boundary area `A`, total edge
length `L` and bounding-box reach `R` about its centroid. The record's
tolerances range from `1e-7` mm to `2.804e-4` mm. The first-order bounds
are `A t` for volume and `L t` for area. At an evaluation point away
from the solid centroid, increase the reach by the distance to that
point. This gives bounds of `A t R` for first moments and `A t R²`
for inertia. Sum these contributions over solids and divide the
centroid-referred first-moment bound by the expected mass for a
centroid bound. Such comparisons allow for how each STEP reader represents
the same tolerant input. The comparison with Arris's own component sum
uses the Gym `1e-12` relative allowance for volume and area and the
`1e-12` coordinate floor for centroid. For first moments the test
propagates those volume and centroid allowances. For each inertia
entry it uses `1e-12` times the largest tensor entry in magnitude.

### Chamfered plates and controls

Each 135.26 mm plate extrudes a 31.21 × 13.525 mm rectangle with a
0.52 mm right triangle removed from each corner. The cross-sectional
area is `31.21 × 13.525 − 2 × 0.52²`, giving `57022.160107 mm³`
per plate. For perimeter remove two lengths of 0.52 mm per chamfer
and add a diagonal of length `0.52√2` mm. Surface area is two cross
sections plus perimeter times length. Coordinate reflection gives
zero products of inertia about each plate's centroid, located at
`(0, 0, ±19.2475) mm`. The inertia diagonal follows by integrating
the coordinate squares over the rectangular cross section less
the four corner triangles, and `x²` along the extrusion. The unit
box control at `(200.5, 200.5, 200.5) mm` has volume 1, area 6 and
centroidal moments 1/6. The test also checks the plate-plus-box
and two-plate totals. The independent volume checks use relative
`1e-12` for components, combination and native readback.

OCCT reports `57022.16012060164 mm³` on each original plate,
`1.36016e-5 mm³` above the closed form and about 239 times the
independent volume allowance. It also reports an X centroid of
`−1.21e-8 mm`, although the transverse end planes and side-support
planes define a reflection-symmetric prism. The combined area differs
by `1.207e-5 mm²` and the largest inertia entry difference is
`0.0802 mm⁵`. The displaced X coordinates do not change the cap
separation or the cross-sectional geometry that determines the volume.
Snapping the eight `−67.6300002` X values in a diagnostic copy gives
the same support dimensions and restores OCCT's agreement with the
closed forms to rounding. The native box alone also agrees to rounding.

This is why the strict volume check uses the closed form under
ADR-0015's evidence standard, with the original OCCT observation
retained. The discrepancy is within the two-reader geometric envelope
and below the generic corpus lint's `measure_differs` threshold.
This dedicated regression retains both checks at their respective
bounds and uses the derived properties for the analytic control.
ADR-0073's second-oracle record concerns cases with no closed form.
[ADR-0015](../../../../docs/adr/0015-a-fixture-may-declare-the-oracle-wrong.md) ·
[ADR-0073](../../../../docs/adr/0073-a-fixtures-measure-differs-may-rest-on-a-second-oracles-record.md)

## Reproduction

From the repository root, use the Python 3.12 environment synced from
`tools/oracle/uv.lock`. The script reads only the pinned fixture bytes.

```sh
fixture=tests/fixtures/query/benchcad-compound-measures
uv run --project tools/oracle --locked --offline --no-sync \
  python docs/evidence/benchcad-compound-measures/oracle.py "$fixture" \
  > target/benchcad-compound-oracle.json
cmp "$fixture/measures.json" target/benchcad-compound-oracle.json
ARRIS_PROPTEST_CASES=16 cargo nextest run --profile fast -p arris \
  --test benchcad_compound_measures
```

The five regressions reached their combined/readback comparisons on the
local baseline under the 512 MiB and 600 s per-input bounds. They now
run as ordinary query fixtures. The coordinate-snapped and posed controls
hold the same independent volume bound.

| Input | First measure failure |
|---|---|
| Flat link | Combined volume exceeds the component sum by 2.4364 × 10⁻⁷ mm³. |
| Knob | Combined volume exceeds the component sum by 7.8061 × 10⁻⁸ mm³. |
| Torus link | Combined centroid differs from the component centroid in Z by 1.4118 × 10⁻¹² mm. |
| Original plates | Each plate exceeds its closed-form volume by 1.4359 × 10⁻⁵ mm³. |
| Original plate and unit box | The plate exceeds its closed-form volume by 1.4359 × 10⁻⁵ mm³, and the combination differs from the component sum by 2.1840 × 10⁻⁴ mm³. |

Every baseline comparison against the differential OCCT envelope passed.

## Prism certificate controls

[The Rust measure tests](../../../../crates/arris-ops/tests/measure.rs)
construct these analytic cases directly so the exact binary dimensions
and affine trim endpoints reach the public query without STEP healing.
The body and each translation pass Full with zero unchecked rows.

- The square frusta have base width `w = 2⁻¹⁰ mm`, top width `2w`, and
  height `H` of `2³⁷ mm` or `2³⁸ mm`. A section at `z = Ht` has area
  `w²(1 + t)²`. Integration from `t = 0` to `1` gives `V = 7w²H/3`,
  `c_z = 17H/28`, and the central inertia checked by the test. The larger
  frustum previously crossed the unit-angle cutoff and lost all side
  flux, yielding `655360 mm³` in place of `611669⅓ mm³` and `c_z/H = 0.65`
  in place of `17/28`.
- A 4 mm box uses degree-one equal-weight spline pcurves around its top
  cap, with exact endpoints in the control and a `d = 2⁻²⁰ mm` outward
  offset in the witness. The added trim area is `ΔA = (4 + 2d)² − 16`.
  The original planar supports and the other trims give the box volume
  of `64 mm³`. The radial field adds `2ΔA/3` from the cap about the vertex
  box centre, whose distance from the cap is 2 mm. The exact-endpoint
  control returns `64 mm³`. For the expanded trim the radial expression
  gives `64.00001017252846 mm³` at axial translations `0`, `2²⁷ mm` and
  `2²⁹ mm`. The previous projected trim allowance accepted the displaced
  trim at `2²⁹ mm` and returned `64.00003051758543 mm³`.
- The oblique control uses a dyadic matrix with orthogonal columns of
  length `30/32`. The cube has width `w = 15/4 mm` and axial direction
  `(22, 20, 4)/30`. Its cap expands by `d = w 2⁻²²` per edge. Direct
  integration gives `w³ + w ΔA/6` with `ΔA = (w + 2d)² − w²`, or
  `52.7343833819052 mm³`. Shifting by `(22, 20, 4) × 2²⁵ mm` preserves
  the dyadic vertices and plane origins. Scaling the projection roundoff
  by absolute world operands gives `52.734400148932735 mm³` after the
  shift. The shifted radial quadrature gives `52.73438338313085 mm³`,
  about `1.2e-9 mm³` from the exact expression due to world-coordinate
  sample rounding. The shifted assertion allows `1e-8 mm³`.

```sh
ARRIS_PROPTEST_CASES=16 cargo nextest run --profile fast -p arris-ops --test measure \
  -E 'test(tall_square_frustum) | test(axial_translation)'
```

### Edge-on-edge fuse

The [tolerance band fixture](../../../../crates/arris-ops/tests/tolerance_band.rs)
fuses two 10 mm cubes at offsets `δ = ±0.5 × 10⁻⁷ mm` along the
diagonal normal to their shared edge. Both results have two shells and
pass Full with zero unchecked rows. The intersection is empty at negative
offset and has a square section of width `δ / √2` at positive offset. The
exact fused volume is `2000 mm³` and `2000 mm³ − 1.25 × 10⁻¹⁴ mm³`,
respectively, using the original operand geometry. The fixture's swept
volume bound is `2.5 × 10⁻¹⁴ mm³` with its existing numerical allowance
of approximately `10⁻⁶ mm³`.

The planar supports and both original cap trims of the moving box retain
the box's dimensions. Sewing the shared edge changes each incident side
trim area by `±3.5355339 × 10⁻⁷ mm²`. The shell's net oriented area is
nonzero, so fixed-trim radial flux changes by
`±1.178511 × 10⁻⁶ mm³` about that shell's vertex-box centre. The
body-wide vertex-box centre near the shared edge suppresses that term
by its position. Open CASCADE independently fuses the two boxes to within
`5 × 10⁻¹³ mm³` of the closed form, and reads both exported Arris
solids as valid. Measuring the exported moving-box solid in isolation
with Open CASCADE reproduces the radial bias. The original cap rims match
through opposite edges of each side face. Axial flux yields
`2000.0000000000002 mm³` at both offsets.

The focused test also uses inclusion-exclusion and the parallel-axis
theorem to check the centroid and inertia at both offsets.

```sh
cargo nextest run -p arris-ops --test tolerance_band \
  -E 'test(=the_band_at_the_fixtures_numbers) | test(=an_edge_on_edge_fuse_keeps_the_box_measures_at_half_a_tolerance)'
```
