# Idea: smooth loft through tilted circles

- Raised: 2026-12-08
- Consumer: arris-gym on arris 0.13.0
- Source: Matched Luna prediction for BenchCAD Vision2Code
  `venturi_tube_002867_s20260505` (BenchCAD CC-BY-4.0, prediction under
  OpenAI API terms). The frozen program SHA-256 is
  `aec818f15f5bb2bd4a2bbc62678b85d497bb1c80d1bc44c9c525ac1724f98add`.

The prediction cuts two smooth eight-section lofts to make a hollow tube.
On the pinned wheel both operands already differ from the locked oracle.
The first three outer circles reproduce the discrepancy with one smooth
side and two planar caps, before any Boolean. Gym has deferred admitting
the CadQuery factory for this program. Gym's
`docs/ideas/solid-makeloft-luna-venturi.md` at `bdf739e` records the full
replay context.

```python
from arris.build import Sketch, Workplane

sections = (
    ((-0.43, -0.07, 0), (0.75, -0.18, 0), 0.105),
    ((-0.3994860799999999, -0.07570496, 0), (0.775344, -0.106272, 0), 0.105),
    ((-0.25137056, -0.06995072000000001, 0), (0.863256, 0.149472, 0), 0.075),
)

profiles = [
    Workplane.of(origin, normal, x_axis=(-normal[1], normal[0], 0)).circle(radius)
    for origin, normal, radius in sections
]
result = Sketch.loft(profiles, kind="smooth")
```

The Gym worker checks the compact Arris program and reproduces the body
digest of the three-section prefix
(`a34bb5641960dda0d8eee5127eb61487f202a94ce485372f46d90d0493f6ca69`).
For the oracle, use each same tuple as
`cq.Workplane(cq.Plane(origin=origin, normal=normal)).circle(radius).val()`
and pass the resulting ordered wires to `cq.Solid.makeLoft(wires)`.
The CadQuery 2.3.0 / OCP 7.9.3.0 worker reproduces the prefix's STEP
data digest
(`2cf21e9854d05f5798b35b6b6fc7083a558691f72737f1224783513c76528613`).
Both results have one solid and three faces.

| Measure | Arris 0.13.0 | Locked oracle |
|---|---:|---:|
| Volume | 0.005306557681738822 | 0.005282361577924689 |
| Area | 0.16354284063617336 | 0.1632128206476805 |
| Y centroid | −0.08280089142505975 | −0.08256584871992348 |
| Lower Y bound | −0.20240249059589877 | −0.1821274197766638 |
| Upper Z bound | 0.10799957200762038 | 0.10527181534636057 |

With the first two circles, the largest reported bounds gap is about
1e−7 and the relative volume gap is about 3.43e−7. With three circles
those gaps grow to about 0.0202751 and 0.456%, respectively. The
eight-section outer loft reports a maximum bounds gap of 0.0477884
and a relative volume gap of about 0.151%. The positive and negative
Y bounds and the Z extents should be compared against a tight enclosure
of each kernel's own surface to distinguish a bounds query discrepancy
from a difference in surface geometry.

Replay the reduction with the release containing explicit section
parameters and bounded refinement. First verify circle correspondence
and recover the oracle's middle section parameter. Then test the same
parameter through ADR-0129 and evaluate the envelope under ADR-0130.
The measurements here are against the pinned 0.13.0 wheel. The prior
explicit-parameter and tight-bounds controls cover different geometry.
[Explicit parameters](../adr/0129-explicit-parameters-place-open-smooth-loft-sections.md) ·
[Bounds refinement](../adr/0130-certify-bounded-refinement-of-the-python-tolerance-envelope.md) ·
[Existing Gym controls](../../tests/fixtures/loft/gym-explicit-loft-validation.md)
