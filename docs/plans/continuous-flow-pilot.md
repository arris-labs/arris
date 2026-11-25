# Plan: continuous-flow-pilot

- Started: 2026-11-26
- Milestone: C13, the harness’s sketch contacts (`docs/ROADMAP.md`)
- Idea: `docs/ideas/continuous-flow.md` (pilot absorbed, Q1 accepted;
  settled in ADR-0094)

## Goal

During C13, choose each bounded plan using current consumer reports and
corpus results as a slot opens. Reconcile nightlies during selection and
allow a verified fix to ship when the maintainer chooses. Retain C13’s
968-program acceptance, full checker and oracle criteria, refusal
histogram, and script corpus. Reassess the pilot at that checkpoint.

## Non-goals

Geometry fixes and new regression fixtures belong to the plans selected
during the pilot. Permanent adoption is a decision at the C13 checkpoint.
Existing tags and the history of C1–C13 stay valid.

## Design deltas

- One ADR amends ADR-0020 §§2–3 for the pilot. Rank available work by
  current evidence at selection. Apply closure before breadth and the
  existing consumer ranking. Retain the two-plan cap and room for findings
  or structural work. A confirmed invalid success or panic can justify
  interrupting an active plan. `ROADMAP.md` retains C13’s goal, scope and
  acceptance and records the evidence that determines the next plan.
- At selection, the person or agent writing the next plan reconciles new
  completed nightly runs in `BACKLOG.md` §Findings and advances a recorded
  run ID only through the last contiguous reviewed run. Start with run
  `44891309220`, the last run reconciled at C12 close. Update existing
  reports by signature and record a new finding with replay evidence.
  Retain scoped docs review at retirement. Use `/close-cycle` for the C13
  shared acceptance and whole-project design and glossary review without
  automatically opening C14. During the pilot, `/release` owns public docs
  review. Review findings since the last recorded run at the checkpoint.
- The same ADR amends ADR-0027 §Decision 3 for C13. Default releases take
  a minor bump for `Breaking` and a patch for other consumer-visible
  bullets. Empty `Unreleased` gives no release. The human still selects
  what publishes and when. Full-gate reuse, green CI, semver checks,
  packaging checks and human-controlled tags stay in the release path.
- `GLOSSARY.md` defines **Continuous flow**. Update the entries for script
  corpus and refusal histogram to describe their role in pilot selection.
  Public API types, signatures and crate boundaries have no changes.

## Steps

**[1]** routine, **[2]** careful work within a given design, **[3]** an
unproven algorithm or bound. Grades select tiers in `.agents/tiers.md`.

- [x] Step 1 **[2]** — Write the pilot ADR and wire the selection and
  checkpoint rules into `AGENTS.md`, `docs/ROADMAP.md`, `docs/README.md`,
  `docs/BACKLOG.md`, `.agents/rules/docs-lifecycle.md` and the `plan`,
  `next`, `retire-plan` and `close-cycle` skills. Walk a case with two
  occupied slots and a new nightly signature. Confirm it is recorded
  and can inform the next selection without exceeding the cap.
- [ ] Step 2 **[2]** — Activate the release clause of the ADR in the
  `release`, `next` and `close-cycle` skills and `.agents/rules/git.md`.
  Run the release decision table below against the documented rule.
  Review a C13 checkpoint with an open finding already accounted for
  and a release candidate that passes its verification and package checks.
- [ ] Step 3 **[2]** — Apply the new selection rules once. Review completed
  nightlies after `44891309220`. Re-run the CAD-Recode reductions on a
  wheel from a recorded `main` SHA and report each outcome against its
  committed expectation. Update the C13 status and recommend one bounded
  geometry plan. Put the tangent post first if it still returns a body
  the full checker rejects.

## Acceptance

- Run `cargo test -p arris --test docs_refs` and `git diff --check`.
  Review live selection and release references in `AGENTS.md`,
  `.agents/{rules,skills}`, `docs/{README,ROADMAP,BACKLOG}.md` and
  `GLOSSARY.md` for conflicting instructions.
- Walk `Unreleased` on a disposable copy for empty (stop), ordinary
  bullets (patch), and `Breaking` (minor). Repeat with C13 marked complete
  and verify the same decisions. Exercise `tools/semver-gate.sh --self-test`.
- Check one real selection against its nightly run IDs and the reduction
  outcomes. Build the wheel with `maturin build --release` from
  `crates/arris-py` and install it in an isolated runner environment. Use
  the six `cq-sketch-*` reductions named in the sketch-contacts idea at
  arris-gym `90051d8c7f3f08ebb36f6a6a1c92ac60a042d84e` with their
  `expected.json` and `oracle.json`. Record checker results, typed refusals
  and measures where the program succeeds. A reproduced defect becomes
  input to geometry planning.
- The later C13 checkpoint uses the pinned arris-gym CAD-Recode corpus
  command in `tests/fixtures/c2/cadrecode/README.md` with the candidate
  wheel, `tools/real-parts.sh` and `tools/script-corpus.sh`. Record fewer
  than 76 failures in 968 programs, zero checker-refused bodies, the
  existing per-reduction criteria and no histogram row above C12’s close.
  Review fix-to-release time where a release occurred, nightly coverage
  and any work repeatedly deferred. The process plan can retire after
  step 3. The checkpoint remains on the roadmap for the geometry plans.

## Docs to update on completion

- `docs/adr/README.md` and the pilot ADR. Point to the effective clauses
  for selection and versioning.
- `AGENTS.md` Current state and `docs/ROADMAP.md` C13. Record the pinned
  rerun, next plan recommendation and checkpoint review criteria.
- `docs/BACKLOG.md` §Findings. Record the last reviewed run and replay
  evidence for any new findings. `GLOSSARY.md` reflects the pilot terms.
- `docs/ideas/continuous-flow.md`. Record that the pilot is active and
  remove the reference to this plan when it retires.

## Open questions

⚠ OPEN: At the C13 checkpoint the maintainer decides whether to keep the
pilot rules. Use the corpus results and pilot evidence recorded above.
