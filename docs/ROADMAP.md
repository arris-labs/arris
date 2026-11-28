# 03 — Roadmap

Every milestone ends with a corpus run that prints numbers, and each retires
the scariest remaining unknown first. A milestone's "out" list is as binding
as its "in" list. One section per cycle. A finished cycle compresses to its
status line (`/close-cycle`), and the next is appended below when opened.

Spine: **C1** M0 → M1 → M2 → M3 → M4 → M5 (the vertical slice, done), then
**C2** (the application gate, done 2026-09-19), then **C3** (every quadric
pair — closure: what Arris builds, Arris takes as an operand; done
2026-09-24), then **C4** (the reader: the STEP reader and a real-part
corpus; done 2026-09-26), then **C5** (the consumer's API: what a
plugin-based CAD cannot start without, ADR-0020's amendment; done
2026-10-02), then **C6** (the blend network: fillets and chamfers on the
face pairs real parts ask for; done 2026-10-05), then **C7** (prismatic
features: shell, offset faces, the multi-tool boolean, split by a plane;
done 2026-10-07, ADR-0047), then **C8** (the query cycle: distance,
ray fire, interference, planar section; done 2026-10-11, ADR-0053 to
ADR-0056), then **C9** (the healing cycle: sheet bodies, gap and orientation
healing, the writer's length unit; done 2026-10-12, ADR-0057 to ADR-0060),
then **C10** (the NURBS cycle: NURBS operands, sweep and loft; done
2026-10-22, ADR-0061 to ADR-0065, ADR-0067, ADR-0068), then **C11** (the
blend residue: the fillets the real parts and scripts were refused; done
2026-11-04, ADR-0070 to ADR-0084), then **C12** (the training harness's
refusals: the programs it runs that Open CASCADE builds, re-scoped
2026-11-16 from the plugin CAD's remaining asks by ADR-0020's amendment;
done 2026-11-22, ADR-0085 to ADR-0093), then **C13** (the harness's sketch
contacts: the CAD-Recode programs Open CASCADE builds and Arris refuses).
An unopened cycle carries
a name, not a number: it takes its number when `/close-cycle` opens its
section (ADR-0020).

---

## Fixtures

The unit of acceptance. A fixture is a directory
`tests/fixtures/<area>/<slug>/` with:

- `fixture.json` — the **recipe**: operands as primitives, profiles and
  poses, the operations applied to them in order, the classification probe
  points, the comparison tolerances, the `precision` the model is built
  with — `Precision::DEFAULT` unless the fixture is in another unit — and
  the closed-form `analytic` values where a formula exists. Both sides evaluate the recipe: the oracle in
  Open CASCADE, the test in Arris. A recipe, not a STEP file, so the corpus
  never depends on a reader that does not exist yet and so a change to an
  operand is a one-line diff.
- `expected.json` — the **oracle's answer**, one per recipe variant:
  volume, area, centroid, the inertia tensor about the centroid, counts
  (vertices, edges, faces, loops, shells), the Euler characteristic and
  genus, the in/out/on result for each probe point, whether Open CASCADE
  built a solid at all, the OCCT version and the recipe's hash. Written by
  `tools/oracle/expected.py`, never by hand, and committed. A change to it is a `fixtures:` commit that says why
  (`.agents/rules/git.md`).
- `dump.txt` — Arris's text dump of the result once the fixture passes,
  the regression guard for ids and provenance (`dump.<variant>.txt` for a
  variant other than `default`). Committed once the fixture passes; the
  corpus lint fails a fixture the runner compares under `primitive/`,
  `transform/`, `boolean/`, `sweep/`, `provenance/`, `blend/`, `offset/`, `shell/` or `split/` without
  one, so those areas hold no ignored fixture by test. A failure waiting for its fix is
  a fixture under `regression/`, outside them, and moves into its area in
  the commit that makes it pass.

The test for a fixture (`arris_debug::corpus::run`, one `#[test]` per
fixture in `crates/arris/tests/corpus.rs`) builds the recipe in Arris,
runs the checker at `Level::Full` — nothing violated, nothing left
`unchecked` — compares counts and genus against `expected.json`, writes
STEP and runs `tools/oracle/compare.py` on it (volume, area, centroid
and every probe, read back by Open CASCADE), tessellates the result at
the fixture's `mesh_chord` and holds the mesh closed with its signed
volume within `mesh_volume_rel` of the oracle's, measures it over the
B-Rep (`ops::measure::mass_properties`) and holds volume, area, centroid
and inertia to the oracle's within `inertia_rel`, classifies every probe
point against the result itself (`arris_check::classify::classify_point`)
and holds it to the oracle's class exactly, asserts each step's
provenance accounting (data-model §Provenance), and diffs the dump —
written instead under `ARRIS_BLESS=1`.
A fixture whose result is no solid does not reach those stages: one the
oracle recorded none for (`degenerate`) must fail with
`OpError::Degenerate`, and one whose recipe says `analytic.expect_error`
must fail with that typed refusal — `tangent-contact`, `non-manifold`,
`blend-too-large`, `tangent-chain`, `vertex-blend`,
`elliptic-revolve`, `vanishes` or `vertex-splits`. For an interior revolve
arc contact, `{"arc-touches-axis": {"loop_index": 0, "segment": 1}}` also
asserts the indices in the refusal. The oracle's numbers record what Open
CASCADE builds instead. A recipe may also say `analytic.counts_differ: "why"` and carry
its own counts, for the one place Arris's convention is deliberately not
Open CASCADE's (a tangent ruling left unimprinted); every other fixture
mirrors the oracle's counts exactly. Likewise `analytic.measure_differs:
"why"` with closed forms for the volume, area, centroid and inertia, for
a result Open CASCADE measurably builds wrong (ADR-0015), and
`analytic.step_differs: "why"` for a result whose own STEP Open CASCADE
does not read back as itself, which only the oracle's self-test skips
(ADR-0023).
Tolerances are the fixture's: relative 1e-9 on volume and area for
analytic results, exact on counts and classifications. The oracle is run,
never linked (`SEED.md` §7).

A third kind, `part` (ADR-0026), is the one fixture that is a file and
not a recipe: a STEP file Arris did not write, under `real/`, its licence
and SHA-256 in `fixture.json`. It records each solid's outcome, `read` or
the `RefusalKind` it is refused as, and for each solid read the battery's
operands and the class each stage lands in: tessellate and measure,
write and read back, a box cut, three drills along the principal axes,
and a fillet. Each refusal it holds records the cycle it blocks. A read
solid is held to Open CASCADE's healed reading of the same file and has
a dump. A part waiting on a kernel bug names its `regression/` fixture
and is not read until that fixture moves. The format is
`tests/fixtures/README.md` §Part fixtures.

The committed tier's refusal histogram (`cargo run -p arris-debug
--example real_parts -- --committed`), which a docs test holds to its
fixtures:

<!-- histogram: committed -->
11 parts, 16 solids: 16 read (2 healed), 0 refused. 54 battery stages: 50 agree, 4 both refuse, 0 Open CASCADE refuses, 0 Arris refuses.

| Cycle | Parts blocked | read | measure | write_read | box_cut | drill_x | drill_y | drill_z | fillet |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| healing | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| NURBS | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| blend network | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| sweep | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

| Refusal | Stage | Count | Blocks |
|---|---|---:|---|
<!-- /histogram -->

---

## C1 — the vertical slice

*Goal: box − cylinder through every crate. A blind hole, an 8-hole bolt
pattern by repeated cut, and a flush box ∪ box union: checker green,
volumes and counts matching Open CASCADE, provenance naming every hole wall
stably across parameter changes (`SEED.md` §6).*

**Status: done 2026-09-12, tag `c1`.** Retired the representation:
analytic surfaces with explicit seams, per-entity tolerances and a pcurve
on every coedge make a plane/cylinder boolean one decomposition and one
selection table, proven by the corpus and property tests without a human
looking at a screen. ADR-0001 to ADR-0005.

### M0 — the harness

*Goal: everything the agent needs to see and to judge exists before the
first line of geometry.*

**Status: done 2026-09-05, tag `m0`.** Retired the oracle round trip
(Open CASCADE's own STEP of every fixture reads back clean) and the corpus
lint. No ADRs.

- The workspace of architecture, with the layer rule checked by CI and
  the hook.
- Ids, handles, `Orientation` and `Precision` (the bookkeeping types of
  data-model, no entities yet).
- `arris-check`'s skeleton: `Level`, `Report`, and a `Violation` variant per
  invariant in data-model §Invariants, with a test that the doc and the
  enum list the same set.
- `TriMesh` and `Polyline` in `arris-mesh`, with signed volume, area and
  closedness.
- `arris-debug`: the software rasteriser to PNG, `View`s and highlights;
  the property-test configuration and numeric strategies.
- The oracle: `tools/oracle/` as a `uv` project over `cadquery-ocp`,
  `expected.py`, `compare.py`, the recipe interpreter for every operation
  C1 will have, and a self-test that round-trips OCCT's own STEP.
- The fixture corpus laid out with every C1 recipe and its `expected.json`
  generated, plus a corpus lint that checks the Euler line and the
  `analytic` values against the oracle.

**Out:** any curve, surface, entity or operation.

**Accept:** `cargo test --workspace` green including the corpus lint;
`compare.py` matches OCCT's own STEP on every fixture; the layer check and
the wasm build pass; a PNG of a hand-built cube mesh rendered and read by
the agent.

### M1 — math and analytic geometry

*Goal: every curve and surface of C1 evaluates, projects and intersects,
proven by property tests against closed forms.*

**Status: done 2026-09-06, tag `m1`.** Retired the plane–cylinder case
table and the parametrisation agreement with Open CASCADE. ADR-0001.

- `arris-math`: points, vectors, unit vectors and frames over `nalgebra`;
  `Interval`; exact 2D orientation and in-circle predicates over `robust`;
  polynomial roots to quartic and interval-guarded Newton; tolerance types.
- `arris-geom`: `Surface` and `Curve` with the parametrisations of
  data-model; evaluation and first/second derivatives; point projection
  onto every variant; `Curve2` and the pcurve of every analytic curve on
  the plane and the cylinder; NURBS evaluation, knot insertion and
  least-squares fitting of a `Curve2::Nurbs` to a sampled curve.
- Intersections: plane–plane (line), plane–cylinder (circle, ellipse, one
  or two lines, or tangent), line–plane, line–cylinder, circle–plane,
  circle–cylinder — each an exhaustive match arm, everything else
  `Unsupported`.
- Geometric property-test strategies in `arris-debug`: random frames,
  poses, radii.

**Out:** cone, sphere, torus and cylinder–cylinder intersections; NURBS
surfaces beyond evaluation.

**Accept:** property tests at 1000 cases each — projection is idempotent
and lands on the surface to 1e-12·scale; every intersection point lies on
both operands to 1e-12·scale; pcurve image matches the 3D curve to the
fitting tolerance; the plane–cylinder case table agrees with the closed
forms in random poses.

### M2 — topology, the checker, primitives, formats

*Goal: a box and a cylinder exist as bodies in the arena, pass every
invariant, and Open CASCADE reads them back with the right numbers.*

**Status: done 2026-09-06, tag `m2`.** Retired the seam, through the
checker and through Open CASCADE's reader, and Euler operators over
immutable entities. ADR-0002.

- `arris-topo`: the chunked arena, entities, orientation composition,
  adjacency indices, deterministic iteration, transactions, `import`,
  `retain` (sparse), the raw insert API for tests.
- Euler operators (Mäntylä's set, adapted to coedges and seams) as the only
  way an operation builds topology.
- `arris-check` complete at `Level::Fast`, plus L5/S5/B1/B2 at `Full`; a
  violation test per invariant.
- `ops::primitive_box`, `ops::primitive_cylinder` (with its seam), each
  returning `Generated` provenance for every entity.
- `io::step` writer; `io::native` round trip; `arris_debug::dump_text`.

**Out:** any operation that takes a body as input.

**Accept:** the `primitive/*` fixtures pass end to end (oracle reads the
STEP: volume, area, counts exact); every invariant's violation test
reports its violation and nothing else; native round trip dumps
identically; ids identical across two runs.

### M3 — tessellation and measurement

*Goal: the agent can look at a body, and the kernel can measure one.*

**Status: done 2026-09-07, tag `m3`.** Retired a constrained Delaunay
triangulation of our own and mass properties as an exact flux integral
over the B-Rep. ADR-0003.

- `arris-mesh::tessellate`: edges discretised once at the model's
  tolerance and shared by both faces; faces triangulated in (u, v) by
  constrained Delaunay over `robust` predicates, seams and periods handled
  through the pcurves; `FaceRange`/`EdgeRange` in iteration order.
- `arris_debug::render_png` over bodies, faces coloured by id, one
  `Highlight` per call; `arris_debug::rerun` (feature) for the human.
- `ops::measure::mass_properties`: volume, area, centroid, inertia by
  Gauss over the faces with quadrature in (u, v).

**Out:** adaptive or curvature-driven refinement beyond a chord tolerance;
`f32` output.

**Accept:** the mesh of every `primitive/*` fixture is closed and its
signed volume matches the oracle within the closed form of an inscribed
polygon's error, `4δ/(3r)` at the runner's `mesh_chord` (`mesh_volume_rel
= 2e-3`, sized by the corpus's smallest radius); `measure` matches the
oracle to 1e-9 relative; a PNG of the cylinder shows one wall, two caps
and a seam, read by the agent.

### M4 — booleans on plane and cylinder (the risk milestone)

*Goal: box − cylinder, then everything C1's corpus asks of it.*

**Status: done 2026-09-11, tag `m4`.** Retired the risk the cycle is
named for: a plane–cylinder boolean is one decomposition over shared
paves and one selection table, and what a manifold `Solid` cannot hold is
a typed refusal rather than a tolerance accident. ADR-0004, ADR-0005.

- The General Fuse decomposition in `ops::boolean`: intersect every face
  pair (M1's table), split faces by the intersection edges with pcurves on
  both sides, share the split edges between operands (the pave model, read
  in the reference tree and rebuilt for coedges), classify each piece
  in/out/on with tolerance-aware point classification, assemble the result
  for `fuse`, `common`, `cut`; `boolean::interferences` is the same
  decomposition as a printable value.
- Coincident planar faces (flush) and tangent cylinder–plane contact as
  explicit cases, not tolerance accidents.
- Provenance built inside the algorithm: `Modified` for split pieces,
  `Generated` for intersection edges and tool-face images, `Deleted` for
  the swallowed rest; `Provenance::then` for chains.
- `ops::transform`.

**Out:** cone, sphere, torus, NURBS operands; two operands whose result has
two shells (enclosed cavity); merging of same-domain faces after a fuse.

**Accept:** every `boolean/*` fixture passes end to end, property tests
hold (volume additivity `V(A ∪ B) + V(A ∩ B) = V(A) + V(B)`,
`V(A − B) + V(A ∩ B) = V(A)`, commutativity of `fuse` and `common` up to
ids, cut-then-fuse restores the volume) at 200 random poses of a box
and a cylinder, and `provenance/bolt-pattern-rebuild` reports 8 of 8 walls
under the same origin across three parameter sets.

### M5 — sweeps and the cycle's corpus

*Goal: a sketched profile becomes a solid, and C1 closes on its numbers.*

**Status: done 2026-09-12, tag `m5`.** Retired the sketch as topology: a
profile is a `geom::Profile` value, and a sweep's faces enter the builder
through `Builder::assemble`, held to Pappus's theorems at a thousand
random profiles. No ADRs.

- A `geom::Profile` of lines and arcs with holes (no `ops::planar_face`:
  a one-face sheet is the healing cycle's); `ops::extrude` (planes and
  cylinders);
  `ops::revolve` (planes, cylinders, and cones/spheres/tori as *surfaces*
  where the profile demands them — their booleans are C2–C3's).
- Extrude and revolve provenance: side faces `Generated` from profile
  edges, caps from the profile face.
- The full C1 corpus run in CI, the corpus's ignored tests included, and
  zero ignored fixtures in `primitive/`, `transform/`, `boolean/`, `sweep/`,
  `provenance/` held by the corpus lint.

**Out:** sweep along a path, loft, draft; a revolve profile touching its
axis (C2).

**Accept:** every fixture of the C1 corpus passes every stage;
`/close-cycle` drift review empty; tag `m5` and `c1`.

### C1 acceptance corpus

The fixtures themselves: every directory under `tests/fixtures/`
`primitive/`, `transform/`, `boolean/`, `sweep/` and `provenance/`, its
recipe, purpose and closed forms in `fixture.json` (`description`,
`analytic`) and the oracle's answer in `expected.json`, run as one
`#[test]` each by `crates/arris/tests/corpus.rs`. The grammar and the
conventions the numbers assume are `tests/fixtures/README.md`'s.

---

## C2 — the application gate

*Goal: Arris covers what the first consumer's facade uses, and its probe
corpus — the recorded kernel failures with their `#[ignore]`d twins — is
green as fixtures. The gate is a corpus run, not a judgement call; the swap
itself is the consumer's, on its own schedule (ADR-0017).*

**Status: done 2026-09-19, tag `c2`, released as `v0.1.1`.** Retired the
application gate: the first consumer's probe shapes pass every corpus
stage in its own units, over blends built in closed form on analytic face
pairs, multi-shell results as lumps of one solid, and quadric faces decided
through their meridians on a shared axis, with the facade's three open
decisions taken. ADR-0006 to ADR-0017.

- Fillet and chamfer, several edges in one call: plane–plane edges with
  miters and three-blend corners, plane–cylinder edges along a ruling and
  around a rim, a second blend on a blended body (ADR-0007).
- Cone, sphere and torus in the intersector wherever two surfaces share an
  axis or a plane holds it, and a line against each (ADR-0008); the
  checker's S5 and B1 and `classify_point` over them, so M5's quadric-faced
  revolves are corpus fixtures.
- Cylinder–cylinder booleans: coaxial, parallel, tangent inside and out,
  equal radii crossing, whatever the tool's seam (ADR-0015, ADR-0016).
- Results of more than one shell as lumps of one `Solid` (ADR-0006); a
  revolve profile touching its axis.
- The facade's three decisions: no name grammar and a guaranteed split
  order (ADR-0009), `Model::retain` never renumbers (ADR-0010), `TriMesh`
  stays `f64` (ADR-0011).
- Plane projection, face frames, inertia matched to an independent
  integrator, the mesh corner block (ADR-0012), STL and OBJ export
  (ADR-0013).
- Elliptic profile segments, swept to an elliptic cylinder (ADR-0014); the
  workspace published from a tag.

**Out:** NURBS–NURBS intersection, sweep along a path, loft, shell, healing,
the STEP reader.

**Accept:** the consumer's probe corpus in its own units — through hole
(8.7434e-5), blind hole (1.8743e-4), enclosed cavity (9.36e-4, two shells),
cylinder − cylinder transversal (2.2079e-5), flush union (2.0), revolve
touching the axis (2π), a fillet on a filleted body, a vertical and a cap
edge filleted in one call.
Every one of them is a fixture in metres at the micrometre default
tolerance a metre model carries (`docs/ARCHITECTURE.md` §How a consumer's
kernel facade maps on, *Units*): the six
`probe-*-m` fixtures under `boolean/`, `blend/` and `sweep/`
(**done 2026-09-17**, the recipe's own `precision`), the enclosed cavity
as `boolean/enclosed-cavity` and the transversal as
`boolean/parallel-cylinders-cut`;
`sweep/revolve-frustum`, `revolve-barrel` and `revolve-ring` passing every
corpus stage with nothing left unchecked; every row of the facade table
(`docs/ARCHITECTURE.md` §How a consumer's kernel facade maps on) present.
The consumer's naming fixtures, its facade over Arris and its twins
un-ignored are the consumer's own acceptance, not this cycle's (ADR-0017).

---

## C3 — every quadric pair

*Goal: a boolean takes a cone, sphere, torus or elliptic-cylinder face as
an operand in any pose, because every quadric pair meets in the
intersector — closure: a body Arris built is a body Arris takes
(ADR-0020). Faces that meet within a tolerance, touching or coincident,
are a corpus of their own and not left to luck.*

**Status: done 2026-09-24, tag `c3`, released as `v0.2.0`.** Retired
closure: every pair of analytic surfaces meets in the intersector in
every pose, conics exact and the rest traced and fitted to NURBS under
one `Meets` result, `Unsupported` left only where a `Surface::Nurbs` is
in the pair; every quadric face is a boolean operand, a section through
an apex or a pole included; and "the same within a tolerance" is an
equivalence decided once per level. ADR-0018 to ADR-0022.

- The general quadric pairs in `intersect_surfaces`: the ruled pairs
  traced by their rulings and fitted inside a region (ADR-0018), every
  pair with a torus traced in the torus's parameter plane and fitted
  whole, a tube circle the other surface holds returned exact (ADR-0019).
- Conics against a cone, a sphere or a torus in `intersect_curve_surface`,
  two coplanar conics in `intersect_curves`, and a fitted `Curve::Nurbs`
  against every analytic surface, a line and a conic.
- A fitted pcurve on every analytic surface over its own projection,
  split at an apex or a pole; a section beside one refused by name
  (ADR-0021).
- The pave model's quadric guard lifted: the frustum, ball, ring,
  elliptic, filleted and chamfered `boolean/*` fixtures, and
  `quadric_operands_obey_every_identity`.
- S5 and B1 over every pair of analytic surfaces.
- Features a tolerance apart (ADR-0022): section vertices by closure,
  fits held to the exact branch, a section edge known by its surfaces, a
  block along an operand edge that edge's piece, a pinch refused as
  `InputReason::NonManifold`; `tolerance_band.rs` holding the band where it
  holds and ratcheting the rest, whose failures are `regression/`
  fixtures and `docs/BACKLOG.md` lines.

**Out:** NURBS operands and NURBS–NURBS intersection (the NURBS cycle's);
blends on quadric face pairs (the blend-network cycle's); a spindle
torus; a revolve of an elliptic segment; the STEP reader.

**Accept:** property tests at random poses of every quadric pair — every
intersection point on both surfaces within the tolerance, the curve's
image matching both surfaces at its samples; the boolean identities of M4
(volume additivity, cut-then-fuse, commutativity) over a quadric operand
against a box and a cylinder; every new `boolean/*` quadric fixture
passing every corpus stage against Open CASCADE;
`crates/arris-ops/tests/blend_prop/` with nothing unchecked in a pose;
`regression/seam-a-tolerance-from-crossing-fuse` moved into `boolean/`;
`docs/DATA-MODEL.md` with no `⚠ OPEN` left.

---

## C4 — the reader and the real-part corpus

*Goal: Arris reads a part it did not design, and every refusal it returns
over a public corpus of real parts is counted. That count, beside the
first consumer's side-by-side regressions, is what picks the cycle after
this one (ADR-0020). Chosen by rule, not measured into: nothing could be
measured until the reader existed. An accepted ADR that cites `C4` means
the NURBS cycle, read through ADR-0020's table, not this one.*

**Status: done 2026-09-26, tag `c4`, released as `v0.3.0`.** Retired the
unranked refusal: `arris_io::step::read` returns a checker-green body or
a counted `Refusal` per solid and placement; Open CASCADE's STEP of
every corpus fixture, and its B-spline conversion, read back to the
oracle's measures (168 corpus tests each, three files refused by name as
describing no solid, one variant Open CASCADE cannot convert); and 38 NIST
parts, 70 solids, read to 29 bodies within the oracle's measures and 41
refusals by kind, with no panic, each body read put through the battery. Six
fetched parts wait on kernel bugs under `regression/`. ADR-0023 to
ADR-0026.

- A Part 21 parser with a typed error carrying the entity id; the
  AP203/214/242 B-Rep subset onto Arris's own geometry, B-splines as
  `Nurbs`, provenance `Generated` from the file's entity (`Role::File`);
  assemblies flattened, AP242's saved views ignored (ADR-0025, ADR-0026).
- Pcurves and degenerate edges rebuilt rather than read, closed form on
  the analytic surfaces and fitted on a NURBS one, held inside its knot
  domain; each entity's tolerance measured from its own gaps, a gap past
  `READ_GAP_FRACTION` refused.
- A typed refusal for everything outside the subset, `RefusalKind::ALL`
  counted by the histogram.
- The real-part corpus (ADR-0026): the `part` fixture kind under `real/`
  (§Fixtures), the battery, `tools/real-parts.sh` over the fetched tier
  in the nightly, and the table mapping every refusal to the cycle it
  blocks, as exhaustive matches.

**Out:** sewing and repair, and open shells — healing is its own cycle;
booleans on NURBS faces (the NURBS cycle's); IGES; writing anything the
writer does not write today.

**Accept:** write → read round trip as a property, over the corpus's
shapes in random poses, to the entities' own tolerances; Open CASCADE's
STEP of every corpus fixture read back to the same counts, volume, area
and centroid the fixture asserts, `step_differs` fixtures skipped
(ADR-0023); a public corpus of real parts read
either to checker-green — mass properties within the fixture's tolerance
of the oracle's — or to a typed refusal, with no panic and no wrong
solid; and the refusal histogram over that corpus printed.

---

## C5 — the consumer's API

*Goal: a plugin-based CAD can start on Arris. A plugin's feature names
what it builds; a body and its provenance cross a process boundary and
survive in a user's file; an edit can stop an operation that is running,
on wasm too; a part can be mirrored; and an assembly keeps its products,
instances and names through STEP. Each is public API the consumer
designs its document model around, so it has to exist before that
consumer's first cycle rather than be found as its regressions later.*

*Chosen by ADR-0020's amendment of 2026-09-26: a consumer blocked on
missing API ranks first, as a consumer waiting on a swap does. The asks
are `docs/ideas/plugin-cad-consumer-asks.md`'s A1–A4 and A11. The
histogram's first line, the blend network (17 of 38 parts), became C6.*

**Status: done 2026-10-02, tag `c5`, released as `v0.4.0`.** Retired the
consumer's missing API: a plugin's feature names what it builds
(`Role::Consumer`, finished by `ops::build`), a body and its provenance
survive in a user's file (`arris_io::body`, versions frozen and migrated),
every operation stops on a poll or a step budget and rolls the model back,
ids included (the thin-elliptic section stops within 3.9 ms of a poll),
`ops::mirror` reflects a body in a plane, and `step::read` returns a
`ProductTree` that `step::write_products` writes back. ADR-0028 to
ADR-0033, ADR-0033 an amendment of ADR-0025 §Instances.

- Consumer roles (A1), body bytes (A2), cancellation (A3), mirror (A11) and
  the STEP product structure (A4): the asks of
  `docs/ideas/plugin-cad-consumer-asks.md` this cycle took.

**Out:** the rest of that idea — `region2` as public API, multi-tool
booleans and per-face tessellation are backlog lines for when the
consumer reaches them; the query and sweep cycles are its ranking input,
recorded and not applied. The first-party binding stands beside this
cycle; its body-bytes interop no longer waits on A2.

**Accept:** a body built under a consumer role, written as body bytes
and imported into a fresh model, is checker-green with the same counts,
measures and provenance, and the previous version's bytes read and
migrate; every operation interrupted at random points returns
`Interrupted` and leaves the model as it was, as a property; a mirrored
corpus fixture matches the oracle's mirror; an assembly's product tree
reads from Open CASCADE's XCAF STEP with the names and placements it
wrote, and Arris's own written assembly reads back to the same tree.

---

## C6 — the blend network

*Goal: a fillet or chamfer lands where a real part asks for one, not only
on ADR-0007's table of face pairs. Chosen by ADR-0020's rule, the
histogram over the real-part corpus first (no consumer waits on a swap
past the asks C5 closed): at C4's measurement (2026-09-26,
`tools/real-parts.sh`'s `both.md`: 38 parts, 70 solids, 29 read and 41
refused; 143 battery stages, 107 agree, 7 both refuse, 29 Arris refuses)
the blend network blocks 17 of the 38 parts, every one at the `fillet`
stage, and healing 14 at `read`, so the blend network is the larger by
three. The committed tier today (§Fixtures) blocks 6 of its 11.*

| Cycle | Parts blocked | read | measure | write_read | box_cut | drill_x | drill_y | drill_z | fillet |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| blend network | 17 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 17 |
| healing | 14 | 14 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| NURBS | 3 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | 0 |
| itself: faceted | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| itself: supplemental geometry | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| itself: unparsed | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| sweep | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

**Status: done 2026-10-05, tag `c6`, released as `v0.5.0`.** Retired the
blend network: a fillet or chamfer follows a chain of line and arc edges
(ADR-0035); the cone, sphere and torus pairs along a coaxial circle blend
(ADR-0036); an end the face across cuts in no closed form is traced and
fitted, the surface exact (ADR-0037); a blend into a step lengthens its
corner edge (ADR-0038); a chain runs on through a four-edge vertex where both
faces turn, tangency read within the blend's size times the normals' sine
(ADR-0039, ADR-0040, ADR-0045); a split rim's two-edge vertex is a
continuation (ADR-0041); an end at a cusp with both walls on one side is cut
by the next wall (ADR-0042); an end across a fan, or a face met twice, is
built (ADR-0043); a miter of unequal dihedrals is two pieces and a trim arc
(ADR-0044). Measured with `tools/real-parts.sh` and `--census-committed`
(2026-10-04): the fetched tier's `fillet` column holds 2 of 27 parts, both
the NURBS cycle's (CTC-01's crossing cylinders, STC-07's NURBS surface), the
committed tier's 5 of 11; 0 failing parts; the fetched battery's 89 stages
79 agree, 4 both refuse, 6 Arris refuses; over both tiers the blend network
blocks 3 at `fillet`, beside C4's 17. Each plan's census is in its ADR. What
is left went to `docs/BACKLOG.md`: the pairs off the axis, a cylinder against
a sphere, the parallel-cylinder row, the overhang tip, the horn and spindle
torus at the axis, the ruling miter, the other chamfer modes, variable
radius and blends over blends.

- ~~Tangent edge chains blended as one (5 `Degenerate(TangentChain)`
  refusals).~~ Done: a stripe follows a chain of line and arc edges
  (ADR-0035), open or closed; the chain's refusals are named
  (`Unsupported` for a pair or an oblique end, `BlendTooLarge`,
  `TangentChain`).
- Blends on face pairs outside ADR-0007's table: ~~a circular edge where
  the table asks a line (circle × plane, 9)~~ done for a plane against a
  cylinder, an open arc or a closed circle, fillet and chamfer; plane ×
  ~~plane × cone, cone × cylinder or cone, a sphere or a torus against a
  coaxial plane, cylinder or cone~~ done (ADR-0036); cylinder × cylinder
  with parallel axes (ADR-0036 §5, no corpus edge), and crossing axes (the
  NURBS cycle's), torus × cylinder off its axis and torus × plane off its
  axis remain, with the elliptic cylinder: moved to the backlog.
- ~~A blend running into a step (`BlendTooLarge`, a mixed corner)~~ done
  (ADR-0038); what stays `BlendTooLarge` is the ring's contact at the axis
  (a horn or spindle torus) and radii Open CASCADE refuses; and a tangent
  corner the walk stops at (`TangentChain`, STC-09).
- The corners refused as `VertexBlend`: ~~a chain through a vertex of four
  edges~~ done (ADR-0039, ADR-0040); ~~the vertex of two edges of a split
  rim~~ done (ADR-0041); ~~the fan (CTC-01) and the face across met twice~~
  done (ADR-0043); ~~the miter of unequal dihedrals~~ done (ADR-0044);
ftc-06's dihedral jump on a collinear run and the tangent cylinder–sphere
edges are attributed (the NURBS cycle's; `TangentChain`, ADR-0045); the
ruling miter remains, on the backlog.
- The remaining chamfer modes (two distances, a distance and an angle):
  moved to the backlog.
- Variable radius, and blends over blends: moved to the backlog.

**Out:** NURBS faces as blend operands (the NURBS cycle's), a blend whose
surface has no closed form (the crease between equal-radius cylinders, the
overhang tip's caps: the NURBS cycle's), healing (the reader's 14 parts),
shell and offset (C7's, ADR-0047).

**Accept:** the committed tier's `fillet` column and the fetched tier's
printed beside C4's 17 of 38, every part leaving it either agreeing with
Open CASCADE's fillet within its fixture's tolerance or refused as another
cycle's; each new face pair a corpus fixture with its oracle, checker
green, and a property over random poses for every pair the intersector
now takes to a blend.

---

## C7 — prismatic features

*Goal: a hobbyist's prismatic part can be modelled on Arris end to end:
hollowed to a wall, its faces pushed and pulled, a pattern of holes cut in
one go, the body split in two. Chosen by ADR-0020's amendment (a consumer
blocked on missing API ranks first) over the histogram: at C6's close the
real-part histogram ranks healing first (14 of 38 parts at `read`), the
NURBS cycle 3 at `box_cut`, the `fillet` column 2 of 27 fetched and 5 of 11
committed; the first consumer, the plugin-based CAD, has no users because
it cannot model an ordinary mechanical part, and its recorded asks are
shell and offset (A7) and the multi-tool boolean (A8) of
`docs/ideas/plugin-cad-consumer-asks.md`. ADR-0047 split the sweep cycle to
take shell and offset without sweep and loft.*

**Status: done 2026-10-07, tag `c7`, released as `v0.6.0`.** Retired the
absence of every edit a prismatic part needs: `ops::offset_faces` (sharp
join, tangent chain dragged, ADR-0048), `ops::shell` (ADR-0049),
`ops::cut_many` and `fuse_many` over one decomposition (ADR-0050, 23× the
chain of cuts on a 10×10 grid), `ops::split` by a plane (ADR-0051) and
per-face tessellation whose edge samples are a pure function of the edge
(ADR-0052); all bound in Python, with 24, 31 and 22 fixtures in `offset/`,
`shell/` and `split/` matched to Open CASCADE or their closed forms, and
sharded properties. ADR-0047 to 0052.

- Shell: a solid hollowed to a thickness, inward or outward, with the
  chosen faces removed as openings, or none for a closed void; the offset
  faces met by the intersectors every quadric pair already has, a vertex of
  three or more offset faces closed by their meeting.
- Offset faces (press-pull): chosen faces moved along their normals by a
  distance, their neighbours extended or trimmed to meet them; the whole
  body's offset is the case where every face moves.
- A boolean with many tools: `cut` and `fuse` of one body by N tools in one
  general fuse, one decomposition rather than N chained ones, provenance
  naming each tool (A8).
- Split by a plane: a body cut by a plane into the solids on either side,
  both kept, provenance naming the side each piece came from.
- Per-face incremental tessellation (A9, landed): an edge's discretisation a
  pure function of the edge and the chord and `tessellate_faces` over a
  subset, so faces meshed at different times stay watertight (ADR-0010).

**Out:** sweep along a path and loft (the NURBS cycle's, ADR-0047); the
shell or offset of a NURBS face, and variable thickness (no exact kind
holds them: the NURBS cycle's); draft and thicken (backlog lines); a split
by a surface other than a plane, or by a body; healing; C6's blend residue
(backlog lines).

**Accept:** each operation a corpus of fixtures with Open CASCADE's answer
(its thick solid, its offset shape, its boolean with several tools, its
splitter), checker green, provenance complete; properties over random poses
and operands, blended bodies among them: a shell's volume against the body
less its inner offset where a closed form has one, a multi-tool cut against
the chained cuts (volume, area, counts), the pieces of a split summing to
the body and each equal to its common with the half-space; every result an
operand of fillet, chamfer and every boolean (ADR-0020 §1); an offset that
would drive a radius through zero or a face out of existence refused by
name. The side plan: faces meshed in any subsets and order give the same
edge polylines bit for bit as one call, and their union is closed.

---

## C8 — the query cycle

*Goal: a consumer can ask a body questions without editing it: how far two
shapes are apart, where a ray first hits, whether two bodies interfere, and
what a plane cuts out of a body. Chosen by ADR-0020's amendment: the
plugin-based CAD's recorded ask A6 (measure, precise snapping, clash
checks, section views) ranks over the histogram, and the real-part
histogram at C7's close does not outrank it: healing 14 of 38 parts at
`read`, the NURBS cycle 3 at `box_cut`, `fillet` 2 of 27 fetched. No DIY
part corpus exists yet to rank by; it is an `/idea` that follows this
cycle's opening, and its histogram picks the cycle after this one.*

**Status: done 2026-10-11, tag `c8`, released as `v0.7.0`.** Retired the
absence of every question a consumer asks of a body without editing it:
`ops::query::ray_fire` over the face-box hierarchy
`arris_check::tree::FaceTree` (ADR-0053), `ops::query::distance` by
certified critical points (`arris_geom::extrema`, ADR-0054),
`ops::query::interference` and `interference_many` (ADR-0055) and
`ops::section`, a solid cut by a plane as a sheet (ADR-0056, with
`Builder::assemble_sheet`); all bound in Python, with 25 fixtures in
`query/` matched to Open CASCADE (`IntCurvesFace_ShapeIntersector`,
`BRepExtrema_DistShapeShape`, `BRepAlgoAPI_Section` and `Common`) and
properties over random poses. ADR-0053 to 0056.

**In:**

- Minimum distance between two entities (point, edge, face, body) with the
  closest points and the entities they lie on.
- Ray fire: the first or every hit of a ray on a body, with the face, the
  parameters and the surface normal.
- Interference of two bodies: the verdict, and the intersection volume where
  the operands are solids.
- Planar section: the wires and faces a plane cuts out of a body, with
  provenance naming the face each came from.
- A hierarchy over face boxes, since nothing in the kernel holds one, shared
  by all four.

**Out:** NURBS–NURBS distance beyond what the existing projection takes
(the NURBS cycle's); sectioning by a surface other than a plane; drawings,
dimensions and views (the section returns wires and faces, not a drawing);
selection UI; healing; the DIY part corpus.

**Accept:** each query a corpus of fixtures with Open CASCADE's answer
(`BRepExtrema`, `IntCurvesFace`, `BRepAlgoAPI_Section`) within the fixture's
tolerance, checker green on every returned shape; properties over random
poses: distance symmetric and zero exactly when the operands touch, a ray's
hit on both its face and the ray, interference agreeing with the boolean's
common, a section's wires lying on the plane and the body's surface.

---

## C9 — the healing cycle

*Goal: what a real part's STEP file holds but Arris refuses to read, it
reads: surface models become sheet bodies, small gaps are closed by an
operation that says what it changed, and a face the file orients the other
way is turned back. Chosen by ADR-0020's amendment over the histogram's
tie with the NURBS cycle, on the numbers at C8's close (no DIY part corpus
exists to rank by): the real-part histogram has healing first, 14 of 38
parts refused at `read` (surface models in 11 parts, 29 refusals; a gap
past the cap in 7), against the NURBS cycle's 3 at `box_cut` and `fillet`
2 of 27 fetched; the first consumer's one open blocking ask is A12 (the
STEP writer's length unit), which opens the cycle. The plugin CAD's A7
sheet bodies and the sweep and loft it also wants are ranked by this
choice: sheets now, sweep and loft with the NURBS cycle.*

**Status: done 2026-10-12, tag `c9`.** Retired
the real parts a file holds and Arris refused to read: surface models read
and written as sheet bodies with `ops::planar_face` and
`measure::surface_properties` (ADR-0057), the STEP writer's length unit
(A12), and the reader's two repairs, a gap up to `HEAL_GAP_FRACTION` of the
part closed by a grown tolerance and a face walked against all its
neighbours turned back, each recorded on `ReadBody::healing` and refused
under `Heal::Off` (ADR-0058 to ADR-0060). The histogram re-run over the 38
parts: healing blocks 0 at `read`, from 14; 66 of 70 solids read, 7 of them
healed. Free-edge sewing (faces that share no edge in the file) was a
non-goal and is a backlog line. ADR-0057 to 0060.

**In:**

- A12: the STEP writer declares the caller's length unit and converts no
  coordinate; millimetres stays the default; `write_with` beside `write`,
  and the Python binding's `step.write` the same.
- Sheet bodies: `ops::planar_face` (a `Profile` as a one-face sheet body),
  surface models in STEP read as sheet bodies, and the operations a sheet
  can be an operand of without a new geometric case (transform, mirror,
  measure of area, tessellation, the checker), each named in the plan.
- Healing as an operation: sewing the gaps `Refusal::Gap` refuses today
  and orienting faces the file reverses, each returning provenance and
  never silent (`ARCHITECTURE.md`: the checker never repairs).
- The refusal histogram re-run over the real-part corpus; the cycle's
  numbers are the `read` column's fall.

**Out:** wire bodies and sheet operands of the boolean, the blends, shell
and offset (a sheet's boolean is its own case); faceted solids; the NURBS
cycle's intersections and sweep and loft; shape fixing beyond gaps and
orientation (tolerance growth, face removal); IGES; the DIY part corpus.

**Accept:** each healed part read to a checker-green body whose mass
properties (sheets: area) match Open CASCADE's `ShapeFix` and
`BRepBuilderAPI_Sewing` within the fixture's tolerance, a typed refusal
where it cannot, no panic; the `read` column of the fetched tier's
histogram lower than C8's 14 of 38, the number printed; a healed body's
provenance names every face sewn or turned; the writer's unit round-trips
bit-exact through `ReadOptions`.

---

## C10 — the NURBS cycle

*Goal: a free-form face is an operand. A profile swept along a path or
lofted between sections makes a body, and a NURBS face meets the analytic
kinds and other NURBS faces in a boolean and a blend. Chosen at C9's close
by ADR-0020's amendment, not by the histogram: no consumer has reported a
regression, and the plugin CAD's largest open recorded ask is A7's sweep
and loft, which ADR-0047 gave to this cycle. Its other open asks (A5's
`region2`, A7's draft and thicken) are a few analytic steps each, not a
cycle, and run beside this one. The histogram alone would not pick it: at
C9's close the 38 parts are blocked 6 by NURBS (`box_cut` 3, `fillet` 3,
one also at `drill_x`) and 7 by the blend network's residue. But part of
that residue waits on this cycle too: a cusp's cap, a corner where both
edges of a cusp are blended, and the crease of two crossing cylinders each
need a fitted NURBS face (docs/BACKLOG.md). The DIY part corpus, still
unbuilt after three cycles that each said it would rank the next, is
built in this one.*

**Status: done 2026-10-22, tag `c10`.** Retired the free-form face as an
operand: a NURBS surface traced against every analytic kind (ADR-0061), a
blend with no closed form walked as a NURBS stripe, on free-form faces,
on analytic pairs no closed form holds and between two free-form faces
(ADR-0062), sweep along a path (ADR-0063) and loft between sections
(ADR-0065), each an operand of the boolean and the blend, and the section
of two NURBS surfaces marched between certified seeds, with the booleans,
S5, B1 and the walked stripe over it (ADR-0068). Beside it, one `libm` on
every target, so wasm32 bodies match native (ADR-0064), and the
developer-first audience with the script corpus (ADR-0067). The fetched
tier's histogram: NURBS blocks 0 of 38 parts at every column, from 6 at
C9's close (3 at `box_cut` and 1 at `drill_x` by 2026-10-13, the last
`fillet` 2026-10-15); the blend network 12 at `fillet` (7 fetched, 5
committed). The script corpus: 18 parts, 71 stages, 67 built, 4 refused
(the blend network 3 at `fillet`, `SurfaceCollapses` 1 at `shell`). Two
NURBS faces flush over an area stay `Unsupported`; draft and thicken,
the side slot, did not start and are backlog lines. ADR-0061 to ADR-0065,
ADR-0067, ADR-0068.

**In:**

- A NURBS surface against each analytic kind: the section, and the
  boolean, `split`, `section` and blend over it.
- Sweep along a path and loft between sections, each with provenance and
  each an operand of every boolean and blend the first item allows; the
  oblique extrude of an arc as the exact `EllipticCylinder`.
- NURBS against NURBS: a marcher with explicit seam handling,
  `intersect_curves` for two NURBS curves, and the boolean and blends the
  real parts ask of them.
- The script corpus (renamed from the DIY part corpus; ADR-0067): hobby
  and CAE parts as Python scripts on the raw binding under
  `crates/arris-py/corpus/`, each stage checked against Open CASCADE.
- Beside the cycle, in the second plan slot: draft and thicken (the
  plugin CAD's A7 asks that need no NURBS). *Not started; moved to
  docs/BACKLOG.md at the cycle's close.*

**Out:** the attribute cycle; IGES and same-domain face merging; the
blend residue that needs no NURBS face (tangent chains of analytic faces,
`BlendTooLarge`'s horn and spindle tori, the parallel-cylinder row) and
variable-radius blends; sheet operands of the boolean; free-edge sewing;
faceted solids; text as glyphs (the consumer supplies the outline).

**Accept:** each NURBS-blocked stage of the 6 parts gives either a
checker-green body whose mass properties match Open CASCADE within the
fixture's tolerance or a typed refusal naming the pair, never a panic.
Sweep and loft fixtures match `BRepOffsetAPI_MakePipe` and
`BRepOffsetAPI_ThruSections`. Properties hold over random free-form
operands (volume additivity, cut-then-fuse). The histogram's NURBS rows
are re-run and printed, below C9's 6 of 38, along with the blend
residue's row. The script corpus is committed, with its histogram
printed.

---

## C11 — the blend residue

*Goal: a fillet or chamfer that a real part or a script asks for, and
Open CASCADE builds, builds, or is refused by a name that says why the
geometry has no blend. Chosen at C10's close by ADR-0020's rule: no
consumer had reported a regression, and the blend network was the one row
of both histograms that was not 0: 12 of the 38 real parts at `fillet`, 4
once the battery's sample left out the edges the blend reads as tangent
and Open CASCADE drops (ADR-0070), and 3 of the script corpus's 4
refusals. With NURBS faces an operand since C10, the caps and corner
patches Open CASCADE fits for these cases were no longer out of reach.*

**Status: done 2026-11-04, tag `c11`.** Retired the blend residue: the
battery's sample re-derived (ADR-0070); a blend that runs over an edge not
the corner's rolls on it (ADR-0071); a junction whose tangent edge leans
meets on that edge's offset, held by a second oracle's record where Open
CASCADE cannot (ADR-0072, ADR-0073); chains through ends and vertices
tangent only within a tolerance (ADR-0074 to ADR-0077); a walked skin's
saddle cell decided at `Full` (ADR-0061 amended); the convex overhang tip
cut by the next wall (ADR-0079); the horn and spindle torus as a face on
its regular band (ADR-0080); the parallel-cylinder ruling edge in closed
form; the flush fan of the hinge leaf's knuckle (ADR-0082), a walked
junction on a seam (ADR-0083) and a cusp of two blended edges as the
stripes' mutual trim (ADR-0084). Beside it, a code commit's tests run
after it on its own tree (ADR-0078) and a plan's full gate on its tip's
(ADR-0081). The blend network row: **0 of 38** real parts (0 of 11
committed, 0 of 27 fetched), from 4; the nightly of 2026-11-03 counts 142
battery stages, 135 agreeing with Open CASCADE, 7 refused by both, 0 by
Arris alone. The run-over census over CTC-01, CTC-03, FTC-08 and STC-06
(`tests/horn_census.rs`) counts 54 `BlendTooLarge` edges where there were
277 (the "contact leaves a face" rows 41, from 98), 953 edges building
alone; Open CASCADE builds 43 of the 54, finds 3 invalid and refuses 8. The
VertexBlend census holds 0 fetched edges and 3 committed (the FTC-06 cusp,
NURBS). The script corpus: 71 stages, 70 built, its `fillet` refusals 0
from 3, `SurfaceCollapses` at the vase's shell the one left. No real part
asks the two-edge cusp: its 16 fetched pairs are overhang tips, still
`TangentChain`. STC-07 AP242's fillet waits on S5's undecided cylinder
pairs (`regression/nist-stc-07-ap242-fillet-checker-undecided`); draft and
thicken, the side slot, did not start. Closed with five nightly findings
open by the human's decision, two of them panics (docs/BACKLOG.md
§Findings). ADR-0070 to ADR-0084.

**In:** tangent chains whose faces are tangent only within a tolerance; a
blend that runs over an edge not the corner's; the horn torus on an arc;
overhang tips; a junction whose tangent edge leans; the saddle cell of a
walked blend beside a B-spline wall; corners the closed forms do not cover
(the flush fan, a walked junction on a seam, a cusp of two blended edges);
the parallel-cylinder row of the blend table (ADR-0036 §5). Beside the
cycle: draft and thicken, *not started; C12's theme until its re-scope, now the named cycle "the plugin CAD's remaining asks"*.

**Out:** variable-radius blends and the chamfer's other modes (two
distances, a distance and an angle); the attribute cycle; IGES and
same-domain face merging; sheet operands of the boolean; free-edge
sewing; two NURBS faces flush over an area; faceted solids.

**Accept:** the histogram's blend network row re-run and printed, below
4 of 38, every stage left a typed refusal naming the edge; each stage
newly built gives a checker-green body whose mass properties match Open
CASCADE's within the fixture's tolerance, with a fixture per refusal it
retires; the script corpus re-run, its `fillet` refusals below 3; the
blend properties extended over the new cases; no panic.

---

## C12 — the training harness's refusals

*Goal: a program the training harness runs, and Open CASCADE builds, builds
in Arris checker-green or is refused by a modelled name; never an
`OpInternalError` and never an `Ok` body the checker refuses. The harness
scores a body exactly where `interference` refuses it. Opened 2026-11-04
as the plugin CAD's remaining asks, and re-scoped 2026-11-16 by ADR-0020's
amendment of that date. Since 0.10.0, the training harness (a consumer
that runs generated code-CAD programs through the binding and scores their
bodies) has filed eleven refusals over its benchmark corpus. Each is a
fixture with a closed form, and together they reach about 1,100 programs.
The plugin CAD has reported nothing. Its draft, thicken and `region2` are
the named cycle next in line.*

**Status: done 2026-11-22, tag `c12`.** Retired the training harness's
refusals: exact batched point classification in the binding
(`classify_points`, 10,648 points on a 269-face part within 0.6 s); a flat
internal edge placed once, and an operand sharing entities with an earlier
one decomposed as its copy (ADR-0087); a touch between a section and a rim
or two edges a vertex of both, a crescent one loop through it twice, and
five tangent operands `Full`-green to their closed forms; solids that touch
along a curve, at a point or through shared topology fused as touching
lumps, each keeping its own contact edges and vertices (ADR-0088 to
ADR-0090); horn and spindle revolutions closing at a torus pole, meshed and
round-tripped through STEP (ADR-0092); tight bounds of any entity in Rust
and Python, three calls on the loaded 269-face FTC-07 solid about 51 ms
each in release (ADR-0093). Beside it: per-face surface properties
(0.11.0), the first PyPI release (0.11.1), a local verification over what
its commit can change (ADR-0085), the nightly's count as a budget with red
meaning a new signature (ADR-0086), outside pull requests through the
verified rebase (ADR-0091), and a crates.io publish that resumes after an
index timeout. The histogram's kernel rows block 0 of 38 real parts and the
script corpus builds 70 of 71 stages (2026-11-20). Left open, in
`docs/BACKLOG.md`: the chain property's flush-top refusals and `fuse_many`
of a cylinder tangent inside a slab's side, the seam cusp, the touch merged
into a vertex, and the nightly findings. ADR-0085 to ADR-0093.

**In:** exact point classification in the binding; a flat internal edge
read as a tangent contact; tangency faults (an operand tangent inside
another, a tool tangent to a bore, two chamfers that use up a face);
revolves of circular profiles that reach the axis; operands that touch only
along a curve or at a point; tight bounds. Beside the cycle: per-face
surface properties, the crates.io publish retry.

**Out:** draft, thicken and `region2` (the named cycle "the plugin CAD's
remaining asks"); `interference` of a cone face against a cone face (a
backlog line, since exact classification covers the harness there);
free-edge sewing; faceted solids and the reader's other refused subsets;
variable-radius blends and the chamfer's other modes; IGES and same-domain
face merging; sheet operands of the boolean.

**Accept:** every harness program of the in list is a fixture under
`tests/fixtures/` with Open CASCADE's values (or its closed form under
ADR-0015 where the oracle is off). Each one builds checker-green within its
tolerance, or is the typed refusal its idea's decision names. None of them
is an `OpInternalError` or an `Ok` body the checker refuses.
`classify_points` agrees with the oracle's probe classes on every fixture
that has probes. The histogram and the script corpus are re-run and
printed, with no row above C11's close, and no panic.

---

## C13 — the harness's sketch contacts

*Goal: a sketch program the training harness runs, and Open CASCADE builds,
builds in Arris checker-green, or is refused by name for a genuine contact
outside Arris's manifold solid contract. An `Ok` body passes the checker.
Chosen at C12's close by ADR-0020's amendment of 2026-11-16, under which measured
refusals of programs a consumer runs today rank before API a consumer has
not called yet. On 2026-11-21 the harness lifted all 968 programs of its
CAD-Recode validation set to sketches. Against 0.11.1, 75 were refused by
type and one returned a body the full checker refuses. Open CASCADE
builds all 76 in the [pinned baseline report][cad-recode-sketch-baseline].
The plugin CAD has reported nothing since its asks. The histogram's kernel
rows block 0 of 38 real parts, and the script corpus builds 70 of 71
stages. Touching lumps (ADR-0088 to ADR-0090) landed after 0.11.1, so the
reductions are re-run on `main` before a row counts as open.*

**Status: open.** The continuous flow pilot (ADR-0094) is active and
selects bounded plans as slots open. The profile-vertex fuse is complete
(ADR-0095). The bottom-edge cut has a named refusal and valid offset
controls. Seven rows from its slice remain open. The retainer plate arc
union is complete (ADR-0096). All 24 BenchCAD programs in its slice
complete and agree with the oracle. The notched circular segment builds
and all seven profile-refusal programs pass Full. In the eleven-row
left-edge slice, seven programs agree with the oracle and four name
same-lump tangent contacts (ADR-0100 and ADR-0101). In the fifteen-row
edge and vertex contact slice, seven builds agree with the oracle and
eight name same-lump contacts (ADR-0102 and ADR-0103). All six
dangling-section union programs pass Full and analytic STEP (ADR-0104).
Shared acceptance is pending.

**First selection (2026-11-26).** Built the release wheel from `main`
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
that original stem `239` agrees with the committed oracle. Stem `236`
still returns `OpInternalError` for a dangling section edge of f12.

| Reduction (`cq-sketch-*`) | Wheel outcome against the committed desired result |
|---|---|
| `post-tangent-to-cap` | Matches. Volume 12937.212343763857, area 3700.1415625092377, centroid (-7.479237709, 4.792377087, -11.586459181), one shell, eight faces, genus zero. Bounds agree with [(-23, -3, -25), (8, 13, 19)] to within 2.1e-7. |
| `corner-contact` | Matches. Volume 4, area 20, centroid (0.5, 0.5, 1), two shells, twelve planar faces, genus zero. Bounds agree with [(-0.5, -0.5, 0), (1.5, 1.5, 2)] to within 2.1e-7. |
| `fuse-at-profile-vertex` | `OpInternalError`: the face arrangement is not a subdivision, a section edge of f9 ends at a node nothing else reaches. Oracle volume 923.25. |
| `tangent-cut-from-bottom` | `OpDegenerateError`: two faces of one lump of the result meet at a tangent contact (+f2, +f8). The oracle builds with volume 337.1681469282041. |
| `tangent-cut-from-left` | `OpDegenerateError`: two faces of one lump of the result meet at a tangent contact (+f5, +f8). The oracle builds with volume 337.168146928204. The earlier one-coedge internal error did not recur. |
| `assemble-notched-arc` | `OpProfileError`: loop 0 crosses itself, segments 0 and 3. The oracle builds with volume 339.3646827287006. |

**First geometry selection (2026-11-26).**
The profile-vertex fuse took the first slot. The 0.12.0 CAD-Recode
rescore in arris-gym `096137d` built 912 of 968 programs with 56 typed
refusals and zero checker failures. Six of those refusals are dangling
section edges, including stem `236`, which also refused on the
candidate above. The prism reduction pinpointed
an extra interior image of the prism's edge on the box wall. The fuse
passes the full checker and matches Open CASCADE. The six stem replays
below and the three tangent-boss replays in [Findings](BACKLOG.md#findings)
identify which share the cause.

The tangent post passes its reduction and the cuts now refuse by type.
The real-parts nightlies leave the kernel histogram at zero blocked parts
and C12's script corpus baseline is 70 of 71 stages. The plugin CAD's
remaining asks are outside C13. BenchCAD's retainer caps also have a
measured full-checker failure (`096137d`, `failure-replay.md`, 24 rows).
That report can be considered separately with the second slot free.
The latest completed Nightly at selection was the already reviewed
11-25 run `45602865976`. The 11-23 differential evidence gap still keeps
the contiguous cursor at `45009073945`. The 968-program rerun belongs
to shared acceptance below.

**Profile-vertex replay (2026-11-26).** The release wheel of Arris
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
[ADR-0095](adr/0095-planar-edge-images-read-the-two-trims.md) is the only
kernel behavior change between the two wheels. It repairs `236` and
`370`. In `370`, both planar trims recede to the same side of the
first solid's `y = -45` wall. The other four programs still refuse on
the same faces. Their incidence traces remain open in
[Findings](BACKLOG.md#cad-recode-unions-with-dangling-section-edges).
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

**Bottom-edge cut selection (2026-11-26).**
The bottom-edge cut took one slot. The `7e939363` wheel above replayed
the 36 programs from the original interior-touch message group. Fifteen
agree with the oracle, twenty refuse with a tangent contact in one lump, and stem `317`
has a typed non-manifold refusal. There were zero checker failures,
internal errors or crashes. The candidate and oracle slice digests are
`8c17d21710c4eaa19be4795e86cefec7c52be487f4a7eb3c47c7ecec83bfea86`
and `ee9bfdeb783c92e51ac62f2254a3313c228a78b54e89f7d8ffb8dc74cc368123`.
The full `119` and its right-hand extrusion alone both refuse. The
reduction refused in all five sandbox runs. The pinned oracle builds
the reduction with one shell and one tangent ruling used by four faces,
which violates S2 for an Arris solid. The corpus pins the named refusal
and checks valid cuts on both sides of the contact. The replay below
traces all 21 refusing programs to their first refusal.

The latest completed real-parts artifacts show zero parts blocked by a
kernel row, and the script corpus baseline is 70 of 71 stages. The
plugin CAD's asks remain outside C13. BenchCAD's 24 retainer cap
checker failures remain a separate candidate with a free slot.
The 11-26 [Nightly](https://github.com/arris-labs/arris/actions/runs/45805317439)
was still running. The 11-25 run is the latest completed one and the
11-23 differential evidence gap retains the cursor at `45009073945`.

### Bottom-edge cut replay

The Arris release wheel at `fccfca953ea72184beb211f30dbd1313e1db7d90`
imports as `0.13.0.dev0`. Its SHA-256 is
`3ef6393d8620c85726c98681e72d9bd4e3b5717fdf4a628d1ded63f3d6f90af1`.
The pinned arris-gym checkout is
`90051d8c7f3f08ebb36f6a6a1c92ac60a042d84e`, with CAD-Recode validation
`17d554bbc50a23de6cf6a742a3e0ed867f000153` and the CadQuery 2.3.0 /
Open CASCADE 7.9.3.0 oracle. The fresh replay selects the original 36
interior-touch message rows from the baseline table.

The raw Arris statuses are `ok: 15` and `arris_refusal: 21`, with zero
syntax, runtime, unsupported API, checker, timeout or crash statuses.
Every refusal is an `OpDegenerateError`. All 36 pinned oracle statuses
are `ok`. The same fifteen programs pass the checker and agree with the
oracle within the fidelity tolerances. The table and oracle slice
digests reproduce the selection run:

- Table: `8c17d21710c4eaa19be4795e86cefec7c52be487f4a7eb3c47c7ecec83bfea86`.
- Oracle slice: `ee9bfdeb783c92e51ac62f2254a3313c228a78b54e89f7d8ffb8dc74cc368123`.

The release wheel at `301a6247c48e62e74998057acb037fb7f697d8e9`
reproduces both digests. Its SHA-256 is
`a10df385f8759fd8af461262fa331a3c6f9ef686f1bdafd2a611552d1d4684cf`.
Five runs each of the reduction and cut prefix name the plate side and
cylinder wall in the `OpDegenerateError`.

[The prefix audit](../tests/fixtures/boolean/tangent-sketch-cut-from-bottom/README.md#cad-recode-prefix-audit)
locates the first refusal in all 21 refusing rows. The cut in `119`
refuses before the added rectangle and outer union. Fourteen prefixes,
including `119`, show a four-use tangent ruling within one shell. Twelve are
plane–cylinder contacts and two are cylinder–cylinder contacts. The
[seven remaining rows](BACKLOG.md#cad-recode-sketch-contacts-after-the-bottom-edge-cut-audit)
stay open with their measured incidence, including `317`'s separate
vertex-named refusal at the second union.

### Retainer plate arc union replay

The reviewed Arris release wheel at `4d9316d7e82418f40dbb246ab47db101348df001`
imports as `0.13.0.dev0`. Its SHA-256 is
`0dfb5031155401919e62a86a78759d741536dd8a3eeb085eb738092cceae8a6e`.
The replay uses arris-gym `096137d7005cbac41528f38c62efcf36a0dcc3e7`,
BenchCAD `5919f578ab09ec283603a082fab07c7639ab56eb`, and CadQuery 2.3.0
with Open CASCADE 7.9.3.0. Five fresh sandbox runs of the reduction
passed Full and matched its pinned oracle.

All 24 first unions passed Full and agreed with fresh oracles, including
the seven that previously reported four intersecting loops. In each
original program the first union starts on line 4 at byte column 4 and
ends on line 20 at exclusive byte column 5. Retain the original text
through that call and append a newline, the closing parenthesis of the
`result` assignment, and a final newline. Compare those prefixes with
`Sandbox.run` in the CQ dialect and `oracle_run.run_many`.

All full programs returned `ok` on both sides and agreed within the
fidelity tolerances. The entries below give the six-digit part of
`bearing_retainer_cap_<id>_s20260505` for every full-program result.

| Full-program result | BenchCAD ids |
|---|---|
| `ok` / oracle `ok`, `agree` (24) | `000183`, `001271`, `002590`, `002809`, `003030`, `003250`, `004154`, `004169`, `004656`, `005195`, `006460`, `006593`, `006881`, `007380`, `007918`, `009827`, `012997`, `013103`, `013380`, `013795`, `015340`, `015370`, `017480`, `017991` |

| Slice | Fidelity table digest | Oracle rows digest |
|---|---|---|
| First unions | `adb8a0a720254fecb854c98568cf39c3058d09eef983c8f1a8c014956c2616d2` | `3477a30236b6ae904658fc40154914d940d6ac29b9451124f6c72c61e9580819` |
| Full programs | `1c3600be3b9d5a0f2c0d7c30a1978f5267fe97b942e373c0f692357f3299d166` | `5f6ac0781d174c31d039c680a1a020e565911a05e474e72331ac39f7ce00f9ff` |

### Notched arc selection (2026-11-27)

The notched arc took one slot. Its [candidate replay](#notched-arc-replay)
records the result. The training harness's 0.12.0 rescore still reports
the seven `OpProfileError` rows from 0.11.1. The retainer plate wheel
above, replayed against the pinned CAD-Recode corpus and oracle from
arris-gym `90051d8c7f3f08ebb36f6a6a1c92ac60a042d84e`, reproduces all seven
(`226`, `252`, `353`, `380`, `570`, `656`, `751`). The same wheel refuses
the stem `226` reduction in five fresh sandbox runs at loop 0, segments
0 and 3. Its notch edge crosses one of the arc's four sampled chords
and stays at least 0.238 units inside the disc. The plan checks the
actual segments, preserves refusals for genuine contacts and replays
the failing prefixes as well as the full programs.

The baseline table digest is
`490b190e2ef572ff8756196d73d1bae017b1484832a33a70b5360581467bf782`
and the oracle slice digest is
`78272ac25ae535744afbd4dfb46d9fc728597f452f14e85498803cc9cdd1885b`.
All seven oracle statuses are `ok`. Under ADR-0020 and ADR-0094 this
reproduced refusal in a consumer's current programs takes the slot.
The plugin CAD has no new report, the kernel histogram still blocks
0 of 38 real parts and the script baseline is 70 of 71 stages. The
11-26 Nightly remains the latest completed run and the 11-23
differential gap still holds the reviewed marker at `45009073945`.
The second plan slot is free.

### Notched arc replay

The reviewed Arris release wheel at `af306aec7d43acdc9b7dc276b6598f4149152996`
(SHA-256 `d8f478bd159d635d696f6472fd9716a641eee730dbaf862bf9fa5af279bfec90`)
replayed arris-gym `90051d8c7f3f08ebb36f6a6a1c92ac60a042d84e`.
The [stem 226 reduction][notched-arc-reduction] passed five of five
Full-checked sandbox runs at its stored tolerance. The seven folded
prefixes and three isolated sketches in the [prefix audit][notched-arc-prefixes]
all agreed with their fresh Open CASCADE records. The full slice had
seven Arris `ok` and seven oracle `ok` rows, with zero checker failures,
internal errors or crashes.

| Stem | Folded prefix | Isolated sketch | Full program against pinned oracle |
|---|---|---|---|
| `226` | Agrees | Agrees | Agrees |
| `252` | Agrees | Agrees | Agrees |
| `353` | Agrees | | Agrees, including the downstream sketch |
| `380` | Agrees | | Checker-clean, `unclassified` at the second union |
| `570` | Agrees | | Agrees |
| `656` | Agrees | Agrees | Agrees |
| `751` | Agrees | | Agrees |

| Replay | Fidelity table digest | Oracle rows digest |
|---|---|---|
| Prefixes | `2982076535c19fac60802c2ca21b2fce74f522a677671e434aaa2892a81e062f` | `bf8a15b8fdd8a280d18d4f8308282985de359af1e7062769c82d59d07800522c` |
| Full programs | `c4d07bf6cb6984d96024de2576ca4f37729a8ad6823384ae0c62e19a30cd6d5e` | `78272ac25ae535744afbd4dfb46d9fc728597f452f14e85498803cc9cdd1885b` |

The pinned `380` row differs in volume, area and centroid. An adaptive
remeasurement of the same Open CASCADE result agrees with Arris at the
existing tolerances. The frozen row retains its `unclassified` verdict.
The [oracle measurement finding][notched-arc-380] records the discrepancy
and replay.

[notched-arc-reduction]: https://github.com/arris-labs/arris-gym/tree/90051d8c7f3f08ebb36f6a6a1c92ac60a042d84e/tests/fixtures/regression/cq-sketch-assemble-notched-arc
[notched-arc-prefixes]: ../tests/fixtures/sweep/assemble-notched-arc/README.md#cad-recode-prefix-audit
[notched-arc-380]: BACKLOG.md#cad-recode-380-oracle-mass-properties-at-the-second-union

### Left-edge cut selection (2026-11-27)

The 0.12.0 rescore in arris-gym `096137d` still shows four builder
faults in the eleven programs originally grouped by a one-coedge edge.
The reviewed `af306aec` wheel above reproduces the same split against
the pinned corpus at `90051d8c`. The reduction of stem `11` reports
`OpDegenerateError` for the plate side and bore wall (`+f5`, `+f8`) in
five fresh sandbox runs. Open CASCADE builds it with volume
`337.168146928204`, area `377.6991118430775` and nine faces in one solid.

| Current result on the 11-program slice | Stems |
|---|---|
| `OpInternalError`, one coedge | `229`, `272`, `629`, `637` |
| `OpDegenerateError`, reports tangent contact in one lump | `11`, `87`, `205`, `280`, `408`, `645`, `935` |

All eleven pinned oracle rows are `ok`. The fidelity table digest is
`9e77c266b8368309b8c7d6ed48df2c2d8e766f183f1c30c5c0731bfe5731d819`.
The oracle slice digest is
`2ee6caea7741daa22816a41b679a8ba8b623a2476a18d70e97604b3c66a28315`.
The [prefix audit](../tests/fixtures/boolean/tangent-sketch-cut-from-left/README.md#cad-recode-prefix-audit)
traces the four builder faults to periodic face membership. Four cuts
have a tangent ruling within one lump. The other three cut prefixes
have two disjoint interiors that touch along two rulings. These findings
set the scope of the [eleven-row replay](#left-edge-cut-replay), including
the exact left cut and its clearance and opening controls.

Under ADR-0020 and ADR-0094 these four reproducible faults in current
consumer programs take priority over additional typed-refusal slices.
The plugin CAD has no new report, the latest real-parts artifact has
zero parts blocked by kernel rows, and the recorded script corpus
baseline is 70 of 71 stages. The 11-27 Nightly is in progress and
the [11-23 evidence gap](BACKLOG.md#findings) still holds the reviewed
marker at `45009073945`. One plan slot was available at selection.

### Left-edge cut replay

The reviewed release wheel at `48ca1f4c56606250965e37263b443c3a039d43f3`
(SHA-256 `4b72392d0832a8fe49f9f1f87174708b43c31069e3fbc38f9768871035b6a87c`)
replayed all eleven CAD-Recode programs at arris-gym `90051d8c`.
Seven pass sandbox Full and agree with the pinned Open CASCADE oracles.
Their original prefixes pass Full and analytic STEP read-back with zero
unchecked pairs, match the fixture probes, and agree with fresh oracles.
The other four programs name the audited faces of a same-lump tangent
contact. The exact reduction and stem `11` prefix each name the plate
side and bore wall in five fresh sandbox executions.

| Slice outcome | Stems |
|---|---|
| Build after periodic face membership correction (ADR-0100) | `229`, `272`, `629`, `637` |
| Build after separating the touching lumps at the deciding cut (ADR-0101) | `87`, `205`, `645` |
| Named same-lump tangent refusal | `11`, `280`, `408`, `935` |

The slice has zero internal errors, checker failures, timeouts or crashes.
All eleven oracle rows are `ok`. The full-program table digest is
`1209a27d44325336bd69e2b638caaebc0b94568979f804d8dd2f305b9f02e7e9`.
The pinned oracle slice digest is
`2ee6caea7741daa22816a41b679a8ba8b623a2476a18d70e97604b3c66a28315`.
The [fixture audit](../tests/fixtures/boolean/tangent-sketch-cut-from-left/README.md#release-wheel-replay)
records the initial wheel's prefix and full-program decisions. The
reviewed wheel reproduces its prefix agreement and fresh oracle digests.

### Edge and vertex contact selection (2026-11-27)

The 0.11.1 baseline grouped fifteen rows by the edge or vertex contact
diagnostic. The same program hashes in the 0.12.0 rescore gave four
agreements and eleven contact refusals. The sketch lift in arris-gym
ADR-0023 surfaced the original refusals. C13 selected the prefix audit
against the touching-lump contract in ADR-0088 through ADR-0090.
The CAD-Recode validation pin is `17d554bbc50a23de6cf6a742a3e0ed867f000153`
(CC-BY-NC-4.0), with CadQuery 2.3.0 and Open CASCADE 7.9.3.0 as the oracle.

The reviewed `48ca1f4c` wheel from the left-edge replay has the same
kernel and binding sources as `18d3a811`. On arris-gym `90051d8c`, the
corner reduction of two prisms touching along one vertical edge passed
five fresh sandbox runs and matched its pinned oracle. The full-program
slice has fifteen `ok` oracle rows.

| Selection replay result | Stems |
|---|---|
| Builds and agrees | `461`, `487`, `899`, `923`, `925` |
| Builds with measure discrepancies | `337` |
| Builds with one Arris shell and two Open CASCADE solids | `565` |
| `OpInternalError`, dangling section of f0 | `670` |
| `OpUnsupportedError`, plane f6 against line e24 | `167` |
| `OpDegenerateError`, names a vertex | `14`, `384`, `447`, `691` |
| `OpDegenerateError`, names an edge | `918`, `987` |

The fidelity table digest is
`38fb445e369f4bff52bbd976929ce9445da8189f056735ef8dd974569cfcbc8a`.
The oracle slice digest is
`3c0ed9cb5036466b9a62a1a47c9210f832abe06cedf80afe8420361ebd1f3b8d`.
The replay produced zero checker failures, timeouts or crashes. At `337`,
the relative volume and area deltas are `3.76e-7` and `3.28e-7`, and the
centroid delta scaled by the bounds diagonal is `1.12e-7`. At `565`,
all four geometric measures agree. The audited material connectivity will
decide the solid count. Both bodies passed Full with zero unchecked pairs
after native read-back. Stem `167` agreed on 0.12.0. Stem `14` first
refuses at its second union on 0.11.1. The
[prefix audit](../tests/fixtures/boolean/cad-recode-edge-vertex-contact/README.md)
records the deciding operation and incidence for each candidate result.

The reproducible internal fault at `670` and the unresolved solid
partition at `565` give this slice priority under ADR-0020 and ADR-0094.
The plugin CAD has no newer report. The BenchCAD bounds, loft and blend
findings remain candidates for a separate slot. The script corpus baseline
is 70 of 71 stages. The 11-27 Nightly histogram has zero parts blocked by
kernel rows, and its [findings](BACKLOG.md#findings) include recurring
split-side checker failures and a tangent-boss arrangement fault. The
11-23 differential evidence gap holds the cursor at `45009073945`.

### Edge and vertex contact replay

The reviewed candidate wheel at `42821c1878322e6e471c2266fcbef09d4424e2af`
replays the fifteen programs on arris-gym `90051d8c`.

| Candidate outcome | Stems |
|---|---|
| Builds and agrees with Open CASCADE | `167`, `461`, `487`, `565`, `899`, `923`, `925` |
| Names a same-lump contact with `NonManifold` | `14`, `337`, `384`, `447`, `670`, `691`, `918`, `987` |

The slice has zero internal errors, checker failures, timeouts or
crashes. Every successful prefix and full program passes Full and
analytic STEP read-back with healing off. The corner reduction yields
two lumps that own distinct contact edges and vertices. The frozen
oracle builds all fifteen. Fresh prefix oracles confirm that each
refusal names a contact within a lump. The
[fixture audit](../tests/fixtures/boolean/cad-recode-edge-vertex-contact/README.md#reviewed-candidate-replay)
records the wheel, replay digests, and source incidence for each result.
The 968-program C13 checkpoint remains ahead.

[cad-recode-sketch-baseline]: https://github.com/arris-labs/arris-gym/blob/90051d8c7f3f08ebb36f6a6a1c92ac60a042d84e/tests/fixtures/c2/cadrecode/arris-report.md

**In**, by reduction, with row counts from the baseline wheel:

- A circular post tangent to a box's cap fused `Ok` with the cap's loops
  intersecting (L5 at `full` and a refusal at read-back). It now passes
  the reduction with volume `31·16·25 + 19·9π` (1).
- A circular cut tangent to a profile's edge: faces touching along a
  curve interior to both result faces (36, cut from the bottom) and a
  one-coedge edge in the builder (11, cut from the left). Under ADR-0004
  and ADR-0088, the exact cut from the bottom retains the typed refusal
  for a contact within one lump. The left-edge replay covers all eleven
  of its rows with seven builds and four named same-lump refusals.
- Result shells that touch along an edge or at a vertex (15): seven
  builds agree with Open CASCADE. Eight name contacts within one lump
  (ADR-0088 through ADR-0090, ADR-0102 and ADR-0103).
- A slanted prism fuses with a taller box at a profile vertex (ADR-0095).
  All six baseline dangling-section programs build and round-trip through
  analytic STEP, including the tangent rim union (ADR-0104).
- The notched circular segment passes Full and analytic STEP. All seven
  baseline profile refusals build after line and circular arc confirmation
  (ADR-0097 through ADR-0099).
- The curved plate and cylinder in the bearing retainer cap now fuse
  and round-trip through analytic STEP. The 24 first unions and full
  programs agree with Open CASCADE (ADR-0096).

### Dangling-section union selection (2026-11-28)

The profile-vertex replay left four
internal faults on `7e939363`. The reviewed `42821c18` wheel from the
edge and vertex contact replay has the same kernel sources as
`750f1d4b`. On arris-gym `90051d8c`, the six programs return
the same table against frozen and fresh Open CASCADE rows.

| Stems | Result at selection |
|---|---|
| `236`, `287`, `370`, `476` | Build and agree with the oracle. |
| `453` | Builds. The pinned comparator gives `unclassified`; adaptive integration of the same oracle shape agrees with Arris. |
| `614` | The second union (line 4, columns 2–694, exclusive end) returns `OpInternalError`, a cycle of f20's arrangement does not turn once. Both operands pass Full. |

All five built bodies pass Full before and after analytic STEP read-back
with healing off and zero unchecked pairs. For `453`, the default
Open CASCADE volume is `303960.3505787896` and its area is
`38556.11060675511`. At adaptive epsilon `1e-11`, those are
`303960.34650337097` and `38556.11021601991`, against Arris's
`303960.346503792` and `38556.11021598082`. Adaptive centroid and tight
bounds also agree at the pinned comparator's tolerances. For `614`,
Open CASCADE builds one solid, with one nondegenerate `INTERNAL` edge
on a plane at `y = 3`. It runs at `x = -14` from `z = -17` to
`18.37626738159547`. The existence of that wire leaves the material
incidence to be checked against Arris's f20 arrangement.

The wheel SHA-256 is
`16a4db1a301aa2ec36d94ac92e944ac08a6a32631c7d9126c4d3bec05406aa56`.
The candidate table digest is
`1d80e7f578c87c447902005926a5493508a9a1747df1dccec8ab1233877d8a04`
and the six-row oracle digest is
`726f558cbe351ba77ec14eb57ad91f434bf28bf4de43054f079782f984ad5b33`.

The surviving reproducible internal error in a current consumer program
gave this bounded slice priority under ADR-0020 and ADR-0094. The
selection traced the first incorrect incidence in `614` and retained the
five other builds as controls, with the second slot free. The plugin CAD has no newer report. The
training harness's BenchCAD bounds, loft and blend reports remain
candidates for that slot. Its newer lobed-knob report concerns a
scoring timeout that it reproduced under CPU contention. The recorded
script corpus baseline is 70 of 71 stages. The 11-27 Nightly remains the
latest completed run and has zero parts blocked by a kernel row. Its
tangent-boss arrangement findings supply controls if the traces agree.
The [11-23 differential evidence gap](BACKLOG.md#findings) keeps the
contiguous marker at `45009073945`.

### Dangling-section union replay

The second union in `614` builds one genus-zero lump. At its tangent
cylindrical rim, the analytic supports give the local order of the
fitted section rays (ADR-0104). The oracle's internal wire lies in the
cap interior, with connected material underneath.

All six deciding prefixes and full programs build. Each passes Full
before and after analytic STEP read-back with healing off and zero
unchecked pairs. An unchanged cylindrical face retains its tangent rim
through a follow-on cut, common and plane split. The frozen and fresh
reviewed replay outputs agree. The default comparator marks `453` and `614` unclassified. Adaptive integration on
the same oracle shapes agrees with Arris at both tested epsilons. The
[fixture audit](../tests/fixtures/boolean/cad-recode-dangling-section-unions/README.md#reviewed-candidate-replay)
records the partitions, probes, measures and replay digests.

**Out:** draft, thicken and `region2` (the plugin CAD's remaining asks);
the backlog's flush-top `fuse_many` refusals unless a reduction lands on
them; `interference` of a cone face against a cone face; free-edge sewing;
faceted solids and the reader's other refused subsets; variable-radius
blends and the chamfer's other modes; IGES and same-domain face merging;
sheet operands of the boolean.

**Accept:** every reduction is a fixture under `tests/fixtures/` with Open
CASCADE's values, or its closed form under ADR-0015 where the oracle is
off. Each one builds checker-green at `full` within its tolerance, or
returns the named typed refusal for a genuine contact outside the
manifold solid contract. Every `Ok` body passes the full checker, and the
replay records zero internal errors. The [pinned candidate-wheel run](../.agents/skills/close-cycle/SKILL.md#cad-recode-on-the-c13-candidate)
checks the cycle's wheel on all 968 programs. It requires fewer than 76
non-`ok` Arris statuses and zero `checker_fail` rows. The histogram
and the script corpus are re-run and printed, with no row above C12's
close, and no panic.

**Checkpoint:** `/close-cycle C13` records the shared acceptance results
above and reviews design and glossary drift. It records nightly coverage,
time from verified fix to publication where a release occurred, and work
repeatedly deferred. The maintainer decides whether to continue the
pilot. Opening the next cycle takes a separate decision.

---

## Beside the cycles

These lines of work stand beside whichever cycle is open (ADR-0020).
The process and tooling changes follow the release rules in
`.agents/rules/git.md` §Tags.

**The refactor sequence** (the `refactor-after-c10` review, option B).
`small-seams` landed 2026-10-23: the union-find, golden-section minimiser,
`next_down`, interval samples, isoline pcurves, io's number formatter and
`read_json` each exist once; `Violation` and `Unchecked` are exhaustive;
the docs lint catches a bare plan citation. Behaviour did not move: every
fixture and blessed dump is byte-identical. `builder-split` landed
2026-10-24: `builder.rs` is a `builder/` module of one concern per file, edge
uses are checked once for `finish` and `assemble`, `BuildError` is nested
by kind and `GeomError::Degenerate` carries a typed `DegenerateReason`
(both breaking in Rust, unchanged text in Python). `sweep-skeleton` landed
2026-10-25: the four sweeps run through one `sweep::skeleton`.
`one-bernstein` landed 2026-10-25: `arris-geom` has one tensor Bernstein
module, `bernstein_n` (one `PolyN<N>`, one `common_zeros`), the 2-D
isolations bit-identical and `torus_walk/` a module split by phase.
`long-functions` landed 2026-10-26: the STEP reader's `build`, the corpus's
`build_step` (now `corpus/`), `prop::recipe::write`, `tessellate_under` and
`boolean_each_witnessed` are phases or per-family functions, none past 150
lines, and a test ties the recipe's op tags to the oracle's `recipe.py`.
`file-concerns` landed 2026-10-26: `arris-py`'s `Model` is a `model/`
module (ops, features, query, topology, io; `multiple-pymethods`),
`check/`, `cdt/` and `pcurve/` are modules by concern, the checker's `Fast`
tests are one binary filed by entity row, the corpus tables write through
one `report::Table`, and `nurbs_census` is deleted; fixtures, dumps and
the Python API are byte-identical. The sequence is closed.
C11's first plan, `battery-honesty`, is retired (2026-10-26).

**The lean gate** (ADR-0032). The pre-commit hook is a path-scoped `fast`
slice, about 110 s at worst against 312 s, and since ADR-0078 its test half
runs after the commit on its own tree (`tools/verify.sh`), so a code commit
returns after the static half and a push waits for a verified tip; the full suite runs once per plan
at retirement, in CI, nightly, at cycle close and at release.

**The reuse gate** (ADR-0069). A push whose diff from the nearest green
commit of `main` is version-only (strings, changelog, prose no test reads)
skips CI's hours-long jobs, which `tools/ci-reuse.sh` decides and fails
closed on. The full run has four `parallel` shards and eight `test` shards.

**Outside contributions** (ADR-0091). Contributors check their fork's
topic branch with `tools/pr-check.sh` before opening a pull request.
Pull requests run the cheap jobs and the reached tests by default.
The maintainer adds `full-ci` to run the full suite before landing code
through a locally verified rebase.

**The measuring harness.** It measures what decides the cycle after C4
(ADR-0024). The oracle answers from a cache keyed on every input it
reads (`target/oracle-cache/`, bypassed by `ARRIS_ORACLE_CACHE=off` in CI
and nightly): the corpus binary takes 10.3 s cold and 1.3 s warm, and a
warm run starts no Python. Random recipes over the operations
`prop::recipe` draws from (every op both interpreters carry but `step`,
a solid read from a file; `sweep` and `loft` among them since C10) run through both kernels in the
differential. At 1000 draws of the fixed seed (measured 2026-10-17 with `loft`
drawn, oracle cache off), 722 reach a comparison and agree, 229 both
refuse, 3 are refused by Open CASCADE and 46 by Arris (all
`Degenerate(Empty)`), and none fails or sits under an exclusion. That is
2.5 s of wall clock per recipe cold. The hook runs 32 cases over what a commit reaches (ADR-0032), a plan's retirement 256 and CI 1000, all on the fixed seed;
depth comes from `nightly.yml`, which runs every property on a seed
drawn from the date, each shard for a budget of 3600 s with 5000 cases as
the ceiling (ADR-0086), packed into 12 jobs of about four hours at most,
plus the differential at 1000 recipes on the same seed; a failure listed
as a known finding leaves its job green. The corpus
benchmark times 514 cases on the reference machine: build 8.40 s, mesh
6.90 s and read 25.68 s, measured 2026-10-07 (docs/ARCHITECTURE.md §Formats and tools). Each night compares against the
last, flagging a case past 3×. Three fuzz targets over the intersectors
(`fuzz/`, outside the workspace) are seeded from every geometry pair.
Their first hour, on 24 cores after the three faults a triage run
found were fixed, reached 25, 42 and 28 executions per second with no
crash, slowed by sections against very thin elliptic cylinders. Each night runs 30
minutes per target from the corpus the nights before grew; the first
night found a fourth, two planes a hair from parallel meeting in a line
with a NaN origin. A red night is a finding to triage, not a gate; CI's
fixed seed is the gate (ADR-0024, amendment of 2026-09-25).
A fourth, `step_read`, runs the STEP reader on Arris's and Open
CASCADE's STEP of every solid fixture: over the parser alone its first
minutes found a page directive that swallowed a line break, and its
first hour after the fix, on 24 cores, ran 298 million inputs with no
crash; over the whole reader, fifteen minutes on sixteen cores ran 11.4
million with none. A fifth, `body_read`, runs `body::read` on any bytes,
seeded from the guard's files: every input is a checker-green body or a
typed error, and the model it reads into is unchanged on an error.

**The first-party binding.** Code-first and agent-driven modelling is one
of the consumers `SEED.md` §1 names, and a binding in this repository is
how that consumer exists before an application is written on top of it.
**Landed (2026-10-02):** `crates/arris-py`, a thin 1:1 layer above the
facade (ADR-0034), published to PyPI as `arris` in lockstep from the same
`v*` tag. It binds the operations with cancel, budget and Ctrl-C, profiles,
measures, the checker's report, adjacency walks, tessellation as mesh
bytes, and STEP, body bytes, native, STL and OBJ; every error is a typed
exception and a handle carries its model. What it waits on: the human's
`pypi` environment and pending-publisher registration and the first
upload. The wheel is prebuilt for Linux x86_64 and aarch64, macOS arm64
and x86_64 (11.0 and up) and Windows x86_64; each is installed from its
file and tested on its own platform, and the determinism corpus runs
natively on macOS, Windows and Linux aarch64. Its own backlog lines
(corner blocks, enumerating a model's bodies, a record naming foreign
inputs) are in `docs/BACKLOG.md`.

**The modelling layer** (ADR-0067). Landed 2026-10-22: ships in the wheel
as pure Python (`arris.build`, amending ADR-0034 §1): immutable values with
chained methods, workplanes as frames, selecting by provenance and role
first with geometric filters in deterministic order, no positional
selectors, tags that survive every operation. The showcase bracket and four
script-corpus parts are written on it and held to the same Open CASCADE
checkpoints as their raw versions. Breaks and versions in lockstep with the
kernel and binding. Its other 14 corpus parts and sheet values are in
`docs/BACKLOG.md`.

**The showcase and the matrix** (ADR-0067). A motor-mount bracket modelled
in Python with faces coloured by operation provenance stands at the top of
the README, held to Open CASCADE's reading of its STEP. Beside it, a test-held
capability matrix (`crates/arris/tests/capability.rs`) records what each
operation does or refuses for every face kind.

**Per-face surface properties** (landed 2026-11-14 at a consumer's ask,
ADR-0020's amendment). `measure::face_surface_properties` and Python's
`Model.surface_properties(face)` give one face's area, centroid and inertia
by the body's quadrature; a body's figure is the sum of its faces', and each
face of the surface battery matches Open CASCADE's.

---

## Named cycles, unordered

These candidates are unordered. ADR-0020's ranking uses the refusal
histogram over the real-part corpus and current evidence from consumers.
It prioritises a consumer's blocking regressions while it waits on a
swap, and applies the amendments for missing API and measured refusals.
Each cycle takes its number when its section opens. At the C13
checkpoint, deciding whether to continue the pilot comes before opening
another cycle (ADR-0094).

- **The plugin CAD's remaining asks**: draft, faces tapered about a
  neutral plane or a parting line (a plane turned about a line on planes,
  a cone on a cylinder, ADR-0047); thicken, a sheet body (ADR-0057) grown
  into a solid through ADR-0048's offset; and `region2` as public API over
  `Curve2` with exact predicates, which S5's exact polygon–polygon overlap
  rides on (A5 and A7 of `docs/ideas/plugin-cad-consumer-asks.md`).
  Opened as C12 and moved out at its re-scope. The harness's measured
  sketch contacts ranked ahead of it at C12's close under ADR-0020's
  amendment of 2026-11-16.
- **The attribute cycle** — attributes a consumer attaches to entities,
  carried through every operation by declared rules over the split order
  ADR-0009 fixes, for a consumer with no naming scheme of its own
  (Parasolid's attribute definitions).
- **The breadth-and-speed cycle** — IGES, read and write; same-domain face
  merging; the performance pass the design reserved room for.

## What not to spend agent time on

A sketch constraint solver, rendering, UI, physics, drawings, mesh
processing beyond tessellation, formats beyond STEP and the native one,
and speed as a headline (`SEED.md` §4 non-goals). A backlog line that
lands in one of these is rejected with that reference.
