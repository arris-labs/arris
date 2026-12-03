# Plan: tangent-bore-arrangement

- Started: 2026-12-03
- Milestone: C16 — Tangent-contact face arrangements
- Idea: [continue-continuous-flow](../ideas/continue-continuous-flow.md#decision-after-c15), Q6 and Q7 absorbed

## Goal

Open the approved cycle and extend the pilot through its shared checkpoint.
Make both recorded tangent-bore cuts build through public `cut` and native
read-back, pass Full with zero unchecked rows, and match the accepted
measures. Retire this batch while the second tangent-boss fuse and shared
checkpoint remain, so release preparation can start at retirement.

## Non-goals

The second tangent-boss fuse is the remaining cycle milestone. Recheck its
recorded draw after this repair and select its plan from that evidence.
BenchCAD loft fidelity, the four CAD-Recode contact reductions, the 198
cross-hole rescores and Gym's 14 scale records remain outside this cycle.
The Dec 3 extrema and CTC-02 findings remain inputs for the free plan slot.

## Design deltas

- [ADR-0121](../adr/0121-prepare-the-first-pilot-release-at-retirement.md)
  records Q6 and Q7. Keep the two-plan cap, evidence-led
  selection, contiguous Nightly review and the pilot's changelog-based
  version rule. Start existing release checks at the first retirement
  with consumer-visible bullets on the pinned source. Record preparation
  start, eligibility or the outstanding gate, and the maintainer's
  decision and reason. Record tag time and both successful registry job
  completion intervals per ADR-0106. Keep the existing release gates,
  maintainer control of tags and the separate next-cycle decision.
- Open the roadmap with the [approved scope](../ideas/continue-continuous-flow.md#decision-for-the-maintainer).
  Select the bore first because the same construction fails at two turns
  on `f13c1f85`, the closed form is available, and the aligned bore is a
  passing control. Keep the boss draw in the checkpoint. Record the
  [Dec 3 reconciliation](../BACKLOG.md#findings), the deferred consumer
  counts above, and the C15 publication follow-up from the idea. C15's
  real-part histogram and script replay supply continuity baselines.
- Both bore draws subtract a square column that contains the existing
  circular void. In box-local coordinates the expected remaining solid
  is a box with a square through-hole, one genus-one shell with its
  centroid at the box center. With the recorded half-extents `(a,b,c)`
  and bore radius `r`, volume is `8abc − 8r²c` (7.805483399593908) and
  area is `8(ab + ac + bc) − 8r² + 16rc` (31.25645019878172).
  Compare the sequential cut to the direct square cut in Open CASCADE.
  Use the closed form for measures and probes if the oracle imprints
  contacts, and record any accepted topology difference.
- In [Architecture §Operations](../ARCHITECTURE.md#operations), record
  the confirmed rule at the stage that loses the incidence. Compare the
  pave model and both face charts against the aligned control before
  changing the rule. ADR-0101 covers bounded tangent rulings for a planar
  target against a circular tool, ADR-0112 covers a crossing beside a
  seam, and ADR-0118 covers shared straight sections. Extend only the
  decision the evidence reaches. Keep the incidence tolerances and
  provenance rules in [Data model](../DATA-MODEL.md#tolerances), and the
  work-budget and rollback guarantees at public `cut`.
- [ADR-0122](../adr/0122-keep-a-tangent-bore-seam-out-of-the-column-wall.md)
  extends ADR-0112 at the hit stage. Certify the inward bore's tangent
  plane to rounding and exclude a written seam strictly inside it at
  both ends. The aligned seam keeps its shared incidence. The signed
  fixtures and the aligned control audit those paves and compare the
  public cut before and after native read-back, also in a rigid pose.
- No planned public Rust or Python type or signature changes, crate
  boundary changes, or new glossary terms.

## Steps

**[1]** routine with mechanical checks, **[2]** careful work in a given
design, **[3]** an unproven algorithm or bound. Grades select
[tiers](../../.agents/tiers.md).

- [x] Step 1 **[1]** — Record the pilot ADR, open the roadmap section
  with the approved scope and this selection, and align the current
  process guidance. Hold the release and checkpoint scenarios below.
- [x] Step 2 **[2]** — Pin both failing turns as ignored corpus
  regressions with oracle values. Inspect Full on both operands and
  compare paves, boundary images and edge uses with the aligned control.
  Record the first lost incidence and whether the two turns share it.
- [x] Step 3 **[3]** — Repair the demonstrated incidence in the boolean
  pipeline and record the rule in its ADR. Promote the passing fixtures.
  Cover the two signed offsets, exact alignment, an equivalent periodic
  chart or rigid pose as applicable, and interruption with rollback.
  Audit provenance and compare the public cut after native read-back.
- [ ] Step 4 **[2]** — Replay both saved chunks and the listed controls
  against the pinned candidate. Recheck the second boss fuse as evidence
  for the remaining plan and record it in Findings. Record oracle and
  checker outcomes and write the consumer changelog bullet at retirement.

## Acceptance

- Procedure: `git diff --check` and
  `cargo nextest run --profile fast -p arris -p arris-check -E 'binary_id(arris::docs_refs) | binary_id(arris-check::doc_drift)'`.
  Walk candidate retirement with work remaining, gate delay through
  checkpoint, and a maintainer deferral. Check the empty, ordinary and
  breaking `Unreleased` cases against the pilot rule.
- Replay `ARRIS_PROPTEST_CASES=5000` with `ARRIS_PROPTEST_SEED` from
  [Findings](../BACKLOG.md#findings) and `ARRIS_PROPTEST_CHUNK=300` (Dec 1)
  or `444` (Dec 3), using `cargo nextest run -p arris-ops --test tangency_prop
  -E 'test(=a_column_tangent_to_a_bore_matches_its_closed_forms)'`.
  Both promoted fixtures must build and preserve the accepted measures,
  Full and provenance. The property alone permits named refusals.
- Run `ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus
  -E 'test(cut_bore_tangent_column) | test(fuse_tangent_boss) |
  test(benchcad_i_beam_fillet_seam) | test(=boolean_benchcad_dovetail_duplicate_curve) |
  test(=blend_benchcad_sprocket_point_contact)'`. Run the operation's
  cancellation control with `cargo nextest run -p arris-ops --test cancel
  -E 'test(a_budget_stops_every_operation)'`. Update the counted polls
  only if the new path intentionally changes its budget use.
- On the pinned candidate replay Dec 3 chunk 280 with the same seed
  and count and `-E 'test(=a_bar_with_bosses_tangent_to_its_ends_matches_its_closed_forms)'`.
  If it still fails, report its face and symptom for the next plan.
- The cycle's later `/close-cycle` accepts the three draws and their
  oracle-backed reductions, the ten earlier tangent-boss replays,
  all 42 pinned BenchCAD rows, the 938 of 968 CAD-Recode builds by stem
  and hash, and the C15 real-part and script continuity checks. Use
  the [C15 corpus identities](../ROADMAP.md#c15--benchcads-remaining-pinned-boolean-faults).

## Docs to update on completion

- ADR index and both decisions, Architecture §Operations, and Findings.
  Update Data model §Tolerances and §Provenance if their rules change.
- Roadmap plan selection and acceptance evidence, `AGENTS.md` current
  state, and the decision link in the idea. Align the active pilot
  references in the git and docs lifecycle rules, `docs/README.md`,
  `GLOSSARY.md`, and `next`, `plan`, `retire-plan`, `close-cycle` and
  `release` skills with the new checkpoint and retirement trigger.
- Changelog `Unreleased` and the retirement record of the pinned
  candidate and release preparation start.

## Open questions

- Settled in step 2. Both turns lose the same cap–column section
  incidence. Removing the common half-turn pose preserves the faults,
  now on column faces `f17` and `f19`. The bored box and column both
  pass Full with zero unchecked rows. The bored box has one genus-one
  shell (10 vertices, 15 edges and 7 faces).
  - The surface pairs find the true tangent rulings. The first
    divergence is in edge–face hits. The bore seam `e39` is strictly
    inside the square, displaced from the wall by about `3.73e-9` and
    `1.80e-8`, respectively. The line–plane tolerance accepts
    coincidence and `coincident_ends` makes hits at the two seam
    ends. The cap–wall sections now each have two distinct paves
    near the true contact, the seam's projected endpoint and the
    rim touch, separated along the wall by `5.46e-5` and `1.20e-4`.
    The rim contacts remain on the bore chart at
    `u = 2π - 0.00013648957` and `u = 0.00029999543`.
  - On each planar cap the short block between those paves has
    its midpoint in the rim's boundary band, and the rim claims
    both ends. The column chart puts the midpoint inside.
    `inside_block` drops the short block. The seam is imaged on the
    column chart at `u = 0.400054595829` or `0.399880001831`, beside
    the true touch at `u = 0.4`. Its chart use can join the cap
    sections at the seam's projected endpoints only. Section 8
    ends alone at the true touch on `f17` at `(0.4, 2.5)`, and
    section 4 ends alone on `f19` at `(0.4, 0.5)`.
  - The aligned control also records a coincident seam, but has one
    shared pave per cap where the seam and touch agree. The two
    section blocks meet at that pave, and the seam is a contact
    with no wall image. An exact quarter turn at the recorded
    dimensions passes as well. There is no duplicate section
    use to reconcile under ADR-0118.
  - Open CASCADE 8.0.1.0.0 gives both sequential cuts 24 vertices,
    36 edges, 14 faces, 16 loops and one genus-one shell. The direct
    square cut gives 16 vertices, 24 edges, 10 faces and 12 loops
    on the same one-shell solid. Both constructions agree with the
    closed form to roundoff and give the same four probe classes.
    The fixtures record the sequential oracle and specify the
    aligned control's topology convention, with whole walls and
    their rim edges split at the four circle contacts.
- The maintainer already approved the scope and pilot. The eligible
  batch's publication is the later maintainer decision.
