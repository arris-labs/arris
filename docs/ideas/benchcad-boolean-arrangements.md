# Idea: BenchCAD's boolean arrangements

- Status: Accepted (A); the seven shaft collar cuts meet the C14 acceptance criteria.
- Raised: 2026-11-29
- Origin: The maintainer agreed to review evidence for the next cycle during the [continuous flow pilot extension](../adr/0106-extend-continuous-flow-through-c14.md#decision).

## Remaining work

Reduce the six bucket failures and two I-beam failures. The bucket
arrangement cannot assign a hole to a region. The I-beam arrangement
cannot complete a one-turn cycle. Trace the first wrong incidence in
each family. A reduction also determines whether a fix to one family
applies to another. The baseline programs, hashes and oracle rows are
pinned for all of C14. The bucket oracle rows each report three solids;
the I-beam rows each report one.
[Pinned BenchCAD corpus](https://github.com/arris-labs/arris-gym/tree/1d577e97620336a122099bce4d01f66d7b4abe82/tests/fixtures/c2/benchcad)

C14 also requires the three oracle-backed tangent-boss reductions to
pass. The November 28 Nightly draw still dangles on the bar end on the
current kernel. Compare its first wrong incidence with the reduction
for a boss near the bar edge. The three existing reductions already
give separate places to investigate.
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
