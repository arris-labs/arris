# Posed split cap fillet at the seam

The [Dec 7 split replay](../../blend/split-side-chamfer-full/README.md#replay)
continues after the corrected chamfer and reaches a positive-side fillet
with `S5? s12` on NURBS faces `f52/f53`. The cylinder, positive split
and fillet alone reproduce it on `c09e6c8b`. The reduced report names
`s2g1` and `f9g1/f10g1`. Rebuilding the split frame from rounded chart
vectors can decide the pair, so the recipe retains the chart vectors of
the saved case.

Open CASCADE takes the selected ellipse at its saved midpoint and
includes both seam arcs on contour 1. `BRepFilletAPI_MakeFillet`
generates two faces. Exact `BRepCheck_Analyzer` accepts the result, with
7 vertices, 11 edges, 6 faces, a volume of approximately 1411.40793 and
an area of approximately 771.60309. `expected.json` holds the full
oracle record.

```sh
cargo nextest run -p arris --test corpus \
  -E 'test(=regression_split_cap_fillet_seam_undecided)' --run-ignored ignored-only
```
