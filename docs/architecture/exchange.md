# Exchange formats

[Architecture](../ARCHITECTURE.md#formats-and-tools)

## STEP AP214 writer

- **STEP AP214** (`arris_io::step::write(&model, &[bodies]) -> Result<
  String, StepError>`): the writer came first because the
  oracle reads Arris's output through it. One product whose shape
  representation lists a solid entity per lump of each solid body
  (`arris_check::lumps`, ADR-0006): a `MANIFOLD_SOLID_BREP` over its
  `CLOSED_SHELL`, or for a lump with voids a `BREP_WITH_VOIDS` adding an
  `ORIENTED_CLOSED_SHELL` of orientation false per void, whose
  `CLOSED_SHELL` holds the void's faces turned — the reversed shell the
  reference tree's writer emits and its reader turns back into a hole;
  per face an `ADVANCED_FACE` whose `same_sense` is the shell's use
  of it, a `FACE_OUTER_BOUND` for the loop of positive winding and
  `FACE_BOUND`s for the rest, each with the same flag as `same_sense`
  (the stored loop is counter-clockwise about the surface normal, STEP's
  bound about the face's effective one); per edge an `EDGE_CURVE` over a
  `SURFACE_CURVE` — a `SEAM_CURVE` when both uses are in one loop — holding
  the 3D curve and one `PCURVE` per use, so a reader takes the model's own
  trimming; the analytic surfaces and curves on `AXIS2_PLACEMENT_3D`
  (origin, `Z`, `X`, as `gp_Ax3` reads them) and the `B_SPLINE_*` entities,
  rational ones as complex entities, so the writer is exhaustive over the
  geometry enums. An edge on a periodic NURBS — a traced section loop —
  is written on its own piece of the curve, clamped over the edge's range
  (`NurbsCurve::segment`): an `EDGE_CURVE` carries no range and a reader
  finds it from the vertices, which on a closed curve put the block that
  wraps past the knots' end on the other side of them. Radians, and the length unit `WriteOptions::length_unit`
  names (millimetres by default): the file declares it as its `LENGTH_UNIT`
  and converts no coordinate. A read with the same
  `ReadOptions::length_unit` skips length rescaling. The
  uncertainty is `default_tolerance`, in that unit; the time stamp is empty and every real is the
  shortest round-trip decimal, so two writes are byte-identical. What
  STEP cannot hold: a degenerate edge's coedge is left out of its loop (as
  Open CASCADE's writer does; a loop of nothing else is
  `StepError::Unsupported`), and a left-handed pcurve conic is written on
  the direct placement STEP has, losing the traversal sense (the reader
  reprojects, and ignores plane pcurves anyway). A sheet is written as a
  `SHELL_BASED_SURFACE_MODEL` (ADR-0057). Wire and general bodies return
  `StepError::Unsupported`. A solid whose shells fail the lump nesting
  check returns `StepError::Lumps`.
  `arris_io::step::write_products(&model, &[bodies], &ProductTree,
  &Control)` writes an assembly (ADR-0033): one `PRODUCT` per distinct
  product, however many occurrences share it (`Some(product)`), each
  placement a `NEXT_ASSEMBLY_USAGE_OCCURRENCE` with its
  `CONTEXT_DEPENDENT_SHAPE_REPRESENTATION` and
  `ITEM_DEFINED_TRANSFORMATION`, names as product names and colours as
  `STYLED_ITEM`s (a face's an `OVER_RIDING_STYLED_ITEM`). The bodies are
  their products' own geometry and the writer never moves them; a tree it
  cannot write is `StepError::Tree`, and it ticks per occurrence and per
  body (`StepError::Interrupted`). `write` is the one-product case, byte
  for byte.

## Part 21 parser

- **Part 21** (`arris_io::step::part21::parse(&str) -> Result<Exchange,
  Part21Error>`): the exchange structure below any
  schema, the first layer of the reader (ADR-0025 §3). It keeps the
  header's entities (`FILE_DESCRIPTION`, `FILE_NAME`, `FILE_SCHEMA`
  required) and every instance of every `DATA` section in a `BTreeMap` by
  id, simple or complex (the partial entities in the order written), with
  its parameters as written — integers, reals in every spelling the grammar
  allows, strings with their encodings decoded, enumerations, binaries,
  typed parameters, references, lists, `$` and `*` — resolving nothing.
  The first place the text leaves the grammar is a `Part21Error` naming
  its line, its column in characters and the instance it was in: a
  duplicate id, a malformed token, an unterminated string or comment, a
  missing header entity, and the edition-3 `ANCHOR`, `REFERENCE` and
  `SIGNATURE` sections and value instances, which are not read. It never
  panics, runs in time linear in the text, bounds nesting at 64, and the
  corpus runner parses every file the writer makes before the oracle
  reads it, each instance kept once.

## STEP reader

- **The STEP reader** (`arris_io::step::read(&mut Model, &str,
  &ReadOptions, &Control) -> Result<Read, ReadError>`, ADR-0025): the AP203/214/242
  B-Rep subset onto the variants Arris has, never a new one. Layered under
  `step/reader/`: `assembly` flattens the product structure
  (`SHAPE_DEFINITION_REPRESENTATION`, `NEXT_ASSEMBLY_USAGE_OCCURRENCE`,
  `CONTEXT_DEPENDENT_SHAPE_REPRESENTATION`, a relationship with an
  `ITEM_DEFINED_TRANSFORMATION`, `MAPPED_ITEM`) to every path from a root
  to a solid, each path one *instance* with its placements composed and
  numbered in the order of their ids; `products` builds the `ProductTree`
  from the same walk — an `Occurrence` per site, with its product's name,
  its placement in its parent in `ReadOptions::length_unit` (or the
  `Refusal` of it), its `solids` as indices into `Read::solids` and its
  children, so the tree and the bodies agree on what instance *k* is —
  and `colours` resolves a `STYLED_ITEM` through its style chain to the
  plain RGB of an occurrence's solids or of a face
  (`ProductTree::faces`), skipping any other colour model rather than
  refusing for it (ADR-0033); `units` reads each representation
  context's length unit (`SI_UNIT` with its prefix, or a
  `CONVERSION_BASED_UNIT`) and plane-angle unit and converts to
  `ReadOptions::length_unit` — millimetres by default, the unit the writer
  declares — as an exact ratio where one is representable, the placement's
  motion riding the conversion so geometry is read in place; the file's
  `UNCERTAINTY_MEASURE_WITH_UNIT` is kept beside the result
  (`ReadSolid::uncertainty`), never used as a tolerance; `geometry` maps
  each curve and surface exactly (ADR-0025 §1): the analytic ones as
  themselves, a `SURFACE_OF_LINEAR_EXTRUSION` or `SURFACE_OF_REVOLUTION`
  that is a plane or a quadric as that quadric, every B-spline subtype, a
  parabola, a hyperbola, a polyline and every other swept surface as an
  exact `Nurbs` (data-model §NURBS), a trimmed curve or surface as its
  basis, and a normal's sense kept beside the variant as a `reversed`
  flag the topology turns `same_sense` by; `topology` reads one
  `MANIFOLD_SOLID_BREP` or `BREP_WITH_VOIDS` through
  `Builder::assemble`, edge ranges found by projecting the vertices onto
  the curve, an edge used twice in a loop a seam, every pcurve rebuilt
  by `pcurve_on` and never read, each loop's pcurves walked to be
  continuous and placed in the surface's own period, a degenerate edge
  the file left out rebuilt along the singular row a loop's walk jumps
  on (`Surface::singularities`), a `VERTEX_LOOP` joined to its face's
  other bound by the exact iso-line, and each entity's tolerance measured
  from its own gaps and capped at `READ_GAP_FRACTION` of the part's size
  (data-model §Tolerances). Healing is a stage of the read
  (`ReadOptions::heal`, `Heal::GapsAndOrientation` by default, ADR-0058):
  a gap past that read cap is grown to, up to `HEAL_GAP_FRACTION` of the
  part's size whatever the model's `max_tolerance`, and every vertex and
  edge grown past the read cap is named in `ReadBody::healing`
  (`Healing::grown`, each `Grown` the entity, its file `#id` and its
  gap); a face whose bounds walk every edge it shares (two at least) the
  way its neighbour does, beside neighbours that agree, has its walk
  turned back before any pcurve is fitted and is named in
  `Healing::turned`; `Heal::Off` is the read before healing, bit for
  bit. The body is checked at `Level::Fast` in
  every build, since a violation there is the file's and not the
  kernel's. Every solid comes back as a `ReadSolid` carrying its
  `FileEntity` and either a `ReadBody` — the body, its provenance, each
  entity `Generated` from its file entity (`Role::File`, data-model
  §Provenance), and its healing record — or a `Refusal`; a refused solid leaves nothing in the
  model and hides no other. A parse error or interruption fails the
  entire read ([Errors](../ARCHITECTURE.md#errors)). The same text reads to the same ids. What
  it does not read: layers, PMI, materials, properties, and the
  edition-3 sections; a faceted B-rep stands where a solid would and is
  counted as refused. A `SHELL_BASED_SURFACE_MODEL` or
  `FACE_BASED_SURFACE_MODEL` reads into a `Sheet` body in the same list
  (ADR-0057). Arris and Open CASCADE's analytic retainer cap exports
  retain their circular supports at import. The caps pass a separate
  Full check under ADR-0096. The all-NURBS conversion reports L5.
- **Cancellation of the readers** (ADR-0030): `step::read` runs in one
  `Model::transaction`, ticking per solid placement and, inside a solid,
  per file edge, face and pcurve fitted; a stop is
  `ReadError::Interrupted` for the whole call — the solids already read
  are dropped, since a refusal is a solid's and an interrupt is the
  caller's. A stop that an attempt-and-fall-back site inside a solid
  swallowed still wins: the solid reads the first stop from its meter
  (`Meter::stopped`) and returns it in place of whatever came after.
  `body::read` and `body::from_json` tick per stage and per vertex, edge
  and face of the tolerance check, and return `BodyError::Interrupted`
  with the model as it was.

## Native format and body bytes

- **Native format** (`arris_io::native::{to_json, from_json, to_bytes,
  from_bytes}`): `serde` of the model under a version header, JSON for
  diffs and `postcard` bytes for storage; data-model §Native format.
- **Body bytes** (`arris_io::body::{write, to_json, read, from_json}`,
  ADR-0029): one body and its `Provenance` under an eight-byte magic and
  `BODY_VERSION`, `postcard` for storage and JSON for diffs, both
  deterministic; data-model §Native format. A write imports the body into
  a fresh model under the writer's `Precision`, so the bytes are the same
  whatever holes the writer's model had. A read migrates every earlier
  version, refuses a newer one and a tolerance the reading model's
  precision cannot hold, imports inside a transaction and checks at
  `Level::Full` in every build profile; the record comes back with the
  map from the writer's ids to the caller's, and what it names outside
  the body is foreign. A version's files are frozen under
  `crates/arris-io/tests/body/v<N>/` and read in the suite forever.

## STL and OBJ mesh writers

- **STL** (`arris_io::stl::{write_ascii, write_binary}`, ADR-0013): one
  or several `TriMesh`es in — one per body, as `step::write` takes
  several bodies of one `Model` — `MeshWriteError` the only failure —
  binary's `u32` triangle count, summed over every mesh. STL has no
  shared vertex index, so several meshes become one file by writing every
  mesh's facets in argument order under a single `solid`/`endsolid`
  (ASCII) or a single header and triangle count (binary); no
  renumbering needed. A facet's normal is the
  triangle's own winding, never the corner block's — never the point of
  asking `RWStl` to compute normals a flat facet does not have a use
  for; ASCII writes every real as the shortest round-trip decimal so two
  writes are byte-identical, binary writes IEEE 754 little-endian `f32`,
  the one narrowing the kernel ships (`.agents/rules/kernel.md`),
  computed in `f64` and cast only at the writer. `tools/oracle/mesh.py`
  reads both forms back through Open CASCADE's `RWStl` — an independent
  reader of the bytes, not a fixture comparison — and
  `arris_debug::oracle::compare_stl` is the Rust seam to it, held to the
  meshes' own summed triangle count and area and to
  `measure::mass_properties`'s volume within the corpus's own
  `mesh_volume_rel`.
- **OBJ** (`arris_io::obj::write`, ADR-0013): the same one-or-several
  `TriMesh`es in. `v` and `f` always, one `g` per `FaceRange`
  partitioning the triangles by face id in iteration order; `vt` and `vn`
  only when a mesh carries a `Corners` block, one of each per face-local
  vertex, `f` then `v/vt/vn` — the same index for `vt` and `vn`, since a
  face-local vertex has exactly one of each and OBJ has no way to name
  one without the other. Unlike STL, OBJ's `v`/`vt`/`vn` indices are
  shared across the whole file, so several meshes are written one after
  another, each mesh's own `f` indices offset by the running total of
  the meshes before it. Every real is the shortest
  round-trip decimal, `f64` throughout, so two writes of the same meshes
  are byte-identical. The writer returns `Result<String, MeshWriteError>`.
