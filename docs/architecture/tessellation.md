# Tessellation

[Architecture](../ARCHITECTURE.md#tessellation)

## Mesh guarantees and construction

`arris_mesh::tessellate(&Model, Body, chord, &Control) -> Result<TriMesh,
MeshError>` turns a body into a triangle mesh with a `FaceRange` per
face and an `EdgeRange` per edge, both in the body's iteration order
(data-model §Adjacency and iteration). The chord tolerance is the
consumer's request — a number like a render's resolution, not a model
tolerance — validated finite and positive (`MeshError::Chord`); in debug
builds the body passes the checker at `Level::Fast` first, as every
operation's input does (`MeshError::InvalidInput`), which is why `mesh`
depends on `check`. The mesh guarantees (ADR-0003):

- Positions are `f64` and exact evaluations of the geometry: a topo
  vertex's point, an edge's curve at a sampled parameter, a surface at
  an interior grid point. Nothing is welded or snapped.
- A topo vertex is one mesh vertex and an edge's samples are one index
  run, so a mesh of a `Solid` is closed by construction. Every edge starts
  with `n` uniform segments, the largest count from its
  curve's `chord_segments` at the chord and, per coedge, the count that
  keeps each step's (u, v) travel under its surface's
  `chord_steps_along` the pcurve's own (u, v) box, so the base count is
  a function of the edge and the chord (ADR-0052). At an internal circular
  contact on a plane, a sample of the inner trim that reaches outside
  an outer chord causes an extra sample on the outer trim. Both faces
  using that edge receive the extra sample (ADR-0096). When chords of
  disjoint planar trims cross, the sampler can bisect the implicated
  circular intervals on the shared edges. A bounded pass rechecks the
  affected rings before CDT. Dependency discovery and propagation charge
  the work budget per visited coedge and incidence
  ([ADR-0151](../adr/0151-refine-crossing-planar-trim-chords-on-shared-edges.md)).
  Its `EdgeRange` is
  the polyline from its start vertex to its end vertex along its curve's
  parameter. A sample inside an end vertex's own tolerance of that
  vertex is skipped: the vertex stands for it (ADR-0077).
- A face's loops are the *same* parameters through each coedge's
  pcurve, triangulated in (u, v) by the constrained Delaunay
  triangulation of `arris_mesh::cdt` and mapped back to the shared
  indices. A seam edge is discretised once and its indices appear in the
  wall's triangles twice, once from each copy of the pcurve; a
  degenerate edge's (u, v) segment maps to one index and the triangles
  that collapse are dropped. A vertex a face's loops pass twice at one
  (u, v) — a crescent's pinch, or a hole meeting its outer loop — is
  one point of the triangulation, at the (u, v) the face first gave it
  (ADR-0003, amendment).
- Triangles are counter-clockwise seen from outside, by the face use's
  effective orientation against the surface normal.
- Same body, same chord, same mesh on every platform, with the
  `parallel` feature on or off.
- `tessellate_faces` meshes a subset of a body's faces. The sampling
  reads coedges and closes over dependent planar rings outside the subset, so
  each edge's polyline and each face's triangles are those of the whole
  body's mesh, bit for bit. A face kept by an operation keeps its mesh
  when its edge sampling requirements stay the same (ADR-0052 and
  ADR-0096 and ADR-0151). A face the body lacks is
  `MeshError::NotInBody`.
- `TriMesh::weld` joins such meshes: the samples of an edge in two parts
  become one index run, compared bit for bit, never snapped; a difference
  is `MeshError::WeldMismatch` naming the edge. A partition of a body's
  faces, meshed apart and welded in any order, is the one-call mesh's edge
  polylines and per-face triangles, and closed for a solid. Contact copies
  in touching lumps have distinct edge ids, so welding retains separate
  indices for the coincident positions and each lump stays closed
  (ADR-0090). The corpus runner holds every fixture to the one-call mesh.
- A face whose surface curves in both directions — a sphere, a torus, a
  NURBS surface — carries interior points on a uniform (u, v) lattice at
  its `chord_steps` spacing, those its loops wind around; a ruled
  direction has an infinite step, so a plane and a cylinder take none
  and their loops' own samples bound the chord. A cone face whose radii
  span more than `RING_RATIO` (2) takes rings: lines of constant `v` at
  radii halving down from its widest, each sampled at its own radius's
  `u` step, so a chain sampled for a narrow radius never leaves a
  Delaunay circle room to cut across a wider one (ADR-0052); a cone
  reaching its apex takes none, since a ring sparser than the apex's row
  of samples would open its fan. The rings and the
  lattice are scaled by the surface's mean speeds before the
  triangulation, so Delaunay's criterion measures distance on the
  surface and not in the parameters (ADR-0003), and a ruled direction is
  then flattened to a thin ribbon — an eighth of a chord step of the
  curved parameter — so the criterion is left to the parameter the chord
  bound is written in (ADR-0005). No triangle of a face on a cylinder
  travels more than one chord step of the turn, whatever the shear of its
  region: the wall of a hole drilled at an angle is a strip oblique to
  the ruling, and in an isometric domain Delaunay would join its boundary
  across the hole rather than column by column.
- A face whose loops are not the simple nested polygons the checker
  promises is `MeshError::Face` with the `CdtError` naming the segments;
  a corner block that does not fit the mesh it is offered to, and a face
  no point of which has a surface normal, are `MeshError::Corners`.
- The interior lattice is capped by its total point count, not per
  direction: a face whose curvature varies enormously over its domain — a
  torus with a minor radius far smaller than its major one, at a fine
  chord — that would need more than `MAX_INTERIOR_POINTS` points is
  `MeshError::GridTooLarge { face, points }` naming how many it would
  need, never an allocation the machine cannot make. `MeshError::Internal`
  is tessellation's own bookkeeping breaking on already-validated input —
  never a property of the body or the chord, and never the CDT's own
  fault, so never a `MeshError::Face`.
- `MeshError::Interrupted` is the caller's poll or budget (ADR-0030). A
  step is an edge, a face (in the domain pass and in the loop pass), an
  interior lattice or ring point, and a CDT insertion or recovered segment
  (`cdt::triangulate_metered`). The parallel face pass splits a meter per
  face and charges them in face order, so a budget stops at the same step
  with `parallel` on or off. The model is only read, so nothing is undone.

## Corner data and normals

`arris_mesh::tessellate_with(&Model, Body, &MeshRequest, &Control)` is the same
mesh with the **corner block** beside it when `MeshRequest::corners`
asks for one: the render buffer, and `tessellate(m, body, chord, control)` is
`tessellate_with` of `MeshRequest::new(chord)` (ADR-0012). Asked for,
`TriMesh::corners()` is `Some(&Corners)` and every position, triangle
and range above is unchanged. A *face-local vertex* is one input point
of one face's triangulation — a loop sample or an interior lattice point
— shared within its face by every triangle that uses it and shared
across faces by none:

- `Corners::positions` gives the shared `TriMesh` position each one
  stands on, `normals` the **outward** unit normal there — the surface's
  own, flipped where the face is used `Reversed`, never averaged with a
  neighbouring face's — and `uvs` the surface's *own* parameters, never
  normalised. `Corners::triangles` is parallel to `TriMesh::triangles`
  and `Corners::faces` to `TriMesh::faces`, one `CornerFace` per face
  with its vertex run and the tightest `uv_box` over it, so a consumer
  that wants `[0, 1]` normalises by that box itself.
- A sharp edge keeps both faces' normals, a seam's two copies differ by
  exactly one period in the parameter they straddle, and a pole or apex
  carries one face-local vertex per triangle of its fan. Where the
  parametrisation is singular the normal is the limit approached along
  the parameter the surface still moves in, from inside the face's own
  (u, v) box. The first-order term of `∂P/∂u × ∂P/∂v` gives `±Z` for
  every corner at a sphere's pole and one normal per corner's own `u`
  at a cone's apex (ADR-0012). At a torus pole the degenerate edge marks
  the fan, and each corner takes the outer-sheet limit
  `cos(v*) radial(u) + sin(v*) Z` in the face use's orientation
  (ADR-0092). For a horn, the double root at `π` makes this limit radial.
- The corpus runner asks for the block on every fixture and holds every
  face-local vertex to both invariants — `surface.point(u, v)` is the
  position it stands on within the face's tolerance, and its normal is
  the outward one there — so the whole corpus covers it, at no
  measurable cost to the run.

Positions and corner data use `f64` (ADR-0011). The consumer casts
`TriMesh::positions` at its own boundary and can average corner
normals across tangent edges for smooth shading. `ops::measure`
integrates mass properties over the B-Rep.
