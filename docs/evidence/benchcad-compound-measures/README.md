# BenchCAD compound measurement baseline

Arris local main `24dc09071623e80948a97bb230a9db8974dd7dc5` (verified
as `24dc0907` with git). The supplied longer spelling ending in
`a9ffc5d90c9468dd` does not resolve. Gym pin
`e9659b886354243a2042271335a1b11eaf122727`. The recovered transcript
records a sibling checkout; at planning time that checkout had advanced,
but its probe entry point `sandbox/_step.py` matches the pin byte for byte.
The four archive hashes also match the pinned git blobs.

From the Arris checkout at the baseline, run
`ARRIS_GYM_CHECKOUT=/path/to/pinned/arris-gym bash docs/evidence/benchcad-compound-measures/replay.sh`.
Use a Gym venv synced from its lock. This builds the release Python
extension and runs one process per original archive, with a 600 s
outer timeout and a 512 MiB RLIMIT_AS applied after imports.
The diagnostic wraps Gym's measure check and explicitly inspects native
readback even when Gym would stop at live preservation. See
[transcript](baseline.txt) and [input hashes](SHA256SUMS). The runner is
a diagnostic; final admission uses Gym's isolated workers.

| Frozen stem (suffix `_s20260505`) | Combined − component sum (mm³) | Worst centroid error / allowance |
|---|---:|---:|
| flat_link_009653 | +2.436427166685462e-7 | 131.43 |
| knob_008648 | +7.806130497556296e-8 | 623.20 |
| torus_link_017596 | +8.17817635834217e-9 | 1.41 |
| hollow_tube_013566 | −7.876077143009752e-5 | 0.000383 |

All pairs reached `apart` before combination. All components, combined
bodies and native readbacks passed Full with zero unchecked rows. Native
readback measures matched live values exactly. Area, padded bounds and
material/shell counts passed. The first, second and fourth inputs failed
Gym's volume comparison; the third failed centroid.

Hollow tube closed form from two chamfered plates is
`2 * 135.26 * (31.21 * 13.525 - 2 * 0.52²) = 114044.320214 mm³`.
The component sum is `114044.32024271811` mm³ and the combined and
readback volumes are `114044.32016395734` mm³. Gym's independent
closed-form assertion allows about `1.14e-7 mm³`. Its fixture README
records that a diagnostic copy with eight X values snapped from
`−67.6300002` to `−67.63` recovers both comparisons. The original
bytes remain the acceptance input. The coordinate edit can affect more
than the integration reference; causation remains open.

## Fixed face uses and trim diagnosis

Run the instrumented Rust probe from the pinned Arris source checkout.
The script and its sibling files can be in a separate evidence checkout.
It uses Bash, Python 3 for Cargo's artifact manifest, the baseline
release Rust library, and `timeout` and `prlimit` on Linux.

```sh
ARRIS_GYM_CHECKOUT=/path/to/pinned/arris-gym \
  ARRIS_PROBE_OUT=/path/to/probe-capture \
  bash /path/to/evidence-checkout/docs/evidence/benchcad-compound-measures/diagnose.sh
```

All six variants exited zero under 600 s and 512 MiB each. The
[transcript](diagnostic.txt) retains each face-use contribution and
shell's totals. The separate components and the fused body have identical
oriented face-use multisets in every run. Body reports were Full with
zero unchecked rows. The probe integrates the same faces at their
component reference, at the union's vertex-box centre and with the
component reference offset by `(37, −23, 61) mm`. It also subdivides each
loop's quadrature grid at the sampled chart quartiles, retaining the
existing surface splits, and integrates with the same Gauss rule and
stored pcurves at the component reference. It samples boundary mismatches
at 33 equal-parameter locations per coedge including both ends.

For reference `r`, write `A = ∫n dA` for the net oriented area,
`D_i = ∫(p_i − r_i)n_i dA` and `Q_i = ∫(p_i − r_i)² n_i dA / 2` for
a diagonal flux and a local first moment. Each fixed-face shift by `d`
gives `ΔV = −d · A / 3` and `ΔQ_i = −d_i D_i + d_i² A_i / 2`.
A measured change of the world first moment uses `Q + rV` at each
reference. Across the four originals, the largest shell reference-law
residuals were `1.75e-10 mm³` and `1.32e-8 mm⁴` in the translated
torus-link control. The tighter quadrature changed a shell's fixed
volume by at most `5.83e-11 mm³` and its local first-moment vector by
less than `1.0e-9 mm⁴`.

| Original input | Combined-volume shift with fixed trims (mm³) | Combined world first-moment change (mm⁴) | Largest same-edge image gap (mm) |
|---|---:|---|---:|
| Flat link | +2.44e-7 | `[+2.06e-6, +3.64e-12, −4.63e-6]` | 3.78e-8 |
| Knob | +7.81e-8 | `[+1.69e-7, −1.23e-16, +1.39e-6]` | 3.36e-8 |
| Torus link | +8.18e-9 | `[+1.18e-7, 0, −3.61e-7]` | 3.55e-4 |
| Hollow tube | −7.88e-5 | `[+7.88e-12, −2.91e-11, −4.37e-11]` | 2.00e-7 |

The fixed-face integrals at the combined reference reproduce the live
measurements to summation roundoff. Summing signed component-local
moments in a common frame therefore addresses preservation. Component
0 of the torus link illustrates first-moment sensitivity even at a
small volume residual. Its combined reference moved its first moments
by about `(+8.41e-8, 0, −1.76e-7) mm⁴` while volume shifted just
`2.57e-9 mm³`. Its central component has the largest absolute trim
gap, but the centre of its vertex box hardly moves on combination.

### Independent accuracy on the plates

The original plates' net oriented areas have X component zero and
Z components `±6.1379992e-6 mm²`. Moving the flux reference 19.2475 mm
in Z changes each measured volume by about `−3.93804e-5 mm³`. The
native unit box at `(200, 200, 200) mm` gives zero net oriented area
and measures 1 mm³ to rounding. Putting it beside an original plate
moves the combined reference far enough to shift that plate's volume
by `−2.18395e-4 mm³`, predicted by the same law.

| Variant | Component volume errors (mm³) | Live compound error (mm³) | Incident-plane reconstruction error (mm³) |
|---|---|---:|---:|
| Original plates | `+1.43590e-5`, `+1.43591e-5` | −5.00427e-5 | +4.37e-11 |
| Eight X coordinates snapped | `+2.91e-11`, `+5.82e-11` | +4.37e-11 | +4.37e-11 |
| Original plate and unit box | `+1.43590e-5`, `−1.11e-16` | −2.04036e-4 | +2.18e-11 |

At the original component references, the quadrature subdivision leaves
both plate errors unchanged. Snapping eliminates the approximately
`2.00e-7 mm` mismatch between adjacent face trims and reduces their net
oriented area to roundoff. The original source includes displaced vertex
coordinates (`#192`, `#220`), a displaced 3D edge line (`#223`), and a
displaced horizontal plane's chart origin (`#236`). The transverse
end-plane edge lines (`#195`, `#249`) are already at X = −67.63 mm.

The original caps in each plate have outward area vectors of
`±421.574450000000 mm²` along X. Each other face has zero X normal
component. The measured directional integral
`D_x = ∫(p_x − r_x)n_x dA` differs from the independent volume
`57022.160107 mm³` by at most `4.37e-11 mm³` per plate with the
original trims, below the `5.70e-8 mm³` allowance. The compound sum
meets its `1.14e-7 mm³` allowance with error below `8.74e-11 mm³`.
For a shell with certified parallel end caps and side surfaces parallel
to their axis, the cap-aligned divergence field uses that direction for
volume and polynomial antiderivatives in the same direction for first
and second moments. The gap here is along the extrusion direction.
The measured cap flux depends on the transverse cross-section and
separation of the cap planes. This gives a path to the oracle using the
original topology and trims. The production law still needs criteria for
recognizing applicable supports, testing moments and bounding reach.

As a second control, intersect the three most independent incident
planes at each vertex and sum signed tetrahedra on the resulting planar
polygons. The reconstruction moved each original vertex within its
vertex tolerance and recovered each plate's volume within
`2.19e-11 mm³`. Some reconstructed segments deviate from their
same-parameter edge curves and trims by twice the stored edge tolerance.
This control identifies the effect of enforcing the support planes.
The directional flux gives a path that requires no such segment moves.

## Accepted measurement law

[ADR-0144](../../adr/0144-measure-volume-and-moments-in-shell-local-frames.md)
uses signed shell-local moments for every solid and cap-aligned fields
for planar prisms whose original trims agree in projection. The original
plate pcurves include affine single-span splines beside analytic lines.
Checking both representations preserves the transverse section without
changing the stored edges or trim charts.

From the Arris checkout with a locked Gym environment at the original pin,
run the same replay with its preservation and closed-form assertions enabled.

```sh
ARRIS_REPLAY_REQUIRE_OK=1 ARRIS_GYM_CHECKOUT=/path/to/pinned/arris-gym \
  bash docs/evidence/benchcad-compound-measures/replay.sh
```

All four cases reach `Status.OK`. Full has zero unchecked rows on the
components, combined bodies and native readbacks. All pairs are apart and the
padded bounds and exact counts pass. The combined volume and area agree
with the component reductions to the displayed precision. The largest
centroid error is `2.18124e-15 mm` on the flat link, about `0.0022` of
its allowance. The plates measure `57022.16010700002 mm³` and
`57022.16010700004 mm³` separately, and `114044.32021400006 mm³` both
combined and after readback. The independent Rust comparisons include
signed first moments and centroidal inertia. [Fixtures and oracles](../../../tests/fixtures/query/benchcad-compound-measures/README.md)

## Candidate verification

The verified Arris candidate is
`cd12729534b1406bedcb3ced1492fb04f1baf2c4`. Its release source is the
same as `ff81df8266557a5868199c8e4f40e97d3388c259`, the commit built
for the linked replay and isolated checks. The intervening commit
changes only five expected volume strings in the determinism snapshot.
Both Gym checkouts used `e9659b886354243a2042271335a1b11eaf122727`.
The diagnostic command above ran with
`ARRIS_REPLAY_REQUIRE_OK=1` and verified all four compressed archives
against [SHA256SUMS](SHA256SUMS). Each probe used one release-extension
process, a 512 MiB address-space cap after imports, and a 600 s timeout.

| Original | Combined and readback volume (mm³) | Combined and readback area (mm²) | Largest centroid coordinate difference (mm) | Solids and shells |
|---|---:|---:|---:|---:|
| Flat link | 35228.94014918122 | 8580.44052415001 | 2.18e-15 | 2 each |
| Knob | 447.3523707051151 | 860.4220701490624 | 4.44e-16 | 2 each |
| Torus link | 255847.4260402588 | 44985.497782747414 | 9.34e-18 | 7 each |
| Hollow tube | 114044.32021400006 | 25560.110962379957 | 1.51e-15 | 2 each |

All four diagnostics returned `Status.OK`. Each pair was apart,
all Full checks reported zero unchecked rows, and the padded bounds
were identical to the component reduction. Combined and native readback
volumes and areas equaled the component reductions. Each original plate
met its independent `57022.160107 mm³` volume within `4.4e-11 mm³`,
and both combined and readback volumes met `114044.320214 mm³` within
`5.9e-11 mm³`. The worst centroid coordinate used 0.22% of its allowance.

For isolated admission, prepare a scratch checkout at the Gym pin with
a Python 3.12 virtual environment synced from its lock. Add
`hollow_tube_013566_s20260505` to the `stem` list of
`test_compound_target_preserves_measures` in
`tests/test_benchcad_compound_replay.py`. This was the only tracked-file
edit in the Gym scratch checkout. Use the candidate's release extension
in the scratch environment's site-packages so both isolated workers
import it. Run the following from the candidate's Arris root after the diagnostic.

```sh
cp target/release/libarris_py.so \
  "$gym"/.venv/lib/python3.12/site-packages/arris/_arris.abi3.so
cd "$gym"
OPENBLAS_NUM_THREADS=1 PYTHONDONTWRITEBYTECODE=1 \
  uv run --locked --offline --no-sync pytest --runxfail --basetemp "$out/pytest" \
  tests/test_benchcad_compound_replay.py tests/test_benchcad_compound_geometry.py \
  -k 'test_compound_target_preserves_measures or test_step_combination_preserves_the_hollow_tube_plate_volume or test_combination_and_readback_preserve_closed_form_geometry or test_nonidentity_ancestor_is_already_applied_to_the_descendant_body'
```

Here `gym` is the absolute scratch Gym path and `out` is an absolute
scratch output directory. Gym's replay kept its 512 MiB per-worker cap
and its 1,800 s shared deadline. The hollow-tube test checks the
dimension-derived closed form at relative `1e-12`. The replay applies
Gym ADR-0048's relative `1e-12` to volume and area, a relative
`1e-12` with an absolute `1e-12 mm` floor to the centroid and bounds
coordinates, and exact material and shell counts.
All ten selected tests passed in 100.50 s with 34 deselected. The four
frozen isolated admissions returned `Status.OK` with solid and shell
counts of 2, 2, 7 and 2, respectively. The separate hollow-tube
closed-form assertion, analytic combination/readback cases and
nonidentity ancestor placement also passed.

### C1 single-solid control

The plan leaves the C1 stem unspecified. The check used
`lobed_knob_000072_s20260505`, the first frozen C1 target, with its
committed OCCT 7.9.3.0 measures. Run [c1-control.py](c1-control.py) from the
scratch Gym checkout in each isolated environment with the corresponding
release extension installed. Build the baseline extension in the Arris
checkout at `24dc09071623e80948a97bb230a9db8974dd7dc5` using
`PYO3_PYTHON="$gym/.venv/bin/python" cargo build --locked --release -p arris-py --features extension-module`.
Copy it to `arris/_arris.abi3.so` in a separate copy of the scratch Gym
environment's site-packages. Run the same command with each environment's
absolute Python path and `record` set to this Arris evidence directory.

```sh
OPENBLAS_NUM_THREADS=1 PYTHONDONTWRITEBYTECODE=1 \
  "$python" "$record/c1-control.py"
```

Both versions returned `Status.OK` through `Sandbox.read_target` with
a 600 s timeout and 512 MiB cap. Both had 11 faces, one solid, one shell,
identical padded bounds and identical area. The volume changed by
`−2.91e-11 mm³` and the centroid moved by `8.61e-16 mm`.

| C1 control measure | Baseline | Candidate | Pinned OCCT |
|---|---:|---:|---:|
| Volume (mm³) | 164237.71144497674 | 164237.7114449767 | 164237.71144496885 |
| Area (mm²) | 20848.81272494257 | 20848.81272494257 | 20848.812724941577 |
| Centroid Z (mm) | 16.72530275567671 | 16.72530275567671 | 16.725302755676662 |

Relative volume error was `4.80e-14` on baseline and `4.78e-14` on
candidate. Relative area error was `4.76e-14` on both.
Centroid error was `3.23e-15` and `3.24e-15` of the oracle box
diagonal, with a `2.00e-7 mm` maximum padded-bound difference on both.
The comparison uses Gym ADR-0005's `1e-9` relative volume, area and
centroid bounds and `1e-6 mm` absolute bounds tolerance.

### Rust continuity

Run these checks from the candidate's Arris root.

```sh
cargo nextest run -p arris-ops --test measure
cargo nextest run -p arris-ops --lib -E 'test(a_body_far_from_the_origin_measures_to_its_closed_form)'
cargo nextest run -p arris-ops --test cancel -E 'test(=mass_properties_stops_at_its_budget_or_poll)'
cargo nextest run -p arris-ops --test surface_properties
cargo nextest run -p arris --test benchcad_compound_measures --test corpus_lint
tools/verify.sh --status cd12729534b1406bedcb3ced1492fb04f1baf2c4
```

The explicit nextest runs passed 14 measure tests, one far-origin test,
one interruption and work-exhaustion test, 19 surface-property tests,
seven compound-measure regressions and 13 corpus lint tests. The default
256-case property count applies to the randomized boxes and cylinders.
The existing closed-form and OCCT assertions hold the measured quantities
at their existing bounds, including mass-properties area in the solid
surface-property fixtures and the analytic volume and moments of the
primitives, cavity and touching boxes. The two supplemental plate
controls and the rigid pose also passed the signed-moment and inertia
comparisons. The tracked fixture expectations and oracle values were
kept fixed for continuity.

The original candidate's repository verification found five volume strings
that differed from the bitwise determinism snapshot. Four moved by one
ULP and the gear extrusion moved by ten ULPs. All area strings, native
body and provenance hashes, surface-property hashes and mesh hashes
matched. The digest update records the measured values at the same
bitwise assertion. Independent volumes checked the changed fields.

| Determinism recipe | Volume change (mm³) | Independent volume (mm³) | Candidate relative error | Reference |
|---|---:|---:|---:|---|
| Boolean cut | +1.42e-14 | 69.4097194550371886058 | 1.83e-12 | Orthogonal cylinder overlap integral |
| Fillet | +3.55e-15 | 22.8496044152971506828 | 4.67e-16 | Rounded box closed form |
| Gear extrusion | −4.55e-12 | 2452.23229432447916969 | 1.05e-16 | Green's theorem on the line-and-arc profile |
| Scaled oblique cylinder | +2.84e-14 | 169.646003293848834877 | 2.54e-16 | `54π` |
| Analytic sweep | +2.84e-14 | 129.903461112306499578 | 4.56e-16 | Circular area times the line-and-arc path length |

For the cut, subtract the integral of
`4√(4 − y²)√(0.7² − (y − 0.3)²)` from `24π`, over `−0.4 ≤ y ≤ 1`.
For the fillet, the rounded box is the parallel body at radius `r = 0.4`
of the inner box with dimensions `a = 3.2`, `b = 2.2`, `c = 1.2`. Its
volume is `abc + 2r(ab + ac + bc) + πr²(a + b + c) + 4πr³/3`.
The gear uses the oriented line integral `½∮ (x dy − y dx)` on its
constructed profile, times the extrusion length of 8. The sweep's volume
is `π × 1.5² × (10 + 8π/3)`.

The largest relative change was `1.85e-15`, against the default
Rust fixture volume tolerance of `1e-9`. The largest relative error from
the independent references was `1.83e-12` on the boolean cut. The
[scaled-cylinder fixture](../../../tests/fixtures/transform/scale-oblique-cylinder/fixture.json)
uses the same analytic volume. The step 3 repair retains its oracle,
all other corpus oracles, and all fixture tolerances.

The refreshed determinism snapshot passed natively and under Node/WASI.
The existing crossing-cylinder cut, all-edge fillet, scaled cylinder and
analytic pipe-sweep fixtures passed their oracle checks. Run the focused
checks from the Arris root.

```sh
ARRIS_PROPTEST_CASES=16 cargo nextest run --profile fast -p arris \
  --test determinism --test corpus \
  -E 'binary_id(arris::determinism) | test(boolean_cross_cylinders_cut) | test(blend_box_all_edges_fillet) | test(transform_scale_oblique_cylinder) | test(sweep_sweep_pipe_l_bend)'
cargo nextest run -p arris --test corpus blend_box_all_edges_fillet
CARGO_TARGET_DIR=target/benchcad-compound-step3/wasm \
  CARGO_TARGET_WASM32_WASIP1_RUNNER="node $PWD/tools/wasi-run.mjs" \
  cargo test --target wasm32-wasip1 -p arris --test determinism
```

Final repository verification passed 3,358 fast tests, with 283
skipped, followed by workspace doctests and the documentation build.
The repair's commit hook ran the test half over
`d39e93db..cd127295` at 16 property cases. The equivalent command
from the verified candidate checkout is
`tools/test-half.sh d39e93db cd127295`.

## Retirement verification

The independent review found two bodies that passed Full with zero
unchecked rows but crossed the cap certificate incorrectly. A square
frustum with base width `2^-10` and top width `2^-9` measured
`655360 mm³` at height `2^38` on the original candidate, against the
closed form `611669⅓ mm³`. Its centroid was at `0.65 H` instead of
`17 H / 28`. A 4 mm box with a `2^-20 mm` transverse expansion of
the top-cap trims measured differently after a pure axial translation
by `2^29 mm` even though the same radial integral applies to both poses.
The reviewed certificate retains the radial flux for these two
cases, including an oblique axis whose dyadic vertices and plane origins
translate exactly. Its shifted radial result is within `1.3e-9 mm³`
of the closed form, while the absolute-coordinate certificate returned
a volume `1.68e-5 mm³` higher. [Design and controls](../adr/0144-measure-volume-and-moments-in-shell-local-frames.md)

The first full gate also found a near-contact volume regression in
`the_band_at_the_fixtures_numbers`. Two 10 mm cubes offset from an
edge contact by ±0.5 of the model tolerance should have a combined
volume of `2000 mm³` to rounding. Closed form and Open CASCADE agree,
while the radial shell flux of a tolerance-welded side trim differed
by `1.178511e-6 mm³`. The repaired query certifies the matching original
cap trims and recovers the volume within the existing band bound.

The retirement replay pins Arris `ace1727e716c82471c6bb846ab0fd45f356e16c3` and Gym
`e9659b886354243a2042271335a1b11eaf122727`. Use the release build and
replay commands above, including the scratch hollow-tube parameter and
a separate baseline extension for the C1 control. The four original
archive hashes match. All four targets admit with no unchecked rows,
both original plates and the native round trip meet the closed form,
and the ten isolated tests pass in 112.81 s. The C1 worker keeps
`Status.OK`, bounds and counts, with relative differences of
`1.77e-16` in volume, `0` in area and `7.14e-18` in centroid.
The flat link and hollow tube combined native bodies both report
`Interrupted` at a one-step measure budget, preserve their native bytes
and reproduce all measures with a 10,000-step retry.

The [Rust continuity nextest commands](#rust-continuity) pass with
`ARRIS_ORACLE_CACHE=off` on the reviewed SHA. The same run checks
the tolerance band and its reduced cases, the primitive and query
corpus rows, and the determinism snapshot.

```sh
export ARRIS_ORACLE_CACHE=off
cargo nextest run -p arris-ops --test tolerance_band \
  -E 'test(=the_band_at_the_fixtures_numbers) | test(=an_edge_on_edge_fuse_keeps_the_box_measures_at_half_a_tolerance)'
cargo nextest run -p arris --test corpus --test determinism \
  -E 'binary(determinism) or test(/^(primitive_|query_)/)'
tools/verify.sh --status ace1727e716c82471c6bb846ab0fd45f356e16c3
```

`cargo nextest run -p arris-ops --features parallel` passes with
1,136 tests. The full gate uses ordinary oracle caching and
passes 3,498 tests, doctests, clippy, formatting and rustdoc.
