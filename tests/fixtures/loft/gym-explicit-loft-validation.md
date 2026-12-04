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

## Installed release wheel replay

On the Ryzen 9 7950X baseline machine, CPython 3.12.3 used an installed
Arris release wheel built from `b86b69ba372a9887febe461e15be41794c03f348`
with Gym source pinned at `ba2c8496c328b3d7ca205958bc486b1a50a43346`.
The wheel `arris-0.14.0.dev0-cp310-abi3-manylinux_2_34_x86_64.whl` had
SHA-256 `e9168935bd799f406b05ae564ff7c78801e500a078b85f5e2511bd9e40744e20`.
See the [BenchCAD replay](benchcad-gear-loft-validation.md#explicit-parameter-change-replay)
for the same wheel's default loft controls.

In temporary copies of Gym's
`tests/fixtures/regression/arris-loft-three-{rectangles,tooth-outlines}/program.py`,
the only change was adding `section_parameters=[0, t, 1]` to the final
`Sketch.loft` call, substituting the middle parameter above. The
adapted programs have these SHA-256 digests.

| Fixture | Adapted program SHA-256 |
| --- | --- |
| Rectangles | `d438dabe1a4c9c5b40805353c952d95af79f67a362d6dfef1c860a56b9c0a601` |
| Tooth outlines | `8abbe0d043bb36f8c63b4edafca1fff9d0e36df180218ef6b727c9b9b59195d8` |

Both fresh workers returned `ok` within 30 s at 512 MiB per worker. The pinned Gym
`figures_agree` passed against each reduction's original `expected.json`.
The relative differences below use the larger measure as denominator,
the centroid distance uses the expected box diagonal, and the bound
difference is the largest absolute coordinate difference.

| Fixture | Worker (s) | Volume difference | Area difference | Centroid distance / diagonal | Bound difference |
| --- | ---: | ---: | ---: | ---: | ---: |
| Rectangles | 1.21 | 6.89e-15 | 7.17e-10 | 1.39e-15 | 1.00e-7 |
| Tooth outlines | 2.86 | 1.51e-14 | 2.35e-10 | 2.59e-15 | 1.00e-7 |

The workers each reported one solid, one shell and genus 0. The explicit
Full reports on native read-back had zero violations and zero unchecked
rows. The diagnostics matched the worker's native body digest, measures
and face kinds in each case.

| Fixture | Vertices | Edges | Faces / loops | NURBS / plane faces | Generated provenance rows | Provenance SHA-256 |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Rectangles | 8 | 12 | 6 | 4 / 2 | 28 | `954c70bac6937ec3b8419b1a38a5c3d901b8b147251468873f4b82a3473ecc69` |
| Tooth outlines | 18 | 27 | 11 | 9 / 2 | 58 | `5f42af5363e7ae6def309dfa41b72440f3c79c5a62c1fdf9bcb08395e6363c82` |

Both provenance records have zero modified and deleted rows. The
native body SHA-256 digests are
`7fff771736180e672c200983c94bbda70c54a8afe9afdefb04a65a72dc63b8aa`
and `b00c877781897b37ac4776ee26c14d685c15394f227d2645de851b9c4d783e7e`
in table order.

The replay used `target/explicit-loft-replay/gym/.venv` for the pinned
Gym environment and `target/explicit-loft-replay/adapted` for the two
temporary program directories. The probe ran each adapted source in a
fresh worker and in a separate diagnostic process.

```sh
replay=target/explicit-loft-replay
python="$replay/gym/.venv/bin/python"
"$replay/gym/.venv/bin/maturin" build --release --locked \
  --manifest-path crates/arris-py/Cargo.toml --out "$replay/wheel"
sha256sum "$replay"/wheel/*.whl
uv pip install --python "$python" --reinstall --no-deps "$replay"/wheel/*.whl
"$python" tests/fixtures/benchcad_loft_probe.py "$replay"/adapted/arris-loft-three-* \
  > "$replay/gym-workers.jsonl"
for fixture in "$replay"/adapted/arris-loft-three-*; do
  "$python" tests/fixtures/benchcad_loft_probe.py --stages "$fixture"
done > "$replay/gym-stages.jsonl"
```

[gym]: https://github.com/arris-labs/arris-gym/blob/ba2c8496c328b3d7ca205958bc486b1a50a43346/tests/fixtures/lofts/README.md#three-section-regressions
