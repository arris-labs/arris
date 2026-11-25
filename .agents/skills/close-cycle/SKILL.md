---
name: close-cycle
description: Close a finished cycle or run the C13 checkpoint. Verify, reconcile findings, review design and glossary drift, and compress its roadmap section.
disable-model-invocation: true
argument-hint: <cycle or milestone, e.g. v0.2 — and optionally the next cycle's theme>
---

# /close-cycle — one roadmap, one section per cycle

`docs/ROADMAP.md` is a living design doc. A finished cycle shrinks to
its status line and the next section is appended when opened. Keep
the history in git and the roadmap in one file.

## Who does what

The session runs on tier 3 (`.agents/tiers.md`) and keeps what is
judgement: the finished check (1), `ROADMAP.md` (its drift and 5–7, the
next cycle's pick), `AGENTS.md`, the commit and the hand-over. The reading
goes to fresh subagents started with the full gate, in the background, each
editing only its own files and never committing:

| Subagent | Tier | Files it edits |
|---|---|---|
| findings (2) | 2 | `docs/BACKLOG.md` |
| drift (3), one per doc | 2 | `ARCHITECTURE.md`; `DATA-MODEL.md` with `GLOSSARY.md` |
| public docs (4) | 2 | `README.md`, `docs/COMPARISON.md` |

Each hands back its fixes with the code that proves each one, and anything
it could not settle. The session reads each `git diff` against those
hand-backs before step 9 and settles the open items itself; a fix it
doubts is reverted, not argued.

## Do

1. **Check it is finished.** Every line of the section done or moved to
   `docs/BACKLOG.md`; `docs/plans/` holds only `TEMPLATE.md`; the full gate
   (`.agents/rules/git.md`) green on this code: run `tools/gate-reuse.sh`
   first. It prints the sha of the nearest full gate already green on code
   this one has not changed (ADR-0085 §3): name that sha in the reply and
   reuse it. It prints none: run the full gate now, in the background, never
   waiting on CI. And
   last *finished* CI run on `main` green in every job (`gh run list
   --branch main`, `gh run view <id>`), since `oracle`, `wasm`, `parallel`
   and `python` run only there. A run still going is never watched: it is
   read again at the end of the close, and a red one stops it then.
   Stop and report any open acceptance requirement.
   For C13, run the shared acceptance in its roadmap section,
   including the pinned 968-program CAD-Recode command in
   `tests/fixtures/c2/cadrecode/README.md` against the candidate wheel,
   `tools/real-parts.sh` and `tools/script-corpus.sh`. Check the
   per-reduction fixture, checker, oracle and refusal criteria and the
   histogram against C12's close (ADR-0094).
2. **Reconcile the findings** (`docs/BACKLOG.md` §Findings). For C13,
   start after the last contiguous reviewed run and advance the marker
   per the findings rules. For other cycles, start at the cycle opening.
   Account for every failing job in that range
   (`gh run list --workflow=nightly.yml`) with a finding, a regression
   fixture or a named exclusion. A failure the triage lists as known
   (`tools/nightly-known.txt`) is accounted for by its finding's block.
   Record each new signature with replay evidence. Walk every block:
   `State` current (`raw` with numbers → `measured`; shrunk → names
   its `regression/<slug>`), `Reproduce` still replays, fixed blocks
   deleted with their fixture lifted, stale ones rewritten or deleted.
   At the C13 checkpoint, a finding with replay evidence can stay open
   if the shared acceptance passes.
3. **Whole-project drift review** (`docs/README.md`). Read
   `ARCHITECTURE.md`, `DATA-MODEL.md`, `ROADMAP.md` and `GLOSSARY.md`
   against the code and fix every sentence no longer true; a term the docs
   now use and the glossary lacks gets its entry. List the fixes in the reply, or say
   why nothing drifted.
4. **Public docs** — `README.md` and `docs/COMPARISON.md` are read against
   the code and `CHANGELOG.md`, not the roadmap, and fixed where they
   disagree:
   - `README.md`: every capability in its Features list is in the
     changelog or the code, and nothing the changelog says is in is missing;
     the "Not yet" list matches the refusals the code returns; every link
     resolves.
   - `docs/COMPARISON.md`: each Arris cell is true at the version being
     cut; the Open CASCADE column matches the `cadquery-ocp` pin in
     `tools/oracle/pyproject.toml`; every fixture path it cites exists
     (`ls`); every measured number is re-measured or still cited to its
     fixture; "What is not claimed" still holds.
   - Neither names a cycle or a plan: those belong to the roadmap.
   List the fixes in the reply, or say why nothing drifted.
5. **Compress the finished section** to: goal, one `**Status: done <date>,
   tag `vN`.**` line naming the risk retired and the ADRs taken, then the
   in / out / accept lists. Before deleting a sentence, grep `docs/`,
   `crates/` and `README.md` for its fact: a measurement or rationale that
   lives only here moves to the doc or code comment that wants it.
   For C13, record the completion date and checkpoint evidence, including
   nightly coverage, time from verified fix to publication where applicable,
   and work repeatedly deferred. Keep the maintainer's decision on whether
   to continue the pilot open until made.
6. **Open the next section and number it** (ADR-0020). At the C13
   checkpoint, leave the next section and its number for a separate
   decision (ADR-0094) and skip step 7.
   Otherwise open `## Cn — <name>`
   with goal, in, out, accept, from the roadmap's outline and the backlog.
   Choose the name by ADR-0020's rule — the refusal histogram over the
   real-part corpus and the first consumer's regressions, the consumer's
   ranking first while one waits on a swap — and record the numbers it was
   chosen on in the goal. Theme and in/out split are the **human's call**:
   propose; if the rule and backlog don't make it obvious, ask.
7. **`Spine:`** gains the new cycle by number; its name leaves "Named
   cycles, unordered"; the standing sections keep their numbers.
8. **`AGENTS.md` "Current state"**: one sentence for the closed cycle, a new
   `**Next:**`, still under ~15 lines. At the C13 checkpoint, record the
   pilot decision if made or call out that it is pending.
9. Commit `docs: close <cycle>`, the body listing the docs updated and the
   drift fixed.
10. **Hand over to `/release`**: tell the human to run it next — a closed
   cycle bumps the minor. Tags and pushes stay the human's. Before that,
   the reply prints `tools/step-rework.sh --since <the cycle's opening
   date>`, the per-tier rework table the grades are re-weighted on
   (`.agents/tiers.md`). Then suggest
   `/refactor-review`, unless a `docs/ideas/refactor-*.md` is still open:
   its milestone plans run in the new cycle's side slot.

## Keep to

- The finished section shrinks to its five parts, however useful the rest
  reads; its facts move to the doc that owns them.
- The next cycle's scope is the human's: propose it, and leave its plans to
  `/idea` and `/plan`.
- The version moves only through `/release`.

`$ARGUMENTS`
