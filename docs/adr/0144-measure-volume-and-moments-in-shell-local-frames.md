# ADR-0144 — Measure volume and moments in shell-local frames

- Status: accepted (2026-12-14)
- Related: [ADR-0006](0006-lumps-in-one-solid.md), [ADR-0015](0015-a-fixture-may-declare-the-oracle-wrong.md)

## Context

Four separated BenchCAD targets pass Full on every component and on
their combinations. The face uses and their signs survive combination,
yet the global integration reference moves. With fixed trims, a shift
`d` changes the radial volume integral by `−d · ∫n dA / 3`. For first
moments `Q_i = ∫(p_i − r_i)² n_i dA / 2`, the change is
`−d_i ∫(p_i − r_i)n_i dA + d_i² ∫n_i dA / 2`. The net normals come
from tolerance gaps between trims. The fixed-face probe reproduces both
shifts within `1.75e-10 mm³` and `1.32e-8 mm⁴`, respectively. Refining
the same trim quadrature changes a shell's fixed volume by at most
`5.83e-11 mm³`, whereas each original hollow-tube plate misses its
section-derived volume by `1.4359e-5 mm³`. The incident-plane control
recovers the volume but moves some reconstructed segments by twice the
stored edge tolerance. [Bounded diagnosis](../evidence/benchcad-compound-measures/README.md#fixed-face-uses-and-trim-diagnosis)

## Decision

Integrate signed volume `v` and first moment `q` about each shell's
vertex-box centre `r`, in stored shell and face-use order. Use the same
effective orientation as B2. With the largest absolute shell volume's
reference `a` as the reduction origin, carry first moments as
`q + v(r − a)` and reduce signed volumes before checking the body's
total. This keeps the integration reference independent of other
shells, including cavities and touching lumps, and avoids a world-origin
first moment. Compensation retains both local and transported terms.

Integrate each shell's second moments about `r + w`, with `w = q/v`
when the centroid is within one vertex-box diagonal of the shell
reference, and `w = 0` otherwise. Carry its raw second-moment matrix
`S` to the body centroid `c` using `d = r + w − c` and `u = q − v w`.
The terms are `S + d uᵀ + u dᵀ + v d dᵀ`. Accumulate these terms with
compensation and take the physical inertia tensor of the sum. This form
of the parallel-axis theorem retains small transverse moments even when
shells are far apart along one axis. Area retains the existing unsigned
quadrature over every face use. A single caller meter covers shell walks,
support and trim certification, quadrature passes and moment reduction.

Use the cap-aligned law for a shell of planes with exactly two distinct
parallel cap faces whose effective normals oppose one another. The
unit-vector angle check screens candidate axes. To certify omitting the
sides, integrate the constant axial area element over each original
trimmed plane. The sum of absolute projected side areas must be negligible
to [`RELATIVE_ROUNDING`](../../crates/arris-math/src/lib.rs) of the sum of
the two projected cap areas. A side with zero axial area element needs no
quadrature. Height and taper both enter the projected area. A tall side
with a small axial normal can project to a large fraction of the section.
For any axial field, the omitted flux is bounded by the projected side
area sum times the largest absolute value of its antiderivative on the sides.

The projected trim test admits bounded line pcurves and nonperiodic,
single-span, degree-one splines with equal weights. Both are affine in
the edge parameter. At each parameter end, subtract the shared vertex
from the plane origin before adding the chart displacement. The test
bounds subtraction roundoff using the operands measured from the shell's
vertex-box centre. A common translation cancels in the residual and in
its rounding scale. The chart and plane-map terms contribute
componentwise. The absolute coefficients of each transverse projection
weight these components to give its own rounding scale, with zero
allowance from world coordinates whose projection coefficient is zero.
The transverse residual must fit that rounding scale, and the full
image-to-vertex gap must fit the vertex tolerance after componentwise
rounding. This gives matching projected coedges and loop junctions to
rounding under the existing solid closure rules. An axial trim gap has
zero flux for these fields.

The original trims can also certify the section directly. Each cap loop
must close in projection to shell-local rounding. Every cap segment
must have an opposite segment on the other cap with matching projected
endpoints and opposite effective boundary direction. Pair the segments
by their common side face using the cap and side coedges' shared edge
ids. Each side must have one four-coedge loop with the cap edges
opposite, matching the corresponding cap trims in all three coordinates
to rounding. Its other coedges run axially to rounding. These conditions
give the same oriented section along the side supports, including any
inner loops, while the full image-to-vertex tolerance guard still applies
to every coedge. This admits an original cap outline when a tolerance-sewn
axial edge shifts the neighbouring side trims near a corner. The same
projected side area bound applies.

In cap coordinates with `z` along the axis, integrate the
`z`-antiderivatives of `1`, `x`, `y`, `z`, `x²`, `y²`, `z²`, `xy`,
`yz`, and `zx` against `n_z`. Retain the original cap trimming and the
ordinary quadrature and rotate the resulting moments back to the world
axes. Shells outside this support and trim certificate use the radial
volume field and the Cartesian moment fields. The topology, checker
invariants and STEP tolerances are unchanged.

## Evidence

The axial cap integral of each original plate agrees with
`135.26 × (31.21 × 13.525 − 2 × 0.52²) = 57022.160107 mm³` within
`4.37e-11 mm³` in the fixed-face probe. The public Rust query checks
the same originals separately, in a combined body and after native
readback, at relative `1e-12`. A rigid pose with reversed component
order, a snapped-coordinate control and an original plate beside a unit box
exercise the same measures. The independent OCCT envelope, first
moments, area, inertia, and exact counts are checked with those volume
assertions. [Promoted fixtures and oracle](../../tests/fixtures/query/benchcad-compound-measures/README.md)

The closed-form Rust tests cover a sealed off-centre cavity and reversed
use hierarchies, corner-touching and distant box shells, and a cylinder
wall in a translated periodic chart. The four linked Gym targets
preserve measures and tolerance-padded bounds with zero unchecked rows.
[Replay and baseline](../evidence/benchcad-compound-measures/README.md)

The retirement regressions hold two tall square frusta to their section
integrals for volume, centroid and inertia on either side of the original
unit-angle cutoff. They check a box with a tolerance-expanded affine cap
trim against the radial integral derived from its added cap area. The
same volume holds at the origin and on both sides of the former axial
translation cutoff. An oblique cube with exactly preserved dyadic vertices
and plane origins exercises cancellation in all three world coordinates.
Its translated radial measure agrees with the closed form to within the
rounding of the world-coordinate surface samples. Every construction
passes Full with zero unchecked rows.
[Analytic constructions](../../tests/fixtures/query/benchcad-compound-measures/README.md#prism-certificate-controls)

The edge-on-edge fuse at either half-tolerance offset has two valid
shells. The second shell's two affected side trims change area by
`±3.54e-7 mm²`, while the cap trims still enclose `100 mm²` each at
their original positions. Shell-local radial flux reproduces the resulting
`±1.18e-6 mm³` bias. The paired cap rims give the closed-form volume to
rounding and preserve the independently derived centroid and inertia.
[Two-box witness](../../tests/fixtures/query/benchcad-compound-measures/README.md#edge-on-edge-fuse)
