# Arc joins for solid shell offsets

Status: Proposed

arris-gym's shell probes on arris 0.12.0 show two cases where an offset
with a circular join has different geometry from intersecting the
offset surfaces. The useful kernel capability is an arc-join shell
offset, with the current sharp construction still available.

- An outward offset of 1 on a centred 10 × 8 × 6 box with the top open
  needs rounded exterior edges and corners. The sharp shell measures
  volume 360. The rounded shell measures `296 + 47π/3`.
  See `tests/fixtures/regression/shell-outward-arc/` in arris-gym.
- An inward offset of 1 on an L-shaped prism with the top open needs a
  radius-1 cylindrical surface at the reentrant vertical edge. The
  sharp shell measures volume 188. The rounded shell measures
  `288 − 5(21 − π/4)`.
  See `tests/fixtures/regression/shell-inward-reentrant-arc/` in arris-gym.

Each fixture derives its measures by construction and includes open
oracle and sharp arris programs. arris-gym ADR-0029 records their use in
the cq subset.
