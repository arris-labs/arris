# Idea: BenchCAD through cuts, body checks and overlapping rim blends

- Status: Open
- Raised in arris-gym's `lift-rects-and-through-cuts` step 7.
- Pin: arris 0.11.1, BenchCAD `code_gen` revision `5919f578ab09ec283603a082fab07c7639ab56eb` (CC-BY-4.0).

## Sprocket body check

`double_simplex_sprocket_009154_s20260505` builds a hub and two chamfered
tooth plates normal to Y. After their unions, it bores the axis and cuts a
rectangular keyway into the bore. The committed oracle report gives one solid
with 6,491 faces. The arris-gym candidate repeatedly reached the body worker
with too little of the 30-second program budget to finish. One profiling run
spent 28.52 s on the prefix ending at the second union, including body read
and checks, and reported 6,488 faces. Both the prefix ending after the bore
and the complete program hit the deadline in the body worker. The corpus
retry completed the same stem on the same wheel, and an isolated run
completed in 29.60 s. In a separate run of 58 keyway sprockets alongside
the full corpus, 29 timed out. Four still timed out when retried at eight
workers: stems `009108`, `009154`, `011623` and `013358` (all
`double_simplex_sprocket_<stem>_s20260505`).

## Bounds after a transverse bore

`piston_000251_s20260505` reduces to the arris-gym fixture
`tests/fixtures/regression/cq-through-side-bore-cylinder-bounds`.
A radius-6 cylinder along Y, from 0 to 12, receives a radius-2 bore
along Z at Y = 5. The bore leaves material at all six original extrema.
The pin measures the volume, area and centroid within tolerance of an
independent two-cylinder integral, but gives Z bounds of about ±6.001614
for a part that extends to ±6. The same outward Z error is present on 56
BenchCAD piston rows.

## Overlapping rim chamfers

`cam_000896_s20260505` reduces to the arris-gym fixture
`tests/fixtures/regression/cq-through-keyway-after-overlapping-chamfers`.
A ring of outer radius 3.84 and bore radius 1.635 receives two 1.51 chamfers on
the same annular face, whose available width is 2.205. The chamfer creates
intersecting faces. A rectangular through cut later raises
`OpInternalError` because a hole in the face arrangement has no enclosing
region. The full checker already rejects the intermediate ring. The desired
outcome is `OpDegenerateError` from the chamfer itself, as for a blend
exceeding its faces. CadQuery 2.3.0 on Open CASCADE 7.9.3.0 reports an invalid
shape for the fixture.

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

## Options

### A. Profile the sprocket and refuse the overlapping blend at construction

Measure the program and body phases separately on the pinned wheel and
compare the same input on the next wheel. Check whether a kernel stage
dominates repeated runs. Exercise overlapping chamfers both with and
without a downstream cut.

### B. Retain the current outcomes

The fidelity table keeps the timings' timeout statuses and the blend's typed
failure. The timeout still prevents a stable table at the current deadline.

## Recommendation

A. Preserve full validation and compare the measured stages to determine
whether the costly work is in deserialisation, checking or measurement.
Use the reduced ring to check that an overlapping blend reaches its typed
refusal before a later operation consumes it. Compare the reduced cylinder's
bounds with its untouched extrema.

## Decision for the human

Prioritise profiling the sprocket and refusing the overlapping blend (A),
or defer these kernel cases (B)?
