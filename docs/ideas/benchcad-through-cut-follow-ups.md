# Idea: BenchCAD through cuts and body checks

- Status: Accepted (option A). The
  [completed sprocket replay](../../tests/fixtures/regression/benchcad-sprocket-body-check.md)
  records deadline margins and phase timings.
  Rounded-rim bounds and the tangent keyway remain open.
- Raised in arris-gym's `lift-rects-and-through-cuts` step 7.
- Pin: arris 0.11.1, BenchCAD `code_gen` revision `5919f578ab09ec283603a082fab07c7639ab56eb` (CC-BY-4.0).

## Bounds where a cut trims a rounded rim

`cam_001007_s20260505` reduces to
`arris-gym/tests/fixtures/regression/cq-keyway-through-filleted-rim-bounds`.
The cylinder starts at Y = 0 and extrudes along −Y. Its cap fillet and
rectangular keyway remove material and leave part of the end face. Arris
boxes the part to Y = +0.0004628821772632914. The original BenchCAD cam
has the same excess, and the annular section integral recovers the
reduced part's other measures.

`spacer_ring_002522_s20260505` is
`arris-gym/tests/fixtures/regression/cq-slot-into-rounded-rim-bounds`.
A slot stops inside the far rim fillets. The greatest Y is on the
full-radius wall at the edge of the slot, where Y is
`sqrt(52.41² − 1.25²) = 52.39509137314296`. The remainder above the
slot floor has a smaller radius. Arris boxes Y at 52.4100001. The
annular section integral agrees with arris on volume, area and centroid.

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
