# Fuse at a profile vertex

The [fixture](fixture.json) fuses a slanted prism to an overlapping
box. The prism profile vertex projects to an edge on the box's outer
wall. The [oracle values](expected.json) and the posed, reversed and
offset variants are checked by the Rust corpus. ADR-0095 describes how
the planar edge image uses the two trims to decide whether it belongs
in the face arrangement.

## Baseline wheel

The release wheel was built from `main`
`eb2f67e8fb9a37c429909d6859dfc6d4682400bd` with `maturin build --release`
in `crates/arris-py`. An isolated CPython 3.13 runner exercised the six
sketch-contact reductions from arris-gym
`90051d8c7f3f08ebb36f6a6a1c92ac60a042d84e`. Each ran five times with the
same outcome through `Sandbox.run` in the fixture's CadQuery dialect.
Both successful bodies read back and passed the full checker. Their
declared measures in `expected.json` and shared geometric measures in
`oracle.json` agreed within the fixture comparison's scaled `1e-6`
tolerance. The direct Python tangent-post reproducer also passed before
and after read-back. A two-program run using the checkpoint recipe found
that original stem `239` agreed with the committed oracle. Stem `236`
still returned `OpInternalError` for a dangling section edge of f12.

| Reduction (`cq-sketch-*`) | Wheel outcome against the committed desired result |
|---|---|
| `post-tangent-to-cap` | Matches. Volume 12937.212343763857, area 3700.1415625092377, centroid (-7.479237709, 4.792377087, -11.586459181), one shell, eight faces, genus zero. Bounds agree with [(-23, -3, -25), (8, 13, 19)] to within 2.1e-7. |
| `corner-contact` | Matches. Volume 4, area 20, centroid (0.5, 0.5, 1), two shells, twelve planar faces, genus zero. Bounds agree with [(-0.5, -0.5, 0), (1.5, 1.5, 2)] to within 2.1e-7. |
| `fuse-at-profile-vertex` | `OpInternalError`: the face arrangement is not a subdivision, a section edge of f9 ends at a node nothing else reaches. Oracle volume 923.25. |
| `tangent-cut-from-bottom` | `OpDegenerateError`: two faces of one lump of the result meet at a tangent contact (+f2, +f8). The oracle builds with volume 337.1681469282041. |
| `tangent-cut-from-left` | `OpDegenerateError`: two faces of one lump of the result meet at a tangent contact (+f5, +f8). The oracle builds with volume 337.168146928204. The earlier one-coedge internal error did not recur. |
| `assemble-notched-arc` | `OpProfileError`: loop 0 crosses itself, segments 0 and 3. The oracle builds with volume 339.3646827287006. |

## Profile-vertex replay

The release wheel of Arris
`7e939363c7380074cc811f331f3342c43c1d07ab` has SHA-256
`413e28cdae5785eb20267ade55caca673c6201ce53c0d129135ae90779247ef0`.
The disposable arris-gym checkout at
`90051d8c7f3f08ebb36f6a6a1c92ac60a042d84e` imported `0.13.0.dev0` from
that wheel. All five reduction runs returned `ok` with no checker
violations, one shell, genus zero and 13 planar faces. Volume
923.2500000000002, area 720.7705098312488 and centroid
(-5.9573517465475225, 1.0338478202003791, 9.402518277822908) agree with
the pinned CadQuery oracle at the scaled `1e-6` tolerance, and the largest
bounds difference is `2.1e-7` or less. CadQuery's cleaned output has 10
faces. The raw pytest invocation raises `KeyError: 'area'` because the
pinned fixture lists only volume and bounds. A temporary pytest extension
supplied the full oracle measures to the existing comparison and reran
the same five inputs successfully.

The six CAD-Recode programs all have pinned Open CASCADE status `ok`.
The pre-rule wheel from Arris
`2c62671805946eadcbad713ec60e872a04984692` returned six dangling-section
refusals on the same slice, including f12 for `236` and f6 for `370`.
[ADR-0095](../../../../docs/adr/0095-planar-edge-images-read-the-two-trims.md)
was the only kernel behavior change between the two wheels. It repaired
`236` and `370`. In `370`, both planar trims recede to the same side of
the first solid's `y = -45` wall. The other four programs still refused on
the same faces. The [tangent-rim audit](../cad-recode-dangling-section-unions/README.md)
records their later resolution.
The candidate run had zero checker failures and crashes. The fidelity
deltas below are relative for volume and area, normalized by the
oracle's bounding-box diagonal for centroid and absolute for bounds.
The face counts reflect Arris's split faces and CadQuery's cleaned output.

| Stem | Candidate raw status | Pinned oracle volume | Candidate comparison |
|---|---|---:|---|
| `236` | `ok` | 16314.502145562792 | `agree`, 3 shells / 3 solids, 20 / 17 faces. Deltas (volume, area, centroid, bounds) = (`2.23e-16`, `0`, `5.52e-17`, `2.00e-7`). |
| `287` | `arris_refusal` | 105929.9887317806 | Dangling section on f5, no candidate measures. |
| `370` | `ok` | 62734.11423757441 | `agree`, 1 shell / 1 solid, 30 / 27 faces. Deltas = (`1.16e-16`, `2.38e-16`, `1.09e-16`, `2.00e-7`). |
| `453` | `arris_refusal` | 303960.3505787896 | Dangling section on f16, no candidate measures. |
| `476` | `arris_refusal` | 178186.1860139995 | Dangling section on f12, no candidate measures. |
| `614` | `arris_refusal` | 239756.90261067485 | Dangling section on f20, no candidate measures. |

The candidate table digest is
`40291de991db591cd892af58691b443ce0bdf31c76f340680e0e020ce1c1b44f`.
The pre-rule table digest is
`7986953a5e4fbaab65a4a565ec4dd11168b0c38a1e7982cc2698f06812bb6e0b`.
The oracle slice digest is
`726f558cbe351ba77ec14eb57ad91f434bf28bf4de43054f079782f984ad5b33`.
