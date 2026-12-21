# arris-gym reductions for bounds and tessellation on arris 0.14.0

- Status: Open
- Raised by arris-gym on 2026-12-12 against the published Python wheel
- [Gym replay and pinned data sources](https://github.com/arris-labs/arris-gym/blob/dd7df8d/docs/reports/arris-0.14.0.md#fidelity-replay)

## Tessellation of a checked two-arc cut

CAD-Recode validation stem `394` builds four solids with 19 faces and
agrees with the frozen oracle. Tessellation at the bounding-box diagonal
divided by 200 reports a crossing on face `f13`. The
[reduction](https://github.com/arris-labs/arris-gym/tree/dd7df8d/tests/fixtures/regression/cq-sketch-contact-394)
draws without the detached box. In `render.py` a unit box at Y = −100
changes the chord enough to reproduce the crossing (`MeshFaceError`).
Y = −75 and −110 both draw. The desired result is a mesh for the
checked body at each of these chords.

The fixture derives from CAD-Recode validation revision
`17d554bbc50a23de6cf6a742a3e0ed867f000153` under CC-BY-NC-4.0.

## Bounds of trimmed solids

These reductions isolate the two cohorts in the
[measured deferrals](../ROADMAP.md#tilted-circle-venturi-loft).
Both come from BenchCAD code_gen revision
`5919f578ab09ec283603a082fab07c7639ab56eb` under CC-BY-4.0.
Each fixture includes the construction and the reduced oracle report.

- Two [filleted collars](https://github.com/arris-labs/arris-gym/tree/dd7df8d/tests/fixtures/regression/cq-cross-hole-through-filleted-rims)
  retain loose bounds. The reduced transverse bore leaves the radial
  extrema intact. Z reaches ±8, while the reported box reaches
  ±8.0014879513. Removing the opposite fillet removes the excess.
- Eleven [propeller unions](https://github.com/arris-labs/arris-gym/tree/dd7df8d/tests/fixtures/regression/cq-two-pitched-blades-bounds)
  retain loose bounds. One blade with the hub passes. With two pitched
  blades the minimum X extends 6.0941127878 past the constructed
  −33.75741918928666. The placement of the prism vertices and the
  extrema of the hub determine all six limits.

## Reproduction

Run in arris-gym at `dd7df8d`. Each strict regression asserts the desired
result. The picture check exercises a mesh worker after body validation.

```sh
uv run --locked pytest --runxfail tests/test_picture.py -k sketch_cut_at_a_shared_ruling
uv run --locked pytest --runxfail tests/test_regression.py \
  -k 'cross-hole-through-filleted-rims or two-pitched-blades-bounds'
```
