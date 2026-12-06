# Plan — CAD-Recode sketch contact 366

- Started 2026-12-06
- Milestone beside the cycles. [Roadmap selection](../ROADMAP.md#cad-recode-sketch-contact-366)
- Source finding. [CAD-Recode sketch contacts](../BACKLOG.md#cad-recode-sketch-contacts-after-the-bottom-edge-cut-audit)

## Goal

The subtractive sketch in pinned CAD-Recode stem `366` gets the shared
volume and containment flags from the public interference query, builds
the cut, and lets the full program finish its union. The common, cut and
full result agree with Open CASCADE and pass Full before and after native
read-back. The C16 consumer verdicts are preserved outside this stem.

## Non-goals

- Stems `71`, `317`, `394` and general handling of contacts with more
  than two coedges per shell edge.
- Changes to Gym's sketch fold, the topology model, cycle scope or publication.

## Design deltas

- Preserve the `ZX` sketch's radius-2 disc centred at `(1, 22)`, the
  subtractive polygon and its corner at `(3, 22)`. The polygon's
  right side is tangent at that corner, where the oblique side also
  meets the circle. Gym extrudes the stock 51 and extends the tool
  from offset −51 for a length of 153 across both stock caps. Keep
  that cap relationship and capture the stored cylinder chart and seam
  before reducing. In world coordinates the contact is along
  `(22, y, 3)` for `−1 ≤ y ≤ 50`.
- Follow `query::interference` from `distance` through
  `boolean::common_probe` and the shared Common selection in
  `crates/arris-ops/src/boolean/`. Compare public `common` and `cut`
  on the same pair. Trace the named edge and faces from the pave model
  through the first failing decision. The prefix audit describes the
  **cut** shell. The query requires its own reference for the **common**.
- Keep ADR-0055's distance, contact, common-volume, containment and
  scratch-model contracts. Exercise S2 edge incidence and S5 face
  contact, and retain provenance for `common` and `cut`.
  [Architecture §Operations][ops] · [Data Model §Invariants][invariants] ·
  [Data Model §Provenance][provenance] · [ADR-0055][query]
- The public entry points are Rust
  `interference(&Model, Body, Body, &Control) -> Result<Interference, OpError>`
  and Python `Model.interference(a, b, *, cancel=None, budget=None)`,
  followed by the existing `common` and `cut` operations. The plan calls
  for no public type, signature, crate boundary or glossary change.

## Steps

**[1]** routine with mechanical checks. **[2]** careful geometric or
numerical work within the design. **[3]** a robustness or bounding
argument to establish. The grade sets the tier.

- [x] Step 1 **[2]** — Replay the pinned prefix and complete stem.
  Use the inspect skill on the two Full-clean operands and locate the
  first wrong incidence or selection in the public query. Compare
  `common` and `cut` and record their separate outcomes. Pin a reduction
  that preserves the stored contact and reproduces the fault as a
  desired, ignored test in `tests/fixtures/regression/cad-recode-sketch-contact-366/`.
  Save Open CASCADE rows for the common, cut and controls.
- [ ] Step 2 **[3]** — Correct the first invalid decision and exercise
  public `interference`, `common` and `cut` on the exact pair and
  controls. Activate and bless the fixture in its passing corpus area.
  Run the pinned prefix and stem on this step's wheel. Update the
  affected Architecture section and add an ADR for any new geometric
  rule and an Unreleased bullet for the restored behavior.
- [ ] Step 3 **[1]** — Run the acceptance corpus below and record
  wheel identity, oracle rows, Full reports and verdict comparisons
  beside the fixture.

## Acceptance

- Use the [pinned Gym and CAD-Recode replay][cadrecode]. Verify the stem
  and prefix program hashes against the [prefix audit][audit] and the
  [selection evidence][finding]. Run both with
  `Sandbox.run(..., dialect="cq", timeout=60)`. The prefix oracle has
  one solid, one shell, six faces and volume `491.7960179940772`. It
  has two coedges per edge. The full oracle has two solids and volume
  `19118.298861127954`. Apply the pinned Gym limits of `1e-9` for
  relative volume and area and centroid distance divided by the bounds
  diagonal, and `1e-6` absolute per padded bound. Record Arris and
  oracle face counts separately.
- For the exact pair require `Overlapping` with both containment flags
  false. Its common volume is `149.08888333824103` in the pinned
  CadQuery 2.3.0 / Open CASCADE 7.9.3.0 preflight. Compare query volume
  bit for bit with Arris's public `common` and check that common plus
  cut partitions the stock volume. Swapping the pair preserves volume
  within the fixture tolerance and swaps containment flags. Require
  Full with zero violations and unchecked rows on both operands and
  on the common, cut, prefix and full results. Reread the results in
  native format and repeat Full and shell-incidence checks.
- Move the polygon's right vertices inward and outward by 0.01 in
  sketch x for crossing and clearance at the original tangent side.
  Confirm each control against an independent oracle row. Use an
  equivalent cylinder chart with its seam away from the contact.
  If a new certificate admits contacts, test checker-valid gaps
  bracketing its limit with unequal entity tolerances. Audit
  provenance and exercise a late poll and budget stop through
  `interference` and any changed boolean entry point. Check
  `Interrupted`, original model bytes and deterministic retry.
- Run the focused corpus with the oracle cache off and the query,
  tangency and cancellation suites.

  ```sh
  ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus \
    -E 'test(cad_recode_sketch_contact_366) | test(interference) | test(tangent_sketch_cut)'
  cargo nextest run -p arris-ops --test interference --test interference_prop --test tangency_prop --test cancel
  tools/py-test.sh tests/test_queries.py
  ```

- Build with `maturin build --release --locked` from `crates/arris-py`.
  Use one wheel for the [42-row C16 BenchCAD replay][benchcad] and
  the [968-program CAD-Recode replay][cadrecode]. Preserve BenchCAD's
  33 agreements and nine independently accepted rows with Full native
  read-back. Compare CAD-Recode by stem and source hash. Preserve all
  938 prior builds and their verdicts. Require `366` to become an
  agreement, with 939 builds, 917 agreements, 22 unclassified outcomes,
  29 typed refusals and zero checker failures, internal errors or
  timeouts across the corpus.

## Docs to update on completion

- Record the verified mechanism in Architecture §Operations and any
  supporting ADR, and the oracle and replay evidence with the fixture.
- Update the Roadmap entry, CAD-Recode finding and AGENTS.md current state
  at retirement.

## Open questions

- Settled in Step 1. The source seam and tool corner ruling are the same
  bounded edge. The pave model images each on the other's boundary without
  a common block. The repeated rays tie in the arrangement shared by
  `common_probe`, `common` and `cut`. With one common block, the exact
  pair's existing Common and Cut selections build Full-clean results
  and match their separate oracle volumes. Step 2 corrects the
  shared decomposition. See the [reduction and trace][trace].

[ops]: ../ARCHITECTURE.md#operations
[invariants]: ../DATA-MODEL.md#invariants
[provenance]: ../DATA-MODEL.md#provenance
[query]: ../adr/0055-interference-is-distances-contact-and-commons-volume.md
[audit]: ../../tests/fixtures/boolean/tangent-sketch-cut-from-bottom/README.md#cad-recode-prefix-audit
[finding]: ../BACKLOG.md#cad-recode-sketch-contacts-after-the-bottom-edge-cut-audit
[benchcad]: ../../tests/fixtures/blend/benchcad-sprocket-point-contact/README.md#pinned-42-row-replay
[cadrecode]: ../../tests/fixtures/boolean/fuse-pull-handle-cylinder-tangency/README.md#cad-recode
[trace]: ../../tests/fixtures/regression/cad-recode-sketch-contact-366/README.md#reduction-and-trace
