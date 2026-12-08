# Retiring a plan in Codex

- Use the [Codex conduct guidance](../../work/references/codex.md) for
  agent notifications and terminal errors. Give each fix agent the
  finding, affected commit, relevant plan and ADR sections, and the
  fixture and source paths it needs. Give the review agent the full plan
  and commit list for its cross-step review.
- Record verification and acceptance job details at launch in the
  coordinator's log. The coordinator owns the acceptance waiter and reads
  its result. Give the conductor the pinned SHA and final results in the
  retirement handback. Send an interim message when the conductor needs
  to act or acceptance misses its expected finish. Within retirement,
  rely on the agent's terminal result for review and fix handbacks.
- Start each acceptance run once for the pinned SHA. While it runs, do the
  independent retirement work listed in the skill. Use the runner's
  completion notification or the existing `launch-at-commit.sh --wait`
  waiter. For a scheduled status check near the expected finish, read the
  result first. Open the log on failure or a missed finish. If the turn
  resumes, recover the pinned SHA and existing job results before
  launching a run.
  If the runner terminates the waiter, keep the same job directory and
  expected finish. Read its verdict if present. Otherwise use a completion
  notification or schedule a check near the expected finish when supported.
  A new waiter can attach to the same job. If it reports a missing verdict
  after acquiring the completion lock, inspect the job log and recover
  from the last recorded passing phase.
- In the review brief for singular topology or tolerance changes, ask
  which fixtures exercise both sides of the threshold and which downstream
  operations prove the resulting topology can be used or fails with the
  intended typed error.
