# ADR-0108 — Reuse torus support for an image on a coincident cylinder

- Status: accepted (2026-11-29)
- Extends: ADR-0107, ordering a fitted edge against a cylinder ruling
- Amends: ADR-0036, locating a planar meridian for a ring blend

## Context

A bore cut can supply a circular rim whose plane differs from its cap's
plane by coordinate rounding. Taking the rim curve as the planar
meridian shifts the fillet's extremal circle with it. A subsequent drill
can then lie in the cap plane and miss the tangency certificate on the
torus.

A repeated cut can meet a cylindrical wall left by the first cut with a
different seam on the same support. A fitted boundary between that wall
and a torus becomes an edge image. A common block may also replace a
piece of the receiving seam. The arrangement still has a fitted ray
tangent to the ruling at their shared pave.

## Decision

In a ring blend, use the cap support's axial height measured from the
rim centre as the plane meridian's height. The offset intersection and
the contact foot both use that meridian. This locates the rolled surface
from the two face supports even when the shared rim was computed from
a distant cylinder origin.

For a fitted edge image between cylindrical faces, require the two
cylinder supports to agree to coordinate rounding. Their radii agree,
their axes are parallel up to sign, and the projections of their origin
difference on the receiving cylinder's transverse frame axes vanish
within projected rounding. Read the torus through the other use of
the image's source edge in the source shell. This gives the torus and
the receiving cylinder to the same contact certificate used for a
new section in ADR-0107.

Both boundary halves must come from the same original straight edge
and have constant-`u` pcurves on the same written ruling to rounding.
This admits a common block's replacement pcurve in the same chart.
Both views of the fitted ray use the certified direction. The stored
curve, pcurves, paves and provenance still follow their existing rules.

## Evidence

The [bore-made rim and repeated drill reductions](../../tests/fixtures/regression/benchcad-shaft-collars.md#bore-made-rim-and-repeated-drill)
pass Full after native read-back, as do both original programs. Open
CASCADE gives one genus-1 solid for each reduction. Repeating the drill
with a half-turn seam change preserves the solid's measures. The case
with a seam below the cap by half a face tolerance is outside the
contact certificate.
