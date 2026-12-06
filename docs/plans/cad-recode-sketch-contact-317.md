# Plan: cad-recode-sketch-contact-317

- Started: 2026-12-06
- Milestone: consumer closure beside the cycles, with C16 continuity
- Evidence: [prefix audit][audit], [finding][finding], [71 baseline][baseline]

## Goal

Isolate the second union in CAD-Recode stem 317, explain the vertex
refusal and determine whether the exact result fits Arris's Solid
contract. Restore the union if a checker-valid shell decomposition
represents the same material. Otherwise pin the typed refusal and the
incidence or connectivity that requires it.

## Non-goals

- General bodies as boolean results or operands, changes to the Solid
  contract, or edits to the consumer sketch.
- Geometry perturbation as a production workaround, unrelated Nightly
  fixes, and patch release preparation.

## Design deltas

- In [Architecture §Operations][ops], trace Rust
  `fuse(&mut Model, Body, Body, &Control) -> Result<(Body, Provenance), OpError>`
  through `fuse_many`, and Python `Model.fuse(a, b, *, cancel=None, budget=None)`
  through the Gym union. Map `+v44` and `+v45` back to their owning
  operand shells, local pieces and first refusing decision. Public
  types, signatures and crate dependencies stay as documented.
- Under [Data Model §Topology][topology], [§Invariants][invariants] and
  [§Provenance][provenance], apply ADR-0088 and ADR-0090. At each of the
  four rulings around the radius-1 cylinder in the square hole, record
  incident coedges, their effective orientations and directions into
  their faces. The rulings span z = −11 to 3 in the larger shell. Check
  E7 at the seam at (−14, −3), counting both uses. Use sections
  normal to the rulings to establish the material sectors. Follow their
  adjacency at both ends, including the second operand's joins, and
  check the vertex links. This establishes whether odd incidence comes
  from an oracle face or seam representation, a missing boundary use,
  or a boundary that cannot close under S2. Reconstruct any proposed
  closed shells and derive lumps under B1 before allowing copies.
- If the shape fits, scope the fix to the first invalid decision and
  record a new assembly or arrangement rule in an ADR, with its
  controls and provenance for every copied edge and vertex. If it
  cannot fit, name the blocking invariant and explain which attempted
  closed-shell partition fails and where.

## Steps

**[1]** routine checks with a fixed design. **[2]** careful geometry or
numerics within the design. **[3]** an algorithm whose robustness or
bounds must be established. The grade sets the tier.

- [x] Step 1 **[3]** — Use `inspect` to capture both operands of the second
  union at Full. Trace the named vertices in public `fuse`; pin an independent
  oracle and a minimal reduction in
  `tests/fixtures/regression/cad-recode-sketch-contact-317/`. Trace all four
  rulings and both ends and run the Solid probe and controls below.
- [x] Step 2 **[3]** — Implement the scoped fix if the probe proves a valid
  partition. Verify material, per-shell topology, provenance and the offset
  controls; activate and bless the regression. Otherwise preserve the
  desired-behavior regression and add a focused assertion for the named
  refusal and blocking incidence. In either case check interruption and
  replay the pinned prefix and full stem on the step wheel. Add the ADR
  for any new rule and an Unreleased bullet for any visible fix.
- [x] Step 3 **[1]** — Run the acceptance corpus on one pinned wheel and
  record the oracle comparisons, Full reports and verdict deltas with
  the fixture.

## Acceptance

- Build with `maturin build --release --locked` from `crates/arris-py` and
  use the [pinned CAD-Recode replay][cadrecode]. Isolate the second union
  expression as `r` at `4:2–623` per the [audit][audit]. Verify full
  source and normalized oracle STEP hashes against the audit, and pin
  the isolated prefix SHA-256. Run both with
  `Sandbox.run(program, dialect="cq", timeout=60)`. The published
  prefix and full oracle measures are two solids and 49 faces, volume
  `69415.29031094382`, area `17525.970642851917` and centroid
  `(-6.160883864490804, -4.011361273604792, -2.5154331203380367)`.
  Oracle bounds run from `(-33, -50, -26)` to `(33.17658212685354, 50, 26)`.
- Independently measure the reduction and both operands. For a build,
  match oracle volume and area relative error and centroid distance
  normalized by bounds diagonal at `1e-9`, and all six padded extents
  at `1e-6` absolute. Check lump membership, counts, and material,
  contact, gap and exterior probes near each ruling and both ends.
  Explain any count changes with the face incidence and shell evidence.
  Require Full live and after native read-back with zero violations and
  unchecked rows. Use the same measure and Full checks for any successful
  signed-offset control.
- The Solid probe checks V4, E7, S2–S5 and B1 on the proposed topology
  and records the derived lumps. Distinct touching lumps own separate
  edge and endpoint ids. If the boundary cannot close or material
  sectors reconnect in one lump, assert the reconstructed incidence,
  vertex links and named refusal. The stem 394 and 565 separate-lump
  controls must build, and the stem 71 and left-edge same-lump
  cuts must preserve their typed refusals. Keep B1 crossing/overlap and
  nesting refusals and S5 interior-contact refusal.
- Use checker-valid signed radius offsets with independent oracle rows
  that open clearance or produce positive overlap at the four walls.
  For any new certificate cover near-contact gaps with unequal
  tolerances and equivalent periodic charts that move the seam. Use
  existing entity tolerances. Exercise budget exhaustion and a late
  poll interruption on public `fuse`; require `Interrupted`, unchanged
  input bytes and model state, and deterministic retry in both verdicts.

  ```sh
  ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus --run-ignored all \
    -E 'test(=cad_recode_sketch_contact_317_solid_probe)'
  ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus \
    -E 'test(cad_recode_sketch_contact) | test(cad_recode_edge_vertex_contact_565) | test(sketch_left_edge_cut_same_lump) | test(tangent_boss_second_union)'
  cargo nextest run -p arris-check --test full -E 'test(b1_) | test(s5_)'
  cargo nextest run -p arris --test touching_lumps --test corpus_lint
  cargo nextest run -p arris-ops --test tangency_prop --test multi_tool_prop --test cancel
  ```

- Compare the [42-row C16 BenchCAD replay][benchcad] and the 968-program
  CAD-Recode replay on one wheel to the [71 baseline][baseline].
  Preserve all BenchCAD verdicts with Full after native read-back.
  Match CAD-Recode by stem and source hash, allowing a fidelity change
  only for 317, with zero checker failures, internal errors or timeouts.
  A full fix yields 941 builds, 919 agreements, 22 unclassified and
  27 typed refusals. A contract-limited result retains 940 builds and
  records the exact refusal stage, reason and entities. Run the full
  gate at retirement.

## Docs to update on completion

- Architecture §Operations and an ADR for any new rule. Update Data
  Model or the glossary if the evidence clarifies an existing invariant.
- Record oracle and replay evidence with the fixture. Replace the
  Roadmap plan link with that evidence and update the finding and AGENTS.md.

## Open questions

- Settled in Step 1. `inherited_contact` finds the plate rim and pin seam
  vertices in the same result lump. The four-use rulings remain inside one
  edge-connected shell even when their adjacency is removed. The lower
  and upper vertex links require different pairings. Preserve the typed
  refusal. The [capture and Solid probe][probe] record the trace and counts.

[ops]: ../ARCHITECTURE.md#operations
[topology]: ../DATA-MODEL.md#topology
[invariants]: ../DATA-MODEL.md#invariants
[provenance]: ../DATA-MODEL.md#provenance
[audit]: ../../tests/fixtures/boolean/tangent-sketch-cut-from-bottom/README.md#cad-recode-prefix-audit
[finding]: ../BACKLOG.md#cad-recode-sketch-contacts-after-the-bottom-edge-cut-audit
[benchcad]: ../../tests/fixtures/blend/benchcad-sprocket-point-contact/README.md#pinned-42-row-replay
[cadrecode]: ../../tests/fixtures/boolean/fuse-pull-handle-cylinder-tangency/README.md#cad-recode
[baseline]: ../../tests/fixtures/regression/cad-recode-sketch-contact-71/README.md#acceptance-replay
[probe]: ../../tests/fixtures/regression/cad-recode-sketch-contact-317/README.md
