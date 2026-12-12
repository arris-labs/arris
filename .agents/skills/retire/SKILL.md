---
name: retire
description: Close a completed plan with independent review, verification, documentation updates and build cache cleanup.
disable-model-invocation: true
argument-hint: <plan slug>
---

# /retire — move the durable parts, delete the rest

Run directly or after `/work` by the current coordinator for Medium
and a fresh coordinator for Large. Both use the same independent review
and checks ([ADR-0143](../../../docs/adr/0143-prioritize-work-by-impact-and-effort.md)).
The handoff carries the plan slug, verified SHA, acceptance commands,
required replay inputs and the docs checklist. Deletion is the done signal.

## Do

In Codex, read [the Codex workflow](references/codex.md) before launching
review or waiting on verification.

1. **Check the handoff and review the commits.** Every step of
   `docs/plans/<slug>.md` is ticked. Check that HEAD matches the verified
   SHA, or verify HEAD with `tools/verify.sh --status HEAD` if starting
   directly. Use the harness-specific wait in `.agents/rules/git.md`.
   Before retirement builds, follow **Build space** there with the planned
   target and replay paths.
   Start the review in a tier 3 subagent (`.agents/tiers.md`). Give it the
   plan file, `.agents/review.md`, `.agents/rules/kernel.md`, `GLOSSARY.md`
   and the plan commits from `git log --format='%h %s' --grep='plans/<slug>'`.
   It reads each commit with `git show`, since other plans may interleave.
   Report findings by axis. A fresh subagent on the tier of the affected
   step fixes each hard finding in its own commit
   (`fix(scope): … (plans/<slug> review)`). Resolve judgement findings on
   the charter's terms (`SEED.md`) and state the decision in the reply.
   A product question waits for the human. Deferred findings go in the
   backlog.
2. **Verify the reviewed tip and start acceptance.** Once review and fixes
   have handed back, pin HEAD and run `tools/verify.sh --status <sha>`.
   Fix any red verification before launching acceptance on that SHA's tree.
   If a review fix changes geometry or iteration, run the affected corpus
   slice on the reviewed SHA before the full gate. Where the public
   operation accepts a work budget, use one on representative fixtures
   and report the fixture and variant on exhaustion.
   Start each acceptance command once. Recover a recorded pass only for
   the same reviewed SHA, command, inputs, environment and required cache
   mode with a successful exit record. Rerun on uncertainty. Use the
   existing gate tools for gate reuse. Never substitute a probe for
   acceptance. Run outstanding acceptance via
   `tools/at-commit.sh <sha> sh -c '<runs>'` using the harness-specific
   wait rule. In Codex without a completion notification, run
   `tools/launch-at-commit.sh <sha> <new-job-directory> sh -c '<runs>'`.
   It starts the same pinned run with default interrupt handling and
   records the SHA, log and exit status in the job directory. Once
   independent work is done, use `tools/launch-at-commit.sh --wait <job-directory>`
   for an interruptible wait that returns the recorded status.
   For acceptance with large captures, use separate build and capture
   phases. Immediately before each phase, run
   `tools/build-headroom.sh --phase <GiB> <output-paths...>` with that
   phase's estimate. Place captures and job records on filesystems with
   sufficient space for their writes. Launch each phase in its own job
   directory so its SHA and exit status survive a later phase's failure.
   Resume from the first phase without a recorded pass on the same SHA.
   Run `tools/gate-reuse.sh --retirement-scope <base> <sha>`, using the parent
   of the first plan step as the base. For `focused`, run the plan's named
   acceptance checks on the verified SHA and exercise any changed routing.
   For `full`, also include `tools/full-gate.sh <absolute-log>` with its
   normal cache setting (ADR-0138).
   Prefix the commands for oracle comparisons the plan touched with
   `ARRIS_ORACLE_CACHE=off`, for example
   `ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus -E 'test(=primitive_box)'`.
   Run `cargo nextest run -p <crate> --features parallel` for each of
   `arris-mesh`, `arris-ops` and `arris` whose changed files intersect
   `git grep -l 'feature = "parallel"' crates`. Include
   `tools/py-test.sh` if the plan touched `crates/arris-py`.
   As job owner, report the pinned SHA, expected finish (about 55 minutes
   for the full gate), exit-status path or harness job ID, and log path.
   Inspect the log on failure or at the first check after a missed expected
   finish. Give the conductor the result in the hand-back. Steps 3–8 can proceed during acceptance. A red
   result stops retirement until fixed and verified on the new tip.
   A prose-only plan uses the commits' hooks as its gate.
3. Execute *Docs to update* line by line, present tense, no "as of this
   plan". A closed `⚠ OPEN:` gets its ADR now, listed in
   `docs/adr/README.md`.
4. **Drift check** every design doc the plan touched against the code and
   list the fixes in the reply. During the pilot, `/close-cycle` does the
   whole-project design and glossary review at the shared checkpoint
   (ADR-0094, ADR-0121).
5. `docs/ROADMAP.md`: update the status line. For a side plan, move its
   entry from active work to completed milestones and reduce it to one
   short entry with the dated reason, before/after result and evidence.
   Separate new workflows, risks eliminated or coverage gained from
   preserved baselines. Link available timings or session IDs for
   `/retro pareto`. Avoid a new replay just to populate metrics. Link the shared checkpoint and
   dated deferrals where relevant. If the plan completes a milestone,
   report it and follow the tag rules in `.agents/rules/git.md`.
6. `AGENTS.md` "Current state": one milestone-level sentence, under ~15
   lines. Its `**Next:**` line names
   `/plan <slug>` while the slug has no file under `docs/plans/`, and
   `/work <slug>` only once it does.
7. `CHANGELOG.md` `## Unreleased`: the plan's bullets if a consumer would
   notice (`.agents/rules/git.md` §The changelog). Every public type or
   signature the commit bodies name goes under `### Breaking` with its fix;
   merge with bullets commits already added. Never the plan's history.
   During the pilot, when this retirement yields the first batch with
   consumer-visible bullets, mark the release opportunity in the open
   cycle's roadmap (ADR-0121).
8. Deferred work gets one action in the matching `docs/BACKLOG.md` area or
   an update to its existing finding. Link longer evidence and shared run
   details from that record.
9. Once acceptance is green and HEAD is verified, `git rm docs/plans/<slug>.md`; commit all as `docs: retire plan <slug>`,
   the body listing the docs updated. `git grep -n <slug> -- ':!docs/plans'`
   comes back empty first: the docs-refs test refuses a file citing it. An
   idea's `absorbed by plans/<slug>` status and the backlog's mentions are
   reworded to name the part done ("the rewrite seams part is done"), not
   deleted. An idea whose last part this plan absorbed is `git rm`'d in the
   same commit (`docs/README.md`, the idea lifecycle), and `git status
   --short` shows no staged or tracked change left behind.
10. **Start pilot release preparation** if step 7 identified the first
    batch. Pin the retirement commit, record its SHA and preparation
    start in the roadmap, and start the existing checks in the `release`
    skill. Record eligibility or the outstanding gate. Bring the eligible
    batch to the maintainer and record the publication decision and reason.
11. **Sweep the build cache** (`target/` grows past 100 GB otherwise; build
   output only, never `target/oracle-cache`), in the background under the
   verification's lock, so it waits out a verification in flight and none
   starts while it deletes their binaries:

   ```sh
   flock "$(git rev-parse --git-common-dir)/arris-verify/lock" sh -c '
     cargo sweep --stamp
     cargo nextest run --workspace --no-run && cargo clippy --workspace --all-targets
     cargo sweep --file
     rm -rf target/debug/incremental target/verify/debug/incremental
     CARGO_TARGET_DIR=target/verify cargo sweep --time 2'
   ```

   `target/verify` is the verification's build output (ADR-0078); its last
   line drops what no verification has used in two days (a week left it at
   175 GB beside `target/debug`'s 93 GB on 2026-11-07), and the next one
   rebuilds the rest.

   Report how much it freed.
12. End with **one recommended next step** from the roadmap's open lines,
    the other plan and the backlog: the skill and its argument, and one
    sentence on why it beats the alternatives. If the retirement records
    the first release opportunity while checkpoint work remains, surface
    `/release` for the existing gate and eligibility checks. Otherwise
    apply ADR-0143 to the recommendation and leave Nightly
    reconciliation and selection to the next `/plan`. When the open
    cycle can run its shared acceptance, recommend `/close-cycle` with
    that cycle (ADR-0094, ADR-0121). Suggest `/retro <slug>`
    first if the plan's sessions had friction worth mining (long stalls,
    repeated corrections, the human asking where things stand).

Durable facts move to the design docs and ADRs; the plan itself is
deleted, not summarised or kept for reference — git has it.

`$ARGUMENTS`
