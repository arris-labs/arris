# Cadrille curved sketch union checker

- Status: Open
- Raised by arris-gym on 2026-12-18 against arris 0.14.0

A reduced Cadrille SFT prediction extrudes one arc and three line segments
and unites that prism with a disjoint cylinder. CadQuery 2.3.0 with
OCP 7.9.3.0 reports two valid solids and a volume of
39,795.90041033575 mm³. Arris 0.14.0 identifies self-intersecting loops
on faces f0 and f1, and intersections of f2 with f3 and f5 away from
shared edges. Importing the oracle's STEP independently reports
`the STEP solid #60 fails the full check`.
[Reduced program and oracle report](../../../arris-gym/tests/fixtures/regression/cadrille-sft-296-sketch-union/)

From the arris-gym root, run
`uv run --locked --offline pytest -rx tests/test_regression.py -k cadrille-sft-296`.
The strict xfail requires the program to pass the checker and agree with
the oracle. The source is SFT prediction 296 on the CAD-Recode validation
split. [CC-BY-NC-4.0](https://creativecommons.org/licenses/by-nc/4.0/) ·
[Capture attribution](../../../arris-gym/tests/fixtures/cadrille/README.md)
