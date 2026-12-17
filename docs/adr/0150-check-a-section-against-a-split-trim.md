# ADR-0150 — Check a section against a split trim

- Status: accepted (2026-12-17)
- Extends the face arrangement in ADR-0004

## Context

In [spring 014759](../../tests/fixtures/boolean/torsion-spring-common-containment/README.md)
one pave divides a NURBS trim into two uses. A section closes the walk
and the walk turns once despite an interior crossing. Each trim piece
separately supplies only one side of the crossing. The resulting common
fails L4 and L5 and interference reports its volume.

## Decision

Before discretising a cycle on a NURBS face, look for a single section
and a continuous run of one-sided pieces of one source edge. Starting
after the section, require the same pcurve ID and parameter direction,
shared nodes and exactly adjoining parameter ranges in traversal order.
The run and the section must share both distinct ends. Only the witness
test sees the joined interval. Keep every pave in the arrangement.

Use the existing test for two fitted pcurves. Nonperiodic polynomial
B-splines with strictly ordered controls along the same coordinate
are continuous graphs there. At interior section samples solve for the
same coordinate on the bounded trim. Use the larger of edge and face
tolerance for both local chart bands and spatial separation. Require
the axial residual within its band, transverse separation beyond its
band plus the residual times the maximum absolute control slope, and
3D separation beyond tolerance. Opposite signs at two such samples
prove a crossing by continuity. A common whole-period shift of the
two graphs on a periodic support preserves this comparison.

Scan each cycle in linear time with constant extra storage. Test at
most one pair per cycle, with at most 21 interior probes and one
bracketed Newton solve per probe (at most 1,100 iterations each).
A failed solve supplies no witness. On exhaustion without both signs
or an ineligible walk, continue ordinary region construction.

## Consequences

Return `Unsupported` with the face and original trim before selection.
The shared split propagates the same failure to interference (ADR-0055).
Neither an empty common nor contact follows from an invalid walk. The
frozen interior classifications contradict the empty OCCT commons.
This decision leaves reconstruction and the checker unchanged.
