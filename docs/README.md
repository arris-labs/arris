# Arris docs

`ARCHITECTURE.md`, `DATA-MODEL.md`, their topic trees and `ROADMAP.md`
are the living design. ADRs record decisions and their reasons at the
moment they were taken and are never edited after acceptance
(supersede with a new one). `SEED.md` at the repo root is the charter:
problem, competition, differentiators, chosen stack, the decisions taken at
kickoff.

| Doc | What it holds |
|---|---|
| [architecture](ARCHITECTURE.md) | Crate layout, arena and handles, operation and error contracts, checker levels, threading and facade mapping. Links to algorithms under `architecture/`. |
| [data-model](DATA-MODEL.md) | Representation and operation provenance routes, shared [invariant codes](DATA-MODEL.md#invariants) and tolerance contracts. |
| [roadmap](ROADMAP.md) | Cycles and milestones with acceptance corpora; the work that stands beside them, and the named cycles not yet opened |
| [backlog](BACKLOG.md) | Current Nightly marker and review gap, finding signatures and replay links, raw ideas by area |
| [adr/](adr/README.md) | Architecture decision records |
| [glossary](../GLOSSARY.md) | The project's words, one meaning each, and the synonyms they replace |
| [review](../.agents/review.md) | What the review of a plan's diff checks, read by the reviewer at `/retire` |

Conventions used in these docs: `⚠ OPEN:` marks a question deliberately left
for implementation time; a decision that closes it gets an ADR.

## Document lifecycle

Three tiers, three lifetimes. Which tier a sentence belongs to is decided by
how long it should stay true.

| Tier | Files | Lifetime | Rule |
|---|---|---|---|
| Charter + decisions | `SEED.md`, `adr/` | Append-only | `SEED.md` is frozen at kickoff. A change of mind is a new ADR that supersedes an old one; the old one is never edited. |
| Design | `ARCHITECTURE.md`, `DATA-MODEL.md`, `architecture/`, `data-model/`, `ROADMAP.md` | Living | Update the owning page when behaviour changes. The roadmap keeps compact milestone status, selection, dated deferrals and acceptance with links to detailed evidence (ADR-0094, ADR-0121). |
| Ideas | `ideas/<slug>.md` | Until decided | A **brainstorm**, not a todo: problem, options with trade-offs, cost, conflicts, recommendation, the decision for the human. From `ideas/TEMPLATE.md`. Accepted → absorbed by its plan and deleted (a plan covering only part of it cuts the file down to the rest); rejected → one line under "Rejected" in `BACKLOG.md` with the reason, file deleted; parked → kept with `Status: Parked`. |
| Finding | `BACKLOG.md` §Findings | Until fixed | Record a measured defect under its signature with what, where, seen, reproduce, evidence and state. Follow the links for shared Nightly run records and longer replays. A reduction under `regression/` updates the finding's state. Reconcile at `/close-cycle` and at plan selection during the pilot (ADR-0094, ADR-0121). |
| Changelog | `../CHANGELOG.md` | Append-only per release | What a consumer can now do, the refusals they will hit, and each break with its fix. The commit that makes a change a consumer would notice writes its bullet under `Unreleased` (a plan's, at `/retire`); `/release` alone turns `Unreleased` into a version (ADR-0027). |
| Plans | `plans/<slug>.md` | Ephemeral | Created from `plans/TEMPLATE.md` when an idea is picked up; edited together; executed with checkboxes ticked and commits referencing it; on completion its commits are reviewed against it, the durable parts move to tier 1/2 and **the plan is deleted**. Deletion is the "done" signal; git keeps it. At most two plans active, each under ~150 lines and ~10 steps; larger work is milestone plans. |

Start with the [roadmap index](ROADMAP.md) for the current checkpoint
and [active work](ROADMAP.md#active-work), and check the
[Findings marker](BACKLOG.md#findings). Follow links for specific replays,
or use the [raw idea index](BACKLOG.md#raw-ideas) to read one area.
Keep one line per raw idea. Record measured defects under Findings with
their replay seed and commit. During the pilot, reconcile new Nightly
runs at selection, capture findings even with both slots full and advance
the marker only through the last contiguous reviewed run. Add a dated
roadmap entry for the selected plan, its deciding evidence and acceptance,
and measured deferrals. Link shared run records and unchanged baselines.

For a plan step, use the architecture and data-model indexes to find the
operation, representation and invariant. Read the relevant heading through
the next heading, or the keyed row or bullet. Follow references for
the specific design decisions and evidence the step uses.

Keep the split-side regression reading route within 16 KiB. Count UTF-8
bytes from the working tree for the roadmap's complete **Split-side blend
residuals** section, the backlog's complete **split-side-of-a-body-is-not-an-operand-clean-at-full**
finding, **Walked stripe construction** in the blend architecture, and
the E8, L5 and S5 rows in the data model. Include the documentation index
rows for those four routes, the roadmap's Active work link and preamble,
the backlog's Findings link, the Operation index's walked-stripe bullet
and the Invariants heading and preamble. Recheck the route if any of these
entries grows or moves. If the selection or finding is absent, use the
2026-12-12 working-tree measurements for both (1,954 bytes for the
selection and 1,723 for the finding). Count all other entries from
the current tree. Include trailing blank lines for complete sections.
Stop the Invariants preamble at the end of its first paragraph.

[ADR-0143](adr/0143-prioritize-work-by-impact-and-effort.md) governs
selection and work size. A small investigation can end with evidence in
the finding. Creating fixtures or changing code requires a plan.

The pipeline is walked by the shared skills `/idea`,
`/plan`, `/work`, `/retire` and, at a cycle boundary, `/close-cycle`
(`.agents/skills/`, symlinked into `.claude/skills/`), under the rules in
`.agents/rules/`. `/work <slug>` completes the plan and retires it.
Medium plans keep implementation and coordination in one session with
independent review. Large plans use fresh agents per step and a fresh
retirement coordinator (`.agents/tiers.md`). `/work <slug> step N` does one step
in the current session. `/contribute` guides a contributor from a fork
through a checked topic branch to a pull request. `/review-pr` guides the
maintainer through review and a verified landing (ADR-0091).
`inspect`, beside them, is how the agent sees a shape it is
changing without a GUI; `map` is how it sees the architecture — the crates,
then each module down to the deepest, an operation's stages — drawn from the
code and checked against the design docs. `/refactor` measures
structural debt and records it as one idea whose milestones compete
for a slot individually. For the human, `/next` says where things stand and
what to run, `/handoff` writes a note a fresh session continues from,
`/retro` mines a plan's sessions for improvements to this environment.

`AGENTS.md`'s "Current state" is capped at ~15 lines and speaks at milestone
granularity only. Current steps live in the active plan.

**Drift review** at `/retire` covers the design pages the plan
touches. Step 3 of `/close-cycle` checks both indexes, every page in their
topic trees, the roadmap and the glossary against the code. `/map`
checks code paths in both indexes and both topic trees. During the pilot
the shared checkpoint uses that review alongside the cycle's corpus acceptance and
Nightly reconciliation since the last recorded run (ADR-0094, ADR-0121).

A finished cycle **compresses in place**. `ROADMAP.md` keeps one section per
cycle with its goal, status line, in/out and acceptance. A retired side
milestone keeps one short entry and links its fixture or report evidence.
Keep incoming anchors, and link historical measurements and replay pins
from their summary. The next cycle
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
