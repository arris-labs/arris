# Plan: benchcad-wing-fillet-corner

- Started: 2026-12-05
- Milestone: consumer follow-up beside the cycles, with C16 continuity
- Idea: [BenchCAD prism bounds, chamfer bounds and wing fillet](../ideas/benchcad-turned-prism-chamfer-and-wing-corner.md) (wing fillet absorbed)
- Oracle access: step 1 needs the second-oracle machine if the measured corner
  has no closed form. Obtain its record before choosing a law (ADR-0073).

## Goal

The bored, tapered wing-nut hub accepts the selected constant-radius fillet.
The reduced case and the 114 pinned BenchCAD refusals with valid oracle
bodies build one solid with verified geometry and pass Full before and after
native read-back. The separate missing-trim-edge case builds with independent
geometry evidence or returns a typed geometric refusal at the failed incidence.

## Non-goals

- General blend networks, variable radii, chamfer changes and arbitrary corner patches.
- Recovering a blend on the 12 invalid-oracle controls without independent geometry.
- Placed-prism and chamfer bounds, propeller and knob measure gaps, and gear lofts.

## Design deltas

- [Architecture §Operations](../ARCHITECTURE.md#operations) and the existing
  `fillet` rustdoc describe the supported two-edge join and its refusal boundary.
  Trace `blend/build/make.rs::join_blends`, `blend/junction.rs`,
  `blend/miter.rs` and `blend/ends.rs` to identify the actual dispatch on the
  stored operand. The same `BlendReason::VertexBlend` can come from several paths.
  Compare the valid oracle's stripe boundaries and supports against the
  original corner, including whether the stripes meet on a common ball,
  need a mutual trim, or meet a separate face. ADR-0062, ADR-0072 and ADR-0084
  give existing constructions whose preconditions the comparison must establish.
  Record the accepted law and its bounded domain in an ADR before using it.
- The candidate takes its bounds from the available stripe ranges and entity
  tolerances. Measure contact and pcurve residuals, the join's orientation
  and surviving trim lengths. For a fitted join, bound the fit and preserve
  the boundary incidences and tangencies the oracle evidence supports.
  Preserve the checked assembly path and meter any new search or fit.
- [Data model §Provenance](../DATA-MODEL.md#provenance) records the verified
  ownership of the join. Keep both selected source edges available through
  `generated_pair` for their shared output, record modified trims and
  consumed entities, and audit untouched entities and operand immutability.
- The Rust entry point stays
  `fillet(&mut Model, Body, &[Edge], f64, &Control<'_>) -> Result<(Body, Provenance), OpError>`.
  The Python binding retains its signature and exception mapping. Construction
  belongs in `arris-ops`, using existing `arris-geom` queries and topology
  builders. The crate graph, body format and checker contracts stay as they are.

## Steps

**[1]** routine, prescribed checks. **[2]** careful, geometry within a given
design. **[3]** unproven, establish the algorithm or its bound. The grade
sets the tier in `.agents/tiers.md`.

- [x] Step 1 **[3]** — Reproduce both Gym reductions and the full programs
  `wing_nut_000008_s20260505` and `wing_nut_016440_s20260505` on current
  main. Capture the pre-fillet operands, selected edges, radius, surface
  kinds, incidence, stripe ranges and first refusal. Use `/inspect` on the
  operands and oracle geometry. Commit the valid reduction as an ignored
  Rust corpus fixture with the oracle record and a reproducible cohort
  manifest. Establish the corner law from local geometry and oracle
  boundaries, with the second-oracle record first where ADR-0073 applies.
- [x] Step 2 **[3]** — Build the supported join through public `fillet`.
  Record the law, trim and provenance contract in the ADR. Promote the
  fixture to `blend/` with its blessed dump, audit provenance and Full
  native read-back, and exercise an interruption during the new path.
  Replay the pinned reduction and full `000008` program in this commit.
  Document the behavior and add its Unreleased changelog entry.
- [x] Step 3 **[2]** — Verify changed radii within and outside the measured
  trim reach, a rigid pose and an equivalent periodic chart where the
  stored supports are periodic. Cover reversed edge selection order,
  unequal tolerances and the nearest existing miter, cusp, walked stripe
  and chamfer controls. Exercise the solver's stopping limit and a
  follow-on cut on the filleted solid. Pin each new geometry case to its
  oracle and update the counted cancellation corpus.
- [x] Step 4 **[2]** — Resolve the distinct `016440` error with a focused
  regression. Trace the trim point, candidate edge projection and retained
  range to the failed incidence. Use a typed refusal naming the affected
  entities where the geometry proves the trim cannot be made. A successful
  construction requires independent geometry and Full before and after
  native read-back. Run both the Gym strict regression and the full stem.
- [ ] Step 5 **[2]** — Replay the full 171-row wing-nut family on a candidate
  wheel, inspect every changed verdict and run C16 continuity. Commit the
  checks, outcome counts, source hashes and replay recipe with the fixture.

## Acceptance

- Valid reduction at Gym `589b500894f398a6bff98b58f9506e1aa216772c`,
  `tests/fixtures/regression/cq-wing-nut-bore-fillet-corner`: radius
  `0.443`, one solid, Open CASCADE volume `961.2192354949308` and area
  `928.1899523460119`, with centroid and bounds in its `oracle.json`.
  Match the applicable oracle record, counts by documented topology
  convention, and probes in the removed material, surviving wing and bore.
  Use the ADR-0073 comparison if local evidence establishes an oracle gap.
- Run `ARRIS_ORACLE_CACHE=off cargo test -p arris --test corpus blend_`,
  `cargo test -p arris-ops --test fillet --test walked_fillet --test cancel`
  and the focused wing corpus tests with the fixture's Full, native,
  provenance and interruption assertions. On the candidate wheel run
  `.venv/bin/python -m pytest --runxfail tests/test_regression.py -k wing-nut-bore-fillet-corner`
  and `.venv/bin/python -m pytest --runxfail tests/test_loft_replay_regressions.py
  -k wing_corner_fillet`.
- Derive the sorted 171-stem slice from the pinned Gym `oracle.jsonl.gz`
  where family is `wing_nut`. Its LF-delimited SHA-256 is
  `49ed6a28dd373fdac29c5f9d4291e80e5a9ef11760662e0e2c038cc3024fb6ba`.
  The uncompressed oracle archive SHA-256 is
  `db298f073af368bc5a73f6856134cd0c8bcafa4bb3a9f6a7911de668fd49136b`.
  The 114 valid-oracle refusals have slice SHA-256
  `586b62706d797fed1e7dc8940323ab796d2d03358a1a89caf09744c24e79a769`
  in the [historical replay](https://github.com/arris-labs/arris-gym/blob/589b500894f398a6bff98b58f9506e1aa216772c/tests/fixtures/c2/benchcad/loft-replay/diagnosis.md).
  Recover them from the historical fidelity table by wing-nut stem,
  `oracle_status=ok` and the two-edge `OpDegenerateError` on the corner.
  In the locked Gym checkout with the candidate wheel, run
  `.venv/bin/python -E -s tools/cq_corpus.py --corpus benchcad --slice "$slice"
  --replay-oracle-rows "$oracle" --out-dir "$out" --work-dir "$chunks"
  --workers 4 --timeout 30` in fresh directories. Verify program hashes
  against the pinned reports. The 114 targets and 44 existing agreements
  need one solid and volume, area, centroid and bounds within Gym ADR-0005
  or a per-row independently supported verdict under Gym ADR-0006. Audit
  Full with zero violations or unchecked rows on all successful bodies
  before and after native read-back. Treat the 12 invalid-oracle rows as
  refusal controls. The thirteenth has the separate step 4 assertion.
- Run the [C16 continuity replays](../../tests/fixtures/boolean/fuse-pull-handle-cylinder-tangency/README.md#c16-continuity-replay).
  Preserve the 42 BenchCAD Full passes and verdicts, the same CAD-Recode
  938 builds and 30 typed refusals by stem and hash, and the script
  corpus's 70 builds and one `SurfaceCollapses`
  (`tools/py-test.sh tests/test_script_corpus.py`). Run the full gate at retirement.

## Docs to update on completion

- Architecture §Operations, data model §Provenance, fillet rustdoc and the
  new ADR describe the certified case and its limits. Update the glossary
  if the discovered construction introduces or sharpens a term.
- Roadmap §BenchCAD wing fillet corner, fixture README, Backlog findings
  for any measured residuals, and `AGENTS.md` current state. Keep the
  consumer-visible changelog bullets with the behavior they describe.

## Open questions

- **Settled in step 1.** The collinear half-edges carry one exact
  plane–plane cylinder. Keep it across the split and trim it with the
  hub's cone outside both wing side planes. Each branch has a positive
  radicand throughout its retained range. The pinned Open CASCADE
  section agrees with the closed-form branch and both of its pcurves
  within the edge tolerance, so ADR-0073 is unnecessary for this join.
  The [fixture record](../../tests/fixtures/blend/benchcad-wing-fillet-corner/README.md)
  gives the bounds and the cap partition, cone rim and wing wall trim
  incidences needed by step 2.
- **Settled in step 2.** The first replay after the cone join reached a
  concave end at the opposite cap's same-plane partition. The wall takes
  its ordinary circular end section plus the retained partition tail.
  [ADR-0132](../adr/0132-continue-a-split-cap-fillet-to-the-cone.md)
  records the four-edge incidence and bound. The two valid Gym programs
  now agree with their oracle records.
- **Settled in step 4.** The upper stripe's cap contact stays clear of
  the bounded top rim arc by at least 0.280626 units at radius 0.61.
  The projected trim parameter falls inside the arc, with a residual of
  0.303876 against tolerance 1e−7. Use `BlendTooLarge` for the failed
  incidence, naming the blended edge and the rim arc. The
  [fixture record](../../tests/fixtures/blend/benchcad-wing-fillet-corner/README.md#upper-wing-trim-refusal)
  records the closed-form bound and both Gym results.
- **Settled in step 2 follow-up.** The cohort contains concave upper contacts
  that cross a circular coplanar partition twice between the wall trims.
  The middle contact transfers to the neighboring cap while the original
  cap retains two pieces. [ADR-0132](../adr/0132-continue-a-split-cap-fillet-to-the-cone.md)
  records the bounds, including the two adjacent arcs of a seam-split rim.
- **Settled in step 2 follow-up.** The lower fillet shortens an existing
  cone–wall pcurve where the new trim meets it. Their endpoints can differ
  within tolerance. The Green integral joins consecutive endpoints in the
  face chart so it integrates a closed boundary. On `009277` the volume
  error against the independent construction falls from `2.15e−10` to
  `3.74e−12` relative. The solid and agreement tolerance stay the same.
