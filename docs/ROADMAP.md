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
contacts: the CAD-Recode sketch programs, done 2026-11-28, ADR-0094 to
ADR-0104), then **C14** (BenchCAD's boolean arrangements, done
2026-12-01, ADR-0106 to ADR-0116), then **C15** (BenchCAD's remaining
pinned boolean faults, done 2026-12-02, ADR-0117 to ADR-0120), then
**C16** (tangent-contact face arrangements, done 2026-12-03,
ADR-0121 to ADR-0123).
An unopened cycle carries
a name, not a number: it takes its number when its approved section
opens (ADR-0020, ADR-0121).

---

## Fixtures

The unit of acceptance. A fixture is a directory
`tests/fixtures/<area>/<slug>/` with:

- `fixture.json` — the **recipe**: operands as primitives, profiles and
  poses, the operations applied to them in order, the classification probe
  points, the comparison tolerances, the `precision` the model is built
  with — `Precision::DEFAULT` unless the fixture sets it — and the
  closed-form `analytic` values where a formula exists. Arris and Open
  CASCADE each evaluate the recipe. A recipe can also read a STEP
  operand to reproduce an operation on an imported body.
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
  one, so those areas hold no ignored fixture by test. The lint also covers
  `build/`, `loft/` and `sheet/`. A failure waiting for its fix is
  a fixture under `regression/`, outside them, and moves into its area in
  the commit that makes it pass.

The test for a fixture (`arris_debug::corpus::run`, with cases in
`crates/arris/tests/corpus.rs`) builds the recipe in Arris,
runs the checker at `Level::Full`, compares counts and genus against
`expected.json`, writes
STEP and runs `tools/oracle/compare.py` on it (volume, area, centroid
and every probe, read back by Open CASCADE), tessellates the result at
the fixture's `mesh_chord` and holds the mesh closed with its signed
volume within `mesh_volume_rel` of the oracle's, measures it over the
B-Rep (`ops::measure::mass_properties`) and holds volume, area, centroid
and inertia to the fixture's measurement references at its tolerances,
classifies the probes against the result in one call to
`arris_ops::query::classify_points` and checks their exact classes,
asserts each step's provenance accounting (data-model §Provenance),
and diffs the dump
(`ARRIS_BLESS=1` writes it). The
[fixture guide](../tests/fixtures/README.md) describes the permitted
unchecked pairs on NURBS bodies and the oracle STEP and NURBS read-backs.
A fixture with `analytic.expect_error` must produce that typed error.
Otherwise a fixture whose oracle records `degenerate` must produce
`OpError::Degenerate`. The runner checks the named result step or the
earlier step specified by `analytic.refuses_at`. An interior revolve arc
contact also checks the loop and segment indices. The oracle records
what Open CASCADE builds for the same recipe.
A recipe can use `analytic.counts_differ: "why"`
and supply Arris's counts when the two kernels represent the same result
with different topology. `analytic.measure_differs: "why"` records a
measurement disagreement and uses closed forms (ADR-0015) or a second
oracle (ADR-0073) for the Arris comparison. A recipe can use
`analytic.step_differs: "why"` for a result whose own STEP Open CASCADE
does not read back as itself (ADR-0023). The oracle self-test and the
Arris corpus skip that round trip. With `analytic.occt_step_unread`, a
separate regression holds Arris's failure to read the Open CASCADE file.
Open CASCADE checks Arris's STEP at the fixture's tolerances in both cases.
Tolerances are the fixture's: relative 1e-9 on volume and area for
analytic results, exact on counts and classifications. The oracle is run,
never linked (`SEED.md` §7).

A `part` fixture (ADR-0026) holds an external STEP file under `real/`,
with its licence and SHA-256 in `fixture.json`. It records each solid as
`read` or with its `RefusalKind`. A read solid is tessellated and
measured against Open CASCADE's healed reading of the same file and has
a dump. When it has a battery, the fixture records the operands and
outcomes of the STEP round trip, box cut, three principal-axis drills
and fillet. Each recorded refusal names the cycle it blocks. A part
waiting on a kernel bug names its `regression/` fixture. The format is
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

*Goal: a CAD-Recode sketch program the training harness runs and Open
CASCADE builds either builds checker-green in Arris or names a contact
outside Arris's manifold solid contract. C12 selected the scope from the
[pinned 968-program baseline][cad-recode-sketch-baseline]. The 0.11.1 wheel
had 75 typed refusals and one checker failure.*

**Status: done 2026-11-28.** Retired the selected sketch-contact checker
and arrangement failures. ADR-0094 ran the continuous flow pilot.
ADR-0095 through ADR-0104 cover the geometry decisions. The maintainer
approved continuing the pilot through one more shared checkpoint and
separately approved opening C14 (ADR-0106).

**In:**

- The tangent post on a box cap and the two prisms sharing an edge pass
  their pinned reductions. The [profile-vertex fuse](../tests/fixtures/boolean/fuse-at-profile-vertex/README.md)
  and all six [dangling-section union programs](../tests/fixtures/boolean/cad-recode-dangling-section-unions/README.md)
  build.
- The exact [bottom](../tests/fixtures/boolean/tangent-sketch-cut-from-bottom/README.md)
  and [left](../tests/fixtures/boolean/tangent-sketch-cut-from-left/README.md)
  tangent cuts name a contact within one lump. The bottom slice has 18
  builds and 18 typed contact refusals. Four remain under investigation.
  The left slice has seven builds and four audited same-lump refusals.
  [Bottom-edge findings](BACKLOG.md#cad-recode-sketch-contacts-after-the-bottom-edge-cut-audit)
- The [edge and vertex contact slice](../tests/fixtures/boolean/cad-recode-edge-vertex-contact/README.md)
  has seven builds and eight named same-lump refusals.
- All seven [notched-arc programs](../tests/fixtures/sweep/assemble-notched-arc/README.md)
  build. The 24 [BenchCAD retainer caps](../tests/fixtures/boolean/retainer-plate-arc-union/README.md)
  agree with the oracle.

**Out:** Draft, thicken and `region2` stayed open in the absence of a new
plugin CAD report. The plan selections repeatedly deferred BenchCAD's
bounds, loft and blend reports while fixing current checker and internal
faults. Flush-top `fuse_many` and the tangent-boss property findings also
stay open. The remaining exclusions cover cone–cone face interference,
free-edge sewing, faceted solids and the reader's other refused subsets,
variable-radius blends, the chamfer's other modes, IGES, same-domain face
merging and boolean sheet operands.

**Accept:** Each deciding reduction has a fixture and an oracle or
closed form. The successful reductions pass Full within fixture
tolerance and the exact contact reductions return a named typed refusal.
The shared replay requires zero internal errors on the deciding
reductions, fewer than 76 non-`ok` Arris statuses across CAD-Recode, zero
`checker_fail` rows, and no increase over C12's corpus histogram rows or
panics in the corpus runs.

The checkpoint wheel was built at Arris
`282761c23c5130a2df7e228f8696281dc7f2c407` and imported as
`0.13.0.dev0` in arris-gym `90051d8c7f3f08ebb36f6a6a1c92ac60a042d84e`.
The same 968 CAD-Recode program hashes yielded 938 builds and 30
`OpDegenerateError` refusals. All 968 Open CASCADE rows built. There were
zero checker failures, internal errors, crashes or timeouts. All 892
previous builds still build, along with 45 formerly refused programs
and the former checker failure. The 0.12.0 rescore built 912. Raw
fidelity comparison gave 916 agreements and 22 unclassified builds.
Nineteen have identical deltas to the rescore's documented oracle
measurement disagreements. The other three, `380`, `453` and `614`,
agree under the adaptive measurements in the linked fixture audits.

- Wheel SHA-256
  `2b542764946b67de36e61013ee83ffd9a489c60ccd014cbbdfbd4ca64098fe33`.
- Fidelity archive SHA-256
  `ca52966c3466ca85bbde491f0d74d6041a99e630f8c2dc5d4790b5caf8d9fe63`.
- Oracle archive SHA-256
  `023832778e951a7901c1ba1c75d6f11ad0bf83b94266156bec4cbca6b3989bd3`.
  The output oracle archive matched the pinned input byte for byte.

The five successful sketch reductions and the BenchCAD retainer
reduction each matched their oracle in five fresh sandbox runs. The
bottom and left tangent-cut reductions each named the same two
expected faces in all five runs. The final wheel reproduced agreement
on all 24 retainer programs.

The [Nightly review](BACKLOG.md#findings) covers completed runs through
11-27, with all 21 failed jobs since 11-22 accounted for. The 11-23
differential job lost its hosted runner before producing JUnit. The
11-28 run was active at the review. The C13 pilot's first selected
geometry fix was verified on 11-26. At the checkpoint publication was
still pending.

The real-parts histogram held every refusal row at C12's close. Across
38 parts, zero are blocked by kernel rows. The fetched tier ran 153
battery stages, of which 146 agreed and seven both refused. Four
previously excluded FTC-07 split failures now agree. The survey still
exits 1 for the same [CTC-02 AP242 drill counts](BACKLOG.md#ctc-02-ap242-e2-survey-timeout-and-drill-counts),
its sole unexcluded failure. No new survey failure or panic was
reported. The script corpus builds 70 of 71 stages with the same
`SurfaceCollapses` shell refusal.

The full gate passed on the checkpoint SHA above with 3,254 nextest
passes. The last completed main CI run,
[45066700112](https://github.com/arris-labs/arris/actions/runs/45066700112),
passed all applicable jobs.

**Publication follow-up, 2026-11-29.** The first selected fix,
[`1daff130`](https://github.com/arris-labs/arris/commit/1daff130), passed
local verification on 2026-11-26 at 05:47 UTC and is included in the C13
release. The successful publication jobs finished on 2026-11-28 at
21:52 UTC for PyPI and 21:53 UTC for crates.io, about 64 hours after
verification. C13 shipped its fixes in one batch after the checkpoint.
[PyPI job](https://github.com/arris-labs/arris/actions/runs/46152689828/job/141025619908) ·
[crates.io job](https://github.com/arris-labs/arris/actions/runs/46152689828/job/141002521831)

The CI runs on the release tag and subsequent main both failed the
oracle self-test.
[Tag CI](https://github.com/arris-labs/arris/actions/runs/46152689871) ·
[Main CI](https://github.com/arris-labs/arris/actions/runs/46152683438)

[cad-recode-sketch-baseline]: https://github.com/arris-labs/arris-gym/blob/90051d8c7f3f08ebb36f6a6a1c92ac60a042d84e/tests/fixtures/c2/cadrecode/arris-report.md

---

## C14 — BenchCAD's boolean arrangements

*Goal: the 15 pinned BenchCAD programs with face arrangement errors
build in Arris, pass Full after native read-back and agree with their
oracle measures.* The C13 release and the post-loft wheel reproduced
six bucket hole faults, seven shaft collar turn faults and two I-beam
turn faults. The slice selects `OpInternalError` messages starting
`kernel bug: the face arrangement is not a subdivision`. Open CASCADE
built all 15. ADR-0020 ranked these failures of existing operations
ahead of the unused API requests.
[Pinned baseline][benchcad-arrangement-baseline]

**Status: done 2026-12-01.** Retired those 15 arrangement faults and
the three tangent-boss regressions at the shared checkpoint
(ADR-0106 through ADR-0116).

**In:** the six buckets, seven shaft collars and two I-beams, their
oracle-backed reductions, and three tangent-boss fixtures with the
recorded Nightly draws.

**Out:** three other BenchCAD internal errors (cable routing panel,
sprocket and dovetail slide), invalid hex-nut controls, blends and
unrelated Nightly traces. Repeated deferrals include 198 historical
cross-hole bounds verdicts pending a consumer `tight_bounds` replay,
gear loft interpolation volume deltas of −10.21% and −8.85%, four C13
contact investigations and the plugin CAD's remaining API requests.
[Other BenchCAD errors](BACKLOG.md#benchcad-internal-faults-outside-the-c14-slice) ·
[Cross-hole bounds](BACKLOG.md#benchcad-cross-hole-bounds-on-the-pinned-baseline) ·
[Gear loft measurements](../tests/fixtures/loft/benchcad-gear-loft-validation.md) ·
[C13 contact findings](BACKLOG.md#cad-recode-sketch-contacts-after-the-bottom-edge-cut-audit)

**Accept:**

- **BenchCAD.** At Arris `263156f1829bb8138973d1eb23c06f9a3869924d`,
  the locked runner `fe5a8446823e3e9d144b012dd5b1fc7a4d59708e`
  matched all 39 program hashes to the pinned baseline and oracle
  rows. All built within 240 s and passed Full with zero unchecked rows
  after native read-back. The six buckets, I-beam `008928` and 24
  retainer controls agree with the pinned oracle. The seven collars
  meet the existing limits for mass properties against source-geometry
  integration corroborated by adaptive Open CASCADE, and for tight
  bounds against exact source extents. I-beam `010860` agrees with its
  independent volume to `3.512e-13` relative and with the pinned area,
  centroid and bounds. These eight rows retain their raw
  `ok / unclassified` verdicts. Native topology gives three genus-zero
  lumps for each touching bucket and one genus-one shell per collar or
  I-beam. Each retainer has one genus-three shell. The I-beam and
  retainer consumer reductions each matched their own oracle in five
  fresh sandbox runs.
  [Bucket evidence](../tests/fixtures/regression/benchcad-buckets.md#final-39-row-replay) ·
  [Collar evidence](../tests/fixtures/regression/benchcad-shaft-collars.md#final-39-row-replay-and-independent-measurements) ·
  [I-beam evidence](../tests/fixtures/regression/benchcad-i-beams.md#pinned-39-row-replay)
- **Tangent bosses.** All three fixtures pass their committed oracle
  comparisons. All ten recorded Nightly draws, including 11-30
  chunk 277, pass the focused replay with the original 5000-case
  settings. The 31 focused corpus tests for C14 pass with the oracle
  cache disabled.
  [Fixture evidence](../tests/fixtures/regression/tangent-boss-arrangements.md) ·
  [Nightly draws](BACKLOG.md#face-arrangement-is-not-a-subdivision-in-split-and-multi-tool-properties)
- **CAD-Recode.** The same wheel replayed the 968 pinned programs on
  arris-gym `90051d8c7f3f08ebb36f6a6a1c92ac60a042d84e`. All 938
  C13 builds still build by stem and hash. The other 30 return
  `OpDegenerateError`. All Open CASCADE builds succeed, with zero
  Arris checker failures, internal errors or timeouts. Both archives
  match C13 byte for byte.
- **Real parts and scripts.** The 38-part refusal histogram matches C13
  with zero parts blocked by kernel rows. The fetched tier recorded
  146 agreements and seven mutual refusals across 153 battery stages.
  Its exit 1 is the previously recorded CTC-02 AP242 drill-count
  disagreement. No new battery failure occurred. All 22 script tests
  passed. The script histogram retains 70 builds in 71 stages, with
  the same `SurfaceCollapses` shell refusal.
  [CTC-02 finding](BACKLOG.md#ctc-02-ap242-e2-survey-timeout-and-drill-counts)
- **Verification.** The local full gate passed all six stages on
  the candidate, including 3,300 nextest tests. Main CI passed all 32
  applicable jobs. The Nightly review is contiguous through
  11-30 run `46410379211`. The 11-28 through 11-30 selection and
  checkpoint reviews account for 39 JUnit reports and three real-part
  reports. Two body-read fuzz jobs reached the four-hour limit.
  [Main CI 46595571367](https://github.com/arris-labs/arris/actions/runs/46595571367) ·
  [Findings and exclusions](BACKLOG.md#findings)
- **Plan selection and publication.** The pinned 7/6/2 refusal counts
  put collars first, then buckets, then I-beams as replays showed what
  still failed. Integrating the two frusta and adding the boxes
  cross-checked the six bucket oracle rows before selection. The
  maximum volume, area, normalized centroid and bounds deltas were
  `2.7e-15`, `3.4e-16`, `7.6e-16` and `2.9e-14`, respectively.
  [Bucket calculation](https://github.com/arris-labs/arris/blob/263156f1829bb8138973d1eb23c06f9a3869924d/docs/ROADMAP.md#bucket-selection-2026-11-29)
  Nightly draws and the three reductions reproduced during I-beam
  acceptance made tangent bosses the final plan. The split-side
  blend and rational-curve bounds findings stayed open. The
  real-part histogram and script replay provided continuity checks.
  The first C14-selected fix, `91fead58`, passed local verification
  on 2026-11-29 at 12:50 UTC. Gear-loft work landed beside the cycle.
  Its quadrature fix `122c46a9` passed verification on 2026-11-28 at
  23:54 UTC. Use that earlier verification for the batch containing
  both fixes under ADR-0106. The maintainer approved continuing the
  pilot and separately opened C15 (ADR-0117).

**Publication follow-up (2026-12-02).** The `v0.12.2` tag-triggered run
started 2026-12-01 at 20:10:53 UTC, after the checkpoint. The crates.io
job completed 2026-12-02 at 06:00:35 UTC, 78 h 06 min after the earliest
local verification of an included fix. After the cancelled wheel jobs
were rerun, PyPI completed at 08:55:49 UTC, 81 h 01 min after that
verification.
[Publication run](https://github.com/arris-labs/arris/actions/runs/46734764434)

| Checkpoint identity | Digest |
| --- | --- |
| Candidate wheel | `74a74bda8cccdf007aa23c6029180bd5e950f2528266542db2e0850249c849cf` |
| Opening BenchCAD wheel (`fcd91c38`) | `6aee7d87596acaab3e93f5009e95668da15853ee3db320b074e31ad879b7648a` |
| Opening BenchCAD fidelity table | `0ff71aa89c33684e9e26e987c5a9f9472cd28098f37889a76878152d1eaa278c` |
| BenchCAD selected stems | `be2ef35b6b8217b5965337107c09680a1d52da34527f52c1194897d2ba870adf` |
| BenchCAD replay fidelity / oracle table | `ac827448750ca1ba4690e4e8eb97e738581a52086ac288e639aa5856c50c7b11` / `5b67a88ac5cf6bc0c64e0694b4a8ace28efafafa6d6c1d80a8d08e0f245f5382` |
| BenchCAD native topology and measures | `8a8512d81d4c19516bd161192c93c67750c0ea654c166ffa82b2d823a72715bf` |
| CAD-Recode fidelity archive | `ca52966c3466ca85bbde491f0d74d6041a99e630f8c2dc5d4790b5caf8d9fe63` |
| CAD-Recode oracle archive | `023832778e951a7901c1ba1c75d6f11ad0bf83b94266156bec4cbca6b3989bd3` |
| Script corpus git tree | `332f2b894a0f70c8403dd497981bf9c45085ec1a` |
| NIST part manifest | `89936a2541b34ba93a4f4b653540666a7865b39e6022280f14544fae7076c83b` |

[benchcad-arrangement-baseline]: https://github.com/arris-labs/arris-gym/blob/1d577e97620336a122099bce4d01f66d7b4abe82/tests/fixtures/c2/benchcad/arris-report.md

---

## C15 — BenchCAD's remaining pinned boolean faults

*Goal: retire the two remaining pinned BenchCAD internal faults with
Full validation after native read-back and agreement with accepted
references.* The opening replay cleared the cable-routing panel and
reproduced the dovetail and sprocket faults (ADR-0020, ADR-0117).
[Pinned opening evidence](BACKLOG.md#benchcad-internal-faults-outside-the-c14-slice)

**Status: done 2026-12-02.** Retired the duplicate-section dovetail cut
and the shallow straight-contact sprocket chamfer (ADR-0117 to ADR-0120).

**In:** `dovetail_slide_019418_s20260505` and
`double_simplex_sprocket_006913_s20260505`, their oracle-backed
reductions, and the shared continuity corpora. Uniform solid scale
landed in the side slot.

**Out:** Gym's placement admission, wheel pin and rescore for 14
frozen scale records, the consumer rescore of the 198 cross-hole verdicts,
gear-loft volume deltas of −10.21% and −8.85%, and the remaining
CAD-Recode contact investigations. All 198 tight boxes meet the pinned
absolute bounds limit of `1e-6`.
[Cross-hole replay](BACKLOG.md#benchcad-cross-hole-bounds-on-the-pinned-baseline) ·
[Gear-loft measurements](../tests/fixtures/loft/benchcad-gear-loft-validation.md) ·
[CAD-Recode contacts](BACKLOG.md#cad-recode-sketch-contacts-after-the-bottom-edge-cut-audit)

**Accept:**

- **BenchCAD.** Both targets and all 40 controls match the pinned
  hashes and pass Full with zero unchecked rows after native read-back.
  The replay holds them to the pinned oracle and the previously accepted
  independent references. The sprocket is one solid, meets the analytic
  `1e-9` relative volume, area and normalized centroid limits and the
  pinned `1e-6` absolute bounds limit. Its deltas are `3.74e-14` volume,
  `1.06e-13` area, `1.04e-14` normalized centroid and `2.00e-7` absolute
  bounds. The replay retains the raw `ok / unclassified` verdict and
  the pinned mass properties. Both Rust reductions pass with the oracle
  cache disabled.
  [Dovetail reduction](../tests/fixtures/boolean/benchcad-dovetail-duplicate-curve/README.md) ·
  [Sprocket reduction and replay](../tests/fixtures/blend/benchcad-sprocket-point-contact/README.md)
- **CAD-Recode.** All 968 Open CASCADE rows build. Arris preserves the 938
  C13 builds by stem and hash. The other 30 return `OpDegenerateError`,
  with zero checker failures, internal errors or timeouts. The fidelity
  and oracle archives match C13 and C14 byte for byte.
- **Real parts and scripts.** The 38-part refusal histogram matches C14
  with zero kernel-row blockers. The 27 fetched parts again give 146
  agreements and seven mutual refusals across 153 battery stages.
  The only unexcluded failure remains the CTC-02 AP242 drill-count
  disagreement. The excluded CTC-02 AP203 read improved from 269.8 s to
  192.3 s and remains above the 60 s limit. The script histogram is
  identical, with 70 of 71 stages built and one `SurfaceCollapses`
  shell refusal. All 22 Python script-corpus tests passed.
  [CTC-02 finding](BACKLOG.md#ctc-02-ap242-e2-survey-timeout-and-drill-counts)
- **Verification and Nightly.** Reused the full gate on
  `a968dece15c0092ff813a8dfa08b563a06be8768`. The latest finished
  CI on remote `main` (`a53684d3`) passed all 32 applicable jobs after
  retrying the Linux x86-64 wheel job. Its first attempt failed while
  unpacking the maturin download, before compiling Arris.
  Nightly review is contiguous through the Dec 1 run `46724009680`.
  It accounts for 13 JUnit reports and the real-part report, with 21
  known property failures and four further signatures. All four replayed,
  including the meridian twin checker report on the first draw of shard
  6, chunk 2. Body-read fuzz reached its four-hour limit without a crash
  artifact.
  [Main CI 46734747760](https://github.com/arris-labs/arris/actions/runs/46734747760) ·
  [Nightly findings](BACKLOG.md#findings)
- **Uniform solid scale.** Reviewed code at `6a002c56` passed the full
  gate, 21 transform cases (including 11 scale cases), all 11 scale oracle
  checks with caching disabled, 256 property draws and the committed
  native body and provenance digests. Python passed 888 tests with two
  skips and a clean mypy check. The Gym candidate wheels from `e3ff92f2`
  predate the final clearance fix. Each manylinux2014 wheel passed 890
  tests on its target (x86-64 or arm64), and arm64 matched the oblique
  cylinder digests.
  [Wheel workflow](https://github.com/arris-labs/arris/actions/runs/46846043648) ·
  [Uniform scale design](adr/0119-uniform-body-scale.md)
- **Selection and release decision.** The two-site dovetail reproducer
  made the duplicate-section fix the first plan. Gym's 720-record frozen
  replay had 310 upstream scores and 250 paired scores. Of the 60
  unpaired records, 10 reach scale first and four reach translation then
  scale. Two query fresh bounds after scaling. This drove the side-slot
  choice. The sprocket was the last reproduced
  internal fault. The dovetail batch became a candidate on retirement
  (`229dd741`, 2026-12-02 00:06 UTC). No batch completed the release
  gates before the checkpoint. The maintainer chose to close C15
  before preparing `0.13.0`. The Dec 3 decision extends the pilot
  through C16 (ADR-0121).
- **Publication follow-up (2026-12-03).** The `v0.13.0` tag-triggered
  run started Dec 2 at 20:41:05 UTC. The earliest local verification of
  an included fix was `6bd69a1b` on Dec 1 at 23:04:56 UTC. The crates.io
  job succeeded Dec 3 at 06:35:13 UTC (31 h 30 min after verification)
  and PyPI at 06:33:22 UTC (31 h 28 min).
  [Release run](https://github.com/arris-labs/arris/actions/runs/46966056717)
  · [ADR-0106 timing](adr/0106-extend-continuous-flow-through-c14.md#publication-timing-clarification)
  [Frozen Gym replay](https://github.com/arris-labs/arris-gym/blob/84957bf20f80dadf95392fcb1adeab4cb08e64dc/docs/reports/benchcad-vision2code-workplane-val.md#changed-records) ·
  [Selection evidence and scale wheel results](https://github.com/arris-labs/arris/blob/db787eb85dee30dd516a68468ac524a66c8e7fd9/docs/ROADMAP.md#c15--benchcads-remaining-pinned-boolean-faults) ·
  [Pilot terms](adr/0117-extend-continuous-flow-through-c15.md)

| Checkpoint identity | Revision or SHA-256 |
| --- | --- |
| Candidate Arris | `db787eb85dee30dd516a68468ac524a66c8e7fd9` |
| Candidate wheel | `db44aaf5a4d69574b7bda700b7291fc2f23f61f125ae3ec098d494a9fe70e559` |
| BenchCAD runner and corpus | `fe5a8446823e3e9d144b012dd5b1fc7a4d59708e` / `5919f578ab09ec283603a082fab07c7639ab56eb` |
| BenchCAD baseline and oracle pin | `1d577e97620336a122099bce4d01f66d7b4abe82` |
| BenchCAD slice | `05ef942843acdc1a147d6266d0ebaad05089fc4cd94f53da007268bed9745c5c` |
| BenchCAD replay fidelity / oracle table | `11aa25699f38f3706900751172fb8050effb7663da7a942875766ace6d7628ae` / `7b9ffcd9f558301422ffa0feb98c8b54b52e8dbdda4bb767baa240bea7ce646e` |
| BenchCAD native results | `8da5ffd931e3f3b8f3864524bcae86f5d8d5f713004bd925f3f0c5053d1e52e7` |
| CAD-Recode runner and corpus | `90051d8c7f3f08ebb36f6a6a1c92ac60a042d84e` / `17d554bbc50a23de6cf6a742a3e0ed867f000153` |
| CAD-Recode fidelity / oracle archive | `ca52966c3466ca85bbde491f0d74d6041a99e630f8c2dc5d4790b5caf8d9fe63` / `023832778e951a7901c1ba1c75d6f11ad0bf83b94266156bec4cbca6b3989bd3` |
| Script corpus git tree | `332f2b894a0f70c8403dd497981bf9c45085ec1a` |
| NIST part manifest | `89936a2541b34ba93a4f4b653540666a7865b39e6022280f14544fae7076c83b` |

## C16 — Tangent-contact face arrangements

*Goal: retire two tangent-bore cut failures and the second tangent-boss
fuse failure with Full validation after native read-back and agreement
with independent measures.*

**Status: done 2026-12-03.** Retired dangling sections next to a tangent
bore seam and at a boss's interior cap tangency (ADR-0121 to ADR-0123).

**In:** Dec 1 bore chunk 300, Dec 3 bore chunk 444, Dec 3 boss chunk
280 and their oracle-backed reductions. The two signed bore turns
failed around an aligned control that built, and the square-hole
closed forms made the cuts the first plan. The second fuse still
failed on the bore candidate `1393a181`, so the second plan restored
that chain's ability to use the first union as an operand. The saved
input, independent measures and ten earlier boss draws held the fix.
One plan slot stayed free.
[Scope](adr/0121-prepare-the-first-pilot-release-at-retirement.md) ·
[Bore evidence](adr/0122-keep-a-tangent-bore-seam-out-of-the-column-wall.md#evidence) ·
[Boss evidence](adr/0123-preserve-a-cap-crossing-at-an-interior-tangency.md#evidence)

**Out:** two BenchCAD gear-loft volume deltas (−10.21% and −8.85%),
four CAD-Recode contact reductions, the consumer rescore of 198
cross-hole verdicts and Gym's 14 scale records stayed deferred from
C15. The Dec 3 NURBS height minimum (chunk 16), recurring CTC-02 AP242
survey timeout and seven waits remained evidence for plan selection.
The Open CASCADE STEP import of the reduced second boss remains a
[reader regression](../tests/fixtures/regression/fuse-tangent-boss-second-union-occt-step/fixture.json).
[Gear lofts](../tests/fixtures/loft/benchcad-gear-loft-validation.md) ·
[CAD-Recode contacts](BACKLOG.md#cad-recode-sketch-contacts-after-the-bottom-edge-cut-audit) ·
[C15 consumer deferrals](#c15--benchcads-remaining-pinned-boolean-faults) ·
[Nightly findings](BACKLOG.md#findings)

**Accept:**

- **Tangent contacts.** All three target chunks and ten earlier boss
  chunks passed at 5,000 cases each with their original Nightly seeds.
  The 31 focused corpus tests passed with oracle caching disabled. The
  saved contact fixtures passed Full after native read-back with zero
  unchecked rows, agreed with their closed forms and oracle references,
  audited provenance and preserved input bytes on exercised interruption
  paths. The counted cancellation check passed.
  [Fixture and replay evidence](../tests/fixtures/regression/tangent-boss-arrangements.md#c16-candidate-replay)
- **BenchCAD.** All 42 rows match the pinned source hashes and pass
  Full after native read-back with zero violations or unchecked rows.
  The 33 oracle agreements and nine independently accepted rows,
  including the sprocket, reproduce C15's verdicts and native report.
  [Pinned replay and acceptance limits](../tests/fixtures/blend/benchcad-sprocket-point-contact/README.md#pinned-42-row-replay)
- **CAD-Recode.** All 968 oracle rows build and the same 938 Arris
  programs build by stem and hash. The other 30 return
  `OpDegenerateError`, with zero checker failures, internal errors or
  timeouts. The profile-vertex reduction passed five runs against its
  pinned oracle. The oracle archive matches C15, and the fidelity rows
  differ only in the Arris version.
- **Real parts and scripts.** The 38-part refusal histogram matches C15.
  The 27 fetched parts again give 146 agreements and seven mutual
  refusals across 153 battery stages, with zero kernel-row blockers.
  The runner exited on the same lone unexcluded CTC-02 AP242 drill-count
  disagreement. The seven named waits match C15, with the excluded
  CTC-02 AP203 read taking 203.5 s versus 192.3 s (60 s limit). The
  script histogram matches C15, with 70 of 71 stages built and one
  `SurfaceCollapses` shell refusal. Twenty-one Python script-corpus
  controls also passed.
  [CTC-02 finding](BACKLOG.md#ctc-02-ap242-e2-survey-timeout-and-drill-counts)
- **Verification and Nightly.** Reused the full gate on
  `724e56e8f138e3b7deaa45b6bc366ba184ed502e`. The last completed main
  CI run on `f13c1f85` passed all 32 applicable jobs. Nightly review is
  contiguous through the Dec 3 run `47003281338`. The review covered
  13 JUnit reports and the real-part report, with 13 known failures
  and three additional property signatures. The checkpoint replay cleared
  both tangent traces. The NURBS height miss remains open. Body-read fuzz
  reached its four-hour limit without a crash artifact. Bench reported
  zero shared cases past 3×.
  [Main CI](https://github.com/arris-labs/arris/actions/runs/46966042007) ·
  [Nightly coverage](BACKLOG.md#findings)
- **Release pilot.** First preparation started at 11:00:17 UTC on
  2026-12-03 at bore retirement `735ae940cf2d34d4c12cc46e693abb271c99a432`.
  That bore-only `0.13.1` candidate reused the full gate on `1393a181` and
  was eligible at 11:28:11 UTC after green main CI, semver, Cargo package
  verification, 888 Python passes with two skips, strict mypy and Twine
  checks. The boss fix adds a second consumer bullet to the current patch
  batch. On 2026-12-03 the maintainer deferred publication and chose to
  work on the next ideas. The batch remains in `Unreleased`. Pilot continuation
  is pending. Publication intervals will be recorded when available.
  [Pilot decision](adr/0121-prepare-the-first-pilot-release-at-retirement.md)
- **Release preparation resumed on 2026-12-08.** Pinned split-side
  chamfer retirement `6a7744ac67aa53925472242247fb27a4df0c00af` at
  20:49 UTC. The expanded batch carries two Rust API breaks and calls for
  a minor release. The last completed main CI, including Python, passed
  at `f13c1f8513e0f177adc7463d321636e7fc304951`. The pinned source needed
  a fresh local full gate. The first verification attempt exhausted local
  disk space and was retried with smaller build artifacts.
  The candidate became eligible at 21:36:00 UTC on 2026-12-08. The full
  gate passed with 3422 tests and 148 skips. Semver, Cargo package
  verification, 1009 Python tests with two skips, strict mypy and strict
  Twine checks passed. The maintainer approved the expanded batch after
  reviewing the version derivation and check results on 2026-12-08.
  [Main CI](https://github.com/arris-labs/arris/actions/runs/46966042007)
- **2026-12-08 release follow-up.** The `v0.14.0` tag triggered its
  release workflow at 21:50:07 UTC. The oracle jobs for the tag and main
  both reproduced a STEP self-read topology change in the turned
  pull-handle fixture. The freshly built Open CASCADE result agreed with
  the pinned oracle data. Its own STEP read-back changed 7 vertices and
  10 edges to 8 vertices and 12 edges. The fixture records this under
  `analytic.step_differs` (ADR-0023). Both registry publications were
  pending when the failure was diagnosed.
  [Tag oracle](https://github.com/arris-labs/arris/actions/runs/48169637469/job/147844110099)
  · [Main oracle](https://github.com/arris-labs/arris/actions/runs/48169622798/job/147843936293)

| Checkpoint identity | Revision or SHA-256 |
| --- | --- |
| Arris source | `bc07c586c9e7eb233745b7872eabcc7859025bab` |
| Candidate wheel | `86d36ca44d0e322445ed54ce23191027e20dba04c6d5c944d3af0d52dc38a28b` |
| BenchCAD runner and corpus | `fe5a8446823e3e9d144b012dd5b1fc7a4d59708e` / `5919f578ab09ec283603a082fab07c7639ab56eb` |
| BenchCAD baseline and oracle pin | `1d577e97620336a122099bce4d01f66d7b4abe82` |
| BenchCAD slice | `05ef942843acdc1a147d6266d0ebaad05089fc4cd94f53da007268bed9745c5c` |
| BenchCAD fidelity and oracle tables | `5f4c424f92df156adc52c22bf760dd5bd345fdd7bd9653e5f112779bb3dcfcc7` / `7b9ffcd9f558301422ffa0feb98c8b54b52e8dbdda4bb767baa240bea7ce646e` |
| BenchCAD native report | `8da5ffd931e3f3b8f3864524bcae86f5d8d5f713004bd925f3f0c5053d1e52e7` |
| CAD-Recode runner and corpus | `90051d8c7f3f08ebb36f6a6a1c92ac60a042d84e` / `17d554bbc50a23de6cf6a742a3e0ed867f000153` |
| CAD-Recode fidelity and oracle archives | `a599ed4e17753847325970fa24eb0ff6f005b4c8bc385597dd1f0c1be6c8ede0` / `023832778e951a7901c1ba1c75d6f11ad0bf83b94266156bec4cbca6b3989bd3` |
| Script corpus git tree | `332f2b894a0f70c8403dd497981bf9c45085ec1a` |
| NIST part manifest | `89936a2541b34ba93a4f4b653540666a7865b39e6022280f14544fae7076c83b` |

---

## Beside the cycles

These lines of work stand beside whichever cycle is open (ADR-0020).
The process and tooling changes follow the release rules in
`.agents/rules/git.md` §Tags.

**Pull-handle cylinder tangency.** Public fuse joins overlapping cylinders
when an end cap touches the other cylinder's wall and the ruling ends on
its circular rim (ADR-0124). All 176 pinned BenchCAD pull handles build
within 30 s and pass Full after native read-back. The replay agrees with
149 frozen oracle rows and 27 approved source-integral references at
the original limits. C16 continuity preserves the 42 BenchCAD native
bodies and the 938 CAD-Recode builds and 30 typed refusals.
[Fixture evidence](../tests/fixtures/boolean/fuse-pull-handle-cylinder-tangency/README.md) ·
[C16 continuity](#c16--tangent-contact-face-arrangements) ·
[Deferred section cases](BACKLOG.md#pull-handle-cylinder-section-incidences)

Selected 2026-12-03 after C16 to restore closure for a fuse of two
kernel-built cylinders. At selection, the C16 real-part battery had zero
kernel-row blockers, the script corpus built 70 of 71 stages, and the
latest main Nightly was the reviewed Dec 3 run. The fused-box shell
fault, 93 gear programs under the three-section loft guard and Python
provenance lookup misses (9 of 12 edges and 8 of 8 vertices) were deferred.
Gym had scored all 14 earlier scale records in paired runs.
[Consumer finding](https://github.com/arris-labs/arris-gym/blob/5774275de8b356b6206dad0189d70dbc64f368aa/docs/BACKLOG.md#fuse-tangent-and-point-contacts) ·
[Nightly findings](BACKLOG.md#findings)

**Rigid-motion axis normalization.** Python's `Model.transform` and
`Solid.moved` accept every finite, nonzero axis direction (ADR-0125).
All three Gym magnitude regressions match the unit-axis Open CASCADE
reference and pass Full with zero unchecked rows before and after
native read-back. The binding replay also checks provenance and
preserves the model on cancellation or budget exhaustion.

Selected 2026-12-04 beside the cycles to restore the rigid-copy contract
at the binding entry point (ADR-0020). Gym's native Python reports
reproduce three failures on the 0.13.0 wheel. A large finite direction
silently leaves a box in place, a direction with subnormal squared length
produces a Full-refused body, and a direction whose squared length rounds
to zero is refused.
[Axis normalization decision](adr/0125-normalise-rigid-motion-axes-in-the-python-binding.md)

The C16 real-part battery has zero kernel-row blockers, with the CTC-02
survey timeout and seven waits tracked in Findings. Its script corpus
built 70 of 71 stages, with one shell refusal. The latest main Nightly
is still the reviewed Dec 3 run. Gym's rotation replay retained all
15,656 reached BenchCAD and 968 CAD-Recode fidelity rows from its
scale control. The three strict native-axis regressions exercise the
binding directly. The provenance lookup misses on 9 of 12 edges and
all 8 vertices, the two planar shell reductions, 93 gear programs
under the three-section loft guard, two gear-loft volume deltas and
four CAD-Recode contact reductions remain deferred. The meridian twin
blend panic was open at selection.
[Gear reports](../tests/fixtures/loft/benchcad-gear-loft-validation.md) ·
[CAD-Recode contacts](BACKLOG.md#cad-recode-sketch-contacts-after-the-bottom-edge-cut-audit) ·
[Nightly findings](BACKLOG.md#findings)

**Closed walked fillet ranges.** A walked fillet on the closed
cone–cylinder junction uses the fitted endpoints for both contacts and
the seam. The exact NURBS twin agrees with the analytic blend and Open
CASCADE at the recorded limits, with zero Full violations and three
recorded undecided S5 pairs before and after native read-back. The
original four-draw property chunk passes. The full-shard Nightly
timeout remains open.
[Fixture evidence](../tests/fixtures/blend/meridian-twin-blend-invalid-edge-ranges/README.md) ·
[Nightly finding](BACKLOG.md#meridian-twin-blend-reports-invalid-edge-ranges)

Selected 2026-12-04 beside the cycles under ADR-0020 with one plan slot
occupied after selection. The December 1 twin-property draw reproduced
a debug E1 panic on `45cf66dc` when reflection rounded the start of
both contact intervals below the fitted curve domain. At selection
the C16 script corpus still built 70 of 71 stages, and
the available Dec 4 real-part report repeated the CTC-02 drill counts
and the seven named waits across the 27 surveyed parts. Dec 3 remains
the last contiguous reviewed Nightly. The reproduced kernel panic
took the first slot. Deferred consumer cases include the Python lookup
misses on 9 of 12 edges and 8 of 8 vertices, two planar shell reductions,
93 gear programs behind the three-section loft guard, gear-loft volume
deltas of −10.21% and −8.85%, and four CAD-Recode contact reductions.
[Gear reports](../tests/fixtures/loft/benchcad-gear-loft-validation.md) ·
[Nightly review](BACKLOG.md#findings)

**Python provenance lookup.** All four lookups accept an equal
enumerated handle regardless of its orientation. Results preserve the
recorded orientations and split order (ADR-0126). The pinned Gym scale
program passes, and both placed-box copies return one image for all 28
source entities. The reversed bore wall and consumed chamfer edge resolve
their records, and native blind-cut import preserves bulk and inverse
provenance under the imported id map. The three uncached Open CASCADE
fixtures pass, with zero Full violations or unchecked rows on the Python
fixture results.

Selected 2026-12-04 beside the cycles under ADR-0020. The Gym report
reproduced on the 0.13.0 wheel and the development extension. Scale and
translation each missed 9 of 12 edges and 8 of 8 vertices. The same
orientation mismatch affected inverse lookup on two faces of the saved
bracket probe.
[Binding decision](adr/0126-python-provenance-lookups-use-entity-identity.md) ·
[Gym report](https://github.com/arris-labs/arris-gym/blob/a398d52f39e4163cac909d84425794fa1279d4d7/docs/BACKLOG.md#arris-scale-provenance-lookup) ·
[Inverse lookup finding](BACKLOG.md#provenance-origins-misses-a-body-face-read-back-with-its-orientation)

The Dec 4 Nightly has zero kernel-row blockers across 27 surveyed parts,
with 146 agreements, seven mutual refusals and the separate CTC-02 drill
count disagreement. The C16 script corpus builds 70 of 71 stages, with
one `SurfaceCollapses` shell refusal. The latest tangent-bore draw passes
on current `main`. The first-boss draw still returns an arrangement
error and needs its own reduction. The loft ideas cover 93 guarded gear
programs and volume deltas of −10.21% and −8.85%. Four CAD-Recode contact
reductions remain open.
[Nightly review](BACKLOG.md#findings) ·
[Gear reports](../tests/fixtures/loft/benchcad-gear-loft-validation.md) ·
[CAD-Recode contacts](BACKLOG.md#cad-recode-sketch-contacts-after-the-bottom-edge-cut-audit)

**Shell offsets across subdivisions and closing rims.** The subdivided
box opens through all three selected top faces and matches the equivalent
single-box cup. The chamfered box keeps its cap above the nested void when
the inward offset clears the selected plane (ADR-0127). Both pinned Gym
programs match their expected records, and both solids pass Full with zero
unchecked rows after native read-back. The shell and offset corpus agrees
with the independent oracle constructions. The script corpus builds 70 of
71 stages, with the torus `SurfaceCollapses` refusal.
[Sealed-cavity decision](adr/0127-a-shell-cavity-can-close-below-its-opening.md) ·
[Subdivided-rim decision](adr/0128-a-subdivided-shell-opening-can-leave-several-rim-patches.md) ·
[Fused cup](../tests/fixtures/shell/fused-box/README.md) ·
[Sealed cavity](../tests/fixtures/shell/vanishing-rim/README.md)

Selected 2026-12-04 beside the cycles under ADR-0020 after both reductions
reproduced on the installed wheel and development extension. Both operands
passed Full. The Dec 4 Nightly had zero kernel-row blockers across 27 parts.
The first-boss draw, 93 guarded gear programs, both gear-loft volume deltas
and four CAD-Recode contact reductions stayed deferred.
[Gym fixtures](https://github.com/arris-labs/arris-gym/tree/e9ce4dfe73aad5340cfc3040398122243e4f1750/tests/fixtures/regression)

**BenchCAD gear loft body validation.** The three first-loft probes
finish within the arris-gym 30 s worker deadline with Full validation and
measurement. All 15 fresh worker runs pass. The checked bodies, provenance
and judged measures agree with the baseline (ADR-0105).

### Explicit smooth loft section parameters

Rust and Python callers can supply section parameters for an open smooth
loft (ADR-0129). The reference parameters bring the two Gym reductions
into agreement with the pinned measures. Their chord-default volumes
were low by 0.06285 and 0.09520 cubic units. Full reports are clean before
and after native read-back. The three gear prefixes retain their
chord-default measures, face kinds and provenance. All 15 fresh gear
workers pass at the 30 s and 512 MiB limits in an isolated run, with a
maximum of 23.81 s.

The two reductions have known section correspondence and build in both
kernels, so they isolate the effect of the parameter choice. The Dec 4
Nightly has zero kernel-row blockers across 27 parts, and the script
baseline builds 70 of 71 stages, with one shell refusal.

The 93 guarded three-section helical programs, the −10.21% and −8.85%
gear-prefix volume differences still need replay or separate kernel work.
The three-section gear’s X extents now match the reference.
See [Loft bounds](#loft-bounds).
Four CAD-Recode contact reductions and the reproduced first-boss
arrangement error remain deferred.
[Gym reductions](../tests/fixtures/loft/gym-explicit-loft-validation.md) ·
[Gear controls](../tests/fixtures/loft/benchcad-gear-loft-validation.md#explicit-parameter-change-replay) ·
[CAD-Recode contacts](BACKLOG.md#cad-recode-sketch-contacts-after-the-bottom-edge-cut-audit) ·
[Nightly review](BACKLOG.md#findings)

### Loft bounds

Python’s `Model.bounds` reports the trimmed extents of the three Gym
lofts and the three-section BenchCAD helical gear with tolerance padding
(ADR-0130). The installed release wheel matches all six reference
coordinates for each Gym loft through the body worker. All 15 fresh
BenchCAD workers pass at 30 s and 512 MiB, with padded extents within
1e-6 of the reference on each side. Full reports have zero violations
and zero unchecked rows before and after native read-back. The gear
native body and provenance digests and non-bounds measures match the
recorded baseline.
[Gym replay](../tests/fixtures/loft/gym-explicit-loft-validation.md#tight-bounds-release-wheel-replay) ·
[BenchCAD replay](../tests/fixtures/loft/benchcad-gear-loft-validation.md#tight-bounds-release-wheel-replay)

Selected 2026-12-05 beside the cycles under ADR-0020 with one plan slot
still free. On the `b86b69ba` development wheel, the three Gym loft
programs build and return the oversized tolerance envelopes through
the body worker. The triangular frustum extends 0.2500001 past X min,
the tilted cone extends 0.0174525 past Y max, and the nine-sided twist
extends 0.2760249 past X min. The three-section BenchCAD helical prefix
extends 9.501 units past each X extreme. All four already return the
closed-form extents through the unpadded query, including after native
read-back. The padded query uses the same certificates for eligible
stored geometry.
[Gym references](https://github.com/arris-labs/arris-gym/tree/ba2c8496c328b3d7ca205958bc486b1a50a43346/tests/fixtures/regression) ·
[Gear reference](../tests/fixtures/loft/benchcad-gear-loft-validation.md) ·
[Bounds decision](adr/0093-a-tight-box-is-outer-within-the-linear-tolerance.md)

At selection, the Dec 4 run `47257112183` was the latest reviewed
Nightly on `main`. Its 27 real-part surveys had zero kernel-row blockers
and the CTC-02 drill-count disagreement. The C16 refusal histogram matches C15 and
the script baseline builds 70 of 71 stages, with the torus shell
`SurfaceCollapses`. The first-boss arrangement failure, 93 guarded
helical programs, −10.21% and −8.85% gear-prefix volume deltas, and
four CAD-Recode contact reductions remain deferred.
[C16 baselines](#c16--tangent-contact-face-arrangements) ·
[Dec 4 Nightly](https://github.com/arris-labs/arris/actions/runs/47257112183) ·
[CAD-Recode contacts](BACKLOG.md#cad-recode-sketch-contacts-after-the-bottom-edge-cut-audit)

### Box-and-upright fuse

The Gym reduction and both pinned Vision2Code phone-stand prefixes fuse
to one manifold solid and match their reference measures. They pass
Full before and after native read-back. The rear-edge trims share one
bounded block with both source edges in provenance (ADR-0131).
Astra completes both cuts and scores as a useful pair (Gym reward
0.20498035323). Sol completes the upright union, then stops at the
unsupported `cq.Plane` call and remains unpaired.

All 42 BenchCAD native bodies pass Full. CAD-Recode preserves 938 builds
and 30 typed refusals by stem and source hash. The script corpus preserves
70 builds and the torus shell's `SurfaceCollapses` refusal.
[Fixture and replay evidence](../tests/fixtures/boolean/fuse-box-upright-rear-edge/README.md) ·
[Common-block decision](adr/0131-share-a-bounded-block-between-transverse-planar-trims.md)

Selected 2026-12-05 beside the cycles under ADR-0020 after the Dec 4
Nightly review. The Gym reduction and two scored prefixes refused at
their upright union on `da1c6faa`, and all three had valid oracle bodies.
The first-boss arrangement failure, four CAD-Recode contact reductions,
93 guarded helical programs, and gear-prefix volume deltas of −10.21%
and −8.85% remain deferred. The wing-corner replay records 114 refusals
with valid oracle bodies and 12 with invalid ones. Its separate missing
trim-edge error has an invalid oracle body.
[Nightly review](BACKLOG.md#findings) ·
[Wing-corner diagnosis](https://github.com/arris-labs/arris-gym/blob/589b500894f398a6bff98b58f9506e1aa216772c/tests/fixtures/c2/benchcad/loft-replay/diagnosis.md)

### BenchCAD wing fillet corner

Selected 2026-12-05 under ADR-0020 with both slots free. The bored hub
and wing initially refused the selected fillet on 114 programs with
valid Open CASCADE bodies. The split root now keeps one cylindrical
stripe through both cap slivers and trims it to the cone. A concave
upper contact can transfer between coplanar caps at two transverse rim
crossings. The distinct upper trim miss remains a typed refusal naming
the selected edge and the rim arc (ADR-0132).

All 114 targets and 44 agreement controls build one solid and pass Full
before and after native read-back. Of the targets, 105 agree directly
with Open CASCADE and nine match independent sectional measures under
the pinned Gym verdict rule. The 12 invalid-oracle controls preserve
their refusals. The C16 replays preserve all 42 BenchCAD verdicts, the
938 CAD-Recode builds and 30 typed refusals, and the script corpus's
70 builds and one `SurfaceCollapses`.
[Fixture and replay evidence](../tests/fixtures/blend/benchcad-wing-fillet-corner/README.md#frozen-wing-family-replay) ·
[Fillet decision](adr/0132-continue-a-split-cap-fillet-to-the-cone.md)

At wing fillet selection, the Dec 4 Nightly `47257112183` was the latest
run on main and the contiguous review marker. Its 27 real-part surveys
had zero kernel-row blockers and the CTC-02 drill-count disagreement.
The script baseline builds 70 of 71 stages, with the torus shell's
`SurfaceCollapses`. The first-boss arrangement failure, four CAD-Recode
contact reductions, 93 guarded helical programs, and gear-prefix volume
deltas of −10.21% and −8.85% remain deferred. The measured 41 propeller
and four gusset bounds gaps, 150 drafted-knob and 15 propeller measure
gaps, and two filleted I-beam through-bore refusals stay in their
consumer follow-ups.
[Nightly review](BACKLOG.md#findings) ·
[Remaining bounds and measure work](ideas/benchcad-turned-prism-chamfer-and-wing-corner.md) ·
[Through-bore evidence](#i-beam-through-bore-follow-up)

### Cylinder bridge over a tangent pair

Completed 2026-12-05. The two externally tangent cylinders retain
separate lumps at the first fuse. Fusing the bridge joins the three lobes
into one genus-zero lump of volume `0.3830973204570558` and leaves one
edge shared by the old walls at the ruling. The reduction, frozen
Matched Luna knob prefix and four agreement controls pass Full after
native read-back.
The exposed-ruling offset reproduces an inherited tangent-contact miss.
The full knob continues through the fourth lobe and boss with oracle
agreement. Gym stops at `Solid.cut(Solid)` with `unsupported_api`,
reward −1.0 and zero paired scores. C16 continuity preserves the 42
BenchCAD verdicts, the same 938 CAD-Recode builds and 30 typed refusals,
and 70 script builds with one `SurfaceCollapses`.
[Fixture and replay evidence](../tests/fixtures/boolean/fuse-cylinder-bridge-over-tangent-pair/README.md) ·
[Incidence decision](adr/0133-share-a-cylinder-bridge-ruling-with-an-inherited-seam.md)

Selection on 2026-12-05 followed ADR-0020 with both slots free. The wheel
from `3d7cc27e` reproduced the duplicate-curve invariant on the reduced
chain and the frozen knob's second fuse.
[Gym report](https://github.com/arris-labs/arris-gym/blob/901a1cffee90df1e6acbf6dd4b1e04e9e54bc3e2/docs/reports/benchcad-vision2code-solid-fuse.md#changed-records-and-first-blockers)

The selection wheel gives the expected padded extents on the turned blade,
mirrored gusset and rotated cap reductions. Their old cohort counts
need a new rescore. The drafted-knob and propeller measure cohorts
(150 and 15 rows), 93 guarded helical programs, gear-prefix volume deltas
of −10.21% and −8.85%, four CAD-Recode contact reductions and the
Dec 4 first-boss dangler remain deferred. The available Dec 5 Nightly
reports give 146 agreements and seven mutual refusals across 27 real
parts, with the CTC-02 drill-count disagreement and zero kernel-row
blockers. The new bore draw passes on current main. The four-edge blend
draw still leaves an S5 pair undecided. The script baseline builds
70 of 71 stages with one `SurfaceCollapses`.
[Nightly review](BACKLOG.md#findings) ·
[Bounds and measure follow-ups](ideas/benchcad-turned-prism-chamfer-and-wing-corner.md)

### I-beam through-bore follow-up

The reported 0.12.0 refusals were resolved by C14's transverse cut
repairs, including ADR-0111's section order at the tangent ruling.
Gym's 0.13.0 replay records one solid for each pinned BenchCAD program
and for the chamfer-free `cq-filleted-beam-through-bore` reduction.
The `010860` volume meets the accepted source-geometry comparison.
[Section order](adr/0111-a-transverse-cylinder-orders-a-section-at-a-ruling.md) ·
[C14 measures](../tests/fixtures/regression/benchcad-i-beams.md#independent-integration-of-the-source-geometry) ·
[Gym 0.13.0 replay](https://github.com/arris-labs/arris-gym/blob/abecaa23b8fc61ddcabf0a8d40d081c1c1f07e87/docs/reports/arris-0.13.0.md#fidelity-replay)

The Dec 5 review on `f2bba671` passed all seven I-beam corpus tests,
five fresh Gym regression runs and sandbox replays of the exact
reduction and both hash-pinned source programs. All three native
read-backs pass Full with zero unchecked rows. The reduction has
one genus-zero shell with 21 faces and matches its pinned measures.
Each source program has one genus-one shell with 27 faces. Their
volumes and areas match the C14 source integrals at `1e-9` relative.
The follow-up closes on that evidence with both plan slots free.
[Pinned sources and controls](../tests/fixtures/regression/benchcad-i-beams.md)

### Transverse bore bounds

Python’s `Model.bounds` reports tolerance-padded extents for cylindrical
walls and fitted rims of transverse bores after native read-back
(ADR-0130). The Gym reduction and all 56 pinned BenchCAD pistons meet
the `1e-6` bounds limit. The largest piston delta on any side is
`2.0000000234e-7`. All 56 pass Full after native read-back with zero
violations and zero unchecked rows. Native body digests and non-bounds
measures match the development baseline. The frozen Open CASCADE
measure differences remain in the replay report. All 42 C16 rows, three
Gym lofts and 15 BenchCAD gear workers pass their existing comparisons.
[Release-wheel replay](../tests/fixtures/query/cq-through-side-bore-cylinder-bounds/README.md#release-wheel-replay)

Selected 2026-12-05 beside the cycles under ADR-0020 with one plan slot
free. All 56 pinned BenchCAD pistons build and pass Full after native
read-back. Their tight boxes agree with the frozen oracle within
`1.16e-7`, while the padded query exceeds the `1e-6` limit on every
row on the development baseline. The Gym body worker uses the padded
query.
[Selection evidence](BACKLOG.md#benchcad-piston-bounds-after-a-transverse-bore)

The Dec 5 Nightly remains the latest reviewed run. The real-part report
has zero kernel-row blockers, the CTC-02 drill-count disagreement and
seven named waits. C16 records the refusal histogram for 38 real parts
and 70 built script stages out of 71.
Four sprocket stems still timed out on retry at selection. The idea
retains the tangent keyway fault and the two rounded-rim bounds cases. The
overlapping chamfer has its own replay below. The 198 historical
cross-hole verdicts, the two gear-loft volume deltas of −10.21% and
−8.85%, and the four CAD-Recode contact reductions remain deferred.
[Dec 5 Nightly](BACKLOG.md#findings) ·
[C16 baselines](#c16--tangent-contact-face-arrangements) ·
[Tangent keyway replay](#benchcad-tangent-keyway) ·
[Cross-hole rescore](BACKLOG.md#benchcad-cross-hole-bounds-on-the-pinned-baseline)

### BenchCAD overlapping rim chamfer

Done. The stock for `cam_000896_s20260505` passes Full after native
read-back through `.hole(3.27)`. The first refusal is
`.chamfer(1.51)` at line 17. The chamfer-only prefix and the full cam
both return `OpDegenerateError` with `BlendTooLarge` and handles
`+e200`, `+e193`, and `+f75`. All ten BenchCAD cohort rows match the
frozen source hashes, `invalid` oracle statuses, refusal reason and
entity handles. The pinned Gym reduction passes its regression and
refuses at the same operation as its chamfer-only prefix.
[BenchCAD replay](../tests/fixtures/blend/chamfer-two-rims-use-up-face/README.md#benchcad-cam-and-overlap-cohort) ·
[Gym reduction](../tests/fixtures/blend/chamfer-two-rims-use-up-face/README.md#pinned-gym-reduction)

Selected 2026-12-05 beside the cycles under ADR-0020 with one slot left
free. Gym observed on Arris 0.11.1 that the overlapping bevels built a
Full-refused body and the following keyway raised `OpInternalError`.
The 0.12.0 frozen table records ten typed overlap refusals, including
`cam_000896_s20260505`. On the development wheel from `4aae6a23`, the
hash-checked cam and Gym reduction both build through the bore and
return `OpDegenerateError` at the two 1.51 chamfers, with the same rim
and face handles in each chamfer-only prefix and its full program.
The two 1.0 chamfers build on both stocks, and 1.1025, where the contacts
meet, is refused. The selection followed Arris retirement `2a0b178b` and
used wheel SHA-256
`37727e1dd2c4710bed8c0150455308f329780783e0123b23d94227ea2ccffeca`.

The Dec 5 Nightly remains the latest reviewed run. The real-part report
has zero kernel-row blockers, the CTC-02 drill-count disagreement and
seven named waits. C16 records the 38-part refusal histogram and 70 of
71 script stages built. Deferred consumer work includes four sprocket
timeouts on retry, two rounded-rim bounds cases and the tangent keyway,
as well as the 198 historical cross-hole verdicts, two gear-loft volume
deltas of −10.21% and −8.85%, and four CAD-Recode contact reductions.
[Nightly](BACKLOG.md#findings) ·
[C16 baselines](#c16--tangent-contact-face-arrangements) ·
[Tangent keyway replay](#benchcad-tangent-keyway) ·
[Cross-hole rescore](BACKLOG.md#benchcad-cross-hole-bounds-on-the-pinned-baseline)

### BenchCAD rounded-rim bounds

Selected 2026-12-06 beside the cycles under ADR-0020 with one plan slot
free. Both pinned cuts build, and the 0.13.0 replay puts their padded
boxes outside Gym's `1e-6` limit by the deltas below. The independent
end-cap and slot-edge extrema make the two query failures directly
testable.

**Done.** Both Gym reductions and both full programs meet the `1e-6`
padded bounds limit on all six sides and pass Full before and after
native read-back. Native body digests, topology and non-bounds measures
match the development baseline. The 42 C16 programs, 56 transverse-bore
pistons, three Gym lofts and 15 BenchCAD gear workers preserve their
accepted results. The full cam's non-bounds deltas remain open.
[Finding](BACKLOG.md#benchcad-rounded-rim-bounds) ·
[Reduction fixtures and replay report](../tests/fixtures/query/benchcad-rounded-rim-bounds/README.md)

| Pinned program | Baseline maximum padded-side delta vs Open CASCADE | Certified maximum padded-side delta vs Open CASCADE |
| --- | ---: | ---: |
| `cam_001007_s20260505` | `0.0004627821772632914` | `2.000e-7` |
| `spacer_ring_002522_s20260505` | `0.014908626857035756` | `1.010e-7` |

Dec 5 Nightly `47510597776` remains the latest listed main run and the
contiguous review marker. Its real-part survey has 146 agreements and
seven mutual refusals across 27 parts, zero kernel-row blockers, the
CTC-02 drill-count disagreement and seven named waits. The C16
continuity record covers the 38-part refusal histogram and 70 built
script stages out of 71, with one shell refusal. The sprocket replay
completed all 120 executions on its tested host. Deferred consumer work
includes the tangent keyway, 198 historical cross-hole verdicts, the two
gear-loft volume deltas of −10.21% and −8.85%, four CAD-Recode contact
reductions and the full cam's non-bounds deltas.
[Nightly review](BACKLOG.md#findings) ·
[C16 baselines](#c16--tangent-contact-face-arrangements) ·
[Tangent keyway](#benchcad-tangent-keyway)

### BenchCAD sprocket body-check profiling

Selected 2026-12-06 beside the cycles under ADR-0020 with one plan slot
free. At the historical 30 s program deadline, 29 of 58 keyway sprockets
timed out while the full corpus was running. Four still timed out on the
eight-worker retry (`009108`, `009154`, `011623`, `013358`). The prefix of
`009154` through the second union took 28.52 s including body read and
checks. Its bore prefix and full program timed out in the body worker.
An isolated full run completed in 29.60 s. The pinned oracle reports one
solid with 6,491 faces for the full program.

Gym's Arris 0.12.0 replay recorded 55 x86-64 and 28 aarch64 timeouts
at 30 s. All 55 affected stems completed at 240 s on both architectures.
The published 0.13.0 replay also reports zero BenchCAD timeouts at
240 s. In its four-worker probe, `011623` and `013358` each took about
31 s on x86-64 and 46 s on aarch64.

**Done.** All 120 executions of the five-program x86-64 slice complete
on the published and pinned development wheels. The tightest margin at
30 s is 2.275 s with four workers. Construction takes the largest share
of elapsed time. The internal Full check accounts for over 99% of native
read time on the four keyway sprockets. If deadline misses recur, measure
reuse of the native read's Full report in the body worker.
[Replay report](../tests/fixtures/regression/benchcad-sprocket-body-check.md) ·
[Gym deadline evidence](https://github.com/arris-labs/arris-gym/blob/40556060e28b91b6b678492731cb5837d4cbcdd0/docs/adr/0030-c2-fidelity-replays-committed-oracle-reports.md#evidence) ·
[Gym release replay](https://github.com/arris-labs/arris-gym/blob/40556060e28b91b6b678492731cb5837d4cbcdd0/docs/reports/arris-0.13.0.md#c2-benchcad-candidate-execution)

The Dec 5 Nightly `47510597776` is the latest listed main run and the
contiguous review marker. Its 27 real-part surveys had zero kernel-row
blockers, the CTC-02 drill-count disagreement and seven named waits.
C16's refusal histogram covers 38 parts and the script corpus built 70
of 71 stages, with one shell refusal. Deferred consumer work includes
two rounded-rim bounds cases, the tangent keyway, 198 historical
cross-hole verdicts, the two gear-loft volume deltas of −10.21% and
−8.85%, and four CAD-Recode contact reductions.
[Nightly review](BACKLOG.md#findings) ·
[C16 baselines](#c16--tangent-contact-face-arrangements) ·
[Tangent keyway replay](#benchcad-tangent-keyway)

### BenchCAD tangent keyway

Selected 2026-12-06 beside the cycles under ADR-0020 with one plan slot
free. Gym's constructed gear reduction recorded a dangling section on
the top chamfer rim in Arris 0.11.1 and a successful build in 0.12.0.
On the development wheel from `71215b8d`, the pinned `y = 2.5` program
and the longer `y = 3.0` control each build one genus-one shell and
pass Full with zero violations and unchecked rows before and after
native read-back. The tangent result's volume is `3857.7170803639833`
against the frozen oracle's `3857.7170803639747`. The matching fixture
hash and fixture path search found no associated row in the frozen
17,900-program BenchCAD baseline or the Gym 0.13.0 replay.

Verified 2026-12-06. The direct Python test and the release-wheel replay
in locked Gym each build one genus-one shell for the exact tangent keyway
and the 2.49, 2.51 and 3.0 controls. All four pass Full before and after
native read-back with zero violations and unchecked rows. The
largest relative volume and area deltas from Open CASCADE are
`2.48e-15` and `1.01e-14`, and the largest padded-side delta is
`2.00e-7`. All 42 C16 replay builds retain their verdicts and Full
native results.
[Fixture and replay evidence](../tests/fixtures/boolean/benchcad-tangent-keyway/README.md) ·
[Gym reduction](https://github.com/arris-labs/arris-gym/tree/abecaa23b8fc61ddcabf0a8d40d081c1c1f07e87/tests/fixtures/regression/cq-keyway-tangent-to-bore-chamfer-rim)

Dec 5 Nightly `47510597776` remains the latest listed main run and the
contiguous review marker. Its 27-part survey has 146 agreements, seven
mutual refusals, zero kernel-row blockers, the CTC-02 drill-count
disagreement and seven named waits. The C16 continuity baseline has
a 38-part refusal histogram and 70 built script stages out of 71, with
one shell refusal. Deferred work includes 198 historical cross-hole
verdicts, two helical gear-loft volume deltas of −10.21% and −8.85%, four
CAD-Recode contact reductions, the full cam's non-bounds deltas and the
newly measured keyway at the cylindrical bore wall (`y = 2.0`).
[Nightly review](BACKLOG.md#findings) ·
[C16 baselines](#c16--tangent-contact-face-arrangements) ·
[Bore wall finding](BACKLOG.md#keyway-tangent-to-the-cylindrical-bore-wall)

### BenchCAD bore-wall keyway

Selected 2026-12-06 beside the cycles under ADR-0020 with both plan slots
free before selection. The Gym reduction ending at `y = 2.0` fails in
0.13.0 and the development wheel from `71215b8d` with an arrangement turn
fault on `f22`. Open CASCADE builds the exact cut, and both kernels
build the 1.99 and 2.01 controls. A through cut on kernel-built chamfered
stock ranks first because the exact contact faults on otherwise usable
operands.
[Measured cut](BACKLOG.md#keyway-tangent-to-the-cylindrical-bore-wall)

Done 2026-12-06. The exact cone–plane conic orders the section rays
at the lower chamfer rim. The cut retains one far wall and both rim
vertices. The three pinned Gym programs each build a genus-one shell
and pass Full before and after native read-back. The largest relative
volume and area deltas from Open CASCADE are `4.654e-13` and
`2.583e-12`. The largest padded-side delta is `2.001e-7`. The C16
BenchCAD replay retains its 33 agreements and nine independently
accepted rows with Full native read-back. CAD-Recode retains its
938 builds and 30 typed refusals by source hash.
[Fixture and replay evidence](../tests/fixtures/boolean/benchcad-bore-wall-keyway/README.md) ·
[ADR-0134](adr/0134-an-exact-conic-orders-a-section-in-the-cone-chart.md)

Dec 5 Nightly `47510597776` remains the latest listed main run and the
contiguous review marker. Its 27-part survey records 146 agreements,
seven mutual refusals, zero kernel-row blockers, the CTC-02 drill-count
disagreement and seven named waits. The C16 baseline records the 38-part
refusal histogram and 70 built script stages out of 71, with one shell
refusal. Both plan slots are available. The 198 historical cross-hole
verdicts, helical gear-loft volume deltas of −10.21% and −8.85%, four
CAD-Recode contact reductions and the full cam's non-bounds deltas stay
deferred. The maintainer's C16 patch deferral stands.
[Nightly review](BACKLOG.md#findings) ·
[C16 baselines](#c16--tangent-contact-face-arrangements)

### CAD-Recode sketch contact 366

Selected 2026-12-06 beside the cycles under ADR-0020 with both plan slots
free before selection. On the `a2a9a327` wheel, the first subtractive
sketch query in `366` still refuses with `TangentContact`. The pinned
oracle gives the cut prefix one shell with two coedges per edge and the
interference operands a positive shared volume. This is the single
remaining audited sketch-contact row with that cut incidence.
[Reproduction and oracle evidence](BACKLOG.md#cad-recode-sketch-contacts-after-the-bottom-edge-cut-audit)

Done 2026-12-06. The pave model shares a common block between the
cylinder seam and the tangent planar corner. The interference query
reports positive shared volume with both containment flags false. The
common, cut prefix and full stem match Open CASCADE and pass Full after
native read-back. The 968-program CAD-Recode replay has 939 builds,
including 917 agreements and 22 unclassified outcomes, with 29 typed
refusals and zero checker failures, internal errors or timeouts. All
938 prior builds and their verdicts hold by stem and source hash. The
42 BenchCAD verdicts hold with Full after native read-back.
[Fixture and replay evidence](../tests/fixtures/boolean/cad-recode-sketch-contact-366/README.md#acceptance-replay) ·
[ADR-0135](adr/0135-share-a-cylinder-seam-with-a-tangent-planar-corner.md)

Dec 5 Nightly `47510597776` is the contiguous review marker at selection.
The real-part report has 146 agreements, seven mutual
refusals, zero kernel-row blockers, the CTC-02 drill-count disagreement
and seven named waits. The C16 histogram covers 38 parts and the script
corpus builds 70 of 71 stages, with one `SurfaceCollapses`. At selection,
CAD-Recode had 938 builds, 916 agreements, 22 unclassified rows and
30 typed refusals. BenchCAD retained all 42 C16 verdicts.
[Nightly review](BACKLOG.md#findings) ·
[C16 baselines](#c16--tangent-contact-face-arrangements) ·
[Consumer replay at selection](../tests/fixtures/boolean/benchcad-bore-wall-keyway/README.md)

Defer the other three measured CAD-Recode contacts (`71`, `317`, `394`),
198 historical cross-hole verdicts, the two helical gear-loft volume
deltas (−10.21% and −8.85%) and the full cam's non-bounds deltas. Both
plan slots are available. The maintainer's C16 patch deferral stands.

### CAD-Recode sketch contact 394

Selected 2026-12-06 beside the cycles under ADR-0020 with both slots
free before selection. The `0aff9ab9` wheel still refuses the
subtractive rectangle's interference query. The pinned cut oracle has
two closed shells with two coedge uses per shell along the shared
ruling. This gives a bounded closure test for the separate-lump
contract after 366 restored a one-shell result.
[Reproduction and oracle evidence](BACKLOG.md#cad-recode-sketch-contacts-after-the-bottom-edge-cut-audit)

Done 2026-12-06. An axial join and the transverse planar corner share
a common block. The interference query reports the common's positive
volume with both containment flags false. The cut preserves two
touching lumps with independently owned copies of the contact ruling.
The common, cut, prefix and full stem agree with Open CASCADE and pass
Full live and after native read-back. The CAD-Recode replay builds 940
programs, including 918 agreements and 22 unclassified outcomes, with
28 typed refusals and zero checker failures, internal errors or timeouts.
All 42 BenchCAD verdicts and Full native reports hold.
[Fixture and replay evidence](../tests/fixtures/boolean/cad-recode-sketch-contact-394/README.md#acceptance-replay) ·
[ADR-0136](adr/0136-share-the-axial-join-of-two-cylinder-trims.md)

The CAD-Recode baseline has 939 builds, 917 agreements, 22 unclassified
rows and 29 typed refusals. BenchCAD retains all 42 C16 verdicts. The C16
histogram covers 38 parts and the script corpus builds 70 of 71 stages.
The in-progress Dec 6 Nightly's real-part report has 139 agreements
and seven mutual refusals across 26 completed surveys, with the CTC-02
timeout and seven named waits. Dec 5 remains the contiguous review marker.
[366 replay](../tests/fixtures/boolean/cad-recode-sketch-contact-366/README.md#c16-continuity) ·
[C16 baselines](#c16--tangent-contact-face-arrangements) ·
[Nightly review](BACKLOG.md#findings)

Defer stems 71 and 317, whose audited shells have edges with more than
two uses within a shell, along with the 198 historical cross-hole verdicts,
the two helical gear-loft volume deltas (−10.21% and −8.85%) and the full
cam's non-bounds deltas. Both plan slots are available. The C16 patch
release stays deferred.

### CAD-Recode sketch contact 71

Selected beside the cycles under ADR-0020 with both slots free. Its first
refusal followed the same query path as stems 366 and 394.

Done. The interference query and public common share the ruling at the
plane-cylinder joins and return the oracle overlap. The common passes Full
live and after native read-back. The exact cut returns `NonManifold (+e49)`
because four coedges meet at one edge and both caps reconnect the material
sectors in one lump. Both signed offsets build and pass Full. The separate
stem 317 union is covered by the joined-pin fixture below.
[Fixture and replay evidence](../tests/fixtures/regression/cad-recode-sketch-contact-71/README.md#acceptance-replay) ·
[Shared ruling](adr/0137-share-the-ruling-of-two-plane-cylinder-joins.md)

The retirement replay builds 940 of 968 CAD-Recode programs,
with 918 agreements, 22 unclassified outcomes and 28 typed refusals.
All 42 BenchCAD verdicts hold after Full native read-back. The C16
histogram covers 38 parts and the script corpus builds 70 of 71
stages, with one shell refusal. Dec 6 Nightly has zero kernel-row
blockers in 26 completed part surveys and repeats the CTC-02 timeout
and seven waits. Dec 5 remains the contiguous review marker.
[394 continuity replay](../tests/fixtures/boolean/cad-recode-sketch-contact-394/README.md#c16-continuity) ·
[C16 baselines](#c16--tangent-contact-face-arrangements) ·
[Nightly review](BACKLOG.md#findings)

Defer the 198 historical cross-hole verdicts, two helical gear-loft
volume deltas (−10.21% and −8.85%), and the full cam's non-bounds
deltas. The repeated Nightly first-boss section refusal and differential
count disagreements remain open. Both plan slots are free. The C16
patch release stays deferred.

### CAD-Recode sketch contact 317

Selected beside the cycles under ADR-0020 with both slots free. The
reviewed 71 replay preserves 940 of 968 CAD-Recode builds and all 42
BenchCAD verdicts. Stem 317 still refuses at its second union on
`+v44` and `+v45`. Both operands build separately, and the oracle's
larger shell has four multiple-use rulings around the cylinder in the
square hole.
[Prefix audit](../tests/fixtures/boolean/tangent-sketch-cut-from-bottom/README.md#cad-recode-prefix-audit) ·
[71 replay baseline](../tests/fixtures/regression/cad-recode-sketch-contact-71/README.md#acceptance-replay)

Done. The exact union returns `NonManifold (+v44, +v45)` from the
inherited-contact check. The bridge connects the pin and walls through
ordinary two-use edges. The reconstructed boundary has four four-use
rulings in one shell, and its upper and lower vertex links require
different pairings. The boundary cannot close under S2. Both signed
radius offsets agree with Open CASCADE and pass Full live and after
native read-back. The replay preserves 940 of 968 CAD-Recode builds
with 918 agreements, 22 unclassified outcomes and 28 typed refusals.
All 42 BenchCAD verdicts and Full native read-back results hold.
[Fixture and replay evidence](../tests/fixtures/regression/cad-recode-sketch-contact-317/README.md#acceptance-replay)

The C16 refusal histogram covers 38 parts and the script corpus builds
70 of 71 stages, with one shell refusal. Dec 6 Nightly is fully reviewed
and has zero kernel-row blockers across the 26 completed part surveys.
It repeats the CTC-02 AP242 survey timeout and seven waits. The late
reports repeat known signatures, including two oblique-chain draws
with undecided S5 pairs.
[C16 baselines](#c16--tangent-contact-face-arrangements) ·
[Nightly review](BACKLOG.md#findings)

Defer 198 historical cross-hole verdicts, the two helical gear-loft volume
deltas (−10.21% and −8.85%), and the full cam's non-bounds deltas. The
Nightly first-boss section refusal and differential count disagreements
remain open. Both plan slots are free. The C16 patch release
stays deferred.

### BenchCAD cross-hole bounds rescore

Selected 2026-12-06 beside C16 under ADR-0020 with both slots free.
The Arris 0.12.0 BenchCAD table records 198 successful builds with
`arris_bug` bounds verdicts. The C15 opening replay measured the
same 126 clevis pins and 72 shaft collars after native read-back.
All six tight bounds sides met the `1e-6` absolute limit for every
program, with a maximum delta of `1.24e-7`. The rescore checks that
result on the current wheel and resolves each historical verdict
under Gym's existing measure rules. Four additional collars first
listed under this fixture in the Gym 0.13.0 table are outside the
historical slice.
[Pinned cross-hole evidence](BACKLOG.md#benchcad-cross-hole-bounds-on-the-pinned-baseline)

**Status: done 2026-12-07.** All 198 builds pass Full after native
read-back with zero violations and zero unchecked rows. Both boxes
meet the `1e-6` limit on all six sides. The largest absolute tight
delta is `1.236316977681895e-7`. Both scoring passes return 198
`unclassified` outcomes. Volume and normalized centroid exceed Gym's
limits for every row, and area exceeds its limit for 197. No checked
independent reference matches both the stem and source hash of these
programs. All 42 C16 verdicts and native body digests hold.
[Replay evidence](../tests/fixtures/query/tight-bounds-cross-hole/README.md)

At selection, the reviewed Dec 6 main Nightly run `47637956723`
had 26 completed part surveys with zero kernel-row blockers, the
recurring CTC-02 AP242 survey timeout and seven waits. The C16
histogram covered 38 parts and the script corpus built 70 of 71
stages, with one shell refusal. The contact 317 replay preserved all
42 BenchCAD verdicts and 940 CAD-Recode builds.
[Nightly review](BACKLOG.md#findings) ·
[C16 baselines](#c16--tangent-contact-face-arrangements) ·
[Contact 317 continuity](../tests/fixtures/regression/cad-recode-sketch-contact-317/README.md#acceptance-replay)

Defer the two gear-loft volume deltas of −10.21% and −8.85%, the full
cam's relative volume and area deltas of approximately 0.001505 and
0.003129 and its centroid and face-count differences, and the known
Nightly first-boss section refusal and differential count disagreements.
The C16 patch release stays deferred.
[Gear loft measurements](../tests/fixtures/loft/benchcad-gear-loft-validation.md) ·
[Cam measure differences](BACKLOG.md#benchcad-rounded-rim-bounds)

### BenchCAD helical gear loft fidelity

**Status: done 2026-12-08.** Both pinned prefixes match the CadQuery
volumes, centroids, padded bounds and adaptive areas using polygon
correspondence and explicit smooth loft section parameters. Both pass
Full before and after native read-back with deterministic provenance.
All ten fresh prefix workers complete within 30 s at 512 MiB each.
Gym scores both prefixes as unclassified against the frozen areas.
[Correspondence rule](adr/0139-pair-parallel-polygon-loft-sections-before-interpolation.md) ·
[Prefix and runtime evidence](../tests/fixtures/loft/benchcad-helical-gear-fidelity/README.md)

All 93 guarded three-section programs time out under the stock 30 s
deadline with the diagnostic adapter. The first audit records 44 deadlines
in the program worker and 49 in the body worker. At retirement five of
the body-worker deadlines move to the program worker. Reproductions reach
face selection, native read-back, Full and measurement. The 42 C16 BenchCAD
verdicts and native body digests, all 940 CAD-Recode builds, all 15
drawing-order workers and the three stock Gym lofts match the pinned
baselines.

Selected 2026-12-07 beside C16 under ADR-0020 with both slots free.
The drawing-order gear prefixes differ from CadQuery by −10.21% and
−8.85% in volume despite meeting the padded bounds limit. Gym's frozen
census provides 93 valid oracle rows at matching source hashes.

The Dec 7 in-progress Nightly completed 27 part surveys with zero
kernel-row blockers and the recurring CTC-02 drill-count difference.
The C16 refusal histogram covers 38 parts. Its script corpus built 70
of 71 stages, with one shell refusal.
[Nightly review](BACKLOG.md#findings) ·
[C16 baselines](#c16--tangent-contact-face-arrangements) ·
[Contact 317 continuity](../tests/fixtures/regression/cad-recode-sketch-contact-317/README.md#acceptance-replay)

Defer the helical worker deadlines, the frozen area scoring discrepancy
and Gym admission. The guard still covers 93 three-section helical
programs, 189 bevel programs and 110 two-section helical programs.
The 198 cross-hole measure verdicts and the full cam's relative volume
and area gaps of approximately 0.001505 and 0.003129 remain open. The
Nightly tangent refusals and count disagreements remain open. The recurring
split-side chamfer Full violation is recorded for the free slot. The C16
patch release remains deferred.
[Cross-hole replay](#benchcad-cross-hole-bounds-rescore) ·
[Cam measure differences](BACKLOG.md#benchcad-rounded-rim-bounds)

### Split-side chamfer Full validation

**Status: done 2026-12-08 beside C16.** The walked chamfer checks for a wall
excursion between sampled trim crossings when the contact ends meet that
loop. It refuses the Dec 7 split cap at `0.04970` and `0.05` with
`BlendTooLarge` naming its edge and wall. The nearby `0.04965` control
matches the Open CASCADE fixture and passes Full live and after native
read-back in both cap charts. NX's default offset leaves the wall
contact above the far cap at all three distances. The native contact
measurements show where its construction differs from Arris's chord.
[Fixture and independent comparison](../tests/fixtures/blend/split-side-chamfer-full/README.md)

The Dec 5 and Nov 30 chunks pass. The Dec 7 chunk reaches a separate
undecided fillet pair. The reviewed wheel preserves all 42 BenchCAD
verdicts and native body digests and all 940 CAD-Recode builds.
[Remaining fillet finding](BACKLOG.md#split-side-of-a-body-is-not-an-operand-clean-at-full)

Selected 2026-12-08 with both plan slots free.
Dec 7 Nightly repeats the positive-side chamfer that returns a body with
a self-crossing face loop and an intersection away from shared edges.
Dec 5 and Nov 30 recorded the same pair of Full rows on positive-side
chamfers. The Dec 7 JUnit shrinks the case to a plain cylinder and one
split-cap rim edge. ADR-0020 gives this returned-body defect priority:
the split side passes Full as an operand, and its chamfer must produce
valid geometry or give a geometrically justified typed refusal.
[Split-side finding](BACKLOG.md#split-side-of-a-body-is-not-an-operand-clean-at-full)

The completed Dec 7 review covers all 13 JUnit reports. The 27 real-part
surveys completed 153 stages with zero kernel-row blockers, the CTC-02
drill-count disagreement and seven named waits. The C16 histogram spans
38 parts, and the script corpus built 70 of 71 stages with one shell
refusal. Carry forward the 42 BenchCAD verdicts and native body digests
and the 940 CAD-Recode builds.
[Nightly review](BACKLOG.md#findings) ·
[C16 baselines](#c16--tangent-contact-face-arrangements)

Defer the 93 helical deadlines, the 198 unclassified cross-hole measure
outcomes, and the pending Gym thin-box checker and same-domain cleanup
reports. The thin-box case is at the oracle's minimum admitted width.
Same-domain cleanup affects selection for a joined rim chamfer even
though the split cylinder agrees in measures. The C16 patch release
decision remains deferred.
[Helical replay](#benchcad-helical-gear-loft-fidelity) ·
[Cross-hole replay](#benchcad-cross-hole-bounds-rescore)

### Thin-box checker

**Done.** Gym's pinned box at the oracle's first admitted width passes
Full live and after native read-back with zero violations or unchecked
rows. The six face areas and tight bounds, body measures, topology and
box-role provenance agree with the stored reference and closed form.
L4 uses the shorter side of exactly closed planar chart rectangles
and retains the cylindrical seam-strip admission and typed refusal.
The exact chart threshold and the adjacent smaller float still fail.
Gym passes all five attempts using the locked fixture and the isolated
scorer patch that supplies the expected shell count and genus.
[Checker decision and fixture](adr/0140-use-the-shorter-side-of-an-exact-planar-chart-rectangle.md) ·
[Pinned Gym fixture](https://github.com/arris-labs/arris-gym/tree/5fb13d145d4638c548a1451ba285faf1da2336a9/tests/fixtures/regression/arris-box-oracle-minimum)

All 42 BenchCAD native digests and Full read-back reports match the
split-side baseline. CAD-Recode reproduces all 968 frozen oracle rows,
with 940 builds, 28 typed refusals and zero checker failures,
internal errors or timeouts.

The review is contiguous through Dec 9. The 38-part C16 histogram and
70 of 71 script stages remain the last shared checkpoint. Dec 9 reports
zero kernel-row blockers in 26 completed part surveys plus the CTC-02
AP242 survey timeout. One slot stays open for findings or structural
work. The latest sweep and split-side fillet recurrences and the Dec 8
turned-end E8 remain tracked with exact replays in Findings.
[Nightly findings](BACKLOG.md#findings) ·
[C16 checkpoint](#c16--tangent-contact-face-arrangements)

Deferred consumer work includes the split cylinder with five native
faces versus four after oracle cleanup, the three-circle Venturi loft
with a 0.456% volume gap, 93 guarded helical deadlines and 198
unclassified cross-hole measure outcomes.
[Same-domain cleanup](#same-domain-body-unification) ·
[Tilted loft](#tilted-circle-venturi-loft) ·
[Helical replay](#benchcad-helical-gear-loft-fidelity) ·
[Cross-hole replay](#benchcad-cross-hole-bounds-rescore)

### Same-domain body unification

**Done.** Explicit same-domain unification replaces Gym's two cylindrical
faces with one and joins both cap arcs. Cleanup returns one solid and one
genus-zero shell with four faces and zero Euler residual. The positive-X
cap arc and chord chamfer together, and the second cut keeps one cylindrical
wall whose two axial rulings chamfer directly. The cleanup, cut and both
chamfers match locked CadQuery measures and bounds and pass Full live and
after native read-back with zero violations or unchecked rows. All 15 Gym
attempts pass using the same wheel that preserves all 42 BenchCAD verdicts
and native Full reports and all 968 CAD-Recode verdicts, including 940 builds.
[Admission decision](adr/0141-unify-same-domain-circular-cylinder-trims.md) ·
[Fixture and replay](../tests/fixtures/boolean/gym-split-cylinder/README.md)

The C16 shared histogram covers 38 parts and the script corpus builds
70 of 71 stages, with one shell refusal. Dec 10 Nightly's available
real-part report covers 27 parts and 153 battery stages with zero
kernel-row blockers and a recurring CTC-02 AP242 drill count mismatch.
Its differential reports one new probe disagreement across 1,000 draws.
The contiguous review stays at Dec 9 while Dec 10 runs. Both plan slots
are available for findings or structural work.
[C16 checkpoint](#c16--tangent-contact-face-arrangements) ·
[Nightly review](BACKLOG.md#findings)

The unfiltered chamfer on the same body, the Venturi loft's 0.456% volume
gap, 93 guarded helical deadlines and 198 unclassified cross-hole
measure outcomes remain deferred. The named breadth-and-speed cycle
still holds general same-domain merging.
[Unfiltered blend](https://github.com/arris-labs/arris-gym/tree/31d3eefd02a87e1dfeed4af522d5e6aacbc499ea/tests/fixtures/regression/cq-solid-clean-unfiltered-blend) ·
[Tilted loft](#tilted-circle-venturi-loft) ·
[Helical replay](#benchcad-helical-gear-loft-fidelity) ·
[Cross-hole replay](#benchcad-cross-hole-bounds-rescore)

### Differential binary-cut classification

**Done.** Open CASCADE first returns `In` on the unposed ellipse prism.
The saved probe lies beyond the upper cap in each fuse operand's local
frame, so it is outside their union and the cut. The fixture requires
Arris `Outside` live and after native read-back, and both cap controls
agree with the oracle. The Dec 10 replay reports one known oracle
disagreement at case 237 and retains the three existing exclusions.
The fixed-seed replay has 722 agreements and zero exclusions. Both
replays pass. All 42 BenchCAD verdicts, native digests and Full
reports hold, as do all 968 CAD-Recode verdicts, including 940 builds.
The reviewed source is `99c5ec23`.
[Fixture and replay](../tests/fixtures/boolean/differential-binary-cut-classification/README.md) ·
[Nightly review](BACKLOG.md#dec-10-binary-cut-probe)

The latest script baseline builds 70 of 71 stages, with one shell
refusal. Dec 10 real-part coverage reports zero kernel-row blockers
across 153 stages, with the recurring CTC-02 drill-count disagreement.
Both plan slots are free. The November multi-tool probe, the Venturi
loft's 0.456% volume gap, 93 guarded helical deadlines and 198
unclassified cross-hole measure outcomes remain open.
[C16 acceptance](#c16--tangent-contact-face-arrangements) ·
[Multi-tool probe](BACKLOG.md#differential-multi-tool-probe-classifies-out-instead-of-in) ·
[Tilted loft](#tilted-circle-venturi-loft) ·
[Helical replay](#benchcad-helical-gear-loft-fidelity) ·
[Cross-hole replay](#benchcad-cross-hole-bounds-rescore)

### Tilted-circle Venturi loft

**Done 2026-12-11.** Python's bounded refinement certifies the closed
biquadratic side through its lifted trims and interior extrema. With the
oracle-derived middle section parameter, all six padded sides agree with
Open CASCADE within 1.004 × 10⁻⁷ at Gym's 1 × 10⁻⁶ limit. The skin
certifies in 73 steps of its 96-step limit. The explicit loft, default
loft and two-circle control each pass Full live and after native
read-back with their pinned hashes. The same wheel preserves all 42
BenchCAD verdicts, native hashes and Full reports, and all 968
CAD-Recode verdicts, including 940 builds. The reviewed source is
`0c31d36d`.
[Fixture and replay](../tests/fixtures/query/gym-tilted-circle-loft/README.md) ·
[Bounds decision](adr/0130-certify-bounded-refinement-of-the-python-tolerance-envelope.md#closed-biquadratic-loft-sides)

Selected 2026-12-11. The recovered middle parameter already reduced the
volume and tight bounds gaps, while the padded box still differed by
0.0195904. The locked three-circle prefix isolates the excess on a single
loft side and provides an oracle for the remaining measure differences.
[Gym 0.14.0 replay](https://github.com/arris-labs/arris-gym/blob/dd7df8d1463d7de1773d2d70abee8090736f9c51/docs/reports/arris-0.14.0.md#three-section-luna-prefix)

The 38-part C16 histogram and 70 of 71 built script stages remain the
shared baseline. The completed Dec 10 Nightly has zero kernel-row
blockers across 153 battery stages, the CTC-02 drill-count disagreement
and seven named waits. The binary-cut replay accounts for its new
differential disagreement. The recurring blend Full and extrema
findings remain open, with both plan slots free.
[C16 acceptance](#c16--tangent-contact-face-arrangements) ·
[Nightly review](BACKLOG.md#findings)

The eight-section outer loft's 0.151% volume gap, 93 guarded helical
deadlines, two filleted collars with outward gaps of 3.73 × 10⁻⁴ and
1.01 × 10⁻³, and 11 loose-box propeller verdicts remain deferred. Gym's
0.14.0 replay classifies 126 clevis pins and 74 shaft collars as
`occt_wrong` against independent integrals, updating the earlier
cross-hole rescore evidence.
[Gym BenchCAD rescore](https://github.com/arris-labs/arris-gym/blob/dd7df8d1463d7de1773d2d70abee8090736f9c51/docs/reports/arris-0.14.0.md#benchcad) ·
[Helical replay](#benchcad-helical-gear-loft-fidelity) ·
[Cross-hole replay](#benchcad-cross-hole-bounds-rescore)

Gym still scores the frozen Luna prediction as `unsupported_api` at
`Solid.makeLoft`. On the explicit prefix, Open CASCADE's default GProp
accounts for most of the frozen volume and centroid deltas. Independent
integration gives relative volume and area
gaps of 3.92 × 10⁻⁹ and 2.71 × 10⁻⁹, and a normalized centroid distance
of 9.45 × 10⁻¹⁰. The Z first-moment difference lies within the integration
allowance.
[Measure error budget](../tests/fixtures/query/gym-tilted-circle-loft/README.md#measure-error-budget) ·
[Remaining Venturi gaps](BACKLOG.md#tilted-venturi-loft-measures-and-admission)

### Split-side fillet Full validation

**Status: done 2026-12-11 beside C16.** The Dec 10 split rim
returns `BlendTooLarge` at `0.035` and `0.05`, naming the overreaching
rim arc and cylindrical wall. The exact rolling-ball limit is
`0.034894831338601`. Radius `0.0348` passes Full live and after native
read-back in both cap charts. NX also refuses `0.05` and builds the
control. Open CASCADE builds the control and reports an invalid solid
at `0.05`.
[Wall contact evidence](../tests/fixtures/blend/split-side-fillet-full/README.md) ·
[Reach decision](adr/0062-a-blend-with-no-closed-form-is-a-walked-stripe.md)

The Dec 7 posed-cylinder fillet and both Dec 10 seam reductions pass
Full live and after native read-back. The NURBS marcher bounds the
singular-point search to each surface's parameter limits in open
directions, retaining the shared trimmed isocurve as a boundary meeting. A shared-edge pair with an
interior crossing still reports `FacesIntersect`.
[Seam evidence](../tests/fixtures/blend/split-cap-fillet-seam/README.md) ·
[Marcher decision](adr/0068-the-section-of-two-nurbs-surfaces-is-marched-between-certified-seeds.md)

All four pinned Nightly chunks pass. The reviewed source `00640e42`
preserves all 42 BenchCAD verdicts and native body digests, including Full
read-back and the independent sprocket comparison. It preserves all 968
CAD-Recode verdicts, including 940 builds and 28 typed refusals. Independent
split-side signatures keep their Nightly keys.
[Consumer continuity](../tests/fixtures/blend/split-side-fillet-full/README.md#candidate-acceptance) ·
[Remaining split-side findings](BACKLOG.md#split-side-of-a-body-is-not-an-operand-clean-at-full)

Selected 2026-12-11 beside C16 for the Dec 10 L5 and S5 returned-body
violations and recurrent undecided NURBS pairs. A fillet on the
checker-valid split operand must return a valid body or a geometrically
justified refusal under ADR-0020.

The Nightly marker remains at Dec 10, the latest completed run on
main. The 38-part refusal histogram and 70 of 71 built script stages
remain the shared baseline. The latest real-parts report has zero
kernel-row blockers across 153 stages, the CTC-02 drill-count
disagreement and seven named waits. The consumer deferrals remain
the 93 guarded helical deadlines, the outer Venturi loft's 0.151%
volume gap, the two filleted collars' outward bounds gaps of
3.73 × 10⁻⁴ and 1.01 × 10⁻³, and 11 loose-box propeller verdicts.
[Nightly review](BACKLOG.md#findings) ·
[C16 acceptance](#c16--tangent-contact-face-arrangements) ·
[Consumer evidence](#tilted-circle-venturi-loft)

### Agent reading paths

Selected 2026-12-12 beside C16. BACKLOG and ROADMAP account for 86%
of growth across the four design and selection files since C16 close
(including the pending selection). Use the side slot for
[shorter selection reads](plans/selection-docs.md). Split-side Full
failures retain priority for kernel work. Dec 11 reports zero kernel
blockers in 153 stages, alongside the 38-part histogram and 70/71
script baseline. Defer the 93 gear timeouts and 0.151% Venturi volume
gap with the [other measured deferrals](#tilted-circle-venturi-loft).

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

**The lean gate** (ADR-0032, ADR-0078 and ADR-0085). A code commit runs the
static checks in the pre-commit hook. Its doctests and path-scoped
`fast` tests run after the commit on its own tree (`tools/verify.sh`).
A push requires a verified tip. Plan retirement, cycle close and
release can reuse a green full gate on the same code.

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
2.5 s of wall clock per recipe cold. The fast verification runs 16 cases
over what a commit reaches, the full gate 256 and CI 1000, all on the
fixed seed. In `nightly.yml` the date seeds each property. Shards have a
3600 s budget and a 5000-case ceiling (ADR-0086), split across 12 jobs
with a 350-minute limit,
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
million with none. A fifth, `body_read`, runs `body::read` on any bytes
and `body::from_json` on UTF-8 input, seeded from the guard's files. Each
path checks Full validation on success, byte-identical model rollback
on a typed refusal and identical answers on repeated input.

**The first-party binding.** Code-first and agent-driven modelling is one
of the consumers `SEED.md` §1 names, and a binding in this repository is
how that consumer exists before an application is written on top of it.
**Landed (2026-10-02):** `crates/arris-py`, a thin 1:1 layer above the
facade (ADR-0034), published to PyPI as `arris` in lockstep from the same
`v*` tag. It binds the operations with cancel, budget and Ctrl-C, profiles,
measures, the checker's report, adjacency walks, tessellation as mesh
bytes, and STEP, body bytes, native, STL and OBJ. Errors are typed
exceptions and a handle carries its model. The first PyPI release
shipped 2026-11-16 in C12. The wheel is prebuilt for Linux x86_64 and aarch64, macOS arm64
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
Each cycle takes its number when approved and opened. At the shared
checkpoint, the maintainer considers pilot continuation and opening
another cycle as separate decisions (ADR-0020, ADR-0117).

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
