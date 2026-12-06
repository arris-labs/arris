# Plan: cad-recode-sketch-contact-71

- Started: 2026-12-06
- Milestone: consumer closure beside the cycles, with C16 continuity
- Evidence: [CAD-Recode prefix audit][audit], [finding][finding] and
  [394 retirement baseline][baseline]

## Goal

Isolate the first interference refusal in stem 71 and determine separately
whether its common and its cut fit Arris's Solid contract. Restore the
query and consumer prefix where the existing contract permits it.
If the cut requires same-lump self-contact, pin the geometry and typed refusal
with an oracle-backed reduction and record which invariant blocks the result.

## Non-goals

- General bodies as boolean results or operands, changes to the Solid
  contract, and the independent stem 317 union.
- Consumer sketch changes, geometry perturbations as a workaround, and
  patch release preparation.

## Design deltas

- In [Architecture §Operations][ops], trace the public Rust
  `interference(&Model, Body, Body, &Control) -> Result<Interference, OpError>`
  and Python `Model.interference(a, b, *, cancel=None, budget=None)` through
  the distance query and scratch `common_probe` (ADR-0055). Compare with
  public `common` and `cut` on the captured prisms. A refusal in the common
  and a four-use edge in the cut are two observations to explain independently.
  Public types, signatures and crate dependencies stay as documented.
- Under [Data Model §Topology][topology], [§Invariants][invariants] and
  [§Provenance][provenance], apply ADR-0088 and ADR-0090. At the oracle ruling
  from `(5, 18, 28)` to `(5, 18, -29)`, order the four coedges by direction
  into their faces in a normal section and pair across material. Trace
  connectivity away from the contact and through each cap, then derive lump
  membership. A radial pairing alone cannot establish that the pairs belong
  to distinct lumps. A viable representation must pass S2, S5 and B1,
  including distinct edge and endpoint ids per shell and provenance for copies.
- Follow ADR-0135 and ADR-0136 only where the trace proves their operand and
  block conditions. Record any new arrangement or assembly rule in an ADR
  with its scope, numerical basis and controls. For an outstanding refusal,
  record the first invalid decision and named entities with the oracle rows.

## Steps

**[1]** routine checks. **[2]** careful geometry or numerics within the
design. **[3]** a robustness or bounding proof. The grade sets the tier.

- [x] Step 1 **[3]** — Use the inspect skill to capture the stock and extended
  tool just before region 2's interference query. Check both at Full and
  trace `interference`, `common` and `cut` to their first refusing decisions.
  Pin an independent oracle for each boolean and register the reduction in
  `tests/fixtures/regression/cad-recode-sketch-contact-71/`. Trace the
  oracle cut's radial pairs and global connectivity. Run the Full probe
  and existing controls below. Pin the separate common and cut verdicts
  before changing either path.
- [x] Step 2 **[3]** — If the common fits a Solid, fix its first invalid
  decision and exercise the query and public common with the pinned pair.
  Verify both containment flags and volume against the independent oracle.
  Replay the pinned prefix and full stem on the step's wheel and record
  the next decision they reach. If the common itself violates the contract,
  assert its named typed refusal with the independent incidence evidence.
- [x] Step 3 **[3]** — If the cut fits the existing contract, complete the cut
  path, activate and bless the passing fixture and replay the prefix and full
  stem. If the material reconnects into one lump and the exact boundary
  requires self-contact, preserve the typed refusal and register a focused
  assertion for it alongside the desired-behavior regression. Record the
  decision and add an Unreleased bullet for any visible fix in its commit.
- [x] Step 4 **[1]** — Run the acceptance corpus and record the pinned wheel,
  oracle comparisons, Full reports and verdict deltas with the fixture.

## Acceptance

- Use `maturin build --release --locked` from `crates/arris-py` with the
  [pinned Gym and CAD-Recode replay][cadrecode]. Isolate the `3:2–728`
  extrusion through region 2 as in the [audit][audit]. Verify program and
  normalized oracle STEP hashes against the [finding][finding] and use
  `Sandbox.run(program, dialect="cq", timeout=60)`. The prefix oracle has
  one solid, 34 faces and volume `169356.34139579334`. The full oracle has
  two solids, 38 faces and volume `178400.76176622068`.
- For a successful common, require query volume equal to the public
  common and containment matching the oracle. Swapping the pair swaps
  the flags and preserves volume. For a successful cut, require common
  plus cut to partition stock volume and check material-sector interior,
  removed, contact and exterior probes. For each successful body compare
  oracle volume and area relative error and centroid distance normalized
  by bounds diagonal at `1e-9`, and all six padded extents at `1e-6`
  absolute. Require Full live and after native read-back with zero
  violations and unchecked rows. Explain count changes from independently
  owned contact topology with the sector and shell evidence.
- For the first Full probe, test each proposed closed shell separately
  for S2 and S5 and test the proposed Solid for B1 and derived lumps.
  Judge the geometry against the cut oracle and pin the boundary probe
  classes. Separate, checker-valid material sectors justify assembly.
  A four-use edge whose pairs rejoin in one lump must retain the typed
  refusal. The 394 and 565 separate-lump controls must build and the
  left-edge same-lump control must still refuse. Keep the existing B1
  overlap and nesting refusals and the S5 interior-contact refusal.
  If no closed shell partition exists, assert the reconstructed incidence
  and named refusal in `cad_recode_sketch_contact_71_solid_probe`.
- Exercise signed offsets of the contact that separate it or make the
  sectors connect with positive clearance, with independent oracle rows.
  For a new certificate, test near-contact gaps with unequal tolerances
  and equivalent periodic charts where applicable. Exhaust a budget and
  interrupt a late poll on the affected public operations. Assert
  `Interrupted`, unchanged input bytes and deterministic retry.

  ```sh
  ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus --run-ignored all \
    -E 'test(=cad_recode_sketch_contact_71_solid_probe)'
  ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus \
    -E 'test(cad_recode_sketch_contact) | test(cad_recode_edge_vertex_contact_565) | test(sketch_left_edge_cut_same_lump)'
  cargo nextest run -p arris-check --test full -E 'test(b1_) | test(s5_)'
  cargo nextest run -p arris --test touching_lumps
  cargo nextest run -p arris-ops --test interference --test interference_prop --test tangency_prop --test cancel
  tools/py-test.sh tests/test_queries.py
  ```

- Use one wheel for the [42-row C16 BenchCAD replay][benchcad] and the
  968-program CAD-Recode replay. Preserve all BenchCAD verdicts with Full
  after native read-back. Match CAD-Recode to the [394 baseline][baseline]
  by stem and source hash, allowing a verdict change only for stem 71.
  Require zero checker failures, internal errors or timeouts. A full fix
  yields 941 builds, 919 agreements, 22 unclassified and 27 typed refusals.
  A contract-limited result retains 940 builds and records stem 71's
  refusal stage and reason. Run the full gate at retirement.

## Docs to update on completion

- Architecture §Operations and an ADR for any new rule. Update Data
  Model or the glossary if the evidence clarifies an existing invariant.
- Record oracle and replay evidence with the fixture. Replace the Roadmap
  plan link with that evidence and update the finding and AGENTS.md.

## Settled by the Full probe

- Step 2 follows the common build. The stock cylinder arrangement repeats
  the tool edge image before selection. The oracle common is a closed
  prism and both containment flags are false.
- [ADR-0137](../adr/0137-share-the-ruling-of-two-plane-cylinder-joins.md)
  registers the bounded ruling before either trim can become an image.
  The pinned prefix and full stem reach the cut's `NonManifold (+e49)`
  refusal after the query reports overlap.
- Step 3 follows the same-lump refusal. The cut's two radial pairs rejoin
  through both caps. Reconstructing the exact boundary yields one outer
  shell and four coedges at its contact edge, which S2 refuses. The public
  cut names `+e49` after unrestricted execution and after either
  interruption and retry. Both signed offsets build, and the ignored
  regression still asks for the exact cut.
  [Captured pair, oracle rows and Full probe][reduction]

[ops]: ../ARCHITECTURE.md#operations
[topology]: ../DATA-MODEL.md#topology
[invariants]: ../DATA-MODEL.md#invariants
[provenance]: ../DATA-MODEL.md#provenance
[audit]: ../../tests/fixtures/boolean/tangent-sketch-cut-from-bottom/README.md#cad-recode-prefix-audit
[finding]: ../BACKLOG.md#cad-recode-sketch-contacts-after-the-bottom-edge-cut-audit
[benchcad]: ../../tests/fixtures/blend/benchcad-sprocket-point-contact/README.md#pinned-42-row-replay
[cadrecode]: ../../tests/fixtures/boolean/fuse-pull-handle-cylinder-tangency/README.md#cad-recode
[baseline]: ../../tests/fixtures/boolean/cad-recode-sketch-contact-394/README.md#c16-continuity
[reduction]: ../../tests/fixtures/regression/cad-recode-sketch-contact-71/README.md
