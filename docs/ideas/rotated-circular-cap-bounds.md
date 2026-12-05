# Idea: tight bounds for rotated circular caps

- Raised: 2026-12-03
- Consumer: arris-gym on arris 0.13.0

A native rigid motion about a cylinder's own axis can enlarge the reported
world bounds of its planar caps. The cylinder has the same volume, area,
centroid and analytic faces after the turn. The fast checker accepts both
bodies.

```python
import math

import arris.build as b

source = b.Solid.cylinder((0, 0, 0), (0, 0, 1), 2, 4)
result = source.moved(axis=(0, 0, 1), angle=math.pi / 4)
print(result.model.bounds(result.body))
```

The x86-64 result gives radial bounds near ±2.82842735. The cylinder
is invariant under this motion and has radial bounds ±2 by construction,
with z from 0 to 4. On a centred Y-axis cylinder with bevels at both ends,
the planar caps alone contribute the excess: the 1.75-radius caps give
radial limits near ±1.75√2, while the cylinder and cone faces each stay
within ±2. Applying the same rotation before or after chamfer leaves
those bounds the same. CadQuery 2.3.0 with Open CASCADE 7.9.3.0 reports
±2 on that bevelled control.

Can arris bound a circular trim of a planar cap from the curve in world
coordinates after rigid motion? The minimal program is a strict xfail in
`tests/fixtures/regression/arris-rotated-cylinder-cap-bounds/` in arris-gym.
The full-revolve comparison appears in the
`tests/fixtures/workplane-rotate/` controls in that repository.
