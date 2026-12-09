# Idea for same-domain body unification

- Status: Open
- Raised: 2026-12-07
- Consumer: arris-gym's CadQuery subset with arris 0.13.0

## Problem

A Boolean cut can leave two faces on one cylindrical surface. In the
consumer's split-cylinder control, CadQuery's cleanup merges them and
returns four faces. The native body has five faces with the same measured
volume, area, centroid and bounds. Arris Gym can omit an interior edge
when choosing straight edges for chamfering. A rim chamfer still needs one
joined arc that the native body represents with separate fragments.

The locked oracle can chamfer that rim. It also retains the unified side
through a second cut and can chamfer the surviving parallel edges. The
native body needs another selection cleanup after the cut and still has
split faces. The strict fixtures record both differences.
[Measured control](https://github.com/arris-labs/arris-gym/tree/2d225b163aad41004c370cfd7ce09e8a99a3344a/tests/fixtures/solid-cut) ·
[Joined rim](https://github.com/arris-labs/arris-gym/tree/31d3eefd02a87e1dfeed4af522d5e6aacbc499ea/tests/fixtures/regression/cq-solid-clean-joined-rim) ·
[Second cut](https://github.com/arris-labs/arris-gym/tree/31d3eefd02a87e1dfeed4af522d5e6aacbc499ea/tests/fixtures/regression/cq-solid-clean-after-new-cut)

## Constraints

The kernel roadmap already places same-domain face merging in the
breadth-and-speed cycle. The operation must return a body that passes
the checker, with deterministic entity identifiers and provenance for
merged faces and edges.
[Arris roadmap](../ROADMAP.md#named-cycles-unordered)

## Options

- Expose an explicit operation that returns a checked body with same-domain
  faces and compatible boundary curves merged. Compare topology and
  geometric measures against the recorded controls. Check the joined rim
  blend and a downstream cut on the returned body.
- Extend the blend operation to accept compatible edge fragments as one
  boundary. This covers the rim control while the raw face count and the
  second-cut control would still need separate work.
- Keep the consumer's selection behavior and its strict regressions.
  Terminal cleanup on the frozen Matched Luna knob already reproduces
  the judged measures with the existing body.

## Recommendation

Evaluate an explicit body operation using the split cylinder first. The
useful acceptance is a valid, deterministic body with the merged side,
unchanged measures and a usable joined rim. A checked body gives the
consumer a result it can pass directly to later Booleans and blends.

## Decision for the human

Should the split-cylinder and joined-rim cases become acceptance controls
when the kernel takes up same-domain face merging?

## Decision

Pending.
