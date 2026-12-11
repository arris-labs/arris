# Curve representation

[Data model](../DATA-MODEL.md#curves)

## Variants, parametrisations and derivatives

```rust
pub enum Curve {
    Line    { origin: Point3, direction: UnitVec3 },
    Circle  { frame: Frame, radius: f64 },
    Ellipse { frame: Frame, major_radius: f64, minor_radius: f64 },
    Nurbs   (NurbsCurve),
}
```

| Variant | `P(t)` | Domain | Periodic |
|---|---|---|---|
| Line | `O + t·D` | ℝ | — |
| Circle | `O + R(c t·X + s t·Y)` | [0, 2π) | 2π |
| Ellipse | `O + a c t·X + b s t·Y`, `a ≥ b` | [0, 2π) | 2π |
| Nurbs | rational; clamped or not ([NURBS](nurbs.md)) | knot range | where the knots and control points wrap |

A uniform scale by `s` maps every origin, radius and NURBS control point
by `s`. A 3D line's range scales with it because its direction is unit.
The other curves' edge ranges and the ranges of degenerate edges stay
fixed (ADR-0119).

The tangent is `dP/dt`, never normalised in the enum's own evaluation; a
line's parameter is arc length because `D` is unit. `Curve::eval(t)` returns
`CurveEval { point, d1, d2 }`; `domain()`, `period()` and `kind()`
(`CurveKind`) follow the table as for surfaces. `Curve::project(p)` returns
the nearest point as `CurveProjection { t, point, distance }`, a periodic
`t` in `[0, 2π)`. A line and a circle project by closed form; an ellipse
through the quartic in `tan(t/2)` of `arris_math::roots`, every candidate
polished so the residual `(p − C(t)) · C′(t)` is zero to rounding. A point
on a circle's axis, at an ellipse's centre, or on the open segment of an
ellipse's major axis inside its evolute (two mirror-image nearest points)
is `GeomError::Ambiguous` naming the locus. A NURBS curve projects by
sampling every span (`2p + 2` parameters each) and bracketed Newton on
the derivative of the squared distance around the best sample, across
the seam of a closed or periodic curve, each bracket read on the one
polynomial piece it lies in — at a knot where the curve is only C⁰ that
derivative jumps, and a bracket across it is left to its halves: the
nearest *local* minimum from that sample, never `Ambiguous` and never a
guarantee against a nearer point the sampling missed.

## Curve feet and distance extrema

**Extrema.** `Curve::feet(p, tol, meter)` returns every foot of
`p`, not only the nearest: `Feet { isolated, continua }` of
`CurveProjection`s, each a parameter where the distance from `p` is
stationary. A line has one; a circle two, at `t` and `t + π`, or, where
the distance round the circle varies by at most `tol.linear` (a point on
its axis), one continuum at `t = 0`. An ellipse and a NURBS curve go
through their Bézier pieces (an ellipse's exact rational quadratic arcs)
in homogeneous form, with `Q = X − W·p` and `N = X′W − XW′`. The feet are
the sign changes of `h = Q · N` in Bernstein form, each polished on the
curve and kept where the offset has no component along the tangent beyond
`tol.linear`. A zero of even order changes no sign and is no extremum. A
piece's two ends are candidates too, since a symmetric pose puts a foot on
an arc's end. Feet never answer `Ambiguous`.

`extrema_curve_curve(a, b, tol, meter)` returns every stationary pair of
the distance between two whole curves: `Extrema { isolated, continua }` of
`ExtremumPair { ta, tb, a, b, distance }`. Isolated pairs (minima,
maxima and saddles) are sorted by `ta`, then `tb`. A curve of pairs along
which the distance stays within `tol.linear` (it does: a gradient that
vanishes along a curve leaves the function no way to change) is one
continuum entry with one deterministic pair. `nearest()` is the least of
either kind. The pair is solved in one canonical order of the two curves
(kind, then their defining numbers compared exactly) and swapped back, so
the answer swaps exactly with its operands. The table:

| Pair | How |
|---|---|
| line–line | closed form; parallel within `tol.angular` is a continuum at `ta = 0` |
| line–bounded curve | the line's parameter eliminated, `s = d·(C − o)`; `h = Q⊥ · N` with `Q⊥` the part of `Q = X − W·o` across `d`, as for a point. A line within the tolerance of a circle's axis (`2(δ + R sin θ) ≤ tol.linear`) is a continuum |
| any bounded curve–circle | the circle's own projection eliminates its parameter. With `P′ = A − c`, `Q` its part across the axis and `ρ = |Q|`, the distance to the circle at the near and far foot is stationary where `ρ (P′·A′) = ± R (Q·Q′)`. The square, multiplied out on a piece by `W⁸`, is a polynomial of degree `8n − 2`. Its sign changes, and its derivative's (a zero of both feet's factors at once is of even order), are the candidates, each paired with the foot it is stationary at and polished on both curves. A point of `a` on the circle's axis is paired with the points where `(A − B)·A′ = 0`, or with the whole circle, a continuum, where its tangent runs along the axis. Where `a` crosses or touches the axis, the zeros of its two components across the axis (and of their derivatives, for a touch), bracketed on samples and bisected, are candidates too, since the squared condition has only a double zero there that the subdivision places no closer than its depth. Two circles about one axis within the tolerance are a continuum near and one far |
| ellipse–ellipse, ellipse–NURBS, NURBS–NURBS | the common zeros of `R·N_A` and `R·N_B`, `R = W_B X_A − W_A X_B`, per pair of pieces, by `bernstein_n::common_zeros` (Krawczyk). A zero in the isolation's margin outside the piece's square is the neighbouring piece's. Where the isolation gives up on a curve of zeros, or leaves a box uncertified, the region is searched in one variable along its longer side, the other curve's parameter moved to its foot at each sample. A continuum is a region along which the distance stays within `tol.linear` and the tangential offset within `tol.linear` of zero at every sample; otherwise the derivative's sign changes are bisected into isolated pairs |

Where a piece's polynomial is below its own rounding everywhere (a
near-continuum), it is a continuum by the same test on the exact distance,
or its stationary points are bracketed on the exact residual at 64
samples. Every polynomial's rounding floor is `BERNSTEIN_ROUNDING` times the
largest coefficient of the same polynomial built from the inputs' absolute
values, after both curves are translated to the middle of their control
points. Release-build cost, per pair: about 2 ms for two cubic NURBS of
four spans, 6 ms at degree 5 and 6 spans, 38 ms at degree 15 and 128 ms
at degree 25 (`MAX_DEGREE`), and under 5 ms for any of them against a
circle. Two conics or arcs within a thousandth of a radian of a family of
pairs cost up to 20 ms.

## Chord segments

`Curve::chord_segments(range, chord)` is the 3D twin of
`Piece::segment_count` ([loop polygons](pcurves.md#loop-polygons-and-planar-region-predicates)): how many straight segments approximate
the curve over the range within the chord, by the same `|d2| h² / 8`
bound with the same floors and ceiling.
