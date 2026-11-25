# ADR-0094 — Pick the next plan from current evidence during C13

- Status: accepted for the C13 pilot (2026-11-26)
- Amends ADR-0020 §§2–3 and its ranking amendments as described below.
- Amends ADR-0027 Decision 3 when the release clause is activated in
  `.agents/rules/git.md` and the release workflow skills.

## Context

C13 has a measurable target over 968 CAD-Recode programs. Since its
scope was picked, touching lumps have landed on `main` and can change
which reductions still fail. Each new consumer report or nightly run can
also change which work is worth taking next. The existing cycle workflow
fixes the scope before the first plan and reconciles nightlies at close.
Reviewing the evidence when selecting each plan brings that feedback into
the decision sooner.

See the [corrected baseline chronology](#activation-and-context-correction).

## Decision

1. **Select each bounded plan when a slot opens.** Use current consumer
   reports, the refusal histogram, the script corpus and nightly findings.
   Apply closure before breadth and ADR-0020's ranking, including its
   amendments for blocked consumers and measured refusals. Keep at most
   two active plans and room for findings or structural work. Record in
   the C13 roadmap which evidence determined the next plan and what it
   aims to prove. A confirmed panic or a successful operation returning
   a body the full checker refuses can justify interrupting active work.
   Use an existing slot for the response or retire a plan before adding
   another.
2. **Reconcile nightlies at selection.** The author selecting the next
   plan reviews new Nightly runs on `main` after the recorded run in
   `docs/BACKLOG.md` §Findings. Start at run `44891309220`, reconciled at
   C12 close. Review the jobs, including known signatures reported in
   green jobs. Update existing findings by signature and record new ones
   with replay evidence as soon as they are seen, including when both
   slots are occupied. Advance the recorded run only through the last
   contiguous reviewed run, leaving the marker before any gap. An
   accounted-for finding can remain open and inform the next plan.
3. **Keep C13 as a shared acceptance checkpoint.** Keep its goal, scope
   and checker, oracle and corpus criteria in the roadmap. Retirement
   checks the design docs the plan touches. At the C13 checkpoint,
   `/close-cycle` runs shared acceptance, reconciles nightlies since the
   recorded run and reviews the whole project's design docs and glossary
   against the code. Record the corpus results, time from verified fix
   to publication where applicable, nightly coverage and any work
   repeatedly deferred. The maintainer decides whether to keep the
   pilot. Opening a new cycle takes a separate decision. Unopened cycles
   still take their number when opened under ADR-0020.
4. **Choose releases by the changelog when the release clause takes
   effect.** During the pilot and at its C13 checkpoint, `/release`
   selects a minor bump for a `Breaking` bullet and a patch for other
   consumer-visible bullets. Empty `Unreleased` stops the release. The
   maintainer chooses what publishes and when. `/release` reviews the
   public docs against the release candidate. Keep full-gate reuse, green
   CI, semver and packaging checks and human-controlled tags.

## Consequences

The roadmap shows the current reason for the next plan. The findings
record preserves what was reviewed and makes a failure replayable after
the nightly artifacts expire. The shared checkpoint, scoped plan
retirement and release each have their own evidence. Existing numbered
cycles and tags retain their meanings. This decision changes no public
type, signature or crate boundary.

## Alternatives considered

- **Keep the previous selection cadence.** The scope of the next cycle
  stays visible, but work that lands or is reported within C13 can change
  which plan should be first.
- **End cycles immediately.** Evidence could choose plans in the same
  way. C13 already has a shared acceptance target, which provides the
  means to evaluate this pilot before making a permanent decision.

## Activation and context correction

The baseline CAD-Recode run used the 0.11.1 wheel released on 2026-11-16.
Touching-lump support landed on `main` on 2026-11-18. C13's scope was
recorded and the cycle opened on 2026-11-22 (`b8ce8f32`, `53b49baa`).

Decisions 1–3 took effect in `7ea8c14b` on 2026-11-26. Decision 4 and
its amendment to ADR-0027 Decision 3 took effect the same day in
`eb2f67e8`, which updated the git rules and release workflow skills.
