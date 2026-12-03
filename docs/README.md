# Arris docs

`ARCHITECTURE.md`, `DATA-MODEL.md` and `ROADMAP.md` are the living design;
ADRs record decisions and their reasons at the moment they were taken and are
never edited after acceptance
(supersede with a new one). `SEED.md` at the repo root is the charter:
problem, competition, differentiators, chosen stack, the decisions taken at
kickoff.

| Doc | What it holds |
|---|---|
| [architecture](ARCHITECTURE.md) | Crate layout, layer rule, arena and handles, operation signature and error model, the checker, threading, how a consumer's kernel facade maps on |
| [data-model](DATA-MODEL.md) | Geometry enums and parametrisations, topology entities, pcurves, tolerances, the invariant list, provenance, native format |
| [roadmap](ROADMAP.md) | Cycles and milestones with acceptance corpora; the work that stands beside them, and the named cycles not yet opened |
| [adr/](adr/README.md) | Architecture decision records |
| [glossary](../GLOSSARY.md) | The project's words, one meaning each, and the synonyms they replace |
| [review](../.agents/review.md) | What the review of a plan's diff checks, read by the reviewer at `/retire-plan` |

Conventions used in these docs: `⚠ OPEN:` marks a question deliberately left
for implementation time; a decision that closes it gets an ADR.

## Document lifecycle

Three tiers, three lifetimes. Which tier a sentence belongs to is decided by
how long it should stay true.

| Tier | Files | Lifetime | Rule |
|---|---|---|---|
| Charter + decisions | `SEED.md`, `adr/` | Append-only | `SEED.md` is frozen at kickoff. A change of mind is a new ADR that supersedes an old one; the old one is never edited. |
| Design | `ARCHITECTURE.md`, `DATA-MODEL.md`, `ROADMAP.md` | Living | Present tense describes the system as it is *now*. The commit that changes behaviour updates the doc. Git keeps the history. `ROADMAP.md` carries one status line per milestone. During the continuous flow pilot the roadmap also records plan selection, deferrals and shared acceptance evidence (ADR-0094, ADR-0121). |
| Ideas | `ideas/<slug>.md` | Until decided | A **brainstorm**, not a todo: problem, options with trade-offs, cost, conflicts, recommendation, the decision for the human. From `ideas/TEMPLATE.md`. Accepted → absorbed by its plan and deleted (a plan covering only part of it cuts the file down to the rest); rejected → one line under "Rejected" in `BACKLOG.md` with the reason, file deleted; parked → kept with `Status: Parked`. |
| Finding | `BACKLOG.md` §Findings | Until fixed | A defect a nightly, a fuzz target or the differential **measured**, in the fixed shape there: what, where, the run and commit and seed it was seen on, how to replay it, the measured numbers, and its state. Written down the moment it is seen — `Seen` and `Reproduce` are what keep it replayable after the run's artifacts age out. Shrinking it to a `regression/` fixture changes its state, not its home. Reconciled at `/close-cycle` and at plan selection during the pilot (ADR-0094, ADR-0121). |
| Changelog | `../CHANGELOG.md` | Append-only per release | What a consumer can now do, the refusals they will hit, and each break with its fix. The commit that makes a change a consumer would notice writes its bullet under `Unreleased` (a plan's, at `/retire-plan`); `/release` alone turns `Unreleased` into a version (ADR-0027). |
| Plans | `plans/<slug>.md` | Ephemeral | Created from `plans/TEMPLATE.md` when an idea is picked up; edited together; executed with checkboxes ticked and commits referencing it; on completion its commits are reviewed against it, the durable parts move to tier 1/2 and **the plan is deleted**. Deletion is the "done" signal; git keeps it. At most two plans active, each under ~150 lines and ~10 steps; larger work is milestone plans. |

Raw ideas go in `BACKLOG.md`, one line each. A line that needs thinking
becomes an idea; one that is obvious goes straight to a plan; not every idea
becomes a plan. A defect someone *measured* — a red nightly job, a fuzz
crash, a differential disagreement — is not a raw idea and does not go on
that list: it goes under `BACKLOG.md` §Findings, in its own shape, carrying
the seed and the commit that replay it. During the continuous flow pilot,
the plan author reconciles new Nightly runs at selection and advances
the marker only through the last contiguous reviewed run. The roadmap gives the reason for the selected plan and
which measured consumer problems were deferred.
Capture new findings even with both active plan slots filled. The
pipeline is walked by the shared skills `/idea`,
`/plan`, `/work`, `/retire-plan` and, at a cycle boundary, `/close-cycle`
(`.agents/skills/`, symlinked into `.claude/skills/`), under the rules in
`.agents/rules/`. `/work <slug>` with no step **conducts** the plan: each
remaining step runs in a fresh subagent on its tier (`.agents/tiers.md`), and
a fresh coordinator retires the plan. `/work <slug> step N` does one step
in the current session. `/contribute` guides a contributor from a fork
through a checked topic branch to a pull request. `/review-pr` guides the
maintainer through review and a verified landing (ADR-0091).
`inspect`, beside them, is how the agent sees a shape it is
changing without a GUI; `map` is how it sees the architecture — the crates,
then each module down to the deepest, an operation's stages — drawn from the
code and checked against the design docs. `/refactor-review` measures
structural debt and records it as one idea whose milestone plans run
in the side slot. For the human, `/next` says where things stand and
what to run, `/handoff` writes a note a fresh session continues from,
`/retro` mines a plan's sessions for improvements to this environment, and
`/wait-what` asks for the last reply again in plain words.

`AGENTS.md`'s "Current state" is capped at ~15 lines and speaks at milestone
granularity only; progress narrative goes into the roadmap's status lines
and the plan being executed.

**Drift review** at `/retire-plan` covers the design docs the plan
touches. Step 3 of `/close-cycle` checks the whole project's design docs
and glossary against the code. During the pilot the shared
checkpoint uses that review alongside the cycle's corpus acceptance and
Nightly reconciliation since the last recorded run (ADR-0094, ADR-0121).

A finished cycle **compresses in place**: `ROADMAP.md` keeps one section per
cycle with its goal, status line, in/out and acceptance. The next cycle
is appended below when opened and takes its number at that moment
(ADR-0020). At the shared checkpoint the maintainer decides whether to
continue the pilot. Opening another cycle takes a separate decision
(ADR-0094, ADR-0121).
Start release preparation at the first retirement that yields a
consumer-visible batch. Record its pinned source and start time, its
eligibility or outstanding gate, and the maintainer's publication decision
and reason in the roadmap (ADR-0121).
Keep one roadmap file.

## What is different from an application's docs

Arris is a library, so three things an application's process leaves implicit
are written down here:

- **Acceptance is a number, never a picture.** A milestone closes on a
  corpus run: checker green, oracle values matched, counts and volumes
  asserted. `inspect` renders pictures for the *agent's* eyes during work;
  no picture is ever a test.
- **The public API is a design doc.** A change to a public type or
  signature is a design delta in the plan, and rustdoc on every public item
  is part of the step, not a follow-up. Pre-1.0, breaking changes are
  allowed but named in the commit body.
- **Every failure becomes a fixture.** A geometry bug is shrunk to a
  minimal case and committed with the desired assertion before it is fixed
  (`.agents/rules/kernel.md`).
