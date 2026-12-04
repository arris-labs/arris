# ADR-0126 — Python provenance lookups use entity identity

- Status: accepted (2026-12-04)
- Follows [ADR-0034](0034-the-python-binding.md) §6 and
  [ADR-0009](0009-no-name-grammar-a-guaranteed-split-order.md)

## Context

Python handles compare and hash by model and typed entity id. Body
enumeration supplies the orientation of a use, so two equal handles
can have different orientations. Provenance lookups previously
required the recorded orientation. A unit-box scale missed nine of its
twelve enumerated edges and all eight vertices. A blind cut also missed
the origin of its reversed bore wall.

## Decision

The Python binding checks the handle's model before looking up its
typed id. For `generated_from` and `modified_from`, read the forward
origin's list first, then append distinct oriented outputs from the
reversed origin in recorded order. Keep the split order within each
list. A role uses its own key. `is_deleted` succeeds for either recorded
orientation. `origins` combines the distinct recorded pairs for both
output orientations and orders them by origin then relation.

## Consequences

Equal Python handles give the same lookup result. Lookup results and bulk
lists preserve recorded orientations. The Rust API and native encoding
continue to represent the oriented record.

The binding tests cover all enumerated entities of scaled and translated
boxes, both uses of a consumed chamfer edge, and the bore wall and cap of
a blind cut. Native JSON cases exercise reversed-only keys and records
that contain both orientations. [Python provenance tests](../../crates/arris-py/tests/test_provenance.py)

## Alternatives considered

- Query only the forward key. Ordinary operation records use that key.
  Imported reversed-only records would return empty results.
- Canonicalise orientations when records are made or imported. This
  would change what bulk readers and native round trips observe.
