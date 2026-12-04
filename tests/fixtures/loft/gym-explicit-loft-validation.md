# Three-section loft fixtures from Arris Gym

`gym-three-rectangles` and `gym-three-tooth-outlines` retain the section
coordinates and drawing order of the pinned Gym reductions. Their rings
are at heights 0, 2 and 6. The middle ring is rotated 12°, scaled by 0.8
and translated by (0.7, 0.4) in XY. The top ring is rotated 28°, scaled
by 1.1 and translated by (1.2, −0.1). The middle section parameter `t`
solves `2 = 2h·t·(1−t) + 6t²` using the reference middle Bézier pole
height `h`.

| Fixture | Middle pole height | Middle parameter | Independent volume |
|---|---:|---:|---:|
| Rectangles | 2.704478616894 | 0.355915061024906 | 56.7126142675 |
| Tooth outlines | 2.66828131202 | 0.358771114796746 | 137.2058237113 |

The [pinned Gym fixture notes][gym] derive the volume by integrating the
shoelace area along the quadratic rails. The workspace Open CASCADE
oracle independently constructs and sews the Bézier sides and planar
caps in drawing order. The corpus tests check that oracle's measures,
topology and STEP conversions. They also check the pinned Gym measures
and a clean, complete Full report before and after native read-back.

```sh
ARRIS_ORACLE_CACHE=off cargo test --release -p arris --test corpus loft_gym_
```

[gym]: https://github.com/arris-labs/arris-gym/blob/ba2c8496c328b3d7ca205958bc486b1a50a43346/tests/fixtures/lofts/README.md#three-section-regressions
