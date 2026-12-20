# Line through a conic point

The [frozen inputs and oracle points](cases.rs) preserve two Nightly minima
and an equal-radius circle in the December ellipse’s frame. Each input
stores the line origin and unit direction, the conic center and its three
axes, the circle or major radius, the minor radius for an ellipse, the
construction angle, and the world point.

The analytic oracle is `center + radius * (cos(angle) * x + sin(angle) * y)`.
The line reaches it at parameter 1.5. Each operand order yields one
non-tangent hit with the same pair of parameters, exchanged. The hit
point equals the first curve evaluated at its returned parameter to
`EXACT` (1e-10) and lies within 1e-7 of the second curve evaluated at
its returned parameter.

On baseline `cf45d0c9`, the conic-first gaps were 1.77045e-10
(November circle), 6.99126e-10 (December ellipse), and 6.99125e-10
(December circle). All three line-first checks passed.

Run the frozen test and the two 5,000-case property chunks from the
repository root.

```sh
cargo test --locked -p arris-geom --test intersect_curves -- frozen_line_through_conic_points --exact

ARRIS_PROPTEST_SEED=82f092903953279ea0c40b5afd8d0b2a07b20e89fb811fc07bdd1596b1ce6ccd \
ARRIS_PROPTEST_CASES=5000 ARRIS_PROPTEST_CHUNK=296 \
cargo test --locked -p arris-geom --test intersect_curves -- a_line_through_a_conics_point_hits_it_there --exact

ARRIS_PROPTEST_SEED=952a36392a498b426923405e19fb1fadf321dc0e7b9c36b3b26ddc13d4866a5d \
ARRIS_PROPTEST_CASES=5000 ARRIS_PROPTEST_CHUNK=511 \
cargo test --locked -p arris-geom --test intersect_curves -- a_line_through_a_conics_point_hits_it_there --exact
```
