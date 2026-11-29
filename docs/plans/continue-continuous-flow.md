# Plan: continue-continuous-flow

- Started: 2026-11-29
- Milestone: Process work after the C13 checkpoint, beside the cycles
- Idea: [continue-continuous-flow](../ideas/continue-continuous-flow.md), option A absorbed

## Goal

Extend ADR-0094 through one further shared acceptance checkpoint. The
maintainer can choose bounded plans from current evidence and release
verified fixes using the changelog. C14 is the separately approved shared
checkpoint. Its review measures what changed in plan selection, what was
deferred, and how long verified fixes took to publish.

## Non-goals

Cycle scope and acceptance targets belong to the opening decision.
Geometry work, CI repairs, release preparation and permanent adoption
belong to their respective plans or decisions.

## Design deltas

- A follow-up ADR extends ADR-0094's selection, reconciliation, shared
  acceptance and release clauses through one more checkpoint and its
  release decision. ADR-0020's ranking, closure before breadth and the
  two-plan cap apply. Selection records which evidence determined the
  choice and which measured consumer problems were deferred. Reconcile
  Nightly from the existing contiguous marker, even if both slots are
  occupied. An already accounted-for finding can stay open at a passing
  checkpoint, subject to the separately approved acceptance criteria.
- Keep ADR-0027's release amendment for the duration of the extension.
  Empty `Unreleased` stops preparation, ordinary bullets give a patch,
  and a `Breaking` bullet gives a minor bump. The full gate, green CI,
  semver and packaging checks, and maintainer-controlled tags apply.
  `/release` reviews public docs against its candidate. Published artifacts
  supply timing evidence from the first verified fix to publication.
- Update the live workflow guidance and ADR index. In the roadmap, record
  the extension and add the dated publication evidence after the C13
  checkpoint snapshot. Use C14's approved shared acceptance criteria.
  Rust and Python APIs, crate boundaries and the glossary definition of
  continuous flow are outside this change.

## Steps

**[1]** routine with mechanical checks, **[2]** careful work in a given
design, **[3]** an unproven algorithm or bound. Grades select tiers in
`.agents/tiers.md`.

- [x] Step 1 **[1]** — Record the extension in the follow-up ADR and align
  the rules, skills and living docs below in one commit. Run the prose
  checks and walk the acceptance cases against the amended instructions.

## Acceptance

- Run `cargo nextest run -p arris --test docs_refs -p arris-check --test doc_drift`
  and `git diff --check`. Review active pilot instructions with
  `rg -n -i 'during C13|C13 pilot|C13 checkpoint|continuous flow' AGENTS.md GLOSSARY.md .agents/rules .agents/skills docs/README.md docs/ROADMAP.md docs/BACKLOG.md docs/adr/README.md`.
  C13's historical commands and results remain specific to C13. Current
  selection, close and release instructions agree on the extension's span.
- Walk three workflow cases against the edited guidance. With two slots
  occupied, a new Nightly signature is recorded under Findings without a
  third plan. With no next cycle approved, the roadmap carries no new
  numbered section. With a checkpoint approved, its close uses its own
  acceptance criteria and reports selection, deferral, Nightly and
  publication evidence before the next pilot decision.
- Walk `Unreleased` for empty, ordinary and `Breaking` cases against the
  version rule, `/next` and `/release`. Check the stop, patch and minor
  results before and at the shared checkpoint. Check that release
  verification and maintainer publication approval still apply.

## Docs to update on completion

- Add the follow-up ADR and its `docs/adr/README.md` entry. Preserve the
  accepted text of ADR-0094.
- Update `AGENTS.md` Current state and process rule, `docs/ROADMAP.md` C13
  and Named cycles, `docs/README.md` Document lifecycle, and
  `docs/BACKLOG.md` Findings guidance. Align the script corpus and refusal
  histogram usage in `GLOSSARY.md`.
- Update `.agents/rules/{docs-lifecycle,git}.md` and the `plan`, `next`,
  `retire-plan`, `close-cycle` and `release` skills for the extension.
- At retirement, link the pilot extension decision in the idea to the
  follow-up ADR in place of its plan reference.

## Open questions

The maintainer approved [C14's scope and acceptance](../ROADMAP.md#c14--benchcads-boolean-arrangements).
