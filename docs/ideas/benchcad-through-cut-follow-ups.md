# Idea: BenchCAD through cuts and body checks

- Status: Accepted (option A). The
  [rounded-rim bounds](../../tests/fixtures/query/benchcad-rounded-rim-bounds/README.md)
  meet the Gym limit. The
  [completed sprocket replay](../../tests/fixtures/regression/benchcad-sprocket-body-check.md)
  records deadline margins and phase timings. The tangent keyway remains
  open.
- Raised in arris-gym's `lift-rects-and-through-cuts` step 7.
- Pin: arris 0.11.1, BenchCAD `code_gen` revision `5919f578ab09ec283603a082fab07c7639ab56eb` (CC-BY-4.0).

## A keyway tangent to a bore chamfer's rim

`arris-gym/tests/fixtures/regression/cq-keyway-tangent-to-bore-chamfer-rim`
is a 20 x 20 x 10 box bored through with radius 2. Its top edges are
chamfered 0.5, so the bore's rim on the top face has radius 2.5. A keyway
rectangle from the axis to 2.5 is then cut through, and its far edge
touches the rim circle at one point. Arris 0.11.1 raises `OpInternalError`
("the face arrangement is not a subdivision: a section edge of f12 ends at
a node nothing else reaches"). With the keyway ending at 3.0 it builds.
CadQuery 2.3.0 on Open CASCADE 7.9.3.0 builds the part. The desired outcome
is a typed `OpDegenerateError` for the tangent contact, as for tangent
cylinders, or the part.
