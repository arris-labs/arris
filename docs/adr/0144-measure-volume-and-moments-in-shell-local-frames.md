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
parallel cap faces whose effective normals oppose one another. Each side
plane contains the axis direction to [`RELATIVE_ROUNDING`](../../crates/arris-math/src/lib.rs)
of unit-vector scale. The projected trim test admits bounded line
pcurves and nonperiodic, single-span, degree-one splines with equal
weights. Both are affine in the edge parameter. At each parameter end,
the face image projects to its shared vertex to coordinate roundoff,
and the full image-to-vertex gap fits the vertex tolerance and rounding.
Thus projected coedges and loop junctions agree to rounding. Projected
side faces collapse to lines, leaving matching oriented sections on
the caps under the existing solid closure rules. An axial trim gap
has zero flux for these fields.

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
