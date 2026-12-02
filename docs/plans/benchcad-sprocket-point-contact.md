# Plan — benchcad-sprocket-point-contact

- Started 2026-12-02
- Milestone [C15](../ROADMAP.md#c15--benchcads-remaining-pinned-boolean-faults)
- Selection follows [ADR-0117](../adr/0117-extend-continuous-flow-through-c15.md)

## Goal

The pinned BenchCAD double-simplex sprocket and an Open CASCADE-backed
reduction build, pass Full with zero unchecked rows after native
read-back, and agree with the oracle. The 39 C14 programs, cable-routing
panel and dovetail retain their acceptance verdicts.

## Non-goals

- Other sprocket programs, general blend or boolean coverage, and the
  measured C15 deferrals. The 968 CAD-Recode programs and the real-part
  and script corpora run at the shared checkpoint.

## Design deltas

- The opening replay reports `OpInternalError`. The pinned fidelity
  message, “the contacts on the shared face through one point was not
  found”, appears in the blend miter and junction paths. The source census
  has four chamfers, two unions and a hole. Identify the first failing
  public call and the exact diagnostic branch on the locked runner.
- For a blend failure, record the selected edges, joint vertex and
  incident faces, the contact curves and bounded parameters, the
  shared-face chart, and the linear and angular tolerances used. Check
  whether a unique crossing exists in the relevant ranges and whether
  both computed contacts meet there. Trace any mismatch to the first
  incorrect construction, branch selection or trim. If the first failure
  is in a boolean, trace its face pair and paves from contact detection
  through arrangement and result selection.
- Fix the first incorrect decision within the existing public Rust and
  Python operation contracts. No public type, signature, crate boundary
  or format changes are planned. Use incident tolerances, preserve
  deterministic topology and provenance, and keep typed refusals for
  genuinely unsupported geometry. If the evidence requires a new
  acceptance or refusal rule, settle and record it before changing code.
  [Operations](../ARCHITECTURE.md#operations) ·
  [Tolerances](../DATA-MODEL.md#tolerances) ·
  [Provenance](../DATA-MODEL.md#provenance) ·
  [Miter](../adr/0044-a-miter-of-unequal-dihedrals-is-two-pieces.md) ·
  [Dihedral tolerance](../adr/0045-a-blended-edges-own-dihedral-is-read-at-the-edges-tolerance.md) ·
  [General Fuse](../adr/0004-booleans-by-general-fuse-over-coedges.md)

## Steps

**[1]** routine, the design and tests are mechanical. **[2]** careful,
a geometric or numeric case within a given design. **[3]** unproven,
the robustness or bound of an algorithm must be established here.

- [x] Step 1 **[3]** — Replay the pinned program on the opening baseline
  and the current tip. Use [inspect](../../.agents/skills/inspect/SKILL.md)
  to isolate the first failing call, check its input at Full, and reduce
  the failure through that public entry point. Commit the ignored fixture
  `regression/benchcad-sprocket-point-contact` with the desired result,
  independently built oracle values and the reproducing trace.
- [x] Step 2 **[3]** — Fix the evidenced contact decision and promote the
  fixture to `blend/` or `boolean/` according to the failing operation.
  Check the adjacent cases and interruption through the public operation.
  Record any new geometric rule in an ADR and add the consumer-visible
  Unreleased entry in this commit.
- [x] Step 3 **[2]** — Replay the 42 pinned BenchCAD programs with the
  candidate wheel. Record identities, Full reports and fidelity verdicts
  in the fixture README, and update the finding with the results.

## Acceptance

- Trace the prefix on Arris `263156f1`, locked Gym `fe5a8446`, then repeat
  at the plan's starting tip `dbdf0798`. Verify the source hash below.
  The regression must reproduce the same diagnosed fault before the fix.
  Record the Open CASCADE volume, area, centroid, counts and point classes
  for the reduction. Include a probe on the changed boundary and probes
  on either side where the oracle can distinguish them.
- Require Full with zero unchecked rows on the reduction's operands and
  fixed result, including result native read-back. Compare repeat runs
  for deterministic body and provenance, and check contact and retained
  face origins. Exercise one common rigid pose and bracket any changed
  tolerance decision with a crossing and a non-crossing case. Where
  periodic supports take part, test equivalent chart translates.
  Interrupt the changed path by budget and caller poll and verify the
  input model and next ids are preserved.

  Run the historical red at `296c7358`, where the reduction is still an
  ignored regression.

  ```sh
  ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus \
    --run-ignored only -E 'test(=regression_benchcad_sprocket_point_contact)'
  ```

  Run the promoted test and the neighboring coverage on the fixed tip.

  ```sh
  ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus \
    -E 'test(=blend_benchcad_sprocket_point_contact)'
  ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus \
    -E 'test(/^(blend|boolean)_/)'
  cargo nextest run -p arris-ops --test chamfer --test boolean \
    --test boolean_prop --test cancel_prop
  ```

  The corpus includes the unequal-dihedral miter, three-chamfer roof
  fan and overhang-tip chamfer, plus the point-touch bucket and dovetail
  controls. Step 2 records which controls exercise the diagnosed branch.
- Build the wheel with `maturin build --release --locked` from
  `crates/arris-py` and install it in locked Gym `fe5a8446`. Use the
  [41-row dovetail slice and replay inputs](../../tests/fixtures/boolean/benchcad-dovetail-duplicate-curve/README.md#pinned-41-row-replay)
  plus `double_simplex_sprocket_006913_s20260505`. Extract pinned oracle
  and fidelity archives from Gym `1d577e976`. Run the wheel, fidelity
  and native read-back commands in the
  [42-row replay](../../tests/fixtures/blend/benchcad-sprocket-point-contact/README.md#pinned-42-row-replay).

  Match all 42 source hashes. Repeat with `Sandbox.run_many` to retain
  native bodies and require Full with zero unchecked rows after read-back.
  Keep the 41 prior verdicts and the C14 independent references for the
  seven collars and I-beam `010860`. For the sprocket, hash
  `6bbf8daa9497bf7315cd776eecd76a8bb21c68d9101d97918acebda24dfe5d9f`,
  require one solid and agreement with independent volume
  `48864.3438513468918`, area `15467.4757580886633` and centroid
  `(0, -17.345, 0)`, and with the pinned bounds. Keep pinned volume
  `48936.358448752086`, area `15511.632133944937` and centroid
  `(4.073023113021723e-6, -17.345000000000105, 1.0454205951655115e-17)`
  in the replay record.
  Apply `1e-9` to relative volume and area and centroid distance divided
  by the box diagonal, and `1e-6` to absolute bounds. Record the face count
  alongside the oracle's 1518 faces and explain any representation delta.

## Docs to update on completion

- `docs/ARCHITECTURE.md` §Operations for the proved contact rule. Update
  the relevant data-model section and glossary entry if their guarantees
  change. Write an ADR if the fix introduces a decision.
- Record the reduction and replay in the fixture README, then reconcile
  `docs/BACKLOG.md` §Findings and C15's roadmap at retirement.
- Add the fixing entry under `CHANGELOG.md` Unreleased. Update
  `AGENTS.md` current state with the next action supported by the evidence.

## Open questions

- **Settled.** The first 252-edge cap chamfer fails at
  `blend::miter::read_miter` on e40 and e41. The two cap contacts
  have one crossing inside their ranges. The shared line solve
  `blend::stripe::lines_cross` loses precision in the normal equations
  for the nearly parallel directions. Re-express the solve using
  the cross product of the directions, keeping the linear and angular
  tests. Step 2 exercises wider-turn and collinear public chamfers and
  an oversized chamfer that returns `BlendTooLarge`. Check the
  ordinary unequal-dihedral miter and overhang-tip controls as well.
  The reduction and pinned call use planar charts.
  [Trace and independent oracle](../../tests/fixtures/blend/benchcad-sprocket-point-contact/README.md)
- **Settled.** The maintainer approved the independently integrated
  volume and area for the full program. The locked Open CASCADE build
  reproduces the pinned measurements. The first divergence appears at the
  first chamfer, and writing and rereading its result through STEP moves
  both measurements toward the independent values. The recorded oracle
  values remain in the replay record.
- **Settled.** The maintainer separately approved the independent
  centroid `(0, -17.345, 0)`. The source's transverse half-turn and
  axial reflection fix it. The locked Open CASCADE build reproduces
  the pinned transverse offset, giving a normalized centroid delta of
  `4.148e-8`. The original centroid tolerance and all remaining criteria
  apply.
