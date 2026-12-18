# ADR-0151 — Refine crossing planar trim chords on shared edges

- Status: accepted (2026-12-18)
- Extends ADR-0052 and ADR-0096
- Preserves ADR-0003 and ADR-0077

## Context

The [CAD-Recode witnesses](../evidence/backlog/cadrecode-prediction-score-tessellation.md#first-crossing-witnesses)
show five proper chord crossings at the score and half-score chords:
circle against line, circles on one loop, and circles on two loops.
Their stored trim intervals are disjoint. Halving the chord globally
still refuses two of the three reductions. The analytic fixtures capture
each arrangement with independent Open CASCADE expectations.

## Decision

Before composing mesh positions, walk the sampled planar rings in CDT
order. Use the same endpoint filtering, first-use chart coordinates,
orientation and repeated-point handling as the rings emitted to CDT.
Each emitted segment retains the outgoing coedge and its bounded
parameter interval. An x-span sweep with a y-span rejection bounds
candidate discovery to overlapping boxes. Exact orientation signs
identify proper crossings, excluding endpoint contacts and overlaps.
Only circle/line and circle/circle chart supports can authorize a
split. Lift the stored pcurves into the XY plane preserving parameters
and check their support hits against both intervals. A coincident or
uncertain result, a tangency, or a hit in both intervals leaves the
constraints to CDT.

For a disjoint pair, insert the midpoint of each implicated interval
whose pcurve and edge curve are circular, strictly between the endpoints
and outside both endpoint balls. Requests are deduplicated and committed
in edge and parameter order. Each inserted parameter is evaluated on
the shared edge and is available to every incident coedge. Reapply the
radius-ordered tangent-circle pass before each crossing scan so an
inserted inner sample can affect the enclosing edge.

A planar face with a circular trim depends on all of its loop edges.
Close the selection transitively over these faces and their edges,
starting at the selected faces' edges. Tangent-circle dependencies lie
within this same closure. Surface requirements for an edge still come
from all its coedges. Each connected set therefore sees the same
inputs and iterates in the same order in a subset and the whole body.
Only selected faces proceed to CDT. A crossing found solely in a
dependency face can request shared samples. Its refusal is surfaced
when that face is selected.

Stop after eight insertion rounds and one final check. Eight halvings
resolve angular spans down to one part in 256 locally without repeating
the global initial sampling at finer chords. Every edge retains at
most `MAX_SEGMENTS_PER_PIECE + 1` parameters, including endpoints, and
an insertion at capacity is refused. Per-face scratch is linear in
the number of coedge samples. For `n` sampled segments, one scan takes
`O(n log n + k)` candidate steps for `k` pairs with overlapping
x-spans, at worst quadratic. Storage of the closure is linear in
face–edge incidence; request storage is bounded by the remaining
capacity on each edge. Every scanned candidate, ring sample and
propagated incidence is metered. The cylinder budget control grows from
1,141 to 2,281 ticks; the cube, sphere and torus controls are unchanged. An interruption propagates before
mesh emission. If a demonstrated crossing persists without progress,
return the face and both segment references in the typed crossing.
Other intersections keep CDT's ordinary refusal.

The three promoted fixtures and strict Gym replay pass within this
limit. A tight slot ending `10⁻⁶` model units inside a radius-10 disc
exercises exhaustion at chord 0.2 after eight insertion rounds and
succeeds at chord 0.005 after six. Its subset returns the same crossing
and a budget one step below the refusal interrupts sampling.

## Consequences

Local sample counts and metered work can increase. Neighboring faces
share the extra samples without a snap or a looser chord. A subset may
scan the other planar rings in its dependency closure. Nonplanar rings,
unsupported pcurve pairs and genuine crossings retain their existing
CDT handling.
