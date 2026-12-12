---
name: retro
description: Read a plan's (or this) session's transcripts and propose improvements to the agent's environment, most severe first.
disable-model-invocation: true
argument-hint: <pareto, plan slug, session id, or nothing for this session>
---

# /retro — improve the environment, not the code

The question is what in this repository's environment (steering files,
checks, tools, docs) made the work slower, wronger or more dependent on the
human than it had to be, and the smallest change that fixes it for every
later session.

## /retro pareto

For this argument use [ADR-0143](../../../docs/adr/0143-prioritize-work-by-impact-and-effort.md)
and stop after the comparison. Before the window ends label results
provisional and use equal elapsed periods. Group roadmap outcomes by
mechanism and check the linked before/after evidence. Include small probes
and stopped work in effort. Report how many planned defect families
reproduced at selection, with unknowns separate.

Use git commit dates in UTC and sum the Nextest Summary seconds in
`.git/arris-verify/<sha>.log` once per run ID. Report how many logs were
available. Show full gates separately where logs exist. These durations
measure test elapsed time, excluding compilation. Use session-digest
below, deduplicate sessions across slugs and exclude unrelated matches.
Count top-level elapsed time once, excluding overlapping child durations.
Show cached, uncached and output tokens separately. State gaps and
recommend keeping, adjusting or ending the experiment. Return the comparison in chat. Once the maintainer decides, record the
decision and comparison in the roadmap. Until then leave files alone.

## Session review

1. **Read the sessions.** Run `.agents/skills/retro/session-digest --slug
   <slug>` for a plan or pass `--session <id>` for a named session. With no
   argument, use `--session "$CODEX_THREAD_ID"` when Codex exposes that
   variable. Otherwise use this conversation's context. The digest prints
   human messages, skills, tools, failed calls and stalls for Claude Code
   and Codex sessions.
   Slug matching uses plan invocations and tool inputs that name the exact
   plan path. Use `--broad` to include incidental mentions when needed.
   For a previous checkout path, pass `--project-dir` for Claude Code
   or `--session` with the Codex session ID. Open a transcript only where
   the digest points at something. Compare cached and uncached input and
   output separately when token counts are available. Read the plan's commits
   too (`git log --grep='plans/<slug>'`). Print `tools/step-rework.sh
   --since <the plan's start date>` (its `Started` line; the whole history
   when no plan is named): a tier whose steps were often reworked is a
   grade candidate for step 2.
2. **Find the candidates**, each with its evidence (session id and a quote
   or command):
   - **The human stepping in**: a correction, a repeated instruction, a
     question about where things stand, an answer the agent could have
     looked up. Each is a missing rule, pointer or skill step.
   - **Navigation**: a fact that took many reads to find, or a doc the
     agent had to be pointed at. Fix with a sharper pointer where the agent
     already looks.
   - **Checks**: a mistake a lint, test or hook could have caught, or a
     check that exists but is not wired. A mechanical rule gets a check,
     not a sentence.
   - **Steering files**: in `AGENTS.md`, `.agents/rules/` and the skills, a
     sentence that changes nothing the agent would do anyway, restates what
     a command or config already says, phrases a goal as a prohibition, or
     has gone stale. Always-loaded lines cost every turn.
   - **Tool economy**: a long gate run repeated, a wait polled by hand, an
     oversized output read whole, a full gate run where the slice would do.
   - **Information access**: a log, oracle value, nightly artifact or
     machine fact the agent could not reach.
3. **Reply with the candidates, most severe first**: what happened (the
   evidence), the change (file and wording, or the check), and its cost.
   Change nothing yet.
4. Apply the ones the human accepts, one commit per change as `docs: …`
   (or `build`/`ci` for a check), the body citing the session it came from.

`$ARGUMENTS`
