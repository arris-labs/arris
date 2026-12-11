# Docs lifecycle: backlog → idea → plan → docs

Full rules in `docs/README.md` ("Document lifecycle"). The short version:

| Artefact | Where | Is | Lifetime |
|---|---|---|---|
| Backlog line | `docs/BACKLOG.md` | one sentence | until picked up or rejected |
| Idea | `docs/ideas/<slug>.md` | a **brainstorm**: problem, options, trade-offs, recommendation, decision for the human. No checkboxes. | until decided: accepted → absorbed by a plan and deleted; rejected → one line under "Rejected" in the backlog with the reason, file deleted; parked → kept with `Status: Parked` |
| Plan | `docs/plans/<slug>.md` | a **todo**: commit-sized steps with checkboxes, acceptance test, docs-to-update list | until retired: durable parts moved to design docs / ADRs, then deleted |
| Design doc | `docs/ARCHITECTURE.md`, `docs/DATA-MODEL.md`, their topic trees and `docs/ROADMAP.md` | the system as it is now, present tense | living |
| ADR | `docs/adr/` | a decision and its reasons | append-only |

- Not every backlog line becomes an idea, and not every idea becomes a plan.
  A small, obvious task skips the idea and goes straight to a plan; a large
  or contested one gets an idea first.
- At most **two active plans**. `docs/plans/` holding a third means retire
  one first.
- During the continuous flow pilot (ADR-0094, ADR-0121), `/plan` selects
  bounded work as a slot opens, from current consumer reports, the
  refusal histogram, the script corpus and Nightly findings. Record new evidence
  in `docs/BACKLOG.md` §Findings even with both slots full. Follow its current
  marker and matching headings. Keep shared run details in the linked
  evidence record. Record the selected plan, deciding evidence, intended
  acceptance and dated measured consumer deferrals in a brief entry in
  the cycle's roadmap section or §Active work for a side plan. Link
  fixtures, reports and findings for replay details. At the first retirement with
  consumer-visible bullets, start release preparation on the pinned
  source. Record the start, eligibility time or pending gate, and the
  maintainer's publication decision and reason in the roadmap (ADR-0121).
- **A plan is read in two minutes**: under ~150 lines and ~10 steps, each
  step a few lines (its detail lives in *Design deltas* or an ADR). Larger
  work is split into milestone plans, each with its own acceptance,
  planned one after the other.
- Keep shared contracts in the design indexes and write algorithm detail
  under `docs/architecture/` and representation detail under
  `docs/data-model/`. Cite the page and heading or invariant code in a plan.
  Update the owning page when behaviour changes.
- **An idea one plan covers only in part** is cut down when that plan
  absorbs its part: the file keeps only what is still unplanned, with
  `Status: Accepted (<option>); <part> absorbed by plans/<slug>`, and the
  next plan absorbs the rest and deletes it.
- **`GLOSSARY.md` holds the project's words.** A new or sharpened term is
  written there in the commit that first uses it in a design doc, ADR or
  public API; a word the glossary lists under _Avoid_ is replaced by its
  term.
- An idea holds options and a decision, its steps left to the plan; a plan
  links its idea's decision (and the ADR if one was needed) as settled.
- Skills: `/idea`, `/plan`, `/work`, `/retire` (which reviews the
  plan's diff against it and `.agents/review.md`) walk this pipeline;
  `/close-cycle` closes a roadmap cycle once its last plan is retired,
  reviews drift and compresses the finished section. A retired side plan
  leaves one milestone entry with its selection reason, result and evidence.
  Link shared deferrals to their dated record. At the pilot
  checkpoint it checks the open cycle's shared acceptance and reviews
  the pilot (ADR-0094, ADR-0121). The next section opens by separate
  decision. Keep one roadmap file.
