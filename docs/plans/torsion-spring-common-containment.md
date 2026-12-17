# Plan: torsion-spring-common-containment

- Started: 2026-12-17
- Size: Large (ADR-0143). The geometric witness and its numerical limits are unproven.
- Milestone: [Active work](../ROADMAP.md#active-work), beside the cycles
- Idea: docs/ideas/benchcad-compound-target-kernel-failures.md (014759 containment absorbed)

## Goal

Contain one invalid success in BenchCAD spring 014759. At
`c210cded27d8af64b9cb8a42fee3fccd70fe6c49` the file-order common fails
L4 and L5 on f11, native read-back rejects it and interference publishes
2.534297467303131 mm³. Both calls must instead give the same geometric
refusal naming original entities. Preserve overlap on 004860.
[Baseline, conflicting oracle and exact calls](../evidence/backlog/consumer-replays.md#torsion-spring-variants)

## Non-goals

No reconstruction or volume certification, Gym admission, five-second
deadline, new checker policy or changes to L4, L5 or S5. Leave the other
unchecked pairs, 16 arrangement errors and worm screws in the backlog.

## Design deltas

- In `arris-ops/src/boolean`, trace the selected loop through `result.rs`
  to the operand face, oriented pcurves, chart, paves and tolerances in
  `pieces.rs`. Compare [015606](../../tests/fixtures/regression/torsion-spring-interference/overlap/README.md)
  and `unpaved_trim_crossing`. Establish which assumption fails before
  extending any predicate. Check the actual bounded curves independently
  of the checker's polygon. A sampled near miss cannot prove a crossing.
- Guard the earliest proven fault shared by `common` and `common_probe`
  before either publishes a result. Use existing `OpError::Unsupported`
  with the unsupported geometry pair when established. Preserve ordered
  caller IDs through `apart.error`, rollback and scratch isolation.
  ADR-0055 §§2–5 propagates that failure. Empty and ZeroThickness would
  assert touching despite evidence of shared interior.
- Record the criterion, tolerance and work bound in a new ADR and
  [Booleans §Face arrangements and half-edge order](../architecture/booleans.md#face-arrangements-and-half-edge-order)
  or §Boundary contacts and result assembly as the trace dictates.
  [Queries §Interference](../architecture/queries.md#interference) and
  DATA-MODEL §Invariants L4/L5/S5 stand. No public type, signature,
  crate boundary, glossary or binding change. Avoid a global Full pass.

## Steps

**[1]** routine, **[2]** careful geometry within a known design,
**[3]** unproven robustness or bound. One commit each.

- [x] Step 1 **[3]** — Run the linked exact calls on just 014759 and
  004860 under the limits below. Stop on baseline drift, timeout, or
  inability to isolate a fault distinct from the control. Freeze an
  attributed reduction under `tests/fixtures/regression/torsion-spring-common-containment/`.
  Match stored geometry and path to the export. Commit reproducible
  oracle records for both, a passing control and ignored desired refusal
  assertions with exact source IDs. Record the first divergent decision.
- [ ] Step 2 **[3]** — Write the ADR and implement the bounded guard.
  Activate the regression and bless the passing fixture in its area.
  Test a crossing and a nearby valid trim with unequal tolerances,
  endpoint contact and equivalent chart shifts where periodic. Exercise
  exhaustion without a false witness, deterministic cancellation and
  both exact public calls. Run the Gym replay below in this commit.
  Add the Unreleased changelog entry.

## Acceptance

Use x86-64 Linux, the tested release extension in `PYTHON`, and `GYM`
at `c9476b1394fdcba2196576f1a3aa933db5daa5d3`. From Arris run in Bash

```bash
set -e
bundle=tests/fixtures/benchcad-compound-targets
(cd "$GYM/$bundle" && sha256sum --check --strict <<'HASHES'
fc9d9811d32c545068fed9e1477d65295f328968835b1767e6ecd3ff8577c3a5  replay.json
2044bb80e600589d7a8c7d94b3051c68060a6515b786b2abede0a182e2868aa3  exports/torsion_spring_004860_s20260505.step.gz
970dd7c543a697ec563a20a34e5b8dee02f4c6b307bdf9791e459bfe86c3a1ce  exports/torsion_spring_014759_s20260505.step.gz
HASHES
)
cargo nextest run -p arris-ops -E 'test(torsion_spring) | binary(=interference) | binary(=interference_prop)'
(cd "$GYM" && "$PYTHON" tools/benchcad/compound_targets.py replay \
  --bundle "$bundle" --out "$(mktemp -d)/replay" --target-timeout 600 \
  --stem torsion_spring_014759_s20260505 --stem torsion_spring_004860_s20260505)
```

- Repeat the [direct checks](../evidence/backlog/consumer-replays.md#replay-the-frozen-selection)
  on those two exports only, fresh imports per call, 512 MiB and 180 s
  per process. Pin exception class, kinds and IDs from the reduction.
  No body or overlap volume for 014759. Require unchanged input native
  bytes after error or cancellation. Repeat a fixed early tick stop twice.
- On 004860 require zero Full violations live and after native read-back,
  audit provenance, record the single unchecked S5 separately and compare
  interference volume bitwise to common mass properties (baseline
  0.07169612753649379 mm³). Gym under 512 MiB must retain its overlap
  rejection and give 014759 an explicit Arris refusal. No internal errors,
  crashes or timeouts. Repeat the [three original springs and Gridfinity](../../tests/fixtures/regression/torsion-spring-interference/README.md#public-interference)
  including constrained replay, typed entities and 16-tick control.
- Preserve OCCT's empty commons. For each pair record an interior point,
  both original-solid classifications at 1e−7 mm and positive face
  clearance beyond tolerance using the linked classifier and extrema
  method. Independently evaluate the reduced trims in OCCT, recording
  parameter brackets and signed separations against the local bands
  or the equivalent winding evidence. Neither kernel's volume is an oracle.

## Docs to update on completion

Update the owning Booleans section, fixture README, BACKLOG finding and
consumer replay evidence. Replace the active roadmap entry with measured
outcomes, remove the idea's plan link and refresh AGENTS.md current state.

## Settled

Step 1 identifies NURBS face f0 and its NURBS trim e5. Two consecutive
uses of one pcurve cover the section endpoints. OCCT witnesses opposite
orders across the intervening pave. The existing bounded predicate
succeeds over the joined interval. See the [trace and reduction](../../tests/fixtures/regression/torsion-spring-common-containment/README.md).
