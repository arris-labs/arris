# Plan: fuse-box-and-upright-with-coincident-section-endpoints

- Started: 2026-12-05
- Milestone: Box-and-upright fuse beside the cycles (`docs/ROADMAP.md`)
- Idea: `docs/ideas/fuse-box-and-upright-with-coincident-section-endpoints.md` (absorbed)

## Goal

Fuse the box and full-width upright into one manifold solid when their
planar overlap puts the upright's diagonal on the stock's top face at
one end and on its bottom rear edge at the other. The reduction and
both pinned Vision2Code prefixes agree with their references and pass
Full before and after native read-back.

## Non-goals

- Curved-face tangencies, the Dec 4 first-boss finding, and other consumer
  fuses with different geometry.
- New CadQuery calls or score changes beyond the affected kernel operation.

## Design deltas

- `docs/ARCHITECTURE.md` §Operations, the pave model and the face
  arrangement under `ops::fuse`. Start in `arris-ops/src/boolean/pave/`
  and `pieces.rs`. The three reported entities suggest an angular and
  curvature tie in the face arrangement. Trace the edges, paves and
  pcurves before choosing where to resolve it. Establish whether the
  tied uses bound the same straight block or whether a block was lost
  or misoriented earlier. Compare each end, the bounded interval, the
  incidences in the receiving face chart and the material sides. A
  shared endpoint or collinear tangent alone cannot establish identity.
- Apply the proven rule where the incidence is established, preserving
  each source in provenance. Record it in an ADR extending ADR-0004 and
  cite ADR-0118 if an existing straight block is reused. Keep ADR-0088
  and ADR-0090's rules for edge-only touching lumps and for an exposed
  contact in a single lump. Use entity tolerances and deterministic
  ordering. The existing Full checker is the acceptance gate.
- The change is internal to `arris-ops`. Rust `ops::fuse(&mut Model,
  Body, Body, &Control<'_>) -> Result<(Body, Provenance), OpError>` and
  the Python fuse APIs keep their signatures. Use the existing pave,
  common block and section edge terms in `GLOSSARY.md`.

### Pinned geometry

The reduction uses a `2 × 2 × 1` stock at `[-1, 0, 0]..[1, 2, 1]`
and the YZ triangle `(1, 1), (2, 0), (3, 2)` extruded from `x = -1`
to `x = 1`. The union section `(0, 0), (2, 0), (3, 2), (1, 1),
(0, 1)` gives volume `6`, area `14 + 4√5`, centroid
`(0, 25/18, 13/18)` and bounds `[-1, 0, 0]..[1, 3, 2]`. The Gym
oracle records one solid and seven faces. For the other cases, freeze
the oracle measures before changing the algorithm.
[Gym reduction](https://github.com/arris-labs/arris-gym/tree/589b500894f398a6bff98b58f9506e1aa216772c/tests/fixtures/regression/cq-box-upright-planar-fuse)

Use the frozen predictions and prefix reconstruction in the
[Gym box-centering report](https://github.com/arris-labs/arris-gym/blob/589b500894f398a6bff98b58f9506e1aa216772c/docs/reports/benchcad-vision2code-box-centered.md#changed-records).
Record the prefix and full prediction hashes. The oracle versions
are CadQuery `2.3.0` and OCP `7.9.3.0`; both prefixes yield one solid.

| Frozen program | Prefix SHA-256 | Full prediction SHA-256 |
| --- | --- | --- |
| Expansion Astra `phone_stand_005218_s20260505` | `7d1a9cbcb95a376623d3923608e6fe339490f3f270892c69ad4f99600e8d3c22` | `88bd3e2f2e941ec96313c51f31d4320d9cbb23a7570621708f8aa6a967d2e8be` |
| Matched Sol `phone_stand_005924_s20260505` | `550f0608cd5cbf76983cde8e4fdcc739195494c4a04be46a4301470abc8bf6de` | `ed816723fa9d9459751f9de2e0fb0ba22b1b9ad84055dfa5de5eaf57f5d18782` |

| Prefix | Oracle volume | Area | Centroid | Bounds |
| --- | --- | --- | --- | --- |
| Expansion Astra | `0.10382019999999995` | `3.461390700055662` | `(-8.354460287963266e-18, 0.7000292236000318, 0.26665176526340734)` | `[-0.41, 0, 0]..[0.41, 1.24, 0.94]` |
| Matched Sol | `0.032761897196950114` | `1.7071480357133413` | `(-6.835478573412057e-18, 0.6125265936651009, 0.2192593617057126)` | `[-0.27607361963190186, 0, 0]..[0.27607361963190186, 0.9921472392638038, 0.7062576687116565]` |

## Steps

**[1]** routine, the design specifies the work and the test is
mechanical. **[2]** careful, geometry or numerics within a given
design. **[3]** unproven, an algorithm or bound must be established.

- [x] Step 1 **[2]** — Add `regression/fuse-box-upright-rear-edge` with
  the oracle, desired assertion and ignored corpus case. Run
  `cargo test -p arris --test corpus regression_fuse_box_upright_rear_edge -- --ignored --nocapture`.
  Verify both operands pass Full, dump `boolean::interferences` and trace
  the exact rejecting pair through the face arrangement. Compare the
  two passing changes of the rear endpoint to `(1.9, 0)` and `(2, 0.1)`
  and the two still-refused changes of the top endpoint to `(1, 0.9)`
  and `(0.9, 1.1)`. Locate the corresponding incidence in both hashed
  consumer prefixes before committing to a rule.
- [x] Step 2 **[3]** — Implement the bounded planar incidence rule and
  write its ADR and architecture update. Promote the passing reproduction
  to `boolean/`, add its blessed dump, and verify shared edge uses and
  source provenance. Check both operand orders and caller interruption
  through `ops::fuse`, with byte-identical input model on refusal or
  interruption. Run the two hashed prefixes against a candidate wheel
  in this step. Compare volume, area, centroid and bounds using the
  pinned comparison limits and require Full before and after native read-back.
  Add the consumer-visible changelog bullet.
- [ ] Step 3 **[2]** — Pin the endpoint variants with oracle measures.
  Test a joint rigid pose and clearance or overlap outside the entity
  tolerance band. Assert that an edge-only contact still yields two
  lumps and an exposed edge contact in one lump still returns its typed
  refusal. Use the reduction to check points in the overlap, inside
  across the former stock wall, on the rear edge and outside the union.
- [ ] Step 4 **[1]** — Replay both full frozen predictions as well as
  their prefixes on the pinned candidate and run the corpus below.
  Record the first outcome after each union, including any later
  independent blocker, and record the actual score status of each
  prediction in the two Vision2Code arms.

## Acceptance

- `ARRIS_ORACLE_CACHE=off cargo nextest run -p arris -E
  'binary(corpus) & (test(/^boolean_fuse_box_upright/) |
  test(/^boolean_edge_touching/) | test(/^boolean_fuse_tangent_boss/) |
  test(/^boolean_fuse_pull_handle_cylinder/))'` passes. The reduction and
  its variants have one shell and one lump, match the exact or pinned
  measures and classifications, and have zero violations and zero
  unchecked rows before and after native read-back. The existing
  touching examples retain their recorded results.
- In a scratch checkout of the pinned Gym runner with the candidate
  wheel installed, run `.venv/bin/python -m pytest --runxfail
  tests/test_regression.py -k cq-box-upright-planar-fuse`. Run both
  reconstructed prefixes and the complete original Vision2Code programs
  with the arm inputs from the box-centering report. Both prefixes must
  agree with their oracle records and pass Full after native read-back.
  Preserve any post-fuse blocker's identity in the report.
- Run the pinned BenchCAD 42-row and CAD-Recode continuity replays
  from the [C16 continuity recipe](../../tests/fixtures/boolean/fuse-pull-handle-cylinder-tangency/README.md#c16-continuity-replay).
  Preserve all 42 BenchCAD Full verdicts and the 938 CAD-Recode builds
  and 30 typed refusals by stem and hash. Run `tools/script-corpus.sh`
  and preserve 70 builds and the existing `SurfaceCollapses` refusal.

## Docs to update on completion

- `docs/ARCHITECTURE.md` §Operations and `docs/adr/README.md` for the
  incidence rule and its ADR. Update `docs/DATA-MODEL.md` §Provenance
  only if the existing source contract needs clarification.
- `docs/ROADMAP.md` §Beside the cycles and `AGENTS.md` current state
  with the consumer replay and continuity results.

## Open questions

- **Settled.** The rear-wall image repeats the wall's own trim in all
  three traces. Both blocks have the same canonical paves, the same
  bounded straight support and the same affine chart trace, traversed in
  opposite parameter directions. Recognize this as a common block
  before placing the edge image. Reuse common-block aliasing and retain
  both edge sources. Keep the face-arrangement tie guard for other cases.
  The material wedges here overlap. For convex planar wedges, a trim ray
  from each enters the other's material strictly. Edge-only and exposed
  contacts still go through the existing result selection and assembly checks.
  [Face arrangement traces](../../tests/fixtures/boolean/fuse-box-upright-rear-edge/README.md)
