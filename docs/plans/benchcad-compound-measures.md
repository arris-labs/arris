# Plan: benchcad-compound-measures

- Started: 2026-12-14
- Size: Large (ADR-0143, unproven numerical mechanism in a shared query and four independently verifiable steps)
- Milestone: [Beside the cycles](../ROADMAP.md#benchcad-compound-measures)
- Idea: [benchcad-compound-target-kernel-failures](../ideas/benchcad-compound-target-kernel-failures.md) (compound measures absorbed)

## Goal

Combining the separated BenchCAD components preserves their volume, area,
volume-weighted centroid, padded bounds and counts through Gym target admission
and native readback. The original chamfered plates also meet their independent
closed-form volume, separately and combined. Preserve the existing single-body
measurement contracts and verify the inertia tensor about the resulting centroid.

[Baseline, replay and pinned bytes](../evidence/benchcad-compound-measures/README.md)
record four failures on local main. Start with fixed-face reference sweeps and
the hollow-tube coordinate control. Stop before choosing a design if the bounded
diagnostic cannot distinguish reference sensitivity from integration or trim
error, or cannot justify a path to the independent accuracy bound.

## Non-goals

Spring variant replay, worm screw sections, separation speed, sphere import,
tangency policy, checker or STEP sewing policy changes, Gym tolerance or reward
changes, new surface-property semantics and a full 827-target campaign.

## Design deltas

- [Queries §Mass properties](../architecture/queries.md#mass-properties) will
  describe the verified treatment of tolerance-closed boundaries, local
  integration references and signed moment reduction. On the baseline, volume
  and first moments share a vertex-box reference and second moments use the
  body centroid.
  With nonzero net oriented area, changing the reference by `d` changes the
  volume flux by `−d · ∫n dA / 3` for fixed trims. Measure this relation and
  the first-moment sensitivity before choosing a correction.
- Keep the existing public `mass_properties(&Model, Body, &Control) ->
  Result<MassProperties, OpError>`, fields, inertia convention and Python
  bindings. Keep the existing crate dependency direction. Reuse checker
  topology where needed without making successful measurement depend on a new
  Full proof. [Data model B1/B2](../DATA-MODEL.md#invariants) supplies shell/lump
  semantics, including cavities and touching lumps. Preserve effective
  body/shell/face orientation and face-use multiplicity.
- If local integration is selected, carry signed moments in local frames,
  account for negative cavity contributions before positive-volume validation,
  and rebase moments and inertia deterministically with compensated reduction
  and the parallel-axis theorem. Avoid subtracting large world-coordinate
  moments for distant pieces or nearly cancelling solid/void volumes.
  Reuse one caller meter for added work, with typed failure and no partial result
  on interruption or exhaustion. Keep area and surface-property contracts.
- Record the chosen law, error bounds and rejected explanations in an ADR
  after the probe. Any shared quadrature or topology change requires evidence
  of its reach and continuity before landing.

## Steps

**[1]** routine, **[2]** careful, **[3]** unproven.

- [x] **[3]** Diagnose on the pinned local baseline. Run the evidence replay
  and instrument identical oriented face uses at component, combined and
  translated references. Compare measured volume shifts with net oriented area
  and record first-moment shifts, face/shell residuals, and trimmed-boundary
  mismatch against stored tolerances. Compare tighter quadrature on the same
  trims and the original versus coordinate-snapped plates, including one plate
  plus a native box. Check both combined and component absolute errors.
  Cap each input/variant at 512 MiB and 600 s, one run per variant and at most
  two reference offsets beyond the existing references. Record any timeout
  or ambiguous result and stop if neither the mechanism nor an accuracy
  path is discriminated.
- [x] **[2]** Pin desired regressions under `tests/fixtures/regression/`.
  Preserve source attribution and hashes. Use original bytes or demonstrate
  that a reduction retains the oriented trimmed faces and reproduces the
  failure. Record independent OCCT per-solid properties and summed volume,
  first moments and shifted inertia, with fixture tolerances justified by
  stored geometry. Use closed forms for the plates and analytic controls;
  document any OCCT disagreement under ADR-0015/0073 before choosing a law.
  Assert desired outcomes and mark reproduced failures ignored with reasons.
  The [fixture record](../../tests/fixtures/query/benchcad-compound-measures/README.md)
  retains all four original archives and the two plate controls.
- [x] **[3]** Record the ADR and land the verified correction through
  `mass_properties`. Enable and promote the fixtures with their oracle
  records. Exercise translated and reordered components, a sealed cavity
  with an off-centre void, legal touching lumps, reversed effective use
  orientations, periodic trim charts, and tolerance gaps. Check analytic
  signed moments and inertia, existing invalid-body behavior, and typed
  cancellation/work exhaustion through the public query. Run the pinned
  four-case replay and closed-form comparison in this commit.
- [x] **[1]** Record final isolated Gym admission and Rust continuity results
  with the verified candidate SHA, budgets, oracles and exact commands.
  Review any changed measures outside the four witnesses against fixture
  tolerances and their oracles before retirement.
  [Candidate verification](../evidence/benchcad-compound-measures/README.md#candidate-verification)

## Acceptance

- Verify the original four compressed archives against
  [SHA256SUMS](../evidence/benchcad-compound-measures/SHA256SUMS) at Gym
  `e9659b886354243a2042271335a1b11eaf122727`. Run the linked release-extension
  replay at the candidate. Require Full with zero unchecked rows, all pairs
  apart, and Gym ADR-0048 preservation for both combined and readback
  against component measurements. Keep the existing `1e-12` relative
  volume/area and coordinate-floor centroid/bounds comparisons and exact
  material/shell counts.
- With that same extension available to both Gym workers in a scratch pinned
  checkout, run `uv run --locked --offline --no-sync pytest --runxfail
  tests/test_benchcad_compound_replay.py -k test_compound_target_preserves_measures`.
  Add `hollow_tube_013566_s20260505` to that test’s parameter list in the scratch checkout and require
  `Status.OK`. Keep the 512 MiB worker cap, the 600 s diagnostic budget,
  and Gym's calibrated 1,800 s shared deadline for its isolated tests.
  Run `test_combination_and_readback_preserve_closed_form_geometry` and
  `test_nonidentity_ancestor_is_already_applied_to_the_descendant_body`
  in `tests/test_benchcad_compound_geometry.py`. Run the pinned
  C1 single-solid target through `Sandbox.read_target` and compare its
  status and measures to the baseline. Use a selector that excludes
  unrelated expected failures when using `--runxfail`.
- Compare each original plate to `57022.160107 mm³` and both combined and
  native readback to `114044.320214 mm³`, using the dimension-derived chamfer
  formula and Gym's existing relative `1e-12` closed-form assertion.
  Run `test_step_combination_preserves_the_hollow_tube_plate_volume` with
  `--runxfail`. The two independent comparisons must both pass.
- Run `cargo nextest run -p arris-ops --test measure` and the enabled
  fixture tests with their recorded oracle comparisons. Include the
  existing randomized boxes/cylinders and run
  `cargo nextest run -p arris-ops --lib -E 'test(a_body_far_from_the_origin_measures_to_its_closed_form)'`;
  exercise the public-query interruption and numerical cases from step 3.
  Run the affected corpus and repository verification before retirement.

## Docs to update on completion

- Queries §Mass properties, the new ADR and measure rustdoc describe the accepted law.
- Update ROADMAP, the backlog finding, AGENTS.md current state and CHANGELOG Unreleased.
  Keep the original baseline and link the accepted measurements.
- Update DATA-MODEL only if the probe establishes a new measurement dependency
  on a representation invariant. No new glossary term is planned.

## Open questions

- Settled by the [bounded diagnosis](../evidence/benchcad-compound-measures/README.md#fixed-face-uses-and-trim-diagnosis).
  The reference-shift laws account for compound volume and first-moment drift.
  Fixed-trim quadrature refinement leaves the plate error unchanged. Signed
  shell-local reduction addresses preservation, and cap-aligned flux of
  the original plate trims meets the independent volume bound.
- Settled in [ADR-0144](../adr/0144-measure-volume-and-moments-in-shell-local-frames.md).
  Cap-aligned flux of the original planar trims meets the independent
  plate bound when the side supports and projected line or affine-spline
  boundaries certify the prism. Other shells use their own local
  reference and the existing divergence fields and quadrature.
