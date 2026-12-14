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
