# Plan: tangent-sketch-cut-from-bottom

- Started: 2026-11-26
- Milestone: C13, [the harness's sketch contacts](../ROADMAP.md#c13--the-harnesss-sketch-contacts)
- Idea: [CAD-Recode sketch prism contacts](../ideas/cad-recode-sketch-prism-contacts.md#decision) (bottom cut absorbed)
- Decision: [ADR-0004](../adr/0004-booleans-by-general-fuse-over-coedges.md) and [ADR-0088 §Decision](../adr/0088-lumps-of-one-solid-may-touch.md#decision)

## Goal

The circular through-cut tangent to the bottom edge of the sketch has an
oracle-backed Rust fixture for the named refusal at exact contact and for
valid cuts on either side of it. A pinned replay locates the first refusal
in CAD-Recode stem `119` and records which of the remaining same-lump
refusals have evidence of the same contact.

## Non-goals

- Support for non-manifold solids or changes to the geometry of the cut.
- The left-edge reduction, notched arc, and unrelated boolean refusals.
  Record a replayable finding for any different cause the audit exposes.
- The full 968-program replay, which belongs to C13's shared acceptance.

## Design deltas

- Apply ARCHITECTURE §Operations and DATA-MODEL §§Entities and Invariants
  (S2, S3, S5, B1 and V4). The pinned 10 × 8 × 5 blank has a radius-2
  through-cut centered at `(0, -2)`. In the plane normal to the ruling
  `(0, -4, z)`, the boundary has four branches. The two local material
  sectors connect around the far side of the bore in the same lump.
  Open CASCADE 7.9.3.0 reports one solid, one shell and nine faces;
  `BRepCheck_Analyzer` passes while one edge on that ruling has four
  coedges. S2 requires two. Duplicating the edge inside the shell leaves the
  geometric self-contact. ADR-0090 copies shared boundaries across distinct
  shells.
- Assert the existing `cut(&mut Model, Body, Body, &Control) -> Result<(Body,
  Provenance), OpError>` contract through the public Rust entry point and
  the existing Python `OpDegenerateError` mapping. The error names the box
  side and cylinder wall. This adds coverage of existing behavior and
  uses the existing crate boundaries and public types.
- The reduction's pinned oracle records volume `337.1681469282041`, area
  `377.69911184307745`, centroid `(0, 0.3727033745282895, 2.5)` up to
  rounding, and bounds `[(-5, -4, 0), (5, 4, 5)]`. Check the oracle against
  `400 - 20*pi` and `340 + 12*pi`. Keep its incidence as evidence for
  the refusal. The accepted cuts have their own oracle records, probes
  and topology assertions.

## Steps

Complexity grades are the tiers in `.agents/tiers.md`. **[1]** routine,
the design and checks are prescribed. **[2]** careful, a geometric or
numeric case within a given design. **[3]** unproven, an algorithm whose
robustness or bound needs to be established.

- [x] Step 1 **[2]** — Pin `boolean/tangent-sketch-cut-from-bottom` with
  the exact-cap operands and oracle incidence above. Use
  `interferences` and the operand dumps to locate the ruling and its
  two source faces. Assert `TangentContact` and the named plane/cylinder
  faces through public `cut`. Exercise a rigid pose and a cylinder chart
  with the seam off the ruling. Add a public-entry test named
  `boolean_tangent_sketch_cut_from_bottom_reports_source_faces`. Check
  that a caller stop returns an interruption and preserves the input bodies.
- [x] Step 2 **[2]** — Add a passing `boolean/tangent-sketch-cut-from-bottom-offsets`
  fixture with the bore moved 0.25 in and 0.25 out. Require a genus-one
  through-hole and a genus-zero open notch respectively, with one lump
  each, full checks, pinned measures, provenance and read-back. At
  `(0, -3.9, 2.5)` the inboard cut keeps material and the outboard cut
  removes it. Reuse the existing blind-hole quarter-tolerance and
  four-tolerance fixtures for the tolerance band.
- [x] Step 3 **[2]** — Replay the original 36-row slice against the pinned
  oracle. For `119`, isolate the right-hand sketch's subtractive prism
  before the added rectangle and outer union. Check the refusal and the
  oracle's edge incidence at that prefix. For the other same-lump
  refusals, record first refusing operations and the measured geometry
  where it establishes the same cause. Keep any distinct or unconfirmed
  case open with its replay evidence, including `317`'s separate
  non-manifold signature. Record raw statuses and digests in C13.

## Acceptance

```sh
cargo nextest run -p arris --test corpus \
  -E 'test(/boolean_(tangent_sketch_cut_from_bottom|tangent_hole|tangent_outside_cut|tangent_cylinders_fuse|ball_in_bore_cut)/)'
cargo nextest run -p arris-ops --test cancel \
  -E 'test(a_budget_stops_every_operation)'
```

Use the standard oracle and checked dumps for the offset fixture.
Bless the cancellation counts for both new fixtures. The named
exact-contact refusal holds through the posed and recharted Rust checks.
The controls include an exterior cut that keeps the target and a fuse
that builds distinct touching lumps.

Use the [C13 candidate-wheel recipe](../../.agents/skills/close-cycle/SKILL.md#cad-recode-on-the-c13-candidate)
with a fresh output directory. The generic reduction helper expects
success and currently reports five refusals. For this reduction run
`Sandbox.run` five times with distinct program text, as in that helper,
and assert `arris_refusal`, `OpDegenerateError`, and the two source faces.
Generate the slice from the pinned baseline table in the disposable
arris-gym checkout, then pass it to the recipe with `--slice stems.txt`.

```sh
gzip -dc tests/fixtures/c2/cadrecode/fidelity.json.gz |
  jq -r '.entries[] | select((.row.refusal.message // "") |
    contains("the faces touch along a curve interior to both result faces")) | .name' > stems.txt
```

Require 36 rows, the 15 prior agreements still checker-clean and within
the corpus fidelity tolerances, stem `119`
refused at its cut by name, and zero internal errors, checker failures or
crashes. Hold the remaining cases only to evidence established at their
first refusing operation. Record unresolved rows as findings, with their
program hash, pinned wheel and oracle record.

## Docs to update on completion

- ARCHITECTURE §Operations — cite the through-cut fixture beside the
  within-lump tangent refusal. Review DATA-MODEL §§Entities and Invariants
  against the recorded incidence.
- ROADMAP §C13 and BACKLOG §Findings — retain replay evidence and open follow-ups.
- The parent idea — point its bottom-cut decision to the durable record.
- AGENTS.md current state — record C13 progress and the next selected work.

## Settled

- The [prefix audit](../../tests/fixtures/boolean/tangent-sketch-cut-from-bottom/README.md#cad-recode-prefix-audit)
  confirms the four-use tangent ruling in 14 cuts, including `119`.
  Seven cases remain open in [Findings](../BACKLOG.md#cad-recode-sketch-contacts-after-the-bottom-edge-cut-audit).
