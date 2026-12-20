# BenchCAD compound separation cost

- Status: Accepted. The impeller and spur gear pair work is complete.
  Spring measures remain open. [Separation replay](../evidence/benchcad-compound-separation-cost/README.md)
- Raised by arris-gym on 2026-12-13 against the published 0.14.0 wheel

## Problem

Gym proves that the pieces of a compound STEP target are apart before
combining them. Its STEP worker shares a 5 s deadline with an
independent worker that reads the combined native body back and runs
the full check. On 827 frozen BenchCAD targets, 70 passed on a Ryzen 9
7950X, 37 passed on an x86-64 CI runner and 42 passed on aarch64 CI.
All 33 targets that passed locally and expired on x86-64 CI had exactly
two pieces. Each needed one `Model.interference` call. Both CI runners
retained the local body hashes and measures on the targets they checked
successfully. [Gym replay and inputs](../../../arris-gym/docs/reports/benchcad-compound-step-targets.md) ·
[CI artifacts](https://github.com/arris-labs/arris-gym/actions/runs/49024601487)

On the Ryzen machine, one `interference` call took 2.21 s for
`impeller_002257_s20260505`, 4.09 s for `impeller_007795_s20260505` and
3.39 s for `spur_gear_000005_s20260507`. That call was in progress when
the deadline expired for `spur_gear_000825_s20260505`. On two torsion
spring inputs, component `mass_properties` calls took 2.33–2.35 s in
total and the full checks took 0.65–0.76 s before the pair call started.
The fast Gridfinity control took 0.003 s for interference. The exact
geometry used by each probe is attributed in the frozen manifest.
[BenchCAD fixture provenance](../../../arris-gym/tests/fixtures/benchcad-compound-targets/README.md#frozen-c2-cohort)

## Remaining investigation

Profile component mass properties separately on the two frozen torsion
springs. Revisit a narrower separation predicate only if the existing
query still dominates the shared deadline after domain reuse. Preserve
contact and containment checks. The [Gym budget probe](../../../arris-gym/docs/reports/benchcad-compound-step-targets.md#interference-work-budget)
changed previously successful admissions to refusals.

## Reproduction

Run the unchanged Gym path at `411c77c` with the locked environment from
the arris-gym checkout. It sends each frozen STEP to a fresh worker and
records per-ID durations, target statuses and worker messages.

```sh
uv run --locked --offline python tools/benchcad/compound_targets.py replay \
  --bundle tests/fixtures/benchcad-compound-targets \
  --out .scratch/compound-separation-cost \
  --stem gridfinity_bin_003403_s20260505 \
  --stem torsion_spring_000709_s20260505 \
  --stem torsion_spring_017852_s20260505
```
