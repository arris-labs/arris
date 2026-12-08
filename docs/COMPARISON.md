# Arris and Open CASCADE

A comparison for someone choosing between the two. Open CASCADE (OCCT) is
the mature kernel most open-source CAD builds on; Arris is a narrower one.
Arris is not aiming at feature parity with OCCT, and this file does not
claim it has any. It lists what each one does today, where they differ in
approach, and what has and has not been measured.

Maintained with the code: `/close-cycle` reviews the whole file against
the code and `CHANGELOG.md`. A row that is no longer true is fixed in the
commit that makes it untrue. The Open CASCADE column describes the
version the oracle pins (`cadquery-ocp` 8.0.1 in `tools/oracle/pyproject.toml`),
not the latest.

## Where each one stands

| Area | Open CASCADE | Arris |
|---|---|---|
| Surfaces | Plane, cylinder, cone, sphere, torus, NURBS, offsets, and more | Plane, cylinder, elliptic cylinder, cone, sphere, torus; NURBS surfaces read, checked, sectioned against analytic surfaces and against each other (ADR-0061, ADR-0068), and swept/lofted (ADR-0063, ADR-0065) |
| Curves | Lines, circles, ellipses, parabolas, hyperbolas, NURBS | Lines, circles, ellipses, NURBS (for sections, extrema, sweep paths, and lofts) |
| Booleans (cut, fuse, common) | Over all of the above, NURBS included | Operates over analytic faces in any pose, NURBS against analytic surfaces (ADR-0061) and NURBS against NURBS (ADR-0068). Cut and fuse support multiple tools. A NURBS face flush with another over an area is refused. A fuse or through-cut can produce touching lumps of one solid, with separate contact edges and vertices. |
| Sections | Full general sections | Exact for conic pairs; traced in a NURBS surface's parameter plane against an analytic one and marched between two NURBS surfaces, fitted elsewhere; planar section of a body as a sheet |
| Fillet and chamfer | Constant and variable radius, on most face pairs | Constant radius (a chamfer: one distance), on chains of edges: in closed form between planes and cylinders (coaxial and parallel-axis pairs included) and on cone, sphere and torus rims, a ball large enough to make a horn or spindle torus included; elsewhere a walked NURBS stripe, on NURBS faces, between two of them and on analytic pairs no closed form holds (ADR-0062); runs over a hole's rim or a face's edge, across a seam, and into a cusp of two tangent walls; no variable radius, and some corners and tangent chains refused by name (`VertexBlend`, `TangentChain`, `BlendTooLarge`) |
| Shell and offset | Yes, including on NURBS | Offset faces and shell on analytic faces (refuses elliptic cylinder and NURBS for offset and shell) |
| Solid scaling | Uniform scaling with `gp_Trsf::SetScale` and `BRepBuilderAPI_Transform` | Uniform scaling about the world origin by a positive, finite factor. The copy preserves analytic supports, trims and shell order, and records one-to-one provenance. Scaled copies that exceed the model’s precision or tolerance cap receive a typed refusal. |
| Sweep, loft, pipe | Yes | Sweep along a path (lines, arcs, helix arcs, B-spline curves, ADR-0063); loft across sections by arc-length matching (ruled and smooth polynomial, ADR-0065). Open smooth lofts accept explicit section parameters (ADR-0129). |
| Distance, interference, clash | Yes (`BRepExtrema`, `BRepAlgoAPI`) | Yes, with a typed refusal for pairs without a formula |
| Point classification | Yes (`BRepClass3d_SolidClassifier`) | Yes, a batch of points against a solid, exact, in order; a point no ray decides is reported as undecided |
| Ray fire | Yes | Yes, on every face kind including NURBS |
| Bounding box | Yes (`BRepBndLib`) | A tight world-axis-aligned box of any entity, certified at the model's tolerance or refused by name |
| Healing | STEP import runs `FixShape` by default. Sewing is available through `BRepBuilderAPI_Sewing`. | Two repairs are on by default and recorded on the body. A gap can close by growing the entity's tolerance up to 5e-4 of the part's size, with a floor at the read tolerance. The reader also reverses a face the file walks against all its neighbours. Surface models that need sewing receive a typed refusal. |
| Sheet and non-manifold bodies | Yes | Sheet bodies (open shells): from a planar profile, a planar section and STEP surface models, which read and write; measured by area and surface inertia; moved, mirrored and tessellated; booleans, blends and shells refuse one. A surface model whose faces do not meet is refused until sewing lands. Non-manifold is refused |
| STEP | Read and write, IGES too | Read (every solid or surface model of a file is a checked body or a named refusal), write AP214 in a chosen length unit; assemblies both ways |
| Other formats | IGES, STL, glTF, and more | STL, OBJ, a deterministic native format in JSON and bytes |
| Provenance | `BRepTools_History` (modified, generated, deleted) | Every operation returns generated, modified and deleted entities for every entity touched |
| Tolerances | Per shape | Per vertex, edge and face; grown by operations and checked |
| Errors on bad input | Often an exception or an invalid shape | A typed error naming the entities; the checker runs after every operation in debug builds |
| Determinism | Not promised across platforms | Same input, same output and entity ids on every platform; no `HashMap` iteration reaches a decision |
| Language and targets | C++; Python through bindings; WebAssembly builds exist but are not its focus | Pure Rust, `#![forbid(unsafe_code)]`, builds for `wasm32`; Python binding on PyPI |
| Licence | LGPL 2.1 with an exception | MIT or Apache-2.0 |
| Speed | Mature and tuned | The corpus is timed and a 3× regression against a saved run is flagged; no comparison with OCCT has been run |

## Capability matrix

The matrix of what each operation does and refuses for each face kind, held
cell for cell to `crates/arris/tests/capability.txt`:

<!-- matrix: capability -->
| operation | plane | cylinder | elliptic cylinder | cone | sphere | torus | NURBS |
|---|---|---|---|---|---|---|---|
| cut | ok | ok | ok | ok | ok | ok | ok |
| fuse | ok | ok | ok | ok | ok | ok | ok |
| common | ok | ok | ok | ok | ok | ok | unchecked S5 |
| split | ok | ok | ok | ok | ok | ok | unchecked S5 |
| section | ok | ok | ok | ok | ok | ok | ok |
| fillet | ok | ok | refused Unsupported(plane surface, elliptic cylinder surface) | ok | ok | - | unchecked S5 |
| chamfer | ok | ok | ok | ok | ok | - | ok |
| offset | ok | ok | refused Degenerate(Offset(NoExactOffset)) | ok | ok | ok | refused Degenerate(Offset(NoExactOffset)) |
| shell | ok | ok | refused Degenerate(Offset(NoExactOffset)) | ok | ok | refused Degenerate(Shell(NoWalls)) | refused Degenerate(Offset(NoExactOffset)) |
| sweep operand | ok | ok | ok | ok | ok | ok | ok |
| loft operand | ok | ok | ok | ok | ok | ok | ok |
| ray | ok | ok | ok | ok | ok | ok | ok |
| distance | ok | ok | ok | ok | ok | ok | ok |
| STEP round trip | ok | ok | ok | ok | ok | ok | ok |
<!-- /matrix -->


## Where the approach differs

These are design choices, not claims about who is better at a task.

- **Refusals instead of guesses.** A pair Arris cannot do returns
  `OpError::Unsupported` naming both faces, or a `Reason` variant such as
  `TangentContact` or `BlendTooLarge`. OCCT more often builds a shape that
  the checker would reject, or fails without a named cause. The
  refusal list is in `CHANGELOG.md`.
- **Provenance by construction.** Every operation records what each output
  entity came from, rather than reconstructing it from history afterwards.
  OCCT's history records are a fair point of comparison, and Arris's
  advantage is that the record is required, not optional.
- **Tolerance per entity.** Both kernels carry per-shape tolerances.
  Arris's section fits use the incident faces' tolerances. In the grazing
  ball cut below, the section edge has tolerance 2.8e-6 in Open CASCADE
  and 1e-7 in Arris.
- **Determinism.** Entity ids and iteration order are part of the contract,
  so the same model rebuilt gives the same ids. No measurement of OCCT's
  ordering has been run against this.

## Measured against Open CASCADE

The corpus records Open CASCADE outputs under `tests/fixtures/` and checks
Arris within each fixture's tolerance. A fixture can hold Arris to a
closed form or second oracle where the Open CASCADE measurements disagree,
or assert a typed refusal. [Fixture format](../tests/fixtures/README.md)

### Fixture comparisons

- [`boolean/pole-slice-beside-seam-cut`](../tests/fixtures/boolean/pole-slice-beside-seam-cut/fixture.json): OCCT loses a sliver at a sphere's
  seam, 4.5e-6 relative in volume; Arris finds the second seam crossing.
- [`boolean/coaxial-fuse-four-off`](../tests/fixtures/boolean/coaxial-fuse-four-off/fixture.json): OCCT closes a 4e-7 crescent on one side
  of a shape and not on its mirror image; Arris gives the same answer for
  both.
- [`boolean/grazing-ball-bar-cut`](../tests/fixtures/boolean/grazing-ball-bar-cut/fixture.json): OCCT's section edge is at 2.8e-6, a
  model tolerance of 1e-7 widened after the fact; Arris's is at 1e-7.
- [`regression/singular-bore-cut`](../tests/fixtures/regression/singular-bore-cut/fixture.json): OCCT builds a shell pinched to a point.
  Arris returns `InputReason::NonManifold` and names the source entities
  at the pinch (ADR-0022).

These are specific cases, not a failure rate. The tolerance-band survey
(`crates/arris-ops/tests/tolerance_band.rs`) perturbs contacts a quarter tolerance to
sixteen tolerances off flush, coaxial or tangent. The November 2026 run
recorded in that file's header classified 2729 of 10 752 generated booleans
as failures. Open CASCADE has not been run over the
same band, so no comparison of rates exists. Do not read the cases above
as "more robust than Open CASCADE".

Open CASCADE also supports variable-radius blends. Arris returns typed
refusals for area-coincident NURBS faces in a boolean, STEP surface models
that need sewing, and offset or shell on elliptic-cylinder or NURBS faces.

## Reproducing the comparison

```sh
uv sync --project tools/oracle                     # once; downloads the OCCT wheel
uv run --project tools/oracle tools/oracle/selftest.py
cargo nextest run --workspace                      # the corpus runs Arris against the oracle
```

`tools/oracle/README.md` lists each script. Oracle values are cached under
`target/oracle-cache/`; `ARRIS_ORACLE_CACHE=off` runs them afresh.

## What is not claimed

- No speed claim. The corpus is timed to catch regressions, not to rank
  kernels, and neither kernel's speed has been measured against the other.
- No breadth parity with OCCT, and none is a goal.
- No general robustness rate. The comparison covers the checked fixtures
  and the recorded tolerance-band survey.
- No production-readiness claim. The API breaks between minor versions
  until 1.0.
- No claim that Arris "solves topological naming": provenance is what a
  naming scheme needs, and the scheme is the application's (ADR-0009).
- No WebAssembly size compared with another kernel: never measured against
  opencascade.js or others.
- No claim about the share of mechanical parts covered by analytic kinds:
  no source exists for such a percentage.
