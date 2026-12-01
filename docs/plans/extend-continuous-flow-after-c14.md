# Plan: extend-continuous-flow-after-c14

- Started: 2026-12-02
- Milestone: Process work beside the cycles after the C14 checkpoint
- Idea: [continue-continuous-flow, Q4 and Q5](../ideas/continue-continuous-flow.md#decision-after-c14), pilot extension and cycle opening absorbed

## Goal

Record the approved extension of continuous flow through one further shared
checkpoint and its release decision. Open **BenchCAD's remaining pinned
boolean faults** with the approved two-fault scope and continuity corpus.
Give the first eligible release batch an explicit publication decision
while checkpoint work remains.

## Non-goals

The sprocket and dovetail geometry fixes have their own bounded plans.
Uniform solid scaling, cross-hole rescoring in the consumer, gear-loft
volume differences and the remaining CAD-Recode contacts are outside
the approved scope. Each tag or publication has its own maintainer decision.

## Design deltas

- A follow-up ADR records the maintainer's separate yes answers to
  extending the pilot and opening the cycle. Extend ADR-0094 and ADR-0106
  for one checkpoint, with ADR-0020's ranking and closure before breadth,
  the two-plan cap, evidence-led selection, and Nightly reconciliation
  from the contiguous marker. The Dec 1 run `46724009680` was in
  progress at selection. Its available differential report passed
  and real-parts repeated the CTC-02 drill-count finding. Recheck the
  run when applying the plan and account for any newer available evidence.
  [Findings](../BACKLOG.md#findings) ·
  [Dec 1 Nightly](https://github.com/arris-labs/arris/actions/runs/46724009680)
- Extend the temporary amendment to ADR-0027 Decision 3. Empty
  `Unreleased` stops preparation, ordinary consumer-visible bullets
  give a patch, and a `Breaking` bullet gives a minor bump. Keep the
  existing full gate or eligible reuse, green CI, semver, packaging,
  public-docs checks and maintainer-controlled tags.
- Bring the first completed, release-eligible batch to the maintainer
  before the checkpoint. Record eligibility time and the decision and
  its reason. For a published batch, record the tag time and each
  successful publication completion, and measure from the earliest
  local verification of an included pilot fix per ADR-0106. If the
  checkpoint arrives before any eligible batch, record that outcome.
  Record C14's publication status per registry and add elapsed times
  for successful publication jobs as they become available.
- Number the approved cycle when opening its roadmap section. Pin the
  replay evidence from Arris `263156f1`, arris-gym `fe5a8446` and the
  committed BenchCAD oracle rows. The
  `double_simplex_sprocket_006913_s20260505` and
  `dovetail_slide_019418_s20260505` programs reproduce distinct
  `OpInternalError` signatures. The cable-routing panel builds and
  agrees, and all 198 cross-hole tight-bounds comparisons pass.
  [Selection evidence](../ideas/continue-continuous-flow.md#next-cycle-evidence-2026-12-02)
- Set the shared corpus to the two target programs, one oracle-backed
  reduction per fault and 40 BenchCAD controls (the 39 C14 rows plus
  the cable-routing panel). Require Full with zero unchecked rows on
  native read-back and agreement using the pinned oracle or the
  independent references already accepted for C14 controls. Replay
  all 968 pinned CAD-Recode programs, retaining the 938 successful
  builds by stem and hash and zero checker failures or internal errors.
  The checkpoint keeps its overall acceptance and verification review.
- This process change uses the current glossary terms and changes no
  public Rust or Python API, crate boundary, CI workflow or hook.

## Steps

**[1]** routine with mechanical checks, **[2]** careful work in a given
design, **[3]** an unproven algorithm or bound. Grades select
[tiers](../../.agents/tiers.md).

- [x] Step 1 **[1]** — Write the follow-up ADR, open the approved
  roadmap section and align the current process guidance. Carry the
  measured replay outcomes into the findings, link the decision and
  run the documentation checks and workflow cases below.

## Acceptance

- Run `git diff --check` and
  `cargo nextest run -p arris --test docs_refs -p arris-check --test doc_drift`.
- Review pilot references with
  `rg -n 'C14|continuous flow|shared checkpoint' AGENTS.md GLOSSARY.md .agents/rules .agents/skills/{plan,next,retire-plan,close-cycle,release}/SKILL.md docs/{README,ROADMAP,BACKLOG}.md docs/adr/README.md`.
  The active instructions name the new checkpoint and historical
  C14 results keep their original names.
- Walk the process with both plan slots occupied and a new Nightly
  signature, with a gap in the Nightly runs, and with the new checkpoint
  ready to close. Check that evidence can be recorded, the marker stays
  contiguous, the shared corpus above governs closure, and the next
  cycle requires a separate approval.
- Walk an eligible batch before the checkpoint and a checkpoint with
  no eligible batch. Check that the release decision or absence of a
  candidate is recorded. Check empty, ordinary and `Breaking` changelog
  cases for stop, patch and minor outcomes. Verify that publication
  approval and each existing release gate still apply.

## Docs to update on completion

- Add the follow-up ADR and update the [ADR index](../adr/README.md).
- Update the [roadmap spine and cycle sections](../ROADMAP.md),
  [current state](../../AGENTS.md), [document lifecycle](../README.md),
  [glossary cross-references](../../GLOSSARY.md), and
  [Findings](../BACKLOG.md#findings), including the three-fault replay
  and the tight-bounds results.
- Align the git and docs lifecycle rules and the `plan`, `next`,
  `retire-plan`, `close-cycle` and `release` skills. Put the release
  opportunity where a retired plan first makes a batch eligible.
- At retirement, link the pilot decision to the new ADR in the idea's
  status. Keep the C14 publication follow-up available while it is open.

## Open questions

The maintainer approved the pilot and cycle scope in Q4 and Q5.
The first eligible batch's publication is the later maintainer decision.
