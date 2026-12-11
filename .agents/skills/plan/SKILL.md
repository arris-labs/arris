---
name: plan
description: Write an executable plan under docs/plans/ from the template — commit-sized checkbox steps, acceptance corpus, design deltas including public-API changes, docs-to-update list — for a feature, refactor, or milestone. Use when the human says "plan", "let's do", "implement", names a milestone ("plan M0"), or accepts an idea's recommendation. Reads the idea file if one exists and absorbs it. Never starts executing.
argument-hint: <slug | milestone | accepted idea slug>
---

# /plan — from decision to todo

A plan is a todo the agent can execute step by step with a commit per step,
and the human can read in two minutes: under ~150 lines and ~10 steps.

1. **Check the limit.** Count active plans under `docs/plans/`, excluding
   `TEMPLATE.md`. During the continuous flow pilot, reconcile new Nightly
   runs, record new findings and replay evidence, and advance the
   contiguous reviewed marker per `docs/BACKLOG.md` §Findings even when
   both slots are full. If both slots are full, wait for a slot to select
   the next plan. A confirmed panic or successful
   operation yielding a checker-refused body can justify interrupting
   active work in an existing slot. To add a separate plan, retire one
   first (ADR-0094, ADR-0121). Outside the pilot, when both slots are full, report
   which plans occupy them and ask which to retire first.
2. **Gather.** Use the `docs/ROADMAP.md` links to read the relevant
   cycle or side milestone and its in/out/accept criteria. Use the
   `docs/BACKLOG.md` marker and matching findings, or the area index in
   §Raw ideas. Follow evidence links for the selected cases. Use
   `docs/ARCHITECTURE.md` and `docs/DATA-MODEL.md` to locate the operation,
   invariant and representation, then read the relevant headings or rows.
   Read the relevant ADRs,
   `.agents/rules/kernel.md`, `GLOSSARY.md`, and `docs/ideas/<slug>.md` if
   the plan comes from an idea.
   During the continuous flow pilot, compare current consumer reports,
   the refusal histogram, the script corpus
   and findings using closure before breadth and ADR-0020's consumer
   ranking. Keep room for findings or structural work. Record the plan,
   deciding evidence, intended acceptance and measured consumer deferrals
   in one dated roadmap entry, in the cycle section or §Active work for
   a side plan. Link shared checkpoint baselines, Nightly coverage and
   detailed evidence from the entry.
3. **Size it.** Work that will not fit ~10 steps is split into milestone
   plans, each with an acceptance of its own, riskiest first. Write only
   the first now, and list the others in its *Non-goals* as one line each.
4. **Absorb the idea.** Its decision becomes the plan's *Goal* and *Design
   deltas*, and the header cites `Idea: docs/ideas/<slug>.md (absorbed)`.
   The whole idea absorbed: delete the file in the same change (git keeps
   it). Only part of it: cut the file down to the rest and set `Status:
   Accepted (<option>); <part> absorbed by plans/<slug>`.
5. **Write `docs/plans/<slug>.md`** from `docs/plans/TEMPLATE.md`:
   - *Goal* is one paragraph of what is true when done; *Non-goals* fence the
     scope; overflow past the milestone's "out" list goes to
     `docs/BACKLOG.md`.
   - *Design deltas* name each design doc section, public type and
     signature, and crate boundary that changes. A non-obvious decision
     becomes an ADR — list it as a step. A `⚠ OPEN:` in a design doc that
     this plan closes is listed here with the ADR that closes it. A new
     term is named with its glossary entry.
   - *Steps* are commit-sized: each has an observable result and its own
     test, fixture or oracle comparison, could be reverted alone, and is a
     few lines long (its detail lives in *Design deltas* or its ADR). Order
     them so the riskiest unknown retires first — for kernel work that is
     almost always the geometric case nobody has proven yet, not the API
     around it. A step that adds a geometric case brings its fixture with
     an oracle value. Run the pinned consumer reproduction in the step
     that changes its behavior, or show that a local reduction preserves
     the stored geometry that selects the affected path and run that
     reduction. Keep the full consumer replay in final acceptance.
     Every step carries a complexity grade, which is also
     its tier, the model that executes it (`.agents/tiers.md`); a step
     that needs another tier names it, `**[1, tier 3]**`, never a model.
     State the scale once, above the list: **[1]**
     routine, the design says exactly what to write and the tests are
     mechanical; **[2]** careful, a geometric or numeric case to get right
     within a given design; **[3]** unproven, an algorithm whose robustness
     or bound has to be established here. A step whose only test is a CI
     run (another runner, a workflow) carries **[CI]** after its grade: it
     needs a push, so the plan's header says it runs on `plan/<slug>`.
   - *Acceptance* is an executable corpus run, ideally the milestone's own:
     which fixtures, which oracle values, which property tests. A pruning or
     acceleration step is held equal to its unaccelerated path (`classify`
     vs `classify_linear`) over samples with loose, unequal tolerances.
     For a new geometric certificate, name checker-valid cases that test
     its assumptions. When the contract gives bounds for individual
     entities, name the entities or repeated family under test and
     assert their extrema through the public query. Check the body union
     separately. Exercise applicable tolerance gaps, equivalent
     periodic charts, numerical stopping limits, and caller interruption
     through the first public entry point as soon as it lands.
     For a replay tool, exercise each failure stage named in acceptance in
     the step that adds the tool. Assert the nonzero exit and the saved
     stage, stem and typed details.
     Before setting a numerical threshold tighter than the model's linear
     tolerance, check it against the stored fixture or oracle record. If a
     step later shows the threshold is infeasible, raise the acceptance
     decision as soon as there is evidence.
     Name the oracle's measurement method for tolerance-gated comparisons.
     If acceptance covers both geometry agreement and consumer scoring,
     name the measurement method and baseline for each.
     A fixture with no closed form (a walked blend) is held to the second oracle's
     record (ADR-0073), taken before a law is chosen: when it is missing,
     step 1 takes it and no ADR fixes a law before it. A plan that needs
     the second oracle's machine says so in its header, so the human is
     asked when the plan is written, not partway through the run.
     For changes to hooks, verification or landing, include a scratch-clone
     case with the real hooks. Assert which SHA was verified and whether
     `pre-push` accepts it. For landing, cover a rebase whose final amend
     changes only prose and assert that static checks ran on the final tree.
     For tooling-only plans, name the affected checks and how to exercise
     any changed routing (see `/retire`).
   - *Docs to update* is written now, while the deltas are fresh — it is
     what `/retire` executes; `GLOSSARY.md` is on it when a term is
     new. Rustdoc on new public items is part of the steps.
   - *Open questions* carry `⚠ OPEN:` items, each with who decides and by
     which step. The agent decides by default — a speed bar, a tolerance,
     a rescope inside the plan — and records its pick and the reason. The
     human decides only a change to a cycle's scope on the roadmap, to the
     project's positioning, or what publishes or costs money.
6. **Check the acceptance inputs.** Generate each archive SHA-256 from the
   bytes at its pinned revision. Before handoff, check the hashes in the
   finished plan against those extracted archives with
   `sha256sum --check --strict`. Run each acceptance grep now. An acceptance
   line of the form "X appears nowhere outside Y" is run while planning, and
   every hit lies in a step's files: rewrite-seams' `Forward`/`Reversed` line
   covered three blend files no step named, and the retirement review found them.
7. Count the lines (`wc -l`); past ~150, move step detail into the deltas
   or split as in 3.
8. Reply with the step list and the open questions, then **stop**. The
   human edits the plan before `/work` starts it. The plan links the idea's
   decision (and its ADR) as settled; code and branches wait for `/work`.
   When the human narrows an implementation request to planning, finish the
   plan and any explicitly requested planning changes, then stop before the
   first implementation step.

`$ARGUMENTS`
