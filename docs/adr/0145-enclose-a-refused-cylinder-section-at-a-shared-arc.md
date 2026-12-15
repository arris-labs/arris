# ADR-0145 — Enclose a refused cylinder section at a shared arc

- Status: accepted (2026-12-15)
- First use: S5 on the Dec 5 mixed split rim fillet (shard 0, chunk 135)
- Follows: ADR-0061 (mixed sections), ADR-0142 (outward spline span enclosure)

## Context

The radius `0.05` table stripe on the [rounded-box split rim][replay]
shares a circular end arc with the walked stripe. The complete support
trace returns `TubeCircle`. Even when two faces share an exact
isocurve, a second branch can cross both trim interiors. S5 requires a
proof over the retained trims before it can clear the pair.

## Decision

On a `TubeCircle` refusal for a cylinder and a NURBS face, S5 can prove
that all contact consistent with the two trims fits within a single
shared circular edge's tolerance. The cylinder coedge must be a line
of constant axial parameter with angular speed `+1` or `−1`. The
cylinder trim rectangle encloses the checker polygons and all trim
curves, using outward line endpoints or the positive-weight poles of
an in-domain NURBS pcurve. The rectangle covers every cylinder chart
point considered by the proof.

Apply ADR-0142's outward extraction to the spline, extending the end
spans to include its trim. Its rational axial coordinate is
`((P − O) · (X × Y)) / (Z · (X × Y))`, where `X`, `Y`, and `Z` are the
stored cylinder axes and `O` is its origin. This choice uses the dual
of the cylinder's stored frame. For each positive-weight span the
rational Bernstein coefficient hull encloses the whole axial range.
Intersect that range with the cylinder's axial trim interval.

For a surviving axial interval, project a candidate cylinder point
to the cap along the cylinder axis, then transfer its angle to the
shared edge's parameter and clamp it to the edge's finite range. In
the common angular chart the cap and the edge are both affine in
`cos t` and `sin t`. The sum of the 1-norms of their three coefficient
differences bounds their separation. Add the arc's speed bound times
the maximum parameter excess and the cylinder axis length bound times
the axial displacement. Charge the frame, angular and trigonometric
arithmetic at their input scales. Require the total to fit inside the
edge's own tolerance on every surviving patch.

S5 leaves any unresolved patch unchecked after the same span, depth
and cell limits as the shared-vertex enclosure. The work meter can
stop the proof. The support tracer, B1 and the boolean inherited
contact search keep their own rules.

## Evidence

The pinned mixed replay includes an independent exact-rational
Bernstein enclosure of the squared cylinder residual. The retained
spline extends axially beyond the cylinder trim. Every possible
contact surviving both trim enclosures falls within the shared arc's
tolerance. The same fillet and provenance pass Full live and after
native read-back. The crossing control retains a second intersection
on the supports. When it moves inside the cylinder trim, the enclosure
leaves the `TubeCircle` pair unchecked. An equivalent whole-turn chart
proves the separated side with unequal face tolerances.

[replay]: ../evidence/split-side-dec4-5-seams/README.md
