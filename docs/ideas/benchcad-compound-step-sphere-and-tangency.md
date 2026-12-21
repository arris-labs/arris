# BenchCAD STEP sphere

- Status: Accepted (separate investigations). The [hinge investigation](../ROADMAP.md#step-hinge-tangency) is complete. Sphere support remains open.
- Raised by arris-gym on 2026-12-12 against the published 0.14.0 wheel

## Problem

For the BenchCAD ball knob, the STEP stores the sphere as a spherical
face bounded by a single vertex loop. The 11.27 mm sphere on its own
is refused as `Unsupported` at face bound #18. The intended volume
is 4πr³/3, with area 4πr² and centroid at the origin.
[Sphere reduction](https://github.com/arris-labs/arris-gym/blob/f5fb759/tests/fixtures/regression/step-sphere-vertex-loop/README.md)

## Recommendation

Handle the isolated sphere in STEP face support with its analytic oracle.

## Reproduction

Run in arris-gym at `f5fb759` using its locked environment.

```sh
uv run --locked --offline pytest --runxfail tests/test_benchcad_compound_geometry.py \
  -k 'sphere_vertex_loops'
```
