# Plan — compact selection and retirement records

- Started 2026-12-12 from `599e91bb`, beside C16.
- Idea: docs/ideas/refactor-agent-docs.md (milestone A absorbed).
  The maintainer accepted option B and the four linked entry points.

## Goal

Find current work, known signatures, selection reasons and measured
deferrals without loading old Nightly reports or completed plan narratives.

## Non-goals

Design pages follow in milestone B. No geometry, ADR, release or cycle
change. Preserve concurrent split-side selection edits separately.

## Design deltas

Keep one ROADMAP and the existing BACKLOG Findings slugs (ADR-0086).
Use focused evidence pages, with one run record shared by its findings.
Keep the contiguous review rule and measured deferrals (ADR-0094,
ADR-0121). Update the instructions that create these records.

## Steps

[1] routine, [2] careful, [3] unproven.

- [x] Step 1 **[2]** — Compact BACKLOG. Group raw ideas, retain each
  action and link longer evidence. Keep current finding summaries and
  replay links, separate historical records. Check all 57 real headings,
  226 ideas, triage, marker, replay fields and relative links.
- [ ] Step 2 **[2]** — Compress ROADMAP and update docs/README.md,
  lifecycle, /plan, /next, /retire and /close-cycle. Check histogram,
  acceptance, dated deferrals, incoming anchors and /next lookup.
  Keep a separate heading for older tooling.

## Acceptance

Run the prose hooks (docs_refs and doc_drift). Compare anchors, local
links, replay evidence, selection reasons and numbers with `599e91bb`.
Check `git diff --exit-code 599e91bb -- crates tests tools` and unchanged
/map inputs. Count bytes for the split-side selection and latest
witnesses separately, aim for 3 KiB combined before routing. Read the
marker, open gap, active plan and current checkpoint from summaries alone.
The combined 16 KiB test follows in milestone B.

## Docs to update on completion

Record results beside C16. Preserve the active kernel work and hand
off the remaining design milestone in the idea.

## Open questions

None.
