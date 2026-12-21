---
name: next
description: Identify the highest-value remaining Arris idea by impact and effort, choose one feasible next action and report relevant project state.
disable-model-invocation: true
---

# /next — what deserves the next unit of effort?

Read-only. Recommend one action. Leave execution, Nightly reconciliation,
plan changes and commits to the owning skills. Never start a build,
probe or gate to answer this question.

## Gather current evidence

- Check `git status --short`, HEAD, recent commits and the last milestone.
  Read the active roadmap entries, measured deferrals, shared checkpoint
  and consumer reports that bear on the choice. Treat prior recommendations
  as hypotheses. Check for a later replay, fix or decision before repeating one.
- Scan both active plans (exclude the template), remaining steps, acceptance,
  blockers and dependencies. Include untracked drafts in the two-slot count.
- Review every file under `docs/ideas/` except the template, including
  untracked drafts and reports without a status. Identify what remains
  open in each. Check parked triggers and later evidence that changes
  the counts or closes part of an idea. Follow the strongest leads to
  their consumer reports, fixtures and current-main replays.

## Find the highest-value idea

Apply the Pareto principle across the ideas. Group overlapping reports
by mechanism and compare the smallest useful part of each idea. Look
for one change that could unlock several independent workflows. Weigh
the severity and reach of the remaining problem, confidence in the
evidence and the effort through verification. Count each gain once.
Separate generated variants, historical failures and preserved results
from likely new gains. Avoid unsupported scores or a fixed 80/20 split.

Pick the best-supported idea even when urgent work takes precedence.
If the evidence is thin, name the uncertainty that could change the pick.
If none has actionable work left, say so.

## Check project state

- Check `docs/BACKLOG.md` Findings, the contiguous marker and gaps against
  `gh run list --workflow nightly.yml --branch main --limit 3`. Check
  `gh run list --branch main --limit 3` and distinguish a remote failure
  from a regression on local main. Report unavailable evidence as unknown.
- Check `CHANGELOG.md` Unreleased and Breaking, release preparation and
  the cycle boundary. Use `.agents/rules/git.md` for the default bump.
  Read the latest tag with `git describe --tags --match 'v*' --abbrev=0`
  and counts with `git rev-list --count <tag>..main` and
  `git rev-list --count origin/main..main` where available.

## Choose one action

Apply [ADR-0143](../../../docs/adr/0143-prioritize-work-by-impact-and-effort.md).

1. Compare the best available active step with the strongest outside
   opportunity. Consider consumer blockers, correctness risks, release or
   checkpoint work, and recurring engineering costs. An existing plan,
   a recent Nightly failure or an accepted refactor has no automatic lead.
   Include the highest-value idea in this comparison.
2. First contain confirmed urgent faults under ADR-0143. Distinguish
   incorrect success from unchecked geometry, typed refusal and timeout.
   A crash in a consumer worker warrants investigation. Establish which
   revision and component failed before calling it a current kernel fault.
3. For each contender ask what changes for callers, how often, how certain
   we are, and what it costs **from here** including review, oracles and
   verification. Compare the remaining cost to finish active work with the
   cost of switching. Ignore sunk effort. Favor a shared fix supported by
   independent cases over another isolated variation at similar severity.
   Use the trial allocation as a guide when choices are close.
4. If uncertainty could reverse the ranking, choose the cheapest probe
   that would resolve it. Specify the input, control or expected verdict,
   budget and what result would change the decision. Reuse a matching
   replay. Require a concrete reason to repeat it.
5. Check feasibility. With two slots occupied, a bounded `/plan probe`
   can still win. Never propose a third plan. For an urgent confirmed
   fault use an existing slot or identify the decision needed to free one.
   Flag missing access, unresolved acceptance and other sessions' files.
   Never recommend committing unrelated edits. If the best action is
   blocked, choose a useful independent action or state the exact unblock.
   A slot may stay empty.

## Reply in one screen

Lead with the winning command and its concrete argument, or the one
decision needed if nothing can proceed. Use the following order.

- **Next** — one executable action and the result it should produce.
- **Top idea** — link the winning idea file and name the specific gain.
  Cite its strongest measurement and revision. Explain why it beats the
  closest competing idea for the effort. If it also wins Next, combine
  the rationale with Why now. Otherwise explain what takes precedence.
- **Why now** — cite the strongest measurement with its source and
  revision. Explain why this beats the runner-up for the effort and
  what evidence would reverse the choice. Give no second command.
- **State** — compress cycle, slots, remaining steps and grades, relevant
  ideas, findings, Nightly gap, dirty paths, unpushed count, tag, commits
  since tag, CI and release status. Include plan size and delegated tier
  when applicable. For a pending release give the pin, preparation start,
  gate or eligibility and maintainer decision if known.

Use `/plan probe <finding-or-idea> <case>` for one unresolved question,
`/plan <slug>` for a justified open slot and `/work <slug>` for an
executable plan. A ready retirement, release, shared close or due
`/retro pareto` review competes on the same evidence. Respect required
gates and the maintainer's release, pilot and cycle decisions.
