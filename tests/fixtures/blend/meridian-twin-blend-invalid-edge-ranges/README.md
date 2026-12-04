# Meridian twin fillet

The first draw of shard 6, chunk 2 of
`meridian_rows_blend_as_their_twins`, with 5,000 cases and seed
`50282632e318d12a748762e16b408ef6de64b4e3c2f987ac1e247a27c9314de7`,
fillets the concave junction between the cone and the narrower
cylinder. The analytic fillet builds a torus, with 5 vertices, 9 edges,
6 faces, 6 loops, one solid, one shell, genus zero and no undecided Full
rows. The analytic operand passes Full and the twinned operand passes
Fast. On `45cf66dc` the twinned fillet reaches E1 on both new contact
edges. These were e26 and e27 in the property and e28 and e29 in the
corpus replay.

| Replay | Both contact trims | Both fitted curve domains | E1 |
|---|---|---|---|
| Printed quaternion | [1.5987211554602254e-14, 6.283185307179602] | [1.6009964071562788e-14, 6.283185307179602] | Both contacts |
| Recipe axis and angle | [1.9539925233402755e-14, 6.283185307179606] | [1.9312205809864414e-14, 6.283185307179606] | None |
| At rest | [0, 6.283185307179586] | [4.3543724564663013e-17, 6.283185307179586] | Both contacts |

The regression retains the Nightly pose to exercise its nonzero rounded
lower endpoint. The oracle uses the equivalent axis and angle. The
corpus replays the printed quaternion to preserve the failing branch.
The closed reflected stripe inherits the fit knots in both contact
curves. Rounding the reflection of the lower trim can put it outside
both domains, so both contacts fail the same invariant.

The passing twin uses `[1.6009964071562788e-14, 6.283185307179602]`
for both contact edges and their pcurves. The seam uses the two ends of
that interval and keeps its arc's own parameter range. Full leaves
S5 undecided for f20–f21, f20–f22 and f21–f22 in the twin, the three
pairs among the trimmed NURBS supports and fitted stripe. The fixture
checks those same pairs through the native body's import map.

## Closed form and oracle

Let `R` and `r` be the lower and upper cylinder radii, `a` and `b`
the heights of the ends of the cone, and `f` the fillet radius. The
cone's half-angle is `α = atan((R − r) / (b − a))`. The meridian circle
of the fillet has centre `(C, H) = (r + f, b + f tan(α/2))`. Its
section is `(ρ, y) = (C − f cos θ, H + f sin θ)` for `−α ≤ θ ≤ 0`.
It joins the cone at `θ = −α` and the upper cylinder at `θ = 0`.

Use the two remaining cylinder spans, the trimmed cone span and that
circle to integrate the volume `π ∫ ρ² dy` and first moment
`π ∫ y ρ² dy`. The planar caps and the revolved straight spans give
their usual areas, and the stripe contributes
`2π f (C α − f sin α)`. The centroid on the axis is at
`ȳ = 1.168875920010997`. The principal inertia along that axis is
`Iₐ = (π/2) ∫ ρ⁴ dy`, and the two transverse components are
`Iₜ = Iₐ/2 + π ∫ (y − ȳ)² ρ² dy`. Substituting
`dy = f cos θ dθ` on the stripe and evaluating the polynomial
integrals on the straight spans gives `Iₐ = 30.778571466227262` and
`Iₜ = 29.07475822059939`. Apply the rigid pose to the centroid and
rotate the tensor into the world frame. The analytic block in the
recipe records these evaluated closed forms, which the analytic Arris
control matches to rounding.

| Quantity | Closed form | Open CASCADE 8.0.1 | Oracle minus closed form |
|---|---:|---:|---:|
| Volume | 22.229155166498156 | 22.229154714018602 | −4.525e-7 (−2.036e-8 relative) |
| Area | 45.74249234130477 | 45.7424917674252 | −5.739e-7 (−1.255e-8 relative) |
| Centroid distance | | | 2.850e-8 |
| Largest inertia component difference, relative to tensor scale | | | 2.920e-8 |

The fixture holds volume, area and inertia to the oracle at `1e-7`
relative, covering the measured oracle deltas and the fitted geometry.
It keeps the default `1e-7` absolute centroid and probe limits. The
twin's volume and area also have the independent `fitted_rel` bound
against the analytic control, about `1.58e-8` here. Both kernels use
the same counts and genus. The measured differences are below
ADR-0015's discrepancy threshold, so the oracle record supplies the
corpus comparison values.

## Pinned acceptance

The corpus controls and property replay use
`e8e331daf75292d784c87f564b77f869c31aa6ac`. The promoted fixture
compares the following Arris measurements with the Open CASCADE record
above. Volume and area columns give signed differences and their
relative values. Centroid is the distance between the two results.

| Comparison | Volume difference | Area difference | Centroid distance |
|---|---:|---:|---:|
| Analytic − Open CASCADE | +4.525e-7 (+2.036e-8) | +5.739e-7 (+1.255e-8) | 2.850e-8 |
| Twin − Open CASCADE | +4.521e-7 (+2.034e-8) | +5.733e-7 (+1.253e-8) | 2.850e-8 |
| Twin − analytic | −3.306e-10 (−1.487e-11) | −5.772e-10 (−1.262e-11) | 2.082e-11 |

The twin also matches the recorded inertia at the fixture's relative
limit and agrees on all five probe classifications. Full reports zero
violations on the analytic result, the twin and its native read-back.
The analytic result has zero undecided rows. The twin has the three S5
pairs listed above on shell s4. After read-back the import map gives
f3–f4, f3–f5 and f4–f5 on shell s0.

The fixture and all seven controls pass with the oracle cache off.
The controls cover the fillet and chamfer on the NURBS cap cylinder
rim, NURBS slot plate rim and turned shoulder, plus the bicubic top
box edge fillet. The promoted fixture takes 888 s in that batch.
The operation-wide budget cancellation test passes in 497 s. The
fixture also exercises late budget and poll interruption through public
`fillet` with unchanged native arena bytes and stable retry provenance.

The Nightly-profile replay of shard 6, chunk 2, at the seed and setting
above passes all four draws in 431 s. The December 1 Nightly full-shard
timeout remains a separate finding.
