# Plan: sketch-left-edge-cut

- Started: 2026-11-27
- Milestone: C13, [the harness's sketch contacts](../ROADMAP.md#c13--the-harnesss-sketch-contacts)
- Idea: [cad-recode-sketch-prism-contacts.md](../ideas/cad-recode-sketch-prism-contacts.md) (left-edge slice absorbed, option A)
- Baseline: [left-edge cut selection](../ROADMAP.md#left-edge-cut-selection-2026-11-27)

## Goal

The eleven CAD-Recode programs originally stopped by a one-coedge
builder fault either build at Full and agree with Open CASCADE or name a
contact proven outside Arris's manifold solid contract. The stem `11`
reduction names the plate side and bore wall in `TangentContact`. The
cuts with clearance or a transverse opening build and match their oracles.

## Non-goals

- General or sheet boolean results, tolerance nudges, or checker exemptions.
- The seven unresolved bottom-edge rows, the original edge/vertex-contact
  slice, and unrelated builder failures. The full 968-program run belongs
  to the C13 checkpoint.

## Design deltas

- [ADR-0004](../adr/0004-booleans-by-general-fuse-over-coedges.md),
  [ADR-0088](../adr/0088-lumps-of-one-solid-may-touch.md) and
  [ADR-0090](../adr/0090-a-shared-contact-is-copied-per-shell.md) govern
  the decision. A tangent ruling whose two surviving faces lie in one lump
  is `Reason::Boolean(BooleanReason::TangentContact)`. A shared edge or
  vertex that would pinch one lump follows `InputReason::NonManifold`.
  Distinct touching lumps carry separate edge and vertex identities.
- A one-use edge is where the builder detects an open boundary. Trace
  the missing or extra coedge back through the kept face pieces, common
  blocks, section paves and touches. Confirm its incidence on the oracle
  prefix before changing the owning rule. Use the operands' tolerances,
  preserve deterministic ids and provenance, and retain the model
  transaction on error and interruption. Record any new geometric
  rule and its bounds in an ADR with the fixing step.
- The four builder errors reach the periodic face-domain classifier in
  `arris-check`. The touching-lump cases reach contact splitting in
  `arris-ops` under Architecture §Operations (General Fuse) and §Errors.
  The Rust operation signatures, error enums, Python exception mapping
  and crate dependencies carry the existing contract. Data Model
  §Invariants (S2, S4, S5 and B1) supplies the acceptance rules.

## Steps

**[1]** routine, specified design and mechanical checks. **[2]** careful,
a geometric or numeric case within a given design. **[3]** unproven, an
algorithm whose robustness or bound must be established here. The grade
is the execution tier.

- [x] Step 1 **[3]** — Audit the first failing prefix of all eleven programs,
  starting with `229`, `272`, `629` and `637`. Use `inspect` to trace the
  four faults and pin oracle-backed reductions under `tests/fixtures/regression/`
  with desired assertions and ignored red tests. Record source spans, hashes,
  operand validity and oracle incidence for each row in the
  [prefix audit](../../tests/fixtures/boolean/tangent-sketch-cut-from-left/README.md#cad-recode-prefix-audit).
- [x] Step 2 **[3]** — Fix periodic face membership in the trim
  chart reached by `229` and promote its regression into the boolean corpus.
  Check the first public operation and its original prefix against the
  oracle decision from step 1.
- [x] Step 3 **[3]** — Resolve `272` using its traced cause and promote its
  regression. A row already fixed by an earlier step still gets its own
  enabled corpus assertion and prefix comparison.
- [x] Step 4 **[3]** — Resolve `629` and promote its regression using the same
  public-operation and prefix checks.
- [x] Step 5 **[3]** — Resolve `637` and promote its regression using the same
  public-operation and prefix checks. Retarget the audit links in steps 2–5
  as the fixtures move.
- [x] Step 6 **[3]** — Build the two touching lumps reached by each of
  `87`, `205` and `645`, using their distinct material sectors and
  bounded tangent rulings. Keep the same-lump refusals. Give each build
  an oracle-backed fixture and keep contact edges and vertices separate
  per shell. Check the public cut and each original prefix against the
  audited incidence and measures. Run the contact controls after each
  geometry change in steps 2–6.
- [x] Step 7 **[2]** — Pin stem `11`'s left-edge reduction and signed offsets
  in the boolean corpus. Assert source faces via `cut`, including a rigid
  pose, equivalent cylinder charts and rollback on refusal and interruption.
  Cover the same named refusal and both successful offsets through the
  Python binding in `tests/test_tangency.py` under `crates/arris-py`.
- [x] Step 8 **[1]** — Replay the prefixes, reduction and eleven full programs
  on a pinned release wheel. Record the row decisions, wheel and table
  digests and checker outcomes in the fixture audit and C13 roadmap.

## Acceptance

- Audit prefixes using the [bottom-edge procedure](../../tests/fixtures/boolean/tangent-sketch-cut-from-bottom/README.md#cad-recode-prefix-audit).
  Count occurrences on oracle face wires per shell and across shells,
  including both uses of a periodic seam. Record the incident normals at
  any multiple-use ruling. For ambiguous incidence, follow the material
  sectors and face connectivity away from the contact to determine whether
  the pieces can form disjoint lump interiors. Check both operands at Full.
  For successful results, compare volume, area, centroid, bounds and point
  probes at the fixture's tolerance and check topology and provenance.
  Where the topology contract requires
  refusal, assert the reason, source entities and evidence for the same
  lump or pinched topology. An oracle validity verdict or diagnostic string
  alone does not settle the classification.
- Register new Rust cases with names containing `sketch_left_edge_cut`.
  Run `cargo nextest run -p arris --test corpus -E 'test(/sketch_left_edge_cut|tangent_sketch_cut_from_bottom|edge_touching_fuse|pockets_touching_edge_cut_many/)'`
  and `cargo nextest run -p arris-ops --test boolean_prop -E 'test(/a_cylinder_tangent_to_a_box_face_fuses_to_touching_lumps/)'`.
  The exact left cut has a 10 × 8 × 5 plate and a flush radius-2 bore
  centered at `(-3, 0)`. The pinned CadQuery oracle reports volume
  `337.168146928204`, area `377.6991118430775` and nine faces in one solid.
  Confirm incidence along `(-5, 0, z)` for `0 ≤ z ≤ 5`. For the offsets,
  use one clearance and one opening well beyond the entity tolerances
  with their own oracle and membership probes. Each successful analytic
  case passes Full with no unchecked pairs and survives analytic STEP
  round-trip. Test seam at and away from the ruling and measured gaps
  around the tolerance band for any new certificate, with a bounded,
  interruptible search if one is needed.
- Run `tools/py-test.sh tests/test_tangency.py` and the
  [C13 candidate-wheel recipe](../../.agents/skills/close-cycle/SKILL.md#cad-recode-on-the-c13-candidate)
  on arris-gym `90051d8c`, adding `--slice stems.txt` for stems
  `11, 87, 205, 229, 272, 280, 408, 629, 637, 645, 935` (one per line).
  Use five fresh `Sandbox.run` executions for the exact reduction and stem
  `11` prefix, asserting the named `OpDegenerateError` and entities each time.
  Compare successful prefixes with fresh prefix oracles and successful
  full rows with pinned oracle rows. Require zero internal errors, checker
  failures, timeouts or crashes across the slice. Each retained refusal
  needs the incidence evidence from its deciding prefix.

## Docs to update on completion

- `docs/ARCHITECTURE.md` §Operations and §Errors with any changed rule in
  its fixing commit. Index any new ADR in `docs/adr/README.md`.
- `CHANGELOG.md` under Unreleased in each consumer-visible fixing commit.
- `docs/ROADMAP.md` C13 replay and disposition. Reconcile the eleven
  rows in `docs/BACKLOG.md` §Findings and update `AGENTS.md` current state.

## Settled by step 1

- The four one-coedge faults start at the same missed periodic ray hit.
  All four pave models supply the needed split regions before selection.
  [ADR-0100](../adr/0100-period-translates-reach-the-written-trim.md)
  records the classifier correction. Steps 3–5 hold its independent
  results to their own oracles.
- `11`, `280`, `408` and `935` require a same-lump refusal at the
  deciding cut. `87`, `205` and `645` should build. Step 6 covers
  their separate interiors because the classifier correction leaves
  their refusals intact. The audit gives both rulings and the separator
  through each bore.

## Settled by step 6

- [ADR-0101](../adr/0101-a-bounded-tangent-ruling-can-separate-cut-lumps.md)
  splits an exact, bounded plane–cylinder contact in a one-tool cut.
  Pair the two surviving coedges on each tangent ray. Ordinary shell
  connectivity separates the two sectors for `87`, `205` and `645`.
  Each shell keeps its own contact topology, with the same-lump case
  retaining the source-face refusal.
