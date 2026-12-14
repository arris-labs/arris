# Kernel failures on the BenchCAD compound target replay

- Status: Accepted (focused kernel investigations); compound measures are [complete](../ROADMAP.md#benchcad-compound-measures). Torsion spring containment is complete; variant replay and worm screw sections remain open.
- Raised by arris-gym on 2026-12-13 against the published 0.14.0 wheel

## Evidence

Gym checked the same 827 frozen BenchCAD compound STEP targets with a
600 s replay deadline and its usual 512 MiB step worker address-space
limit. That run completed all 827 jobs. All 742 targets that had
completed at the local 5 s deadline produced the same canonical rows.
The [allocation investigation](../ROADMAP.md#torsion-spring-interference)
found 51 crashes on the released wheel. All three frozen reproductions
now return named refusals within the worker limit. The remaining 48
variants need current-main replay. The worm screw section failures remain open.
[Gym calibration](../../../arris-gym/docs/reports/benchcad-compound-step-targets.md#deadline-calibration)

- **Worm screw section queries.** Four exports return `OpInternalError`
  from a NURBS/cylinder section query whose turning points cannot be
  told apart. `worm_screw_016605_s20260505` takes 139.114 s locally,
  260.603 s on x86-64 CI and 205.626 s on aarch64 CI before the refusal.
  The local `worm_screw_011347_s20260505` takes 383.206 s and returns
  `OpDegenerateError` naming a tangent contact (`+f0`, `+e2`, `+f3`).

## Investigation

Reduce the worm screw section to the NURBS and cylinder faces involved.
Measure whether a determinate section or a specific geometry refusal is
possible. Replay the remaining 48 spring variants on current main under
the same budget and record named refusals, crashes and deadlines.
[Separation cost](https://github.com/arris-labs/arris-gym/blob/e9659b886354243a2042271335a1b11eaf122727/docs/reports/benchcad-compound-step-targets.md#interference-work-budget)

## Reproduction

From the locked arris-gym checkout, run the focused replay and strict
assertions using the attributed BenchCAD STEP fixtures.
[Exact commands and frozen inputs](../../../arris-gym/tests/fixtures/regression/compound-target-kernel-failures/)
