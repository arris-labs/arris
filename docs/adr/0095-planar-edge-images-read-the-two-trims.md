# ADR-0095 — Planar edge images read the two trims

- Status: accepted (2026-11-26)
- Plan: `fuse-at-profile-vertex` step 2
- Amends: ADR-0004, placement of an operand edge on another face

## Context

A prism's profile vertex can put a straight edge on the interior of a
box wall. The two supporting planes cross the box plane along the
edge, and both prism walls leave it on the same side. Imaging the edge
onto the box wall gives the arrangement a dangling half-edge at its
interior endpoint. The prism intersects the interior of another wall
of the box.

## Decision

The coincident face-pair pass places its images first. The coincident
edge–face pass resolves common blocks at the boundary before placing
interior images. For a straight edge with two planar incident faces on
a plane of the other operand, read the direction into each trim as
`n × t`, using the plane's natural unit normal `n` and the unit edge
tangent `t` in stored coedge order. Outer and inner loops both have the
trim on the left. Reversing a face use flips both factors.

Use the normal and in-plane components of each direction to get its
signed angle from the other plane. When the angles have the same sign
and both magnitudes exceed `Precision::angular_tolerance`, omit the
interior image. In a section normal to the edge, both trim rays leave
the trace of the other plane on the same side. The two rays of that
trace therefore lie in the same sector of the edge's incident faces,
with the same membership in the operand solid. Opposite signs put the
rays in different sectors and the edge can bound a cut. The straight
edge and planar trims make the directions constant along all its
blocks. The edge–face test uses the existing entity tolerances to
establish coincidence before this angular test.

## Consequences

- The edge keeps its operand incidence. Hits at its endpoints can still
  pave the other face's boundary. Sections through face interiors can
  use those vertices.
- The rule applies to the direct placement of coincident straight edges
  between planar trims. ADR-0016 governs surface tangencies, and
  ADR-0088, ADR-0089 and ADR-0090 govern shell contacts.

## Alternatives considered

- Drop dangling edges from the arrangement. This would discard evidence
  of a missing boundary pave or section and could remove a genuine cut.
- Use only the supporting surfaces' crossing verdict. It would keep
  imaging the prism's edge because it cannot distinguish the two trims.
