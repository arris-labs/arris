# Plan — CAD-Recode sketch contact 394

- Started 2026-12-06
- Milestone beside the cycles. [Roadmap selection](../ROADMAP.md#cad-recode-sketch-contact-394)
- Source. [CAD-Recode sketch contact finding][finding] and [prefix audit][audit]

## Goal

The interference query reports the correct shared volume and
containment for the subtractive rectangle in pinned CAD-Recode stem 394.
The cut keeps the two oracle regions as separate touching lumps. The cut
and full stem agree with Open CASCADE and pass Full after native read-back.

## Non-goals

- Stems 71 and 317, general self-contact within one lump, and new solid kinds.
- Changes to Gym's sketch fold, cycle scope or publication.

## Design deltas

- Capture the two-arc stock prism and extended rectangle entering
  `Model.interference`. Preserve the arc join at `(24, 17)`, the tool
  side through it, and both stock caps at `z = -9` and `17`. The stock
  length is 26. The tool starts 26 below the stock and extrudes 78.
  Record the cylinder charts, paves and trims before reducing.
- Trace `query::interference` through `boolean::common_probe` and compare
  public `common` and `cut` on those operands. Pin an independent oracle
  for the common. Use the cut oracle to locate the two material sectors
  and test them as one Solid with independent shell topology before
  changing selection or assembly. Check S2, S5 and B1 along the ruling.
- Apply ADR-0055's scratch-model, volume and containment contracts.
  Follow ADR-0088 and ADR-0090 for separate touching lumps, opposite
  coedge uses and provenance of copied entities. Read ADR-0101's cut
  rule and ADR-0135's common-block rule against the trace. If a valid
  shell pair fails B1, isolate the exact trimmed face-pair decision and
  reproduce it independently before proposing a correction confined
  to that contact. Record a new geometric rule or checker decision
  in an ADR with the acceptance step that exercises it.
  [Architecture §Operations][ops] · [Data Model §Topology][topology] ·
  [§Invariants][invariants] · [§Provenance][provenance]
- Public entry points are Rust
  `interference(&Model, Body, Body, &Control) -> Result<Interference, OpError>`
  and Python `Model.interference(a, b, *, cancel=None, budget=None)`,
  followed by existing `common` and `cut`. The plan calls for no public
  type, signature or crate boundary change.

## Steps

**[1]** routine checks. **[2]** careful geometry or numerics within the
design. **[3]** a robustness or bounding proof. The grade sets the tier.

- [x] Step 1 **[3]** — Use the inspect skill on the captured operands,
  the selected common and the oracle cut's two shells. Trace the first
  refusal, pin independent oracle rows, and register the reduction in
  `tests/fixtures/regression/cad-recode-sketch-contact-394/`. Assemble
  the two cut regions with separate contact ids and run the Full probe
  below. Record the common's topology and the cut's representability
  before choosing either fix.
- [x] Step 2 **[3]** — Correct the first invalid decision in the common
  path, using the exact-pair query and common comparison and the
  controls below. Run the pinned prefix and stem on the step's wheel
  and record how far each reaches.
- [ ] Step 3 **[3]** — Complete the cut path if Step 2 leaves a refusal.
  Exercise the two-lump incidence and native read-back on the reduction
  and pinned prefix. Verify the same-lump refusal control. Activate
  and bless the fixture, run the full stem, and document the verified
  rule in Architecture and an ADR where needed. Add the Unreleased
  bullet with the restored consumer behavior.
- [ ] Step 4 **[1]** — Run the acceptance corpus and record the pinned
  wheel, oracle comparisons, Full reports and verdict deltas with the
  fixture.

## Acceptance

- Rebuild the [pinned Gym and CAD-Recode replay][cadrecode] with
  `maturin build --release --locked` from `crates/arris-py`. Verify
  source and STEP hashes against the [selection evidence][finding]
  and [audit]. Run the prefix and full stem via
  `Sandbox.run(..., dialect="cq", timeout=60)`. The prefix oracle has
  two solids, 10 faces and volume `6291.0755638739565`. The full oracle
  has four solids, 19 faces and volume `15755.942581490403`. Compare
  relative volume and area and centroid distance divided by bounds
  diagonal at `1e-9`, and each padded bound at `1e-6` absolute.
- For the captured pair require Full-clean inputs, an `Overlapping`
  query with containment flags from the common oracle, and query
  volume equal to public `common`. Swapping the pair swaps the flags
  and preserves volume within the fixture tolerance. Common plus cut
  partitions the stock volume. Compare classifications inside each
  cut lump, on the shared ruling and outside. Require Full with zero
  violations and unchecked rows on the common, cut, prefix and full
  stem, live and after native read-back. The cut and prefix have two
  lumps with the contact from `(24, 17, -9)` to `(24, 17, 17)`, separate
  edge and vertex ids for each shell, and two opposite uses per edge in
  each shell. Record provenance for both operations and both copies of
  any source contact.
- For the first Full probe, run the new independent-shell fixture
  and these existing controls. The 565 result must retain its two
  lumps and the left-edge cut must retain its same-lump refusal.
  If B1 alone fails on 394, preserve B1's crossing and nesting
  refusals in the checker suite before changing that decision.

  ```sh
  ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus --run-ignored all \
    -E 'test(cad_recode_sketch_contact_394_lumps)'
  ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus \
    -E 'test(cad_recode_sketch_contact) | test(cad_recode_edge_vertex_contact_565) | test(sketch_left_edge_cut_refuses) | test(tangent_sketch_cut)'
  cargo nextest run -p arris-check --test full -E 'test(b1_)'
  cargo nextest run -p arris --test touching_lumps
  cargo nextest run -p arris-ops --test interference --test interference_prop --test tangency_prop --test cancel
  tools/py-test.sh tests/test_queries.py
  ```

- Pin independent oracle rows for rectangle offsets on both sides of
  contact and an equivalent periodic chart of the stock. For any new
  contact certificate, exercise checker-valid gaps on both sides of the
  threshold with unequal tolerances. Stop a late poll and exhaust a
  budget through the affected public operations. Check `Interrupted`,
  unchanged input bytes and deterministic retry.
- Use one wheel for the [42-row C16 BenchCAD replay][benchcad] and
  the 968-program CAD-Recode replay. Preserve all 42 BenchCAD verdicts
  with Full native read-back. Match CAD-Recode by stem and source hash
  against the [366 retirement baseline][baseline]. With 394 as the sole
  verdict change, require 940 builds, 918 agreements, 22 unclassified
  outcomes and 28 typed refusals, with zero checker failures, internal
  errors or timeouts. Run the full gate at retirement.

## Docs to update on completion

- Architecture §Operations and any new ADR. Update Data Model
  §Invariants and the glossary if the B1 decision changes.
- Record oracle and replay evidence with the fixture. Update Roadmap,
  the CAD-Recode finding, and AGENTS.md current state at retirement.

## Open questions

- Settled in Step 1. The tool corner's axial block repeats the stock
  arc join's written trim on the major cylinder, causing a direction
  and curvature tie during face splitting before common selection.
  The two independently extruded cut shells pass S2, S5 and B1 with
  separate contact ids, live and after native read-back. Use the
  existing touching-lump representation. See the [trace and oracle
  rows](../../tests/fixtures/regression/cad-recode-sketch-contact-394/README.md).
- Settled in Step 2. Register the bounded axial join and the transverse
  planar corner as a common block under [ADR-0136][join]. The existing
  cut pairing already builds the reduction, pinned prefix and full stem.
  Step 3 exercises the result's incidence and provenance and activates
  the fixture.

[ops]: ../ARCHITECTURE.md#operations
[topology]: ../DATA-MODEL.md#topology
[invariants]: ../DATA-MODEL.md#invariants
[provenance]: ../DATA-MODEL.md#provenance
[audit]: ../../tests/fixtures/boolean/tangent-sketch-cut-from-bottom/README.md#cad-recode-prefix-audit
[finding]: ../BACKLOG.md#cad-recode-sketch-contacts-after-the-bottom-edge-cut-audit
[benchcad]: ../../tests/fixtures/blend/benchcad-sprocket-point-contact/README.md#pinned-42-row-replay
[cadrecode]: ../../tests/fixtures/boolean/fuse-pull-handle-cylinder-tangency/README.md#cad-recode
[baseline]: ../../tests/fixtures/boolean/cad-recode-sketch-contact-366/README.md#c16-continuity
[join]: ../adr/0136-share-the-axial-join-of-two-cylinder-trims.md
