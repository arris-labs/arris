# Plan: cad-recode-dangling-section-unions

- Started 2026-11-28
- Milestone C13, [the harness's sketch contacts](../ROADMAP.md#c13--the-harnesss-sketch-contacts)
- Requested as `$plan cad-recode-dangling-section-unions`
- Baseline, wheel and oracle in the [C13 selection](../ROADMAP.md#dangling-section-union-selection-2026-11-28)

## Goal

Resolve the second union of CAD-Recode stem `614` and hold the entire
six-row dangling-section slice to its oracle. A manifold result builds
with correct lump connectivity and provenance, passes Full, and survives
analytic STEP read-back. A contact outside the manifold contract has a
named typed refusal with evidence at its source entities. The slice has
zero internal errors.

## Non-goals

- Broader split, multi-tool, and tangent-boss repairs. Replays of cases
  that reach the affected rule serve as controls.
- Sheet booleans, new contact topology, same-domain face merging, and the
  full 968-program C13 checkpoint.

## Design deltas

- Architecture §Operations (General Fuse) and §Errors. Follow the
  reported turn fault on f20 back through the half-edge walk, section blocks,
  images, common blocks, paves and trim decisions. Compare the trace with
  oracle face 26's one-use `INTERNAL` straight edge on the plane at
  `y = 3`. Determine from the source trims and material on both sides
  whether the edge bounds a division, lies inside an ordinary face, or
  records a genuine contact. Use ADR-0004 and ADR-0016 for section
  construction, ADR-0095/0102/0103 for image placement, and ADR-0088
  through ADR-0090 for contact and lump pairing. Keep the arrangement's
  subdivision checks and entity tolerances. Record any new geometric rule,
  its bound and the evidence in an ADR with the fix.
- Data Model §Pcurves, §Invariants and §Provenance. Keep the curve and its
  two face uses consistent through their written trims, including periodic
  copies where applicable. A surviving section keeps both source faces
  and a surviving image keeps its source edge. Assert the shell and
  vertex fans where contact determines the result.
- Start in `arris-ops` at the stage identified by the trace. Reuse existing
  trim, geometry and topology queries through their current crate
  boundaries. Preserve deterministic ordering, operation metering and
  rollback. Existing Rust entry points and `Result<(Body, Provenance),
  OpError>` signatures and Python exception mapping carry the outcome.

## Steps

**[1]** routine, specified design and mechanical checks. **[2]** careful,
a geometric or numeric case within a given design. **[3]** unproven, an
algorithm whose robustness or bound must be established here. The grade
is the execution tier.

- [x] Step 1 **[3]** — Use `inspect` to capture the second union's actual
  operands, Full reports, f20 arrangement and the first incorrect
  incidence. Audit the oracle's internal wire and nearby material points
  on each side. Compare the reduced and original operations with fresh
  oracle results. Register the smallest red case with its desired
  assertion and oracle under `tests/fixtures/regression/`.
- [x] Step 2 **[3]** — Correct the first incorrect decision and promote
  the `614` reduction. Prove the rule through the public Rust operation at
  exact contact, clearance and overlap, and under a rigid pose or
  equivalent periodic chart when relevant. Check finite work and
  rollback with `Control`, verify provenance, and replay `614` and the
  existing `670` covered ruling and `167` bounded corner as controls.
- [x] Step 3 **[2]** — Pin deciding prefixes for `287`, `453` and `476`
  against the `7e939363` fault and current oracle. Preserve the pinned
  `453` measurements and reproduce the adaptive comparison on the same
  pre-export shape using `BRepGProp` volume and surface properties with
  epsilon `1e-9` and `1e-11`. Check partition, genus and membership probes
  as well as the measures. Replay `236` and `370` as prior image-rule controls.
- [x] Step 4 **[1]** — Run the Rust and Python acceptance below and record
  the prefix and full-program verdicts, native and STEP checks, wheel
  SHA-256 and replay digests in the fixture audit.

## Acceptance

- Follow the [prefix audit procedure](../../tests/fixtures/boolean/cad-recode-edge-vertex-contact/README.md#reproduce-the-audit).
  Save the deciding source call, span, original and prefix hashes, and
  normalized oracle STEP hash. For `614`, the second union oracle gives
  volume `239756.90261067485`, area `31490.98220137901`, centroid
  `(-3.27387661535041, -9.64548213218664, 0.59332203706129)` and one solid.
  Its lone `INTERNAL` line runs from `(-14, 3, -17)` to
  `(-14, 3, 18.37626738159547)`. Confirm shell incidence and material
  witnesses before using that wire to decide the expected result.
  A remaining contact refusal requires a source edge or vertex and
  evidence that the incident material reconnects within one lump.
- Run the following after registering the new `cad_recode_dangling_section_union`
  corpus cases and promoting the `614` reduction.

  ```sh
  cargo nextest run --profile fast -p arris --test corpus \
    -E 'test(/^(boolean_cad_recode_dangling_section_union|boolean_fuse_at_profile_vertex|boolean_cad_recode_edge_vertex_contact_(167|670)|boolean_retainer_plate_arc_union|boolean_fuse_bar_end_bosses_tangent)/)'
  cargo nextest run --profile fast -p arris-ops --test boolean_prop \
    -E 'test(a_cylinder_tangent_to_a_box_face_fuses_to_touching_lumps)'
  cargo nextest run --profile fast --ignore-default-filter -p arris-ops --test cancel \
    -E 'test(a_budget_stops_every_operation_at_the_same_step_and_leaves_the_model_as_it_was)'
  tools/py-test.sh tests/test_tangency.py
  ```

- Use the [pinned candidate-wheel recipe](../../.agents/skills/close-cycle/SKILL.md#cad-recode-on-the-c13-candidate)
  with `--slice stems.txt` containing `236`, `287`, `370`, `453`, `476`
  and `614`, one per line. Run with frozen and fresh oracle rows in separate
  directories. Require zero internal errors, checker failures, timeouts
  and crashes. Successful prefixes and programs pass native Full and Full
  on every analytic STEP root with healing off and zero unchecked pairs.
  Compare shell and solid counts, genus, per-solid probes, volume, area,
  centroid and bounds at the recorded fixture and fidelity tolerances.
  Keep both `453` verdicts if the adaptive comparison confirms the
  published default integration differs on the same geometry.

## Docs to update on completion

- `docs/ARCHITECTURE.md` §Operations and §Errors and `docs/DATA-MODEL.md`
  §Provenance where the rule changes. Index any new ADR in
  `docs/adr/README.md` and update the existing glossary entry if its
  geometric definition changes.
- `CHANGELOG.md` Unreleased in the consumer-visible fixing commit.
- `docs/ROADMAP.md` C13 replay, `docs/BACKLOG.md` §Findings and `AGENTS.md`
  Current state. Keep provenance, oracle and replay evidence with the fixtures.

## Open questions

- Settled in step 1. The fitted section pcurves send both outgoing rays
  outside the cylindrical trim at the tangent rim pave. This makes the
  clockwise predecessor a boundary stub. The oracle's internal wire
  lies within the ordinary cap, with connected material below it.
  [Arrangement and oracle audit](../../tests/fixtures/boolean/cad-recode-dangling-section-unions/README.md#stem-614-baseline).
- Settled in step 2. ADR-0104 uses the analytic supports only where
  the exact ruling meets the same written rim node within the face
  tolerances. A reduction whose resolved pave exceeds those tolerances
  keeps its separate regression for hit placement.
- Settled in step 2. The [tangent-boss replays](../BACKLOG.md#face-arrangement-is-not-a-subdivision-in-split-and-multi-tool-properties)
  retain their own faults. Chunk 233 fails on a planar cap with two
  circular rim images, after the near crossing merges into a bar corner.
  The other chunks dangle before the angular order can walk a cycle.
