# ADR-0138 — Scope retirement for standalone replays

- Status: accepted (2026-12-07)
- Extends: ADR-0085 §3

## Context

The cross-hole bounds rescore added a manually invoked replay and its
report. The reviewed tip reproduced that report and the C16 continuity
artifacts, and passed the named Rust and Python probes. The full gate
also passed, spending 2,494 seconds in workspace Nextest
(session `01a24d47-8326`).

## Decision

`tools/gate-reuse.sh --retirement-scope <base> <tip>` selects focused
acceptance for prose, workflow YAML, standalone shell tooling and the
explicitly listed cross-hole replay files. The replay's recipe and
expected results remain corpus inputs and require the full gate when
changed. When wiring a listed replay file into automated checks, remove
that file from the focused list in the same commit.

Focused retirement runs the plan's named acceptance on the verified tip
and exercises changed routing. A full retirement runs those checks and
the workspace gate. Focused acceptance writes no full-gate record.
Commit verification and full-gate reuse retain their existing rules.

## Extension: helical gear diagnostics

The explicit focused list includes the manually invoked helical gear
diagnostic scripts, Gym patch, reports and replay instructions. Retirement
still runs the named Rust loft probes, the pinned Gym replay and the
continuity checks. The full gate spent 2,413 seconds in workspace Nextest
on this standalone replay (session `01a251e4-ca02`). Added files outside
the list follow the ordinary retirement scope rule.
