# Inward shell through a subdivided top

The fuse has the exterior of an 18 × 8 × 6 box. The oracle cuts a
16 × 6 box from the inner floor at (z=-2) through the top. The result
has the same floor area as the opening, so its area is the box area
plus the four inner walls. Its volume, centroid and area agree with
the [pinned Gym fixture](https://github.com/arris-labs/arris-gym/tree/e9ce4dfe73aad5340cfc3040398122243e4f1750/tests/fixtures/regression/shell-fused-box).

At baseline the stock passes Full and the opening probes designate all
three top faces. The shell reports `kernel bug: a skin edge appended was
not found`. The ordinary thick-solid oracle returns an empty compound.
