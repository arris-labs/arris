# Idea: BenchCAD's boolean arrangements

- Status: Accepted (A); bucket portion absorbed by [plans/c14-benchcad-bucket-arrangements](../plans/c14-benchcad-bucket-arrangements.md). The shaft collars meet C14 acceptance.
- Raised: 2026-11-29
- Origin: The maintainer agreed to review evidence for the next cycle during the [continuous flow pilot extension](../adr/0106-extend-continuous-flow-through-c14.md#decision).

## Remaining work

Reduce the two I-beam failures. The arrangement cannot complete a
one-turn cycle. Trace the first wrong incidence and compare it with the
bucket traces when available. The baseline programs, hashes and oracle
rows are pinned for all of C14. The I-beam rows each report one solid.
[Pinned BenchCAD corpus](https://github.com/arris-labs/arris-gym/tree/1d577e97620336a122099bce4d01f66d7b4abe82/tests/fixtures/c2/benchcad)

C14 also requires the three oracle-backed tangent-boss reductions to
pass. The November 28 draw still dangles on the bar end. The November 29
draw repeats a turn fault after the second fuse. Compare their first
wrong incidences with the three existing reductions.
[Arrangement finding and replay](../BACKLOG.md#face-arrangement-is-not-a-subdivision-in-split-and-multi-tool-properties)

## Accepted decision

The maintainer approved option A and opened C14 for the 15 measured
arrangement faults. The C13 release and post-loft wheel produced the
same statuses, refusals and measure deltas in the 50-row selection.
That selection included the 15 arrangement faults, three other internal
faults, 24 oracle-agreeing retainer controls and eight hex nuts the
oracle marked invalid. The first C14 selection verified the narrower
39-row replay against the same pinned oracle rows. The measured faults
in existing operations rank first under ADR-0020. The open cycle's
roadmap records the shared acceptance, measured deferrals and the
evidence deciding each bounded plan.
[C14 decision and checkpoint](../ROADMAP.md#c14--benchcads-boolean-arrangements) ·
[ADR-0020](../adr/0020-the-direction-after-c3-closure-then-measurement.md) ·
[ADR-0106](../adr/0106-extend-continuous-flow-through-c14.md)
