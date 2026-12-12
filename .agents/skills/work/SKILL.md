---
name: work
description: Execute selected steps or complete and retire a plan with coordination sized to its risk.
disable-model-invocation: true
argument-hint: <plan slug> [step number or range]
---

# /work — one step, one commit

`/work <slug> step N` (or `N-M`) works those steps in this session
using *Do*. With no step, finish and retire the whole plan. With no slug, use the
sole active plan or ask which of two. Read [ADR-0143](../../../docs/adr/0143-prioritize-work-by-impact-and-effort.md).

Before starting an unverified historical family, including in an older
plan, run the bounded current-main check from `/plan` or reuse its pinned
result. Check each direct verdict. If all pass, identify missing coverage
and propose the smallest remaining work. If this changes agreed acceptance,
stop for that decision before expensive captures. Never silently drop
fixtures, tick unrun checks or retire an incomplete plan.

- **Medium** — follow *Do* in this session for each remaining step,
  carrying forward replay paths and results. After the last step verify
  HEAD with `tools/verify.sh --status HEAD`, fix any red under the affected
  step and follow `/retire` here with independent review. Give one combined
  report. Skip the between-step handoffs and step 7 prompts. If a new
  proof, contract change or wider risk emerges, record why and switch to
  *Conduct* for remaining work.
- **Large** — follow *Conduct* through retirement. Use this route for
  older plans without a size unless clearly Medium under ADR-0143.

Both routes honor *Keep to*, requested ranges and **[CI]** boundaries.
An explicit range ends before retirement. For a whole plan continue
between steps without waiting for another invocation.

## Do

1. Open `docs/plans/<slug>.md`; target the first unchecked step or the given
   range. No slug: one active plan is it; two means ask which, naming each
   one's next step. Re-read its *Design deltas* and any `⚠ OPEN:` naming it.
   Follow the architecture and data-model indexes to the named headings
   or rows. Read the relevant material and follow its references as needed. A
   **[CI]** step is worked on `plan/<slug>`, and the push its test needs is
   asked for before writing it, not after.
2. Before the step's first build, follow **Build space** in
   `.agents/rules/git.md` with the planned target and replay paths. Implement
   the step with its test, fixture or oracle comparison, the docs it changes
   and rustdoc on every new public item.
3. Run only the step's own tests (`ARRIS_PROPTEST_CASES=16 cargo nextest
   run --profile fast -p <crate> --test <file>` or `-E 'test(/^<area>_/)'`;
   a slow-set test the step changes by name, without the profile) and
   `cargo fmt --all`. The hook runs
   fmt and clippy at the commit; the doctests and the `fast` slice run after
   it, verified on the commit's own tree (ADR-0078, `tools/verify.sh
   --status`). Leave gate selection to `/retire` (ADR-0138). A step
   needing a full gate sooner says why in its commit. A step that makes a
   property's cases dearer names its slowest shard's time at 16 cases in
   the commit body; the full gate pays sixteen times that, and `fast`
   stops a test at 8 min. A run expected past a minute goes with
   `run_in_background`, and the step goes on with what does not depend on
   it (`.agents/rules/git.md`, no foreground waits) — a subagent of
   *Conduct* does the same and ends its turn only when the commit is in
   `git log`: the harness moves any foreground command to the background
   after 180 s whatever its `timeout`, and its completion notification
   resumes the subagent. For a geometric change,
   look at the result (`inspect` skill) before trusting a green test.
4. Read your own `git diff --cached` against `.agents/review.md` and
   `.agents/rules/kernel.md` before committing: an `unwrap` on geometry, a
   public item nothing calls or tests, a test whose input or assertion got
   weaker while its name and doc comment keep the old claim. A weakened
   test is a plan open question, never a quiet edit.
   Before ticking a replay step, regenerate its tracked reports using the
   files staged for the step and the declared pinned inputs. Verify that
   every retained reduction reproduces its claimed stage and typed outcome.
5. Commit `type(scope): summary (plans/<slug> step N)` with the box ticked
   in the same commit; the body says why, cites docs/ADRs, names any public
   type or signature changed.
   A commit that repairs an earlier step's work names that step, never the
   step in hand (`.agents/rules/git.md`, attribution). A commit whose hook
   runs the test half inline is meeting an earlier commit's red (the
   previous verification failed); the fix of that red carries the earlier
   step's suffix, and the step in hand commits after it.
6. A step that shows the plan is wrong edits the plan in that commit and
   says so; a rescope inside the plan is the agent's to decide, written as
   *Settled* with its reason, and the work goes on. A failure that resists a first fix gets the `inspect` skill's
   diagnosis loop (a red loop, then ranked hypotheses) before any theory. A geometry failure outside the step's scope becomes an ignored
   `regression/` fixture in the same step (`inspect` skill); its fix is a
   backlog line.
7. Reply: what landed, the commit, anything surprising. For a replay capture,
   include the capture path and the exact successful command for consuming
   it, with its working directory, interpreter and required environment.
   Then list every remaining unchecked step, one line each — number,
   `[weight]`, short title, what it depends on or may rewrite — mark the
   next, and end with `/work <slug> step N` (or `N-M`). Stop unless a range
   was requested.

## Keep to

- One step per commit, its box ticked only when its test ran.
- No foreground wait: no `until`, `while` or `sleep` loop on a gate, a test
  run or CI. The completion notification is the wait.
- A classifier "no verdict" error is transient: retry the identical call
  once; don't rewrite the command into variants.
- A failing hook is fixed, or the step stops and says why; `--no-verify`
  is never the way past it.
- A case that will not pass with the design as written is an open question
  in the plan, never a widened tolerance, a wildcard `match` arm or a
  fallback path.
- An open question, a fork between designs or a rescope is the agent's,
  whoever the plan names: take the recommended option, write it as
  *Settled* with its reason, and go on through the requested range. Only a
  push, publish, branch, a change to the plan's acceptance or a product
  question (what the kernel offers its callers) waits for the human.
- The last ticked box of an explicit step or range leaves the plan open for
  `/retire`.

## Conduct

In Codex, read [the Codex workflow](references/codex.md) before launching
or waiting on subagents.

1. Read the plan; for each unchecked step note its tier: its grade, or
   the tier it names (`**[1, tier 3]**`). A **[CI]** step stops the
   conductor before it starts: its push is the human's.
2. For each step in order, include a short reading list in the handoff:
   applicable repository rules, relevant ADRs, design page headings or
   invariant codes, and
   source entry points. The step agent follows references as needed.
   Pass on the command and capture path from any earlier replay it uses.
   Start one fresh subagent on the step's tier
   (`.agents/tiers.md` says how in this harness), and wait for its
   hand-back: the harness delivers it, never a poll of its output. Its prompt: "Work step N of `docs/plans/<slug>.md` in this
   checkout by *Do* in `.agents/skills/work/SKILL.md`, that one step only,
   and commit it. A run whose result you need goes in the foreground
   under `timeout` if it ends within 3 minutes, else with
   `run_in_background`, and you end your turn only when the commit is in
   `git log -1`, never while a run or the commit's hook is pending; the
   commit's test half is not yours to wait for. Never `until`/`while`/`sleep`
   in Bash or Monitor; `tools/verify.sh --status` waits for you. You answer to the conductor, never the human:
   hand back the commit id and anything surprising, or the question that
   stopped you." The conductor writes no code itself; it alone talks to
   the human.
   A notice that the subagent is waiting on its own background work is
   interim. The job owner reports the pinned SHA, expected finish, exit-status
   path and log path when starting a long job. Use the harness exit result
   when it retains one. The conductor waits for the owner; the owner opens
   the log on failure or at the first check after a missed expected finish. In Claude Code, use the harness
   notification and set a one-line `ScheduleWakeup` fallback after at
   least 20 minutes (about 60 for a full gate).
   Follow the job-wait rule in `.agents/rules/git.md` for command jobs.
3. On each hand-back, check what landed: the last commit names `(plans/<slug>
   step N)`, the plan has step N ticked, `git status` is clean. Its test
   half may still be running: that is not a failure, and the next hook or
   the push waits on it.
   - A question only the human may answer (*Keep to*: a push, publish,
     branch, change to the plan's acceptance or product question): stop and
     relay it.
   - Not landed for any other reason: one fresh subagent one tier up (3
     stays 3) gets the step and the first one's report; a second miss
     stops the conductor with both reports.
4. After the last box, read `tools/verify.sh --status` for HEAD, waiting on
   a run in flight. `pass` is the plan's tip verified. `fail` is an earlier
   step's red: a fresh subagent on that step's tier fixes it in a commit
   carrying that step's suffix, before retirement. Start a fresh
   retirement coordinator with the slug, verified SHA, acceptance commands,
   any replay commands and capture paths it needs, the plan's docs
   checklist, and the path to
   `.agents/skills/retire/SKILL.md`. Use a fresh agent when it can
   delegate the review and fixes on their specified tiers. Where nesting
   cannot do that, hand off to a fresh top-level session with the same
   brief. Wait for its hand-back using the harness rule above.
5. Reply as *Do*'s step 7 does, one line per step conducted (its commit,
   its tier, anything surprising), then the retirement's reply.

`$ARGUMENTS`
