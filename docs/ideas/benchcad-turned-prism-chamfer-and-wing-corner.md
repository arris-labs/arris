# Idea. Tight bounds for placed prisms and chamfers, and replay measure gaps

- Status: The [wing fillet follow-up](../ROADMAP.md#benchcad-wing-fillet-corner) is complete. Bounds and measure gaps remain open.
- Raised by arris-gym on arris 0.12.0
- BenchCAD `code_gen` at `5919f578ab09ec283603a082fab07c7639ab56eb` (CC-BY-4.0)

Two reduced fixtures derive the bounds from the geometry and give the
same volume, area and centroid on arris and Open CASCADE.

| Fixture under `arris-gym/tests/fixtures/regression/` | Exact extent | arris extent |
| --- | --- | --- |
| `cq-turned-blade-prism-bounds` | X min −4 and Z max 7.334940 from the six vertices | X min −6.373461 and Z max 8.705258 |
| `cq-mirrored-gusset-chamfer-bounds` | Y from −6 to 6 before and after the one-end chamfer | Y from about −6.158114 to 6.158114 after the chamfer |

On 41 propeller programs the assembled body's bounds extend past the union
of the bored hub and the exact bounds of the turned blade prisms. Four
gussets show an outward excess after a chamfer of the positive end.
Both fixtures record the oracle for the exact reduced program.

For the gear deadlines and smooth section parameters, see
[the loft work on the roadmap](../ROADMAP.md#explicit-smooth-loft-section-parameters).

## Replay measure gaps

The four-blade reduction in `cq-propeller-hub-blade-measures`
preserves an initial oracle trim integral and the independently
constructed geometry. Across eight propellers the candidate agrees
with the constructed hub and placed prisms. The pinned Open CASCADE
volumes differ from the construction by 1.08e-9 to 4.14e-9 relative.

`cq-draft-knob-flute-measures` reduces `knob_002035_s20260506` to two
intersecting flutes on bored draft stock. The section integral is from
the given circles and heights. The reduced candidate's volume differs
by 1.24e-9 relative, while deleting either flute brings the volume
inside 1e-9. On the full stem the candidate's volume differs by 9.71e-9
relative and the pinned oracle's by 7.04e-10. The analytic construction
and the raw oracle report accompany the reduction.
