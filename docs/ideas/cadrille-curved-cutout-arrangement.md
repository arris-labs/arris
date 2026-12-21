# Cadrille curved cutout arrangement

- Status: Open
- Raised by arris-gym on 2026-12-18 against arris 0.14.0

A reduced Cadrille SFT prediction extrudes a profile with one arc and a
circular hole. CadQuery 2.3.0 with OCP 7.9.3.0 reports one valid solid
and a volume of 15,949.745473277442 mm³. Arris 0.14.0 returns the native
internal error `kernel bug: the face arrangement is not a subdivision:
a cycle of f0's arrangement does not turn once`.
[Reduced program and oracle report](../../../arris-gym/tests/fixtures/regression/cadrille-sft-779-curved-cutout/)

From the arris-gym root, run
`uv run --locked --offline pytest -rx tests/test_regression.py -k cadrille-sft-779`.
The strict xfail requires agreement with the oracle. The source is SFT
prediction 779 on the CAD-Recode validation split.
[CC-BY-NC-4.0](https://creativecommons.org/licenses/by-nc/4.0/) ·
[Capture attribution](../../../arris-gym/tests/fixtures/cadrille/README.md)
