# Idea: tight bounds and short sections for analytic drafts

- Status: Open
- Raised by arris-gym ADR-0027 on arris 0.12.0

The arris-gym CadQuery dialect builds circular and rectangular drafts
from a revolved meridian, two-section lofts or a union of a prism, wedges
and quarter cones. The full checker accepts the ordinary parts. The
following measured bounds exceed the exact projected section bounds.

| arris-gym regression fixture | Largest bounds excess |
| --- | ---: |
| `cq-draft-tilted-disc-bounds` | 0.01745 |
| `cq-draft-tilted-rectangle-bounds` | 0.03280 |
| `cq-draft-rotated-outward-bounds` | 0.36603 |

The first two reproduce directly through the public build API.

```python
from math import cos, radians, sin

from arris.build import Sketch, Workplane

plane = Workplane.XY().rotated(radians(1), (1, 0, 0))
meridian = Workplane.of(plane.origin, tuple(-v for v in plane.y), plane.x)
cone = meridian.polygon([(0, 0), (1, 0), (2, 1), (0, 1)]).revolve("y", radians(360))

angle = radians(20)
h, q = 2 * cos(angle), 2 * sin(angle)
planar = Sketch.loft(
    [plane.rect(4, 3), plane.offset(h).rect(4 - 2 * q, 3 - 2 * q)], kind="ruled"
)
```

The circular extrema come from the projected cap circles. For the planar
draft the tight box comes from the eight cap vertices. The rounded
draft widens a rotated rectangle by the outward offset at the wide cap.

A second limit is validation of very short profile segments. The
`cq-draft-disc-near-apex` and `cq-draft-square-near-apex` fixtures
approach collapse with cap dimensions around 1e-8. The
`cq-draft-shallow-outward-rectangle` wedge has a short edge of length
`2 * sin(radians(1e-10))`. These constructions receive typed refusals.
An analytic draft operation able to represent the limiting geometry
would let callers avoid creating such intermediate edges.

The fixtures, exact measures and pinned oracle reports are in
`arris-gym/tests/fixtures/regression/`. The tilted-cone bounds reproduce
across both public constructions. See also
[the loft bounds follow-up](../ROADMAP.md#loft-bounds).
