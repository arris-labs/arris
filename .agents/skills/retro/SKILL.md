---
name: retro
description: Read a plan's (or this) session's transcripts and propose improvements to the agent's environment, most severe first.
disable-model-invocation: true
argument-hint: <plan slug, session id, or nothing for this session>
---

# /retro — improve the environment, not the code

The question is what in this repository's environment (steering files,
checks, tools, docs) made the work slower, wronger or more dependent on the
human than it had to be, and the smallest change that fixes it for every
later session.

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
