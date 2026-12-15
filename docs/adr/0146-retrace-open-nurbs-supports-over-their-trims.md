# ADR-0146 — Retrace open NURBS supports over their trims

- Status: accepted (2026-12-15)
- First use: S5 on the Dec 5 NURBS split rim fillet (shard 2, chunk 131)
- Follows: ADR-0068 (marched sections), ADR-0142 (trim enclosures)

## Context

The two walked stripes at the Dec 5 drilled-cylinder split rim
have open charts. The first chart's low end and the second chart's high
end approach within the patch-flush tolerance across a turn of the
stock wall, beyond both trims. The
marcher's patch-flush guard stops before it reaches the singular
descent at the shared arc. The retained faces have one shared end arc.

## Decision

When the NURBS marcher refuses an open NURBS pair as `Unsupported`,
S5 can trace the section again on the portion of each chart that
encloses its trim. The pair must share an edge. S5 accepts only
line and in-domain positive-weight NURBS pcurves for the enclosure.
Outward line endpoints, the pcurve pole hulls and the checker polygons
give a rectangle containing every parameter the checker can classify
inside either face. Intersect each rectangle with its support's
parameter domain, which contains all projections onto that support.
If at least one rectangle shortens its support, restrict the spline by
knot insertion. This preserves the surface at the retained parameters.
Both charts must remain open after restriction.

The restricted section still runs the patch-flush guard, boundary and
turning seed isolation and constrained singular descent. Any unresolved
section or interruption leaves the retry undecided. The checker uses
the original surfaces, both trims and the existing shared topology
tolerances for every returned branch, isocurve and point. B1 and the
boolean contact search use the complete supports.

## Evidence

The [pinned Dec 5 draw][replay] retains one isocurve and no other
branches or points. The isocurve follows the finite shared arc within
its own tolerance in both directions. The original model and native
result with the same provenance pass Full. The Dec 4 pairs and Dec 11
control already return their shared arcs on the complete supports.
A synthetic pair with both patch overlap and a crossing exercises
the restricted trace. The crossing is reported when both trims
contain it, disappears when either clips it, and retained patch
overlap leaves the pair unchecked.

[replay]: ../evidence/split-side-dec4-5-seams/README.md
