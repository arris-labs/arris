# Idea: refactor-after-c16

- Status: Accepted (B) on 2026-12-12. All six milestones await planning.
- Raised: 2026-12-12
- Prompt (verbatim from the human): "$refactor"

## Problem

The next split-side replay needs stable blend code. Meanwhile, reasoning
about a new boolean contact requires following selection, shell pairing,
lump checks and provenance through one 3,375-line file. Two sweep builders
also spell out the same cavity ordering. A change to one can miss the other.

**Measured** at `a72e98bc` with the four refactor scripts and a module
inventory. The last kernel review measured `1a7bc1e6`. Since then, 632
commits (25 refactors) took Rust source from 152,311 to 175,871 lines
including inline tests. Separate tests total 97,629 lines. Across ten
crates, 60 source files exceed 900 lines and 56 of 4,170 functions exceed
150. The newer `refactor-agent-docs` covered reading paths only, retired
through `selection-docs` and `design-docs` (`c989fc61`, `b4a07793`).
Its snapshot `347f779e` covers just the last 26 commits.

## Findings

### Previous work, checked first

- **Read · fixed.** `rewrite-seams` (`a9c2eeec`) left `Rewrite` insertion
  methods and `StoredUse::new` in `ops/rebuild/mod.rs`. The two closure
  helpers no longer appear as copies. `blend-phases` (`fbd528a4`) separated
  `blend/build/` and shortened `junction`, `stripe` and `place_contacts`.
  `census-and-tests` (`caa0f374`) left one `over_committed_tier`, row
  checks under `fixtures::lint`, a modular `blend_prop` and one
  `prop::profile::LoftSection` used by `loft_prop`.
- **Read · open.** `Build::lump_order` still clones the model once on
  the multiple-shell path for scratch assembly. Keep it until separately
  profiled. `geom/nurbs/fit.rs` still has one `FitError::Degenerate(String)`
  variant. Typing it would break the API.
  The direction flag conversion in `sweep/mod.rs` also remains local.
  `topo/orientation.rs` has no public flag constructor. Keep that API
  proposal in the backlog.
- **Measured · open.** `arris-debug` grew from 29.2k to 31,128 source
  lines. Its crate split still needs a relink measurement and a separate
  layer ADR. **Read · open.** `oracle::workspace_root` canonicalises the
  path while `render.rs` and `fixtures/mod.rs` join relative paths.
  Honouring `CARGO_TARGET_DIR` changes output locations. Both backlog
  items stay separate. Other split and duplicate-entity reports concern
  geometry or test scheduling. The blend follow-up moves below.

### Boolean result assembly · 4 steps

**Read.** `ops/boolean/result.rs` grew from 1,963 to 3,375 lines.
Keep `Build::select_and_plan` as the visible order of operations. Move
`shell_components` and `radial_pairs` together, then isolate contact
checks, then assembly and provenance helpers. Keep tests beside the
behaviour they exercise. Pairing decides shell membership before
`lump_order` can distinguish contacts in one lump from contacts between
lumps. Preserve the second `check_shared_contacts` and the order of
`slits`, `point_contacts` and `assembly`. Keep the fuse-only adjustments
in `one_result`. Compare ordered shells and named contact refusals.

### Boolean paving · 4 steps

**Read.** In `ops/boolean/pave/`, `sections.rs::section_curve` (287 lines)
both creates periodic blocks and decides which face pair supplies each
block. Separate range construction from ownership. In `past_cap.rs::candidate`
(272), keep seam certification distinct from the chart checks.
`hits.rs::merge` (240) groups touches with vertices or crossings while
`coincident.rs::coincident` (222) handles pieces on operand boundaries.
Extract local phases in each. Sharing one contact predicate would lose
that distinction. Compare seam wrapping and source pairs in both operand orders.

### Blend ends and contacts · 6 steps, after the replay

**Read.** All eight functions in the [old follow-up](../evidence/backlog/idea-evidence.md#refactor-eight-blend-functions-over-150-lines-and-finish-the-blend-phases-cleanup-of-refusals-contact-placement-entity-docs-and-imports)
remain over 150 lines under `ops/blend/`.

- `walked.rs::spine` (296) samples the ball, offsets faces and selects
  section pieces. Keep fit failures with the offset phase.
- `ends.rs::face_end` (253) handles flush fans and cusps before piercing
  the opposite face. `fan_end` (189) crosses several pieces.
  `ring.rs::face_end_of` (214) distinguishes axial and off-axis cuts.
  Extract their own trim and arc phases. Keep the three constructions separate.
- `ring.rs::blend_surface` (177) solves meridian contacts then checks the
  regular band. `ContactPlacement` derives the same open flag three times.
  Carry it from the read. In `corner.rs::corner_sphere` (190), separate
  pole selection from meridian construction.
- `miter.rs::read_miter` (175) finds shared faces and crossings.
  `miter_curve` (154) constructs the chamfer or fillet curve. Keep these
  responsibilities distinct and isolate the two curve cases.

### Blend construction and refusals · 4 steps

**Read.** `blend/cap_transfer.rs::transfer` (277) finds two hits, checks
the retained rim pieces and tests the middle interval on the neighbour.
`blend/build/cap_join.rs::draft_join` (209) splices retained uses.
Keep detection separate from writing coedges. Extract the checks and
splices locally. Group `build/mod.rs::record` (163) by provenance source
without reordering it. Compare split-rim coedge order and generated ids.

**Read.** In `stripe.rs` the closure passed to `StripePair::of` and the
`unsupported` method construct the same refusal before and after the
read. Share its constructor. Use the existing refusal helper in
`junction.rs::kink_exits` only with identical entity order. Document
`stripe_run_over`, `stripe_contact_edges` and `stripe_remnants` in
`build/entities.rs` and import `ends` where repeated parent paths obscure it.

### Sweep shell ordering · 2 steps

**Read.** `ops/sweep/along.rs::sweep` and `loft.rs::loft_impl` both give
a closed path one outer shell followed by cavities in loop order, and
an open path one shell. They differ in loop-count source and the
`Role::Sweep` versus `Role::Loft` wrapper. Pass the count and role
constructor to one private finishing helper. Compare both roles on
open and closed paths with holes. No discrepancy found.

### Survey and census · 3 steps

**Read.** `debug/survey.rs::survey` (333) mixes oracle availability,
per-solid comparison and battery eligibility. Isolate those decisions,
preserving sheet handling and first-placement selection.
`debug/census/run_over.rs::run_over_markdown` and
`vertex.rs::vertex_blend_markdown` group different edge lists by cause
and count the same six columns. Share the ordered counts. Only the vertex
report adds a cycle column. Compare both Markdown outputs byte for byte.

### Leave these alone

- **Read.** Three identical seven-line `cross` functions in
  `debug/render.rs`, `io/stl.rs` and `mesh/trimesh.rs` would need a public
  helper across layers. The backlog observation is resolved here.
  `sweep::degenerate` and the binding's `model::refused` also cross crates.
  The four apparent invariant duplicates (`length_interval`,
  `inconsistent_cap`, `unskinned`, `unmade_slot`) have different strings.
- **Measured · previous consolidation no longer applies.** The six
  line and spline descent constants still match, as do polishing, patch,
  halving and flush budgets. Keep independent algorithm budgets.
  **Read.** The new `MAX_CELLS` pair bounds a plane contact check and a
  torus walk independently. **Measured.** `geom/trace_torus.rs` remains
  2,730 lines. Size alone gives no new reason to split it.
- **Measured.** The rule scan reports 162 unwraps, 31 expects, eight
  panic-like hits, 24 zero fallbacks, 178 wildcard arms, 47 argument-count
  allowances and no hash collections. **Read.** All 162 unwraps come from
  test-only bounds modules (88, 39, 35). The 23 nearby wildcard hits include
  pair guards, property defaults and unrelated matches. These counts
  establish neither a geometry failure nor a complete safety audit.

## Constraints it runs into

Every milestone must replay its affected corpus against its starting
commit with every blessed dump, `fixture.json`, `cancel_counts.txt` and
`tolerance_band.txt` byte-identical, ids and refusal strings unchanged.
Preserve metering, arithmetic order and provenance. Any suspected wrong
answer goes through `inspect` first as a separate regression fixture
with an oracle. No such drift found in the compared copies.

Stay within ADR-0013's layers and two active plans (ADR-0094, ADR-0121).
No public change proposed. A public type or signature change is a break
requiring the human's yes, the binding update and a `CHANGELOG.md`
`### Breaking` entry in the same commit (ADR-0027).

## Options

### A — All first
About 23 steps over six plans. Delays the Dec 11 replay and moves its
code before the failures are pinned.

### B — Interleave
Same scope, one side plan at a time. Start with boolean results alongside
the replay. Take paving next if independent, then blends once the failures
are pinned and the affected files free. Sweep and survey can fill a gap.

### C — Only when touched
No dedicated slot. Smaller immediate cost, but mixing moves with geometry
fixes makes unchanged output harder to demonstrate.

### D — Do nothing
No review cost now. Each new contact still crosses the full result file
and both sweep builders must keep cavity order in sync.

## Recommendation

**B.** Keep the main slot on the split-side failures. If the replay
reaches boolean result assembly, start with sweep ordering instead.

## Decision for the human

Round 1

❓ **Q1 — Timing.** Interleave the six milestones in the side slot (B),
with A, C and D as alternatives?

➡️ Yes, B preserves the replay and gives each move its own comparison.

❓ **Q2 — First milestone.** Start with boolean result assembly and use
sweep ordering first if the replay touches the same code?

➡️ Yes, the largest growing file has a clear boundary at shell pairing.

No new ADR for these private changes. No later questions pending.

## Decision

Round 1, 2026-12-12 — “yes” to both recommendations.

- **Q1 — B.** Interleave the six milestones one at a time in the side
  slot. Keep the Dec 11 split-side replay in the main slot.
- **Q2 — Yes.** Start with boolean result assembly. If the replay touches
  that code, take sweep shell ordering first.
