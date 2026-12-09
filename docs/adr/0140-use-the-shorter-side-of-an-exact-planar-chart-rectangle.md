# ADR-0140 — Use the shorter side of an exact planar chart rectangle in L4

- Status: accepted (2026-12-10)
- Related: [ADR-0112](0112-preserve-a-plane-section-beside-a-cylinder-seam.md)

## Context

L4 normally tests a loop against the chart clearance using its mean
width, twice the absolute area divided by the perimeter. For a rectangle
with sides `h` and `l` this gives `h*l/(h+l)`. Gym's smallest
CadQuery-admitted box is one binary64 step above the chart clearance.
Four planar faces have positive signed area and a shorter side above
clearance. Their mean widths fall below clearance.

## Decision

On a plane, consider four bounded straight pcurves whose oriented
endpoints meet exactly in the written chart. They must walk the four
distinct corners of an axis-aligned rectangle in order. Examine the
endpoints of the original pcurves before using the sampled polygon,
since discretisation closes junctions.

Require the shorter side to strictly exceed the existing chart clearance,
and require a finite, nonzero signed area. Derive the signed area from
the product of the sides and the order of the corners. The sign feeds
the ordinary outer-loop and hole checks. All other loops use the sampled
polygon rule, including the cylindrical seam strips of ADR-0112.
L4 and the Boolean's assembled-loop query use the same test.

## Evidence

The [minimum-width box fixture](../../tests/fixtures/primitive/box-checker-thin-face-area/README.md)
passes Full live and after native read-back, with all six face areas and
tight bounds matching the closed forms. L4 controls exercise the exact
threshold and the floats on either side, both windings, coedge rotation,
exchanged axes, translation, and a junction closed within tolerance.
The public I-beam cut exercises the admitted cylinder strip and the typed
narrow-chart refusal with rollback.
