# Cylinder through-bore tangent to a box wall

With arris 0.12.0, cutting a radius-1 cylinder from a centered 4 × 6 × 4
box refuses when the cylinder is tangent to the wall at x = 2. A bore
from (0.5, 1, 3) succeeds. Moving the base to (1, 1, 3) gives the tangent
case. Both cylinders run 6 units along −Z.

```python
import arris.build as b

stock = b.Solid.box((-2, -3, -2), (2, 3, 2))
tool = b.Solid.cylinder((1, 1, 3), (0, 0, -1), 1, 6)
result = stock.cut(tool)
```

The pinned arris worker returns `OpDegenerateError` with
`degenerate result: two faces of one lump of the result meet at a tangent contact (+f3, +f7)`.
The CadQuery oracle returns one valid solid of volume 96 − 4π and area
128 + 6π. Its centroid is (−4π/V, −4π/V, 0), where V is the volume.
The cut contacts the wall along a full line, and the oracle records
one shell of genus zero. The outer bounds remain those of the box.

The exact repro and desired outcome are in
`arris-gym/tests/fixtures/regression/arris-tangent-cylinder-bore/`.
The CadQuery control and its recorded oracle response are in
`arris-gym/tests/fixtures/cq-solid/`. See arris-gym ADR-0039.
