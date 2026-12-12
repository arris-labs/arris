# ADR-0143 — Prioritize work by impact and effort

- Status: accepted (2026-12-13)
- Extends ADR-0020 and ADR-0094 for work selection and execution

## Context

All three [Dec 11 draws](../evidence/split-side-dec11-blends/README.md)
already gave the intended results at the start of the investigation.
Five steps added regression coverage. Their five fast runs alone took
36 minutes in aggregate (11,598 test executions, session 01a26a16-8362).
The earlier fixes covered more cases than their original witnesses.
Replaying related failures together can reveal that gain before we plan.

## Selection

Keep closure before breadth. Reconcile Nightly in order, even with both
slots occupied. Group reports by failing mechanism across dates and
consumers. Preserve every seed, fixture obligation and distinct signature.
Repeated draws measure recurrence. Count independent affected workflows
separately from generated variants.

1. Interrupt for a confirmed panic, corruption, silently wrong answer,
   successful operation producing invalid geometry or critical consumer
   regression. Contain the fault first. Use an existing slot or retire a
   plan before adding another (ADR-0094). Preserve agreed acceptance.
2. Otherwise compare the strongest candidate with the best competing use
   of the effort. Weigh severity, observed exposure, shared mechanism and
   confidence against implementation steps, oracle access and verification
   cost. Prefer a demonstrated blocker or a reusable fix. Separate unchecked
   results from violations and safe refusals. File size alone cannot
   justify a refactor. Identify rework, defects or the change it enables.
3. When the choice depends on an assumption, do the cheapest discriminating
   check first. Pin the current main SHA and input. For historical failures
   replay the exact call and check the intended verdict, including Full
   and native read-back where applicable. A green property that permits
   internal errors is insufficient. For performance, profile representative
   slow inputs and a control under the same budget. Bound the probe by
   cases or time. Record the decision it will change before running it.
4. If the behavior already holds, link the evidence to the finding and
   identify existing regression coverage. Batch missing fixtures by
   mechanism. If evidence is unavailable or inconclusive, record the gap
   and the smallest next probe. Keep the finding open. Promote only the
   residual fault or a justified coverage gap. Give parked work a concrete
   trigger for reconsideration.

Use the existing finding, idea or roadmap entry once. Record the baseline,
expected gain, cost and why this wins in a few lines. Name the alternative
deferred and link its evidence. A spare slot can stay empty.

## Execution

| Size | When | How |
| --- | --- | --- |
| Small | Bounded diagnosis, evidence or prose only | One session, no plan. Update the existing record if useful. Use ordinary hooks for a commit. |
| Medium | Known design, one or two independently testable steps, including batched regression fixtures | One session implements and coordinates retirement. Keep independent review. |
| Large | New algorithm, numerical proof, invariant, public contract, cross-cutting risk or more than two steps | Fresh agent per step and fresh retirement coordinator. |

Small work stops before changing code, tests, corpus inputs, automation
or contracts. A new fixture requires a plan even when behavior already
holds. Size determines coordination only. Keep the two-plan cap, oracle
and fixture rules, independent review of plans, verification, release
and push gates. ADR-0138 selects retirement scope. Explicit acceptance
remains binding. Escalate when evidence changes the risk. Ask before
changing agreed acceptance. A stopped investigation earns no pass.

## Evaluate after two weeks

Compare Dec 13–26 with Nov 29–Dec 12, 2026 (UTC) in `/retro pareto`.
Try roughly 60% of effort on consumer outcomes, 25% on correctness
families and 15% on tooling and structure. These are guides across work,
never quotas or reasons to delay urgent fixes. Use available session
durations, assigning each session once by primary purpose.

Compare newly successful workflows, confirmed wrong answers eliminated,
families resolved and regressions introduced or escaped. Count each gain
once, with preserved baselines reported separately. Compare verification
minutes and uncached input and output tokens per comparable gain. Aim to
halve overhead without increasing escapes. Report raw totals, missing data
and zero denominators. Revisit the split and coordination rules with the
maintainer. Cycle opening and publication remain separate decisions.
