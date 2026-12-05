# Idea: Fuse three overlapping boxes with shared face boundaries

- Status: Open
- Consumer: arris-gym's CadQuery-compatible rectangular arrays, arris 0.11.1.

Three unit-height boxes with 2 × 2 footprints have lower XY corners at
`(-1, -1)`, `(-1, 0)` and `(0, -1)`. Their union fills a 3 × 3 square
except for its top-right unit square. The prism has volume 8, area 28,
centroid (0.375, 0.375, 0.5), one shell and genus zero.

```python
from arris.build import Solid

a = Solid.box((-1, -1, 0), (1, 1, 1))
b = Solid.box((-1, 0, 0), (1, 2, 1), model=a.model)
c = Solid.box((0, -1, 0), (2, 1, 1), model=a.model)
result = a.fuse(b, c)
```

The pinned wheel raises `OpDegenerateError` with
“degenerate result: the faces touch along a curve interior to both result
faces (+f9, +f16, +f3)”. Arris-gym's
`tests/fixtures/regression/rects-three-way-overlap` holds the same union
to the construction as a strict expected failure. CadQuery 2.3.0 with
Open CASCADE 7.9.3.0 reports an invalid solid of volume 4 for that fixture.
No in-subset BenchCAD row is left unclassified by this case.

Investigate whether the union can resolve the overlapping coplanar face
pieces into the single closed-form prism. Defer behind corpus-backed
failures if the change would require broader arrangement work.
