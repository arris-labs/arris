# CAD-Recode STEP readback and contact classification

- Status: Open
- Raised by arris-gym on 2026-12-13 against arris 0.14.0

## Evidence

On both x86-64 and aarch64, five of the 968 validation references
expose two kinds of STEP failure. Four reduced STEP files and their
oracle reports live in arris-gym. The files derive from CAD-Recode
under CC-BY-NC-4.0.
[Counts and attribution](../../../arris-gym/docs/reports/cadrecode-validation-references.md)

- Stems 47 and 402 agree with the oracle when built directly. Their
  STEP imports fail with `Topology` on an open loop. The reductions
  isolate an arc profile and a tangential join. Each should import
  as one checked solid with the oracle volume, area, centroid and bounds.
  [Readback fixtures](../../../arris-gym/tests/fixtures/regression/cadrecode-step-open-loops/)
- The contact query on stems 394 and 461 returns `OpDegenerateError`.
  On stem 81 it returns `OpUnsupportedError` for a cylinder surface and
  a line curve. The two reduced pairs have zero distance and zero
  intersection volume. Both should classify as touching. Gym excludes
  touching pieces from compound targets.
  [Contact fixtures](../../../arris-gym/tests/fixtures/regression/cadrecode-compound-contact/)

## Suggested checks

Exercise the reduced STEP bytes directly under the kernel's import
and contact tests. Recheck the two open loops against their recorded
measures and the two contacts against the recorded geometric evidence.
From the arris-gym checkout, run
`uv run --locked pytest -rx tests/test_cadrecode_reference_regressions.py`
to see all four strict expected failures.
