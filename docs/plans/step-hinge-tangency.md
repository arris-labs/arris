# Plan: step-hinge-tangency

- Started: 2026-12-16
- Size: Large under ADR-0143. Recovering a bounded contact may require a
  geometric proof shared with booleans. Fresh agent per step and retirement.
- Milestone: [STEP hinge tangency](../ROADMAP.md#step-hinge-tangency), beside the cycles
- Idea: docs/ideas/benchcad-compound-step-sphere-and-tangency.md (hinge absorbed)

## Goal

Both frozen plate/tube pairs return `Touching { contact: Contact::Curve, .. }`
through the public interference query, including Gym's original operand order.
This corrects one wrong dimension and resolves one refusal in a single hinge
workflow. Gym still excludes touching pieces from compound admission.

At Arris `3305d583efbf9d0b4befcada8b862fe6dd348108` the release binding
returned point for end (#45, #324) and `OpUnsupportedError` for middle
(#324, #841), plane +f0 against line +e20. A fresh hollow cylinder against
a box returned curve. All six operands passed Full without unchecked pairs.
Reuse this three-case probe, 30 s per case, to localize the first divergence.

## Non-goals

Sphere vertex loops, general STEP healing, other contact families, Gym
policy, interference speed and changes to boolean material selection.

## Design deltas

- [Queries §Distance and §Interference](../architecture/queries.md#interference),
  ADR-0054 and ADR-0055 §§2,6. Preserve
  `ops::query::interference(&Model, Body, Body, &Control) -> Result<Interference, OpError>`,
  `Interference::Touching`, `Contact`, `interference_many` and Python signatures.
  Keep distance's deterministic witness, scratch common, overlap and face
  precedence, cancellation and typed failures outside proven cases.
- Trace `query/interference.rs` through distance, `common_probe` and its
  sections, contacts, blocks and positive-length images. Repair the first
  lost witness in its owning layer. For an empty common require a bounded
  curve on both trimmed faces. Two close endpoints or tangent supports
  alone cannot prove curve contact. Preserve isolated point contacts.
- [Booleans §Paves, section edges and chart tolerances](../architecture/booleans.md#paves-section-edges-and-chart-tolerances)
  and [Data model §Seams and closed faces](../DATA-MODEL.md#seams-and-closed-faces)
  and [§Tolerances](../DATA-MODEL.md#tolerances). Respect written edge uses,
  trims, holes and entity tolerances. Distinguish split cylinder faces from
  a single periodic seam. Keep imports in facade tests and query logic in
  arris-ops. No new dependency, tolerance floor or public contract.

## Steps

Grades set delegated tiers. **[1]** routine, **[2]** careful geometry within
a known design, **[3]** unproven algorithm or bound.

- [x] Step 1 **[2]** — Pin both exact STEP reductions under
  `tests/fixtures/regression/` with attribution, analytic ruling intervals
  and Open CASCADE distance and common-volume records. Register desired,
  initially ignored `step_hinge_tangency` corpus assertions and a passing
  primitive control. Trace the three calls in scratch. Record the first
  stage losing the end interval and the origin of the middle refusal.
  Stop at those stages. If the baseline differs, check bytes, order and
  loaded extension before changing scope. Escalate a reader defect for rescoping.
- [x] Step 2 **[3]** — Correct the end dimension first. Prove the retained
  interval from the step 1 evidence, recording any new geometric rule and
  its limits in an ADR. Move passing fixtures to query and enable them.
  Exercise both operand orders, equivalent cylinder charts, endpoint-only
  contact, a trimmed-away ruling and a gap above tolerance. Verify Full
  on new controls, run the focused suites and replay Gym for both rows.
  Include the middle row here if the same repair clears it.
- [x] Step 3 **[3]** — If middle still refuses, resolve the diagnosed
  plane/line case within its proven trim domain. Keep a negative control
  outside that domain and preserve unrelated refusals. Document any new
  proof in an ADR. Promote the middle fixture and repeat step 2 checks.
  If already cleared, retire this step by citing step 2 evidence.
- [ ] Step 4 **[2]** — Verify the public pair and many-body queries,
  deterministic retry after budget interruption and unchanged operands.
  Record final results, archive hashes and reproduction in the fixture README.
  Run all acceptance checks. Each behavior change carries its Unreleased
  bullet in the same commit.

## Acceptance

Use [Gym's reductions](https://github.com/arris-labs/arris-gym/tree/f5fb759f4c569a38c156120e40a43469b94bbb77/tests/fixtures/regression/step-hinge-tangency)
of BenchCAD code_gen `hinge_000013_s20260506` at
`5919f578ab09ec283603a082fab07c7639ab56eb` (CC BY 4.0). Preserve the
decompressed STEP bytes. From the pinned Gym checkout verify the archives.

```sh
(cd tests/fixtures/regression/step-hinge-tangency && sha256sum --check --strict <<'HASHES'
fbb03cb30a7caf75442bcbac1463e79fcf3e91592749cfa8186bdd423d3ea79a  end.step.gz
c2be52217f671b99b6769685c34f0f8f37b4fb8a611db344b95ecd1093b82cfc  middle.step.gz
HASHES
)
```

The plate ends at x = 28.465 − 5.23 = 23.235 mm. At y = 0 the outer
ruling spans z in [14.521, 37.761] for end and [−11.621, 11.619] for
middle. Verify these intervals against the actual trims. The closed form
determines dimension. Cross-check zero separation with OCCT DistShapeShape
and zero shared volume with Boolean Common and volume properties.
For the control use the box from (−23.235, −1.45, −40.665) to
(23.235, 1.45, 40.665) and the end cylinder along +Z at (28.465, 0)
with a radius 2.615 through-bore extended 1 mm at both ends.

Require clean Full live and after native read-back, curve in both orders
and a witness on both operands within model tolerance. Preserve existing
point, face, apart, overlap and containment verdicts. From Arris run

```sh
cargo nextest run -p arris --test corpus -E 'test(step_hinge_tangency) | test(query_interference_)'
cargo nextest run -p arris-ops --test interference --test interference_prop --test cancel
```

From pinned Gym use a scratch interpreter with locked dependencies and
the candidate release wheel. Confirm workers inherit it. Both strict rows
must pass at acceptance. Record any remaining refusal separately at step 2.

```sh
"$PYTHON" -c 'import arris._arris; print(arris.__version__, arris._arris.__file__)'
"$PYTHON" -m pytest --runxfail -q tests/test_benchcad_compound_geometry.py -k step_hinge_tangency
```

## Docs to update on completion

Update Queries §Interference and the affected boolean section if changed,
the roadmap milestone, hinge control links and AGENTS.md current state.

## Open questions

*Settled in step 1:* Both pairs reach `contact_curve` with the full
23.24 mm ruling. Each interval is rejected at the single-use boundary
of each split cylinder face. Middle also refuses later in selection
when the plate sample lands on that shared edge. See the
[trace and oracle](../../tests/fixtures/regression/step-hinge-tangency/README.md).

*Settled in step 2:* [ADR-0147](../adr/0147-count-a-tangent-ruling-on-a-cylinder-trim.md)
retains the boundary interval for the empty common. The release wheel
passes Gym's strict end row. Middle still refuses at selection on
`+f0` against `+e20`, so step 3 is required.

*Settled in step 3:* [ADR-0148](../adr/0148-classify-a-plane-at-a-split-ruling.md)
classifies the plate sample outside using both written cylinder trims.
Public and scratch common use the same classification under ADR-0055 §2.
The selection table stays unchanged. Both strict Gym rows pass.
