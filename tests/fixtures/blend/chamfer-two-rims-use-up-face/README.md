# Overlapping chamfers on an annular face

The [Rust fixture](fixture.json) and its
[follow-on cut](../chamfer-two-rims-use-up-face-then-cut/fixture.json)
test the blend-too-large refusal on a ring with a 4-wide annulus. The
[Python tangency tests](../../../../crates/arris-py/tests/test_tangency.py)
also exercise the Gym reduction. They drill a radius-1.635 bore through
a radius-3.84 cylinder of height 8, then select both rims of its top
annulus. The distance 1.1025 makes the two contacts meet. At 1.51 they
overlap by 0.815. Both distances return `OpDegenerateError` with the
blend-too-large reason, the rim edges and their shared face, in both
selection orders. The native model bytes are identical across each
refusal. The 1.55 × 0.93 through-keyway centred at (0, 1.635) is never
called after the overlap.

## Analytic controls

With outer radius `R`, inner radius `r` and height `h`, the stock has
volume `π (R² − r²) h`, area `2π ((R + r) h + R² − r²)` and
centroid at height `h/2`. At chamfer distance `d = 1.0` the top
annulus retains a band of width `R − r − 2d = 0.205`. Pappus's
centroid theorem, applied to the two triangular meridian sections,
gives removed volume `ΔV = π d² (R + r)`, with centroid at height
`h − d/3`. Subtract its moment from the stock moment to get the new
centroid. The two bevels reduce the area by
`2π (R + r) d (2 − √2)`.

| Body | Volume | Area | Centroid |
|---|---:|---:|---|
| Drilled stock | 303.4118768910486 | 351.056485677228 | (0, 0, 4) |
| Chamfered at 1.0 | 286.2116571126445 | 330.90517473644564 | (0, 0, 3.779647435897436) |

Both bodies have one shell and genus one and pass Full with zero
violations and unchecked rows before and after native read-back.

## Pinned Gym reduction

The [frozen oracle report][oracle] at Gym
`fe5a8446823e3e9d144b012dd5b1fc7a4d59708e` records CadQuery 2.3.0
and Open CASCADE 7.9.3.0 returning `invalid`
(`BRepCheck_Analyzer: shape is not valid`). Its full program SHA-256
is `bf8c15b5d89bcb29e32a312a8bdc48cbb8a361039012e64e8dec0949e4e04c93`.

The regression passes all five executions with `--runxfail` on the
release-mode Arris wheel from `4aae6a2319729837f8a6ffb7db47100a2d67ac61`
(SHA-256 `37727e1dd2c4710bed8c0150455308f329780783e0123b23d94227ea2ccffeca`).
The Gym sandbox stock ending at `.hole(3.27)` passes Full after native
read-back. The prefix ending at `.chamfer(1.51)` (SHA-256
`a142c1ea556d749a07b55e1e111046e96b2ab65dba444aead498c4e3eb4766af`)
and the full program each return the same `OpDegenerateError` for the
blend with handles `+e6`, `+e1` and `+f7` and no result body.

[oracle]: https://github.com/arris-labs/arris-gym/blob/fe5a8446823e3e9d144b012dd5b1fc7a4d59708e/tests/fixtures/regression/cq-through-keyway-after-overlapping-chamfers/oracle.json
