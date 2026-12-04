# Inward shell through a subdivided top

The fuse has the exterior of an 18 × 8 × 6 box. The oracle cuts a
16 × 6 box from the inner floor at (z=-2) through the top. The result
has the same floor area as the opening, so its area is the box area
plus the four inner walls. Its volume, centroid and area agree with
the [pinned Gym fixture](https://github.com/arris-labs/arris-gym/tree/e9ce4dfe73aad5340cfc3040398122243e4f1750/tests/fixtures/regression/shell-fused-box).

At baseline the stock passes Full and the opening probes designate all
three top faces. The shell reports `kernel bug: a skin edge appended was
not found`. The ordinary thick-solid oracle returns an empty compound.

The three openings leave four rim patches. The middle opening leaves two,
one along each long wall. Both top seams disappear through the mouth and
keep a piece at each end. Arris keeps 32 vertices, 56 edges and 26 faces
in one shell of genus zero. The single-box oracle has 16 vertices, 24
edges and 11 faces. Both measure volume 384 and area 820 with centroid
(4, 0, −0.625).

## Candidate replay

The `0.14.0.dev0` wheel built at Arris revision
`26d436db76168ee5fac9581c3d9de044d4326194` passed both pinned Gym
regressions with `--runxfail` on Python 3.12. Each program ran five times
as a fresh execution and matched its expected record. The Python binding
slice passed all nine shell tests. This case checks `Solid.shell`, the
four rim patches' provenance and tags, and Full with zero unchecked rows
after native body read-back.

At that revision all 72 shell and offset corpus and corpus-lint tests
passed with the oracle cache disabled. All 33 Rust shell and property
tests passed with `ARRIS_PROPTEST_CASES=256`. The script corpus built
70 of 71 stages with the existing torus `SurfaceCollapses` refusal.

A downstream cut on the native-reloaded cup uses a box from (1, −0.5, −4)
to (2, 0.5, −1). It removes one cubic unit through the floor. The result
has volume 383 and one shell of genus one, with zero Full violations or
unchecked rows.

The retirement replay built the candidate at
`7fcd96a101d966dd6f9bb6e2ca02c3401df1ecb8`, with wheel SHA-256
`68d7b09e3031caa5d3547bb6fed8a8af1fd820fb799e267e4f9c7af6d9f25087`.
Both pinned Gym programs pass, with five fresh executions each. The full
Python suite passes 346 tests with two skips, 589 docstring examples,
and strict mypy.
