# ADR-0139 — Pair parallel polygon loft sections before interpolation

- Status: accepted (2026-12-07)
- Follows: [ADR-0065](0065-a-loft-matches-sections-by-arc-length-and-is-exact-where-a-ruled-spans-kind-holds-it.md)
  and [ADR-0129](0129-explicit-parameters-place-open-smooth-loft-sections.md)
- Reference trees read: Open CASCADE `BRepFill_CompatibleWires`,
  `BRepOffsetAPI_ThruSections`, `AppBlend_AppSurf` and `Approx_BSplComputeLine`.
  Gym ADR-0026 records the two-section comparison.

## Context

Two pinned BenchCAD helical gear first lofts have 196 line segments per
loft section. Drawing-order Arris lofts pass Full but differ in volume from
their CadQuery prefixes by 10.2% and 8.8%. The [oracle rail witnesses](../../tests/fixtures/loft/benchcad-helical-gear-fidelity/README.md)
recover winding-preserving start indices `[0, 169]` and `[0, 169, 0]`.
Every side of the three-section loft reaches its middle section at `v = 0.5`.

## Decision

For this diagnostic replay, use two or three single, closed, straight-sided
outlines with the same vertex count and a resolved corner at every vertex.
Their directed planes are parallel within model tolerance, with successive
stations separated by more than the linear tolerance in one direction.

Keep the first outline's drawn start and winding. Pair each succeeding
outline to the preceding aligned outline. Use the first section's frame
to compare their vertices, subtracting the lateral coordinates of each
wire's length-weighted centre. A candidate is a cyclic start and either
winding. Its score is the mean Euclidean distance of the paired vertices,
including the separation normal to the planes. The candidate with the
lowest score wins if its gap to the second score exceeds the model's
linear tolerance. Otherwise return `LoftCorrespondenceError` naming the
loft section and the candidates within the tolerance, ordered by drawn
start and forward winding first. A distinct rail choice in a symmetric body
can have the same measures. The aligned ordering changes only where each
wire starts and the direction in which it is walked.

Pass the original placed vertices in the chosen order to `Sketch.loft`
in smooth mode. For three sections, let `D₀` and `D₁` be the lengths of
the two chord vectors between consecutive aligned polygon pole arrays.
Each length is the square root of the sum of squared distances between
corresponding placed vertices, with the first vertex counted twice as
the terminal pole of the concatenated wire. Use the explicit parameters
`[0, D₀ / (D₀ + D₁), 1]`. Two sections use the smooth loft's default
parameters. `Sketch.loft` handles profile validity and the conditioning
of explicit parameters as in ADR-0129.

## Consequences

- The asymmetric controls give middle `v = 0.34297762356626493` with
  the original first vertex and `0.34351089262133233` when the first
  start shifts one position. Independent samples of every oracle rail
  match both choices. Shifting or reversing later outlines and applying
  one rigid motion preserve the correspondence in world geometry.
- The square-to-diamond controls cover an exact tie and a perturbation
  on each side of the score-gap limit. All have checker-valid lofts with
  the oracle's explicit pairing.
- Correspondence and parameter choice are inputs to the existing loft API.
  The diagnostic adapter lives with the replay fixtures. Gym's production
  reach and the kernel's native format and provenance rules stay as before.

## Alternatives considered

Nearest-start and least-squares pairing select the same shifts on the
two prefixes. The equal-edge branch of the oracle compares the distances
of all vertices after lateral centring. Counting each closed-wire vertex
once would give `v = 0.34208770411816597` on the asymmetric control, and
using the sum of individual distances would give `0.34197291742475205`.
Both coincide with the correct station for the symmetric pinned triple.
