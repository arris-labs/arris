# Idea: BenchCAD's boolean arrangements

- Status: Accepted (A); opened as [C14](../ROADMAP.md#c14--benchcads-boolean-arrangements).
- Raised: 2026-11-29
- Origin: The maintainer agreed to review evidence for the next cycle in [the continuous flow decision](continue-continuous-flow.md#decision).

## Problem and evidence

The training harness has 15 BenchCAD programs that Open CASCADE builds
and Arris stops with a face arrangement internal error. During splitting,
the arrangement divides a face into regions for classification. A hole
with no containing region or a cycle that fails the turning check leaves
the operation without a valid subdivision. The error messages identify
where detection occurs. Each family still needs a reduction to determine
the cause. [Boolean architecture](../ARCHITECTURE.md) ·
[BenchCAD fidelity report](https://github.com/arris-labs/arris-gym/blob/1d577e97620336a122099bce4d01f66d7b4abe82/tests/fixtures/c2/benchcad/arris-report.md)

The current replay used the 50 stems with either `checker_fail` or
`OpInternalError` in the pinned BenchCAD fidelity table. The C13 release
build at `19d2394d` and the post-loft candidate at `fcd91c38` gave identical
statuses, refusals and comparison deltas on every row. The candidate has
the same kernel and binding sources as the current checkout at `bebba9ff`.

| Replay subset | Rows | Result on both wheels |
| --- | ---: | --- |
| Bucket | 6 | `SplitFault::Hole` |
| Shaft collar | 7 | `SplitFault::Turn` |
| I-beam | 2 | `SplitFault::Turn` |
| Cable routing panel, sprocket, dovetail slide | 3 | Other internal errors |
| Retainer cap | 24 | Builds pass Full and agree with Open CASCADE |
| Hex nut | 8 | Arris `checker_fail`, oracle `invalid` |

The [pinned BenchCAD replay](https://github.com/arris-labs/arris-gym/tree/1d577e97620336a122099bce4d01f66d7b4abe82/tests/fixtures/c2/benchcad)
identifies the inputs by stem and program SHA-256. This review used
arris-gym `fe5a8446823e3e9d144b012dd5b1fc7a4d59708e`, with the pinned
oracle rows, no frozen verdicts, four workers and the report's 240 s run
deadline. The candidate wheel SHA-256 was
`6aee7d87596acaab3e93f5009e95668da15853ee3db320b074e31ad879b7648a`.
The candidate table digest was
`2703096a4d5ef7e694df0ad593f9273f932d0ece728e62b74ed5b75cdac937a4`.

The Nov 28 Nightly repeated a dangling section in the tangent-boss fuse
property at chunk 359. Three related tangent-boss failures already have
oracle-backed reductions after ADR-0104. The Nightly ran on `4408202a`,
so the new draw still needs replay on the current kernel. Its other red
jobs reported a torus turning-point refusal and the known CTC-02 drill
counts. The C13 checkpoint found zero parts blocked by a kernel row
across 38 real parts. The script histogram still builds 70 of 71 stages.
[Nov 28 Nightly](https://github.com/arris-labs/arris/actions/runs/46135104871) ·
[Arrangement finding](../BACKLOG.md#face-arrangement-is-not-a-subdivision-in-split-and-multi-tool-properties) ·
[C13 checkpoint](../ROADMAP.md#c13--the-harnesss-sketch-contacts)

## Constraints

ADR-0020 ranks what the consumer runs today ahead of unused API asks.
Closure means outputs of existing operations stay usable by the next
operation. Keep the Full checker, typed errors, provenance and the
manifold solid contract. The same error variant can have different causes
and calls for separate reductions. The cycle takes a number when approved
and opened. The pilot selects bounded plans as slots open and ranks new
evidence then. **Face arrangement** uses the existing topology meaning.
[SEED.md §6](../../SEED.md#6-core-features) ·
[ADR-0020](../adr/0020-the-direction-after-c3-closure-then-measurement.md) ·
[ADR-0094](../adr/0094-pick-the-next-plan-from-current-evidence.md) ·
[ADR-0104](../adr/0104-cylinder-supports-order-a-fitted-rim-crossing.md)

## Options

### A — Open BenchCAD's boolean arrangements

**In** — The six buckets, seven shaft collars and two I-beams above, plus
the three existing tangent-boss reductions as a kernel corpus gate.
The new Nightly tangent-boss draw can inform plan selection after replay.
Use the same deciding programs and oracle reports throughout the cycle.
Allow roughly 8–12 plan steps across bounded plans, depending on how many
distinct causes the reductions reveal.

**Out** — Other BenchCAD internal errors and the invalid hex-nut controls,
tight box reporting, gear loft interpolation, blends, unrelated Nightly
traces and plugin CAD API asks. The four C13 contact investigations stay
open. Each can be ranked again if fresh evidence changes its priority.

**Accept** — Recreate the 15-row slice from the pinned table by selecting
`OpInternalError` rows whose message begins `kernel bug: the face
arrangement is not a subdivision`. Assert the family counts of 6, 7 and
2 and verify every program SHA-256 against its oracle row. Replay the
slice and the 24 retainer controls with `tools/cq_corpus.py --corpus
benchcad --slice … --replay-oracle-rows …` on the checkpoint wheel.
All 15 must build and pass Full after native read-back within the pinned
deadline, with zero internal errors, checker failures, timeouts or
crashes. Compare volume, area, centroid and bounds under the existing
fidelity rules and record topology. If the oracle disagrees with a closed form,
document the independent reference. If a case proves to require a
non-manifold result, bring its topology evidence back for a scope decision.
The 24 retainer controls must continue to agree, the three tangent-boss
fixtures must pass their committed oracle comparisons, and every new
reduction must carry its own oracle. Preserve the 938 C13 CAD-Recode builds
by stem with zero checker failures or internal errors, the real-part
refusal histogram with no new battery failure, and the 70/71 script result.
[Fidelity rules](https://github.com/arris-labs/arris-gym/blob/1d577e97620336a122099bce4d01f66d7b4abe82/docs/adr/0005-the-agreement-tolerance-is-set-from-a-calibration-set.md) ·
[C13 replay recipe](../../.agents/skills/close-cycle/SKILL.md#cad-recode-on-the-c13-candidate)

### B — Prioritise BenchCAD bounds

The historical report gives 198 `cq-cross-hole-bounds` verdicts and other
distinct bounds families. Start by measuring the consumer's use of
`Model.tight_bounds`, since the worker still calls `Model.bounds` and
Arris already certifies a clevis pin and cross-hole collar. A focused
consumer replay and any remaining kernel cases would take roughly 3–7
plan steps. The current internal failures would stay open.
[ADR-0093](../adr/0093-a-tight-box-is-outer-within-the-linear-tolerance.md) ·
[Consumer fixture](https://github.com/arris-labs/arris-gym/tree/1d577e97620336a122099bce4d01f66d7b4abe82/tests/fixtures/regression/cq-cross-hole-bounds)

### C — Leave the next cycle unopened

This costs zero cycle plan steps now. The maintainer can revisit the
decision on a new blocking consumer report or a changed histogram. The
15 reproduced internal errors would have no shared checkpoint.

## Recommendation and decision

Choose A. It targets live internal errors on oracle-valid consumer
programs and gives the pilot a measurable shared result. Reconsider the
scope if a fresh replay changes the 15-row baseline, the reductions show
a topology outside the contract, or a consumer reports a higher-ranked
blocker. The maintainer approved option A in
[Q3](continue-continuous-flow.md#q3--open-benchcads-boolean-arrangements).
The [C14 roadmap](../ROADMAP.md#c14--benchcads-boolean-arrangements) holds
the active scope and acceptance criteria.
