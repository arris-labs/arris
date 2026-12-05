# Idea. Tight bounds for extruded arc profiles

- Status: Open
- Raised by arris-gym ADR-0028 on arris 0.12.0

Extruding a loop of two semicircles on a workplane rotated 30 degrees
in its plane should give a cylinder of radius 2. This construction
passes the checker and gives the cylinder's volume and surface area.
Its reported x and y bounds are both approximately ±2.73205.
The circular extrema give ±2. An extruded pair of rotated major arcs
shows a maximum excess of 0.47914 over its exact box.

```python
from math import radians

from arris import Loop, Segment
from arris.build import Sketch, Workplane

plane = Workplane.XY().rotated(radians(30))
loop = Loop.path((0, -2), [
    Segment.arc((0, 2), (2, 0)),
    Segment.arc((0, -2), (-2, 0)),
])
solid = Sketch(plane, loop).extrude(4)
```

The desired boxes and measured oracle reports are in
`arris-gym/tests/fixtures/regression/arris-mirror-y-rotated-arc-bounds/`
and `arris-gym/tests/fixtures/regression/arris-mirror-y-rotated-disc-bounds/`.
The latter oracle shape is invalid, and its requested bounds follow
directly from the radius. The two arcs in the former have distinct centres
and the oracle's valid shape matches the independent extrema.
