# Fuse an offset hexagonal prism to the top of a slab

- Status: Open
- Consumer: arris-gym on arris 0.12.0

A planar fuse returns `OpUnsupportedError` with
`no closed form for +f1 (plane surface) against +e13 (line curve)`
when a hexagonal prism starts at the top face of a slab and its footprint
lies strictly inside that face. The slab and the prism build separately.

```python
import arris.build as b
from math import cos, sin, tau

plane = b.Workplane.XY()
stock = plane.offset(-1).rect(8, 10).extrude(2)
vertices = [(1 + 2.125 * cos(tau / 6 * i), -3 + 2.125 * sin(tau / 6 * i)) for i in range(6)]
prism = plane.offset(1).polygon(vertices).extrude(1)
result = stock.fuse(prism)
```

CadQuery 2.3.0 / OCP 7.9.3.0 builds one solid that agrees with the
construction. The prism volume is `P = (3√3/2) × 2.125²`. The union volume
is `160 + P`, its area is 244.75, and its centroid is
`P/(160 + P) × (1, −3, 1.5)`. The arris-gym polygon property first found
the refusal on a 40 × 40 × 2 slab. Keeping those dimensions and centring
the prism clears the refusal.
