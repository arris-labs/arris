# Backlog

One line per raw idea. Picking one up means `/idea` (needs thinking) or
`/plan` (obvious); the line is removed then — as is a line a roadmap cycle
has committed to, which now lives in `docs/ROADMAP.md` instead. Rejected
ideas keep one line below with the reason, so the same idea is not
re-brainstormed. A *measured* defect is not a raw idea: it goes under
[Findings](#findings) below, in the fixed shape, with the number that
reproduces it.

- Gym CadQuery adapter: support the `cq.Plane` call used after the Matched Sol phone-stand upright union. The fuse passes Full and the unsupported call keeps the prediction unpaired. [Replay evidence](../tests/fixtures/boolean/fuse-box-upright-rear-edge/README.md#frozen-predictions-and-scoring)
- Compare the face-piece boundary key against the full generated edge origins when a boolean section is shared. ADR-0009 describes all boundary origins, while the key currently uses the owner pair for a shared section. Seek an ordering regression before changing the key.
- GitHub setup for outside contributions (ADR-0091). Create `full-ci`, protect `main` from force pushes and deletion, and confirm the two CI tiers on PR #2 after its changelog conflict is resolved.
- Exercise the ADR-0112 plane and drill seam in a multi-tool cut where a third candidate falls outside the certified seam neighborhood. Check whether proximity merging can connect the two labeled incidences through that candidate.
- A cheaper `FaceDomain` for a many-faced B-spline part: building the classifier for NIST FTC-07's first solid (269 faces) takes about 0.29 s of the 0.39 s that `classify_points` takes for 10,648 points (release), almost all of it sampling the faces' B-spline pcurves at the model's tolerance (`Piece::sample`, 10^5 points a face) and indexing the polygons (`SideIndex::new`); the 10,648 classifications are 0.1 s. A lazy domain, a coarser sampling for the box only, or a sampler that walks a knot span once would each cut it; `classify_points`' 0.15 s bar was relaxed to 0.6 s on that account
- The blend's other functions past 150 lines that the refactor review did not name: `walked::spine` 296, `ends::face_end` 244, `ring::face_end_of` 214, `corner::corner_sphere` 190, `ends::fan_end` 189, `ring::blend_surface` 177, `miter::read_miter` 175, `miter::miter_curve` 154; `rolled_of` and `add_run_over` stay. Also small leftovers of `blend-phases`: `stripe.rs`'s `unsupported` closure and method build one error and `StripePair::of` takes a `&dyn Fn` only for it, `junction.rs`'s `kink_exits` writes `blend_refusal(TangentChain)` inline, `ring.rs`'s `ContactPlacement` recomputes `open` in three phases, three `stripe_*` functions in `build/entities.rs` lack doc comments, and `super::super::ends` paths want a `use`
- `.githooks/*` runs the whole `fast` profile, though only the shell tests the static half already runs read it: place it (ADR-0085)
- Verification robustness (verify-after-commit review): the runner's pid in `post-commit` assumes `setsid` execs rather than forks (absent on macOS), and a crashed `running` file can hang `--status` on a reused pid, so a per-sha `flock` held by the runner is the fix; a stale `arris-verify/next` after an aborted commit can let `post-commit` record a stale `pass`; an inline `pass` tests the working tree, unstaged edits included
- A stale build in the main `target/` reddened the full gate at d398a43b (2026-11-04, C11's close): `multi_tool_prop::two_skins_adjoining_on_a_slid_seam_junction_are_decided` (S5? f26 against f27, NURBS, in 1.1 s) and `split_prop::a_side_is_an_operand_of_every_operation` shards 0, 1, 3 failed there, the same test passed in `target/verify` (13 s) on the same tree and rustc 1.99.0, and after `cargo clean -p arris-math -p arris-geom -p arris-topo -p arris-check -p arris-ops -p arris-debug` the whole gate passed; not attributed (an incremental artefact cargo reused, cause unknown). If it recurs, keep the bad `target/` for a diff of the two test binaries before cleaning, and consider `CARGO_INCREMENTAL=0` for `tools/full-gate.sh`
- Verification resources (verify-after-commit review): the 20G/24G bound is unmeasured and the hook's 48G plus 24G exceeds the 61 GiB machine; `target/verify` is about 53G with /home at 85%; `hook-flow-test` and `verify-test` assert on wall-clock sleeps and are flaky under load, and CI runs neither
- `pre-push` checks tips only, so commits behind a pushed tip can be red; "`main` always green" means every pushed tip (verify-after-commit review)
- A time breakdown per plan (agent, gate, CI, human) in `/retro`'s session digest, from the transcripts
- Another harness's tier table in `.agents/tiers.md` and its conductor, a driver script that starts the harness's command line once per step on the tier's model, when one first runs a plan here (development-throughput idea)
- Two plans at once in two worktrees, once verify-after-commit has run a cycle and its memory numbers are in: the hook's lock is per worktree, so they would compete for memory, not queue (development-throughput idea)
- `/retire` runs the full gate while the docs are edited, and a review's hard fix lands after it with only the fast hook; the gate's scope has no unit name, so its `MemoryPeak` cannot be read to check the 48G bound (development-throughput review)
- Two `unwrap_or` fallbacks the `unwrap_or` read could not justify by reading, no input reproduces either: `trace_torus.rs` takes vanishing order `0` when no patch ends at the edge's `v0` (`along` empty), and `check.rs`'s seam `PeriodMismatch` reports `period: 0.0` when neither direction is periodic. Find a case or prove each unreachable
- `crates/arris/tests/docs_refs.rs` reads any hyphenated word before `step N` as a retired plan's slug, so prose like "two-step 3" would trip it; clean today, an allow-list when it first does
- The other 14 script-corpus parts on `arris.build` (`build.py` beside each `part.py`), after the first four showed the layer's line counts and models' sizes (`corpus/README.md`).
- Sheet values in `arris.build` (a face or a shell as an operand, thicken's input): the layer holds solids only, with sheet bodies waiting on the boolean's sheet operands.
- `Selection.untagged()` (the faces no tag names yet): the showcase and three corpus ports each write the same helper to tag what an operation made (modelling-layer step 8); and `created_by` finds nothing after a `fuse`, whose record does not name its tool's own faces
- `opt-level = 3` for the test profile: measured 1.35× (139 s → 99 s on four corpus tests, 148 s → 109 s on a `twin_prop` shard) against slower builds (plans/hook-gate-speed, ADR-0066). Hook split, 2026-10-31 replay of five code commits: its nextest stage (compile, link and run together) is 20–485 s, the largest stage; this item acts there, so it ranks with the relink line below (verify-after-commit step 1)
- The `arris-debug` split: a light testkit above topo, a corpus crate and the renderer, so the crate (3.5× its size at the kernel-seams review) stops linking into every lower crate's test build; its own idea and ADR with a layer row, after a measured relink time (the `refactor-after-c10` review)
- The 116 s relink of the test binaries after a lower-crate change is now the larger half of a small hook; an idea if it stays so (plans/hook-gate-speed, ADR-0066). The 2026-10-31 hook split cannot see the relink apart from the test compile it sits in (the nextest stage, 20–485 s on five commits), so the measured order of D's items is: this and `opt-level` inside that stage first, `real_nist_ftc_07` not in the hook at all (verify-after-commit step 1)
- Three `PipeElbow` outcomes in `crates/arris-ops/tests/tolerance_band.txt` (Radius +4 under fuse, common and cut: a torus against a cylinder, 4 units of tolerance band) went from `generic`/`flush` to `INTERNAL Geometry(the section of the torus surface and the cylinde)` when the libm switch moved a last digit (plans/libm-everywhere step 5); the section of those two surfaces is ulp-sensitive there, and its seven band neighbours already fail the same way. Blessed as the record; shrink it to a `regression/` fixture and fix the section
- Point-contact copying exposed six tolerance-band faults previously masked by `NonManifold`. A rod tilted in its bore and a pipe shifted away from its elbow leave an edge with one use (`regression/band-tilted-rod-fuse-open-edge`, `regression/band-tilted-rod-common-open-edge`, `regression/band-elbow-pipe-fuse-open-edge`). Two cuboids tilted across a shared edge leave crossing shells (`regression/band-tilted-edge-boxes-fuse-overlap`). Repair the face selection and split at these near-coincident boundaries.
- Faces tangent along a shared edge, such as two cylinders meeting along a ruling that is also a seam, can have tied radial directions. The boolean refuses such a shared edge as `NonManifold` (ADR-0090).
- Contact edges that reach the boolean split with incomplete common blocks. A triangular void touching the convex edge of its host box reports `TangentContact` during face splitting. Three asymmetric wedges sharing an edge can report a missing common block or reach the face splitter's `TangentContact`, depending on operand order. Complete the common blocks before building the face arrangements (ADR-0090).
- Nightly [38126162322](https://github.com/arris-labs/arris/actions/runs/38126162322) (commit `a83751b`, seed `71ff362cc834012beccbd071531ecf289dbacc8ad66c1c61138ddf5afb204c19`, 5000 property cases, 1000 differential): the differential's case 222 disagrees with Open CASCADE on counts (shrunk: Arris 16 vertices, 24 edges, 10 faces against 14, 22, 10; `volume_rel` 0.124 in the printed fixture), and in `workspace-rest` three properties failed: `a_random_line_crosses_a_quadric_where_its_distance_changes_sign` (a line against a cone of half angle 1.388, "no sign change at the crossing t = -3295933"), `a_cone_keeps_its_axis_and_half_angle_and_grows_by_d_over_cos` (aborted, "Too many global rejects") and `a_written_body_reads_back_as_itself::shard_0` (a ball cut by a cylinder reads back with "L4 f1: hole loop 0 lies outside every outer loop"); none panics, none is shrunk to a fixture yet
- The differential's case 18 on the 10-14 nightly (run 38529547057, commit `cd10106`, seed `cf1ac2a9beae735e35b1444074ecd7837d84c90c6d23124248f8d68577b96438`, 1000 differential cases) classifies a probe point differently from Open CASCADE: shrunk in 47 candidates, probe `o1-x--in` at (-6.5695, -1.0920, -3.4704) is Out for Arris and In for the oracle; no panic, not replayed on a later commit (C10's close)
- Global self-intersection of a sweep: a path that comes back through its own tube. The local fold is refused (`SweepReason::SweepFolds`); the global case is left to the checker's face-pair test, and Open CASCADE does not detect it either (sweep non-goal)
- A NURBS segment in a `Profile` (`ProfileSegment` has lines, arcs and elliptic arcs only), so a swept or revolved outline cannot be a spline
- A point as a loft's end section (a cone or dome tip), guide rails, and end tangency for a loft: ADR-0065 refuses a point section and has no rail or tangent input; picked up when a consumer asks
- Loft review leftovers (2026-10-17): a closed loft whose last section equals its first is not refused as `Coincident` (only consecutive sections are compared); `KNOT_COINCIDENCE`, `WEIGHT_COINCIDENCE` and the exact-span sample counts are private constants outside `arris-math`; `interpolate_skin`'s singularity test is an exact `== 0.0` pivot, so near-equal parameters give a garbage surface rather than a refusal; cap orientation in `flow` reads the mean displacement of loop 0, untested for an S-shaped loft; `kind_of` has no test for a clockwise circle section against a counter-clockwise one
- BenchCAD helical worker deadlines: all 93 diagnostic three-section programs time out in two audits. The program and body worker counts are 44 and 49 in the first audit, then 49 and 44 at retirement. Reduce the cost in face selection, native read-back, Full and measurement using the saved reproductions. [Deadline traces](../tests/fixtures/loft/benchcad-helical-gear-fidelity/README.md#tracing-the-deadlines)
- BenchCAD helical frozen area and Gym admission: both pinned prefixes match adaptive CadQuery areas, and 004294 retains the frozen area gap at the first loft. Admission awaits a Gym scoring decision and completions within the existing worker limits. [Pinned area evidence](../tests/fixtures/loft/benchcad-helical-gear-fidelity/README.md#area-integration)
- Python padded bounds: add a ruled NURBS control on each side of the near-degree-elevated candidate threshold (ADR-0130). The gear exercises admitted rulings within rounding and the planar controls straddle the tolerance.
- Python padded bounds: add a checker-valid non-ruled skin outside the closed biquadratic eligibility conditions and check its conservative box (ADR-0130).
- Check the padded outer wall and body with the unequal-tolerance transverse-bore control. The control checks the rims and bore wall, and the default-tolerance reduction checks the remaining boxes (ADR-0130).
- If BenchCAD sprocket deadline misses recur, measure reuse of the native read's Full report in the body worker on the affected host and worker setting. [Profiling evidence](../tests/fixtures/regression/benchcad-sprocket-body-check.md#recommendation)
- Frame laws beyond rotation-minimising and fixed binormal: Frenet, a guide rail, an auxiliary surface, a twist or scale law (ADR-0063, decision 2); picked up when a consumer asks
- A ray through a sphere's pole or a cone's apex is refused by `ray_fire` as `QueryReason::Singular`, since the surface has no normal there; the hit could carry the limit normal (the cone's axis side, the sphere's radial direction) — add it when a consumer's pick lands on one (C8 ray-fire step 7 finding; no `query/` fixture ray goes through one)
- Cone–cone off a common axis, cone–elliptic cylinder, elliptic cylinder–elliptic cylinder not parallel, and a NURBS surface against any analytic surface but a plane or a sphere are refused by `extrema_surface_surface` (and a curve against a NURBS surface's interior by `extrema_curve_surface`): none reduces below three unknowns, so the pairs need a certified solver in three or four unknowns; add it when a corpus shows the refusal (minimum-distance steps 3 and 4, ADR-0054 §4)
- A minimum of the distance at a knot where a NURBS edge or surface is only C⁰ is a kink, no stationary pair, so `extrema_*` do not report it; the distance recursion has to treat such a knot as a vertex (minimum-distance step 7)
- `real_nist_ftc_07` takes about 16 minutes in the default profile (959 s on 2026-10-10, the same before minimum-distance; ADR-0032 measured 163 s), so one test is most of the full gate's wall time: find which pass slowed (the ray-fire commits and C7 are the suspects) or move it to the nightly set (minimum-distance retirement finding). The pre-commit hook never runs it: the `fast` profile excludes `real_*` (`.config/nextest.toml`), so it costs a code commit nothing and weighs on the full gate only (verify-after-commit step 1)
- Split by a surface other than a plane, by a face of the body, or by another body, and a split's pieces kept as one compound (the roadmap's C7 out-of-scope, split-by-plane)
- Split of a sheet: a face split by a curve, a surface trimmed by a plane (the healing cycle's sheet bodies; split-by-plane non-goal)
- Promote `regression/box-edge-touching-split` and add a `section` assertion for the same plane. For a 10-cube touched along an edge by `x − y = 10`, public `split` returns `NoCrossing` and `section` returns `None` in both the C15 release and C16 checkpoint wheels. The ignored Rust split fixture passes on C16 (planar-section step 2 finding).
- Bless and promote `regression/cylinder-rim-touching-split` and add coverage of its `section`. The plane `x + z = 2` crosses a cylinder of radius 3 and touches its top at `(−3, 0, 5)`. Both the C15 release and C16 checkpoint wheels build the two sides and report a section area of `35.6054452765236`. The C16 Rust split replay reaches the missing dump after its checker and oracle stages (planar-section step 7 finding).
- `section` takes solids only; a sheet, a shell or a wire body is `NotSolid` (planar-section non-goal)
- Second moments of a section (`I_x`, `I_y`, `J`, the engineering section properties): area and centroid only today (planar-section non-goal)
- Many parallel sections in one decomposition (a slicer, a stack of drawing views): each `section` runs its own pave; 20 sections of the real tier's largest part (nist-ctc-04, 517 faces) took 21.9 s in a release build, about 1.1 s each (planar-section step 7)
- The round (arc) join at an outward convex edge of `offset_faces`, and at a concave edge of an inward `shell` (a convex one of an outward), which meet sharp today (ADR-0048 §2, ADR-0049): add it when a fixture or a consumer asks.
- `offset_faces` keeps a filleted pocket wall's floor dragged with it (the tangent chain is transitive); a press-pull that keeps the floor and re-blends the fillet at its old radius is the blend's, if a consumer asks (ADR-0048 §6).
- An `offset_faces` that changes topology (a face vanishing and its neighbours meeting, a degree-four vertex splitting into an edge) is refused as `Vanishes` or `VertexSplits`; the global arrangement (the idea's option B) is raised only if the real-part corpus asks.
- The Python binding's mesh does not carry the kernel's per-corner normals and (u, v) block (`MeshRequest::with_corners`, ADR-0012), which a renderer wants; bind it, and `vt`/`vn` in the OBJ writer with it (python-binding step 9)
- `topo::Model` has no public iteration of its bodies, so Python cannot list the bodies of a model read by `Model.from_native`; add the kernel API and `Model.bodies()` (python-binding step 10)
- `Imported.translated()` raises when the written record names entities outside the body (a boolean's inputs): import those entities too, or take an `IdMap` for them, so a cut's whole record crosses models (python-binding step 10)
- The STEP product tree as Python values is read-only: `step.write_products` has no binding, so an assembly cannot be written from Python (python-binding step 10)
- Python wheels for musllinux, Windows arm64, 32-bit targets and Python builds without abi3: each is one line in the `wheels.yml` matrix, if someone asks (ADR-0034)
- CI pins: `PyO3/maturin-action` has no `maturin-version` and `uvx twine` is unpinned, so release builds follow whatever is current; pin both and bump deliberately (plans/python-wheels review)
- A typed lineage value (`Provenance::lineage(output)`, a tree down to `Role`s), if a second consumer asks for one rather than walking the record itself (ADR-0009 alternative)
- Two tolerance fractions are named constants in `arris-geom` (`SECTION_FIT_FRACTION`, `PCURVE_SINGULAR_BAND`), where `.agents/rules/kernel.md` and DATA-MODEL §Tolerances ask for `arris-math`: move them, or let the rule name the crate whose algorithm owns the constant (C4 close drift review)
- `region2` as public API over `Curve2`, with exact predicates, so a consumer's sketcher shades exactly the regions `extrude` accepts; weigh against the backlog's narrowing of `pub` internals (plugin-cad-consumer-asks A5)
- Branch per plan with a PR at retire, a ruleset on `main` requiring CI (the maintainer bypassing it for release commits), `CONTRIBUTING.md`, and a job that lets prose-only PRs skip the heavy CI jobs: once a second writer commits, an outside contributor or two agents at once (branch-per-plan-and-changelog, option A; ADR-0027)
- `polyhedron` in the measuring harness's random recipes (`prop::recipe` and the differential), so a consumer's own topology is an operand of the random booleans and blends too, not only of the committed `build/` fixtures (consumer-roles non-goal)
- A `no_std`-friendly `arris-math`, if an embedded or wasm consumer ever wants it
- NURBS degree elevation as a primitive edit (data-model §NURBS names it; no C1 step needs it — knot insertion is enough for M1's fitting)
- Knot insertion on a periodic NURBS that keeps the wrap: today the result's knots no longer imply a period and it extrapolates outside its domain (data-model §NURBS); needed once a periodic curve from STEP is edited
- S5's coincident-surface arm tests face overlap on a grid of interior points carried through 3D, so an overlap thinner than the grid spacing passes; an exact (u, v) region intersection replaces it once a boolean can produce such faces (M4 finding candidate). Reviewed at M4 step 10: the boolean's exact overlap test is the (u, v) arrangement in `arris-ops`, above `arris-check`, so S5 cannot call it; the exact test for the checker is a polygon–polygon overlap in `region2` (segment crossings plus one containment), still to write
- The checker's L5 (`full.rs`, loops that intersect) asks `Polygon2::self_intersections` and `intersections` for every crossing pair only to test for one, and a ring whose segments all meet makes that quadratic in memory: a body read from bytes the `body_read` fuzz target mutated allocates 4 GiB (`crates/arris-io/tests/body.rs`, ignored). An early-exit `any` form of the sweep is the fix (body-bytes step 8 finding)
- `TriMesh::push_position` casts the position count to `u32` with no bound, so a mesh past four billion vertices wraps silently instead of returning a typed error (M3 finding, confirmed by the kernel-seams review)
- `obj::write` offsets each mesh's `f` indices by a running `u32` total of the positions and corners before it, so several meshes past four billion vertices together overflow it (a panic in debug, a wrap in release) though each fits alone; a typed `MeshWriteError` as binary STL's count has (C2 close-cycle drift review)
- The tessellation property test measures a NURBS face's mesh deviation against a closed form only (`crates/arris-mesh/tests/tessellate.rs` skips `project` for `SurfaceKind::Nurbs`), covering the analytic kinds and one hand-built saddle; `Surface::project` onto a NURBS surface exists since the reader (ADR-0025), so the deviation can be measured by projection on any NURBS face, the exact `to_nurbs` twins and read files' B-spline faces included (M3 finding)
- Open CASCADE's own STEP of a crescent cap writes two `VERTEX_POINT`s at the point where its outer bound and hole touch, where its shape has one, and its own reader heals them into one; Arris's reader keeps a vertex per `VERTEX_POINT`, so its reading is valid and measures right but has two more vertices than the oracle's shape: merge a face's coincident vertex instances within their tolerances — `boolean/fuse-cylinder-tangent-inside` holds it as `occt_step_counts_differ` (tangency-faults step 2 finding). The sewing is considered in `docs/ideas/sew-step-crescent-vertices.md`. Where one loop arrives at one of the two and leaves at the other, as the crescent wall of `boolean/fuse-end-disc-tangent-to-wall` does, the reader refuses the loop as open: `regression/fuse-end-disc-tangent-to-wall-occt-step` (step 5)
- A whole sphere bounded by one `VERTEX_LOOP` and no seam, as Open CASCADE writes the sphere of a cut-out void, is refused by the STEP reader ("a VERTEX_LOOP beside other than one EDGE_LOOP"): map it to the seamed sphere Arris builds — `shell/sphere-closed-in` and `-out` hold it as `occt_step_refused` (shell step 4 finding)
- The STEP reader gives an edge of the two-rim collar two uses in the same direction. Open CASCADE reads the same file as one genus-1 solid. The desired read is held by `regression/benchcad-shaft-collar-two-rims-occt-step`.
- The STEP reader rebuilds a cap circle's pcurve across the planar end trim when Open CASCADE places the circle's end at the bar corner. Full reports L5 on the cap. The desired read is held by [the second tangent boss STEP regression](../tests/fixtures/regression/fuse-tangent-boss-second-union-occt-step/fixture.json).
- Faceted B-reps (`FACETED_BREP`, the tessellated entities) in STEP are refused as `Refusal::Unsupported`, until a faceted body kind exists and the real-part histogram ranks it (ADR-0025 §2): faceted solids in 1 part (FTC-08's `-tg`, 2)
- Blends on face pairs outside ADR-0007's table that C6 left (the cone against a plane, a cylinder or a cone along a coaxial circle, and a sphere or a torus against a coaxial plane, cylinder or cone along a parallel, are built, ADR-0036): the elliptic cylinder against anything (a torus against a cylinder or a plane off its axis and a cylinder against a sphere are walked stripes since nurbs-face-blend, ADR-0062); the first consumer's old backend blends some of these, so its side-by-side run will find them as regressions (ADR-0017). At C6's close the fetched tier's `fillet` column holds 2 parts of 27, both the NURBS cycle's (CTC-01's crossing cylinders, STC-07's NURBS surface); the committed tier's 5 of 11 are a cylinder pair 1, cylinder against sphere 1, `TangentChain` 1 (FTC-06 at C6's close; convex overhang tips now build, ADR-0079), `BlendTooLarge` 1 (FTC-08, which Open CASCADE refuses too) and 1 NURBS (docs/ROADMAP.md §C6)
- Variable-radius blends, and blends over blends (a fillet whose edge lies on an earlier blend's face beyond the chain, corner and miter cases C6 built): left by C6, for the first consumer or real part that asks
- The concave overhang tip's fitted cap: FTC-06's 8 concave requests (4 tangent chains), which Open CASCADE builds with degree 8 x 8 caps up to 1.14 from any torus, are `TangentChain` here; the exact torus cut changes the volume by 1.0325 against its 0.9953 (`regression/nist-ftc-06-concave-overhang-fillet`, ignored; ADR-0079 step 3 amendment)
- A second oracle's record for FTC-06's 11 cusps Open CASCADE builds invalid: Arris can build checker-green bodies, but their measures have no accepted oracle yet (ADR-0073; the exact overhang-tip construction is ADR-0079)
- The chamfer along the crease where two equal-radius cylinders whose axes meet cross (NIST CTC-01) is an `EllipticCylinder`, which `Surface` has, and waits for a consumer to ask; the fillet is built since nurbs-face-blend step 9b, a walked stripe that narrows to a pole at the vertex where the cylinders turn tangent (`blend/nist-ctc-01-crossing-cylinders-crease-fillet`)
- A cusp whose two edges are both blended, other than two circular arcs, or an arc and a line, of one sense filleted or chamfered under a plane (built as the mutual trim, ADR-0084): two lines or mixed senses stay `TangentChain` (`regression/cusp-corner-*`, ADR-0042 §6). The cusp pair census (`real_parts --cusp-pairs`, `-committed`; cusp-corner-patch step 8) finds 16 pairs in the fetched tier's AP242 parts (CTC-04 4, FTC-06 8, STC-06 4; the committed tier's 12 are CTC-04 and FTC-06), every one an overhang tip with its walls on either side, still `TangentChain` at the battery's radius: no real part has a both-edges cusp of a plane wall, so the join is held by its fixtures and properties only
- The cusp pair census does not yet say whether each overhang-tip pair is convex or concave: a convex pair is the candidate for the mutual trim under a non-plane wall, a concave one is the fitted cap of the line on FTC-06 above (`real_parts --cusp-pairs`, cusp-corner-patch step 8)
- The cusp closure fixtures `cusp-corner-crescent-{chamfer,fillet}-{box-cut,split-top,split-oblique}` (and the chamfer second-blend) still carry the 5e-9 volume and inertia tolerance of the cut-on-the-section reason, measured only for the oblique split: measure each and tighten to the smallest round value that passes, as the spandrel and the fillet second-blend were.
- An S-bend (inflection) chain, where a blended edge's next edge turns the other way through a tangent vertex: no part in either tier has one (the census of `cusp-run-out` step 1 named all 21 of FTC-06's chain ends cusps), so it waits for a consumer to ask
- A cusp's node `Q` matched within `tol.linear`: the cut's trace ends its branch where the stripe and the next wall come within `tol.linear` of tangency, which at a node lies along the branch from the closed-form `Q` by more than the distance to it across, so in some poses of a wide fillet (0.74 of the wall's height) the branch's end misses `Q` by a hair past `tol.linear` and the end is `Unsupported`; Open CASCADE builds it, and so does Arris at rest. The fix decides how a trim point at a node is matched to the branch's end (ADR-0042 §4), which is a tolerance decision for its own plan (`regression/cusp-small-arc-wide-fillet`, cusp-run-out step 4 finding)
- A cusp corner fillet whose big arc's torus is a spindle (`r > big / 2`, crescent big 1.5, small 0.45, h 1.78, both top arcs at 0.84, 0.8 of ADR-0084 §5′'s bound): it builds, at the mutual trim's volume to 4e-11, but `Full` leaves the plane against that torus undecided (S5, "not decided"); a single-edge fillet of that arc is refused, a chamfer is decided (`cusp_corner::a_cusp_corner_fillet_with_a_spindle_torus_is_decided`, ignored, cusp-corner-patch step 7 finding)
- A cusp corner fillet in some poses: the line's cylinder against the arc's torus, or two tori, is refused `Unsupported` (no closed form) and builds at rest, turned alone, moved alone and chamfered, so rigid-motion covariance fails; the same root as the line above, the trim point at a node matched within `tol.linear` to the traced section's end (`cusp_corner::a_cusp_corner_fillet_in_a_pose_that_failed_builds`, ignored; found by `cusp_corner::cusp_corner_fillets_are_the_mutual_trim`, cusp-corner-patch step 7 finding)
- A loop with a cusp at a coarse chord: a face whose loop has two arcs tangent at a vertex fails to mesh at the fewest segments per turn (chord 0.2 and up on a plate with a crescent hole), its two arcs' polygons crossing near the cusp — `MeshError::Face` where a valid face must mesh at any chord; the render's coarse first pass meets it (`regression/crescent-hole-coarse-mesh`, cusp-run-out step 3 finding). `Profile::edges` validates on the same fewest-segment polygon, so a crescent profile whose small radius is not half its big one is refused as `SelfIntersecting` (`regression/cusp-profile-off-half`, cusp-run-out step 4 finding). ADR-0096 fixes the pinned near-seam cylinder cusp in the Full checker and the mesh. The near-seam property exclusion still needs a replay.
- The near-seam cylinder fuse agrees in memory with the closed-form volume `7.634070148223195`. Open CASCADE 8 measures `7.634061487980539` after reading the Arris STEP and also reports a smaller area. Isolate the discrepant trim or face integral in [the seam cusp regression](../tests/fixtures/regression/fuse-cylinder-tangent-inside-seam-cusp/fixture.json).
- Open CASCADE 8’s all-NURBS STEP conversion of the retainer plate union reads but reports L5 on caps f1 and f4. The analytic exports pass Full. Trace the rebuilt B-spline trims and their chord candidates in [the converted STEP regression](../tests/fixtures/regression/retainer-plate-arc-union-nurbs-step/fixture.json).
- A touch merged into a vertex a hair from it: a cylinder tangent inside another along a ruling 1e-12 to 1e-7 rad off both seams has the touch merged into the outer seam's vertex, where the section leaves 4e-9 rad off the rim's direction (the curvatures' difference times the distance to the true touch), past the angular tolerance that ties two directions and orders them by curvature, so the cap's arrangement orders them by angle and faults (`Split` Turn). The tie wants the angle the two curves turn through within the vertex's tolerance, not the angular tolerance alone (`regression/fuse-cylinder-tangent-inside-seam-hair`, tangency-faults step 10 finding)
- `offset_faces` of a fillet's face to a spindle torus (tube past the major radius): the seam's section on the plane through the axis is `Unsupported` (the shared-axis arm refuses a spindle's tube circles, horn-torus step 3), surfacing as an internal geometry fault where a spindle result of a built offset should be the section's band arcs (horn-torus step 7 finding)
- A blend of an edge off its face: an edge whose line lies 1.3e-7 off one of its planes in the file, inside the edge's tolerance and outside the face's, faults as `Internal(Geometry(NotOnSurface))` — the blend's curves are drawn on the face at the faces' tolerance, which the edge's should widen, or the construction should start from the edge projected onto both planes; NIST FTC-06's two such edges, shrunk to `regression/edge-off-its-plane-fillet` (C6 blend-pairs step 3 finding)
- A blend's output at a loosely written corner: NIST CTC-03's two plane-against-plane edges at (−232.41, 425.455, 77.154) and (−232.41, 59.990, 77.154), each filleted alone at r 0.889, return a body whose face fails the checker at L2 (a loop's pcurves jump 4.6e-7 in (u, v)) where the file's faces and edges are 1e-7 tolerant and Open CASCADE builds it; a release build does not check, so the survey's census counted them as built — `regression/nist-ctc-03-two-plane-edges-fillet-checker-fault` (blend-residue step 1 finding); NIST FTC-08's edge at (59.69, 30.48, 44.831) filleted alone at r 0.2721, a chain of three, fails the same way (two loops' pcurves jump 3.1e-7 and 2.4e-6) — `regression/nist-ftc-08-fillet-pcurve-jump-checker-fault` (blend-corners step 5 finding, from the census run with `paranoid`)
- A ruling blend chained over a ledge: the ogive bar's tip ruling, a cylinder against a cylinder below a step and a cylinder against a plane above, both edges filleted, meet at a vertex of five edges and are refused `Degenerate` ("the corner at the edge's end is one the closed forms do not cover") where Open CASCADE builds the chain; `regression/ogive-bar-step-chain-fillet` holds it (parallel-cylinder-blend step 5 finding)
- A chamfer's cone ending on a plane parallel to its axis and off it (an open arc's chamfer at a side face off the axis): the end is a hyperbola, exact as `plane_cone` writes it, which neither tracer takes, so the end stays `Unsupported` naming the cone and the plane where the fillet's torus there is traced (blend-residue step 6 finding)
- Edges written as B-splines where their faces meet in a circle or a line (a plane and a cylinder, two planes): the blend refuses them as `Unsupported` naming the curve, 287 edges in 5 parts at C6 blend-pairs step 3; the reader, or the blend from the faces' own intersection, could see the conic
- Free-edge sewing: faces that share no edge in a STEP file, matched by position and merged into one shell (`BRepBuilderAPI_Sewing` proper); no part of the corpus needs it, every surface model read so far is a one-face open shell (ADR-0058 §6)
- General shape fixing beyond gaps and orientation remains deferred, including small-edge and face removal and merging same-domain faces beyond the admitted circular cylinder trims ([ADR-0141](adr/0141-unify-same-domain-circular-cylinder-trims.md)).
- Sheet bodies as operands of the boolean, and wire bodies: a sheet's boolean is its own case (roadmap's C9 out-of-scope)
- The torus tracer's isolations to `Halving::LookAhead`, the halving the line–NURBS arm takes: under the old score a system linear in one variable is halved along the other to the bottom before it certifies (C8 ray-fire step 1); switching moves the last digits of six blessed dumps' traced curves, a `fixtures:` re-bless
- `CrowdedSingularity` on the NURBS twins of a cone against a plane square to its axis (the cone first) and of some sphere × cylinder poses, about 1 pair in 20 of `nurbs_nurbs_prop`'s draw and 3 of 192 booleans of `twin_prop` with both operands twinned (nurbs-nurbs-operands step 2): an uncertified box left of the cone's continuum in the seeds loop (`march/walk.rs`); `the_twins_of_a_cone_and_a_plane_and_of_a_sphere_and_a_cylinder_are_met` holds the answers, ignored
- A section across a NURBS crease: where a patch is only C0 (an interior knot of multiplicity at least its degree, a bilinear patch's every knot line), the section has a corner there, and `fit_branch` fits it smooth at its own parameter, refining toward the corner until `MAX_FIT_SPANS` (`FitError::Diverged`) — the fit wants the crossings as C0 breaks; `every_other_pair_is_unsupported` exempts a creased operand and `a_section_across_a_bilinear_patchs_knot_lines_is_fitted` holds the answer, ignored (CI at 1000 cases, 2026-10-21)
- The tilted Steinmetz pairs (two equal cylinders on crossing axes, in a pose that mixes the axes) both twinned are refused `TubeCircle` or `CrowdedSingularity` by the marcher: the loop condition vanishes on the rulings through the tangent points and `bernstein_n` halves the short parameters of 600-long twins to the bottom, never the long ones, so boxes far from any zero outgrow the front or come back uncertified (nurbs-nurbs-operands step 5; four halving rules tried broke `march_` tests); `the_tilted_twins_of_two_equal_cylinders_on_crossing_axes_meet_in_two_ellipses` holds the answer, ignored
- The twins of two circles tangent outside, in a general pose, meet at no distance-zero pair in `intersect_curves`: `extrema_curve_curve` misses a non-simple zero (`System::settle`); `two_circles_touching_outside_are_one_touch_as_their_twins_are` holds the answer, ignored
- The `intersect_surfaces` fuzz target on NURBS pairs found no crash in 1218 runs, but its slow units reach 819 s for one input (the 10-minute run took 6285 s), on analytic pairs with no twin and on twins alike: a walk or an isolation with no bound (`fuzz/artifacts/intersect_surfaces/slow-unit-*`; nurbs-nurbs-section step 9)
- A NURBS face flush with another surface over an area, refused by the intersector as `Unsupported` (a patch on which the other surface's implicit form vanishes throughout); the boolean's coincident arm is same-kind only (nurbs-analytic-section non-goal)
- A NURBS section that turns at a kink of a B-spline (a knot of `v` where it is only continuous), touches an edge of the domain and enters it there, crosses an edge at a corner, or meets isolines of both directions of the other surface at once (a face with a boundary edge of `u` and one of `v` on the other surface, `z = uv` on `z = 0`) is refused by name as a `SectionFault`; random B-splines were refused at 3 of 2457 poses (nurbs-analytic-section steps 3 and 4; a touch that does not enter the domain and a saddle on an edge are traced since nurbs-face-blend step 6)
- `Surface::project` misses a point of a kinked rational B-spline by 2.9e-6 (`tests/nurbs_project.rs`, ignored; nurbs-analytic-section step 3)
- The CTC-02 AP242 `box_cut` corpus run takes 176 s in the debug-optimised test profile (676 s before L4 decided on coarse polygons first and 256 s before S5 sampled a traced branch instead of fitting it; nurbs-nurbs-operands steps 1 and 3), and `drill_x` 125 s. The walk itself is not the cost: sampled, the run is the mesh's interior grid asking the face polygons' winding number point by point (~40 s, half of it the weld stage's face-by-face meshes), the flux integral (~22 s), the build (22 s) and the read (~16 s). Random NURBS patches traced against a plane still take minutes at 256 cases in the property tests, so `tests/nurbs.rs` no longer traces one
- S5 on two long NURBS neighbours costs minutes at `Full`: `sweep/sweep-thread`'s three flank pairs (three helix turns, a shared rail each) take 155 s each, 463 s of the fixture, and `sweep/sweep-thread-chamfer`'s chamfer against each flank 390 s before the marcher refuses it `UnresolvedTurning` (1207 s in all; both fixtures in the slow set). Where the marcher spends it is not yet sampled; the pairs meet only along their shared edge (nurbs-nurbs-operands step 7). The same cost made `twin_prop`'s `meridian_rows_blend_as_their_twins` shards 56 to 102 min each at 256 cases with both faces twinned in one case of two, past CI's job limit at 1000, so that row twins both in one case of 8 (the box and ruling rows keep one in two); restore it once S5 is cheap there; it is also why `twin_prop`'s `meridian_rows_blend_as_their_twins` runs a 32nd of the cases, and the fix lowers that cost (ADR-0024's 2026-10-21 amendment)
- `sweep_prop`'s `the_checker_is_green_or_the_sweep_is_a_named_refusal` and `a_swept_body_round_trips_through_step` cost about 40 s a case in debug builds (9,600 and 10,400 CPU-s at 256 cases, 2026-10-21), so each runs a 16th of the cases: find which pass of a random G1 sweep is the cost, and lower the cost when it is fixed (C10's close)
- B-spline edges where two analytic faces meet in a conic (a fillet's NURBS curve × plane or × cylinder: CTC-02 #14911, FTC-11 #1299, FTC-10 #6434): the blend asks `intersect_curve_surface` of a NURBS curve, which it takes, but the edge is a blend's, so it waits on the blend plan (nurbs-analytic-section step 1)
- A walked blend's surface takes 128 to 755 cubic spans along its spine at a quarter of the default tolerance (CTC-05's e256 755, a bicubic bump's S-shaped edge 558, a cylinder's twin about a circle twice its plane twin's): the balls as a function of the traced piece's parameter are only C¹, since the tracer's walked coordinate switches between arcs and rides the fitted offset's knots and a contact on a C² face kinks at its knots, so the skin converges at O(h²) where a smooth family gives O(h⁴); skinning by the edge's parameter in its normal planes took the bump to 213. A smooth guide for `v`, with the face's knot crossings as breaks, before the traced ends and the checker pay for the patches (nurbs-face-blend step 4)
- A fillet between a NURBS face and a coaxial cylinder, cone or sphere (a twinned cylinder against a cone or a sphere, whichever is the twin, the corner of a shoulder or a dome) is refused `Unsupported`: the two offsets' section is a circle about the shared axis, and ADR-0061's tracer reports its turning points as ones it cannot tell apart (`the section of the NURBS surface and the cylinder surface is degenerate`), or, for the cylinder's twin against a cone, finds no piece that holds the ends' balls. A chamfer there builds. `twin_prop`'s ignored `a_twinned_cylinder_fillets_against_a_cone` and `..._a_sphere` hold it, and the property rejects the pair (nurbs-face-blend step 8 finding)
- Open CASCADE's drill of CTC-02 AP242 e2 along its first principal axis removes half of what its own solid classifier finds inside the drill (69 676 mm³ against 145 600 ± 2 900 by 40 000 samples; Arris removes 143 792, and `common` of the same pair 143 792): the oracle is wrong and the part has no closed form, so `regression/nist-ctc-02-ap242-drill-x-nurbs-cylinder` stays ignored until a body the drill crosses can be held to an exact value (nurbs-analytic-section step 7); until a part fixture under `regression/` for it exists to wait on (`tools/real-parts.waits` takes only those), the fetched tier's survey exits 1 on that stage (nurbs-analytic-section step 9)
- The reader refuses Open CASCADE's own STEP of CTC-02 AP242 e2's box cut (`regression/nist-ctc-02-ap242-box-cut-nurbs-plane`): `#17219: the edge's end is at 0.3598 on its curve, not past its start at 0.4185`, an edge on a B-spline curve whose end parameter precedes its start; Arris's own result for the recipe is checker green and within the oracle's measures (nurbs-analytic-section step 7 finding)
- A lenient Part 21 reading of a string's lone `\` that starts no directive, which a file breaks the standard with and the parser refuses whole (D2MI `827-9999-904 rev c`, line 45 751) — the real-part histogram (ADR-0026 §5, 38 parts, docs/ROADMAP.md §C4): 1 part
- Offsets read from STEP (`OFFSET_SURFACE`, `OFFSET_CURVE_3D`) are refused as `Refusal::Offset`: an offset variant, or an exact form where the basis allows one, once the real-part histogram ranks it (ADR-0025 §2) — the real-part histogram (ADR-0026 §5, 38 parts, docs/ROADMAP.md §C4): none
- Composite curves and surfaces and curve-bounded surfaces in STEP (`COMPOSITE_CURVE` and its subtypes, `RECTANGULAR_COMPOSITE_SURFACE`, `CURVE_BOUNDED_SURFACE`) are refused as `Composite` and `CurveBounded`: split into their segments, or trimmed by their boundary, once the real-part histogram ranks them (ADR-0025 §2) — the real-part histogram (ADR-0026 §5, 38 parts, docs/ROADMAP.md §C4): none
- Prototype sharing: a body per product with its occurrences placing it, instead of one baked body per instance, if a consumer's assemblies are large enough that the copies cost (ADR-0033 non-goal)
- A STEP placement by `CARTESIAN_TRANSFORMATION_OPERATOR_3D` is refused as `Unsupported` for every solid below it: read the rigid ones (unit scale, orthonormal axes) once a file in the real-part corpus writes one — the real-part histogram (ADR-0026 §5, 38 parts, docs/ROADMAP.md §C4): none
- An ABC-dataset subset for the real-part corpus's fetched tier, filtered to models whose licence is confirmed: the Onshape grant covers a public document by a free-plan user after 2018-08-07, or one before it without a LICENSE tab, and ABC's metadata records neither the plan nor the tab. Needs a way to read both, for example through Onshape's API (ADR-0026 §2)
- Reading a real part's all-B-spline conversion takes minutes: Open CASCADE's `occt_step.py --nurbs` of FTC-06 cut by a speck, 150 faces, reads in 300 s, CTC-04's, 523 faces, in 520 s, against 1–13 s for the same parts' own files; the corpus skips that read-back for a recipe on a `step` operand. Profile it beside the fetched tier's 790 s and 900 s reads (ADR-0026, amendment of step 7)
- Reading back Open CASCADE's smooth loft is slow: `loft/loft-closed-torus-like`'s two read-back stages (plain and `--nurbs`) take 12 s each on Open CASCADE's B-spline approximation of the ring, against 4 s for everything else the fixture runs, and `loft/loft-duct` is about 22 s in all; profile it beside the line above (plans/loft step 5)
- The boolean's remaining hot passes are sequential: the edge-on-face hits of the pave model and the ray cast that classifies every piece (`classify_point`), plus the checker that runs after every operation in debug builds. `parallel` covers the face-pair intersections and the per-face splitting and buys 1.4× on the eight-cut bolt pattern; the hits are a candidate for the same treatment, and the classifier needs its ray casts to stay in a fixed order (M4 step 13 finding)
- Adaptive or curvature-driven mesh refinement beyond a chord tolerance, if a consumer's mesh sizes come out too coarse or too dense against `arris-mesh`'s uniform (u, v) grid (M3 non-goal)
- `interference` of a cone face against a cone face is refused as `OpUnsupportedError` (8.6% of the training harness's pairs: a cone-bearing body shifted by 0.03 to 0.3 of its diagonal; the frustum `polygon([(0, 0), (2, 0), (1, 3), (0, 3)])` revolved about y against itself moved 0.3 along x). Out of C12: the harness scores those pairs exactly by `classify_points` instead; a cycle that grows the cone–cone section in the boolean takes it
- A cone apex against the interior of a planar face is still `Unsupported` in `common` and `interference` (plane against the apex vertex). The two surfaces meet at a single `Crossing` point with no section edge, and the classifier's `On` sample has no transversal side. Open CASCADE reports point contact in both operand orders, held by `regression/interference-cone-apex-on-face`. The fix needs to distinguish contact at the trimmed apex from a crossing through a singular point (plans/interference step 3 finding).
- The boolean's isolated-touch retry is eligible when a surface pair has any isolated touch. The pair's touch can lie outside the trims or away from the original sample. The retry still requires a clear sample within the same piece and a certified side. A regression that exercises an unrelated `On` sample would establish whether eligibility also needs the touch coordinates (point-touch retirement review).
- Draft (faces tapered about a neutral plane or a parting line) and thicken (a sheet grown into a solid): the plugin CAD's A7 beside shell and offset, left out of the prismatic-features cycle (C7) by its scope; draft on planes stays analytic (a plane turned about a line), on a cylinder it is a cone (ADR-0047) — C10's side-slot line, unstarted at its close (2026-10-22) and at C11's (2026-11-04); the named cycle "the plugin CAD's remaining asks" with A5's `region2`, out of C12 at its re-scope (ADR-0020, amendment of 2026-11-16)
- Chamfers with two distances, or a distance and an angle (`BRepFilletAPI_MakeChamfer`'s other modes): `ops::chamfer` takes one distance measured on both faces (fillet-and-chamfer non-goal)
- A revolve of an elliptic profile segment, refused today as `SweepReason::EllipticRevolve` (ADR-0014): it needs a surface of revolution with an elliptic meridian — a variant or a `Nurbs` — and ellipse sections in the meridian arm's table (ADR-0008), with its own corpus; for the first consumer or corpus that revolves an ellipse (facade-swap step 3)
- A section of a horn or a spindle torus at its axis that the trace does not part: a plane holding the axis (the tube circles meet the axis point's collapsed row, `SectionFault::TubeCircle`; the shared-axis arm answers a horn's two circles and refuses a spindle's, which cross into the lemon) a surface crossing a horn along a tube circle (`TubeCircle`, the quotient by the circle double along the axis row) and one touching a horn's axis point alone, tangent to the axis (`TangentAlongCurve`) — one tangent along a tube circle, a horn blend's junction, is traced; a box cut through the middle of a filleted cylinder at a horn or spindle blend meets the first (horn-torus step 3 finding)
- F1's NURBS pcurve extent and turn checks are sampled. A narrow interior turn between samples may touch a torus pole undetected. Use a certified extent and turn bound for that case.
- Lumps stored on the `Body` entity and in the native format rather than derived by `arris_check::lumps`: every STEP write and corpus count of a multi-shell body re-runs B1's face-pair meeting test and ray casts, so storing becomes worth it once that shows up as a cost (multi-shell `⚠ OPEN` 3)
- Narrow `pub` internals: ops `boolean` interference types, topo `Staged*`/`RawInsert`/`CHUNK_SIZE`, geom tuning constants and `segments_intersect`/`interior_knots`, check `Report::with_*`; one export scheme per crate (kernel-seams review)
- A split rim's pairs that `split-rim-vertex` step 4 left without a fixture: a split concave cone's base (Open CASCADE refuses it, `not done`, though it builds the whole circle), a sphere against a cylinder or a cone and a cone against a torus (Open CASCADE writes no valid split operand: the sphere's pole breaks its closed-edge split, and no revolve of the other pair was drawn)
- A split pin's chamfer: Open CASCADE's volume of the split ring is 2.2e-4 below its own whole-circle chamfer, which Arris matches to 1.3e-7, so the fixture waits for a closed form with all four measures held under `analytic.measure_differs` (split-rim-vertex step 4 finding)
- A flush fan on a curved surface (pieces on one cylinder or sphere, `blend/flush-cylinder-pieces-vertex-blend`): refused as `VertexBlend` since flush-fan-end; Open CASCADE builds it
- Flush-fan loose ends (flush-fan-end review): no `blend/` fixture holds a three-piece end against Open CASCADE (the step and knuckle fixtures have two pieces; only the property exercises a middle piece); `blend/flush-fan-arc-past-its-wall` may refuse at the stripe, not the end; the census's `flush_fan` accepts opposed normals and a convex edge where the kernel refuses; `flush_fan_at`'s vertex-distance test is vacuous
- A blend whose vertex has a smooth, seam or collinear extra edge (`stc_06`, `stc_07`, the committed `ctc-04` smooth cylinder × plane 4): Open CASCADE builds 2 of the 37 asked on the fetched tier and the rest invalid or refuses, so it is tangent continuation's or the NURBS cycle's, not a fan; ftc-06's dihedral jump on a collinear run (a four-edge vertex whose second face changes, Open CASCADE builds none) is the NURBS cycle's too
- A miter where a plane–cylinder ruling blend meets another blend (a half disc's chord–arc edge and its chord's cap edge): the ruling blend's contact on the cylinder meets the sharp third edge — a circle — away from the other blend's contact, so the corner is two arcs — refused as `VertexBlend` since fillet-and-chamfer step 7; C6 left it (blend-miters)
- A chamfer of a plane–cylinder edge along a ruling is a walked NURBS surface (ruled, its control net planar), not the `Surface::Plane` that `ChFiKPart`'s is: the chord rule matches Open CASCADE to 9 digits (`blend/d-chord-edge-chamfer`), the exact plane through the contact line on the plane and the cylinder's ruling at the chord would keep the face analytic for the booleans (nurbs-face-blend step 7 finding)
- A fillet corner of three planes none of which is square to the other two (the corner where a cube's vertical edge meets an oblique cut, all three filleted): the sphere about the ball's centre is the same, but no frame puts every side on its equator or a meridian, so one side is a tilted great circle with a fitted pcurve on the sphere — refused as `VertexBlend` since fillet-and-chamfer step 9, while three chamfers there build. Its blocker is gone: `pcurve_on` fits a pcurve on a sphere over the projection since c3-conic-hits step 1, so what is left is the corner's own construction; the blend-network cycle's vertex blends
- The discretisation chord from the surface's speed over the face's (u, v) box (`Surface::speed_bounds`), not at the first pcurve's first point, before NURBS faces or blends on tori with a large R/r ratio (kernel-seams review)
- ADR-0005's ribbon flattening detects a ruled direction only through an infinite `chord_steps`, so a ruled NURBS never gets it: a `Surface::is_ruled(direction)` query (kernel-seams review)
- The workspace paths derived five ways into one `paths` module honouring `CARGO_TARGET_DIR` (kernel-seams review)
- S5 and B1 compare every face pair behind a box test: sort-and-sweep the boxes before the intersector (kernel-seams review)
- `Builder` kill operators and `Slots::len` are linear in the whole builder: a live slot count and an incremental edge-use index, once a blend runs local operators on large bodies (kernel-seams review)
- Mass properties that do not depend on where the body is: the boundary integral runs over each face's own fitted pcurves, which meet their neighbours' only within the edge's tolerance, so the gaps between them are measured at their distance from the origin — two crossing cylinders' common 108 from it has its centroid 4.6e-6 off the exact centre when the seam runs through a crossing vertex and 1.5e-7 at a generic turn, both 1.4e-10 at the origin, and the first is past `fitted_rel`'s bound. Measuring about a point of the body (its box centre) and moving the moments back is the likely fix; `mass_properties`' own accuracy claim and `fitted_rel`'s doc then change with it (plans/seam-parametrisation-faults step 6 finding)
- Open CASCADE's own STEP of a cylinder against a cone chamfered (`blend/turned-shoulder-chamfer`), a walked B-spline face, is refused by the reader as `RefusalKind::OpenLoop` in both the plain and the converted file (#145's bound #146 jumps in (u, v) at vertex #24, not along a singular row), named by `analytic.occt_step_refused`: whether the file's pcurves or the reader's singular-row rule is at fault is not classified (plans/c6-blend-pairs step 5 finding)
- Open CASCADE's own STEP of a plane against a torus filleted along a parallel (`blend/bead-root-fillet`, `blend/cut-torus-rims-fillet`), a walked blend of degree 2 by 14 with contacts of degree 14: the reader fits a contact's pcurve on it for about four minutes in a release build and refuses it as `RefusalKind::Pcurve` (the fit's normal equations singular) — `regression/bead-root-fillet-occt-step`; the blend fixtures skip the read by `analytic.occt_step_unread`. Both the time and the refusal are the reader's on a walked NURBS face, which a real part's file can carry as well (plans/c6-blend-pairs step 6 finding). Open CASCADE's walked blend of a NURBS cap against a cylinder is not read after 11 minutes either — `regression/nurbs-cap-cylinder-rim-fillet-occt-step` (nurbs-face-blend step 5b finding)
- Open CASCADE's STEP of a sphere cap converted to B-splines — a dome on a cylinder, its pole a vertex at the end of the seam with no degenerate edge — is refused by the reader as an unsupported entity, "a face of one loop wrapping a period, with no singular point on its side": the converted surface's collapsed pole row is not found as the singular row the loop closes on — `regression/dome-cap-nurbs-read-back`; `blend/dome-rim-fillet` names it by `analytic.occt_nurbs_refused` (plans/c6-blend-pairs step 6 finding)
- Two cones sharing an apex meet in up to four rulings through it, and the tracer refuses the pose as `SectionFault::SharedRuling`; a closed form (the rulings where the two cones' directions agree) when a consumer's cones meet so (quadric-intersection-curves step 5 finding)
- A section beside an apex or a pole is refused, not built (`BooleanReason::BesideSingularity`, ADR-0021; `regression/ball-beside-pole-slice-cut`): its pcurve turns `u` by up to π over a stretch as long as the miss, which `pcurve_on` fits and the (u, v) polygons do not resolve — `region2` cuts a piece evenly in its parameter by the *largest* second derivative anywhere on it, caps at 65536 segments, and reports a deviation bound larger than the face, so the split finds no interior point after tens of seconds (built from a miss of 1e-4 on a ball of radius 2, not at 1e-5). What lifts it: a segment count per knot span from that span's own curvature — the fit already halves its spans where `u` swings — and a chord converted to length where the pcurve is, not once per face at its first pcurve's first point, which on a sphere is a pole; both reach the checker's polygons, tessellation and `measure`, so it is a plan of its own with the measuring harness beside it (c3-conic-hits step 6 finding)
- The procedural `Curve::Intersection { surfaces, chart }` on the fitted section's spline as its chart, ADR-0018's upgrade path (option C): taken when a tripwire fires — a fixture whose tolerances grow through chained booleans across a fitted edge, or a consumer re-evaluating at a finer precision than the model was built at (ADR-0018)
- A section fit that reuses the tracer's samples across the face pairs on the same two surfaces: one region per boolean already makes their curves bit for bit the same, but each pair traces and fits again — if profiling asks (quadric-intersection-curves docs list)
- A loop of a torus section within about 1e-4 of a tube circle all the way round is `SectionFault::UnresolvedTurning`: the march follows graphs `v(u)` and that loop is a graph `u(v)`, so it needs a march along `v` as well, chosen per stretch. Measured on the 2 by 0.5 ring from one tolerance to 1e-4 off each of step 3's seven holder poses; clean from 1e-3 (c3-torus-pairs step 3 finding). Nearer the tube circle over a stretch only, the march does follow it in `u`, where one float of `u` moves the root up to 3e-6 along the circle: the fit is held to that stretch (`SectionBranch::distance`), but a turning point's cubic, matched to those steps, runs the branch up to 7e-7 along the section from its fit at the same parameter beside it, on both surfaces (a ring sliced 1.6e-6 off a meridian plane, c3-tolerance-apart step 5c finding)
- Two tube circles on the other surface with more of the section besides (an elliptic cylinder along a chord of the centre circle) is `SectionFault::TubeCircle`: the quotient by both factors has no closed form to walk, so the residual branches cannot be traced. Two circles with nothing else is returned (c3-torus-pairs step 3 finding)
- A cone off a tube-circle pose by less than the tolerance with its apex by the torus is `SectionFault::TubeCircle`: `Implicit::firmness`, the lower bound of `|∇F|` on the surface that holds the residual within `tol.linear` once the circle is divided out, has no bound by a cone's apex (c3-torus-pairs step 3 finding)
- The Villarceau circles of a bitangent plane come back as four fitted arms through two singular points, not as exact `Curve::Circle`s: a "bitangent within `tol.linear`" detector would have to stay consistent with the tracer's own singular-point rule, for one pose of measure zero (ADR-0019, c3-torus-pairs open question 2)
- The joint exclusion (`excluded_together`) runs for `N > 2` only; turning it on at `N = 2` is a measured change of its own: the 2-D isolations' box counts and dumps would move, so it wants the goldens re-recorded and a corpus run showing the saving (plans/one-bernstein, Q3)
- `PolyN::mul` (N >= 3) and `PolyN::mul_axiswise` (the 2-D isolations) are one product summed in two orders, last bits apart; `BernsteinAlgebra::mul` picks by `N == 2`. One order for every N is a measured change: re-record the N >= 3 goldens and check the `march`/`spline_nurbs` dumps hold (plans/one-bernstein step 2 and review)
- The oracle refuses a curved pcurve on a surface of linear extrusion by name: `measure.py`'s area of such a face is the Green contour integral of the basis arc length against `dv`, exact where the trim is rulings and arcs, and a boolean that cuts an elliptic cylinder with anything else — two crossing elliptic prisms, whose walls meet in two conics — has no oracle. It wants a quadrature of that integral along the pcurve, and Open CASCADE's own measurement of the same shape is 6e-4 (fixed order) to 1.2e-3 (adaptive) out, so the fixture cannot be checked against it either (c3-conic-hits step 4 finding)
- Two surfaces, a curve and a surface, or a point and a surface a hair off parallel, coincident or tangent have no verdict: two planes at an angle under the angular tolerance but apart, a circle or a line a hair off a plane, a vertex a hair off one, a plane a hair off tangent to a cylinder are `OpError::Unsupported`, and a torus section at a near-tangency is `Fault::Geometry` ("degenerate: tangent along a curve"), a cylinder is placed with a non-finite frame, an ellipse lands 1.2e-7 off its surfaces — where the band wants the flush or the generic body. 1236 of the band survey's 4312 failures, the faces level of c3-tolerance-apart's goal that none of its steps takes (`regression/flush-union-a-tolerance-off`, `boss-flush-tilted`, `boss-flush-posed-gap-fuse`, `pipe-elbow-a-tolerance-off`, `coaxial-fuse-a-tolerance-off`, `coaxial-fuse-tilted-frame`, `tangent-hole-a-tolerance-out`, `tangent-outside-tilted-posed-fuse`). An edge-on-edge overlap one or two tolerances deep (plane against point) has no fixture: Open CASCADE builds a shell of odd Euler characteristic there too (plans/c3-tolerance-apart step 1 finding). Two edges crossing at a grazing angle — two boxes touching along an edge, one turned a fraction of a tolerance about its middle, posed far out — are hit where they cross at points scattered along them by the rounding over the angle, 1.3e-6 apart at 6.4e-9 of a radian, and the crossing is two vertices where one is desired (`regression/edge-touching-tilted-posed-cut`, step 9 finding)
- Material a tolerance or two thick between two walls a hair off tangent — the lens a pin makes poking through its bore, the sliver a tool makes grazing a face — is a piece the (u, v) polygons cannot resolve (`Fault::Split` NoInterior, Hole) or a loop of zero signed area (L4, L2): 560 of the band survey's failures. Whether such a sliver is built, left out of the flush body or refused by name is a decision per level, with the polygons by span beside it (`regression/pin-in-bore-a-tolerance-off`, `tangent-outside-a-tolerance-in`, `tangent-outside-grown-common`, `tangent-cylinders-overlap-common`) (plans/c3-tolerance-apart step 1 finding). The same between features a few tolerances apart that are no longer one: a seam just past the two tolerances within which its touch joins a crossing vertex has its two crossings as vertices of their own, and a common keeps the triangle between them and the vertex at some turns, L4 — two tolerances to 2.6 at a right angle, and the band of the seam-turn property kept out of it (`regression/seam-two-tolerances-from-crossing-common`, step 2b finding). And a meridian plane a hair off a ball's seam's — the face through the axis 1.3e-7 of a radian off it — lies within the tolerance of the seam over most of its length and bounds a lune a few tolerances wide beside it: `TangentContact` at a vertex where the section leaves along the seam, and posed far out the seam's crossings at the poles, placed only to rounding over that angle, read as a section passing beside one (`BesideSingularity`); `singular_slice` keeps its turn at 90° off the seam's band, and the two shrunk poses are `a_meridian_plane_a_hair_off_the_seams_halves_the_ball`, ignored (step 4 finding). And two boxes pushed four tolerances into each other across a shared edge, posed half a turn about y and 65 out, fuse into a notch face of zero signed area (L4) where unposed they build; Open CASCADE's own fuse there is no closed shell, so the pose has no fixture, and the band's held property keeps that contact's cut and not its fuse (step 9 finding)
- The builder and the checker refuse what the band's near-tangent contacts leave them: an edge with one coedge (`Fault::Builder`, EdgeUses, 434 — 64 of them `tangent-hole`'s fuse and common at the exact contact, where the top face's section circle is tangent to its own edge), a shell that does not close, B1's missing outer shell, V2 and V3, shells that meet (`Fault::Lumps`, 27), a fit whose normal equations are singular: 488 of the band survey's failures (`regression/tangent-hole-fuse`, `coaxial-fuse-a-tolerance-off`, `tangent-cylinders-tilted-fuse`, `tangent-outside-tilted-posed-common`) (plans/c3-tolerance-apart step 1 finding)
- The band survey still files failures under c3-tolerance-apart's own mechanisms, across its poses and sizes, where the fixtures' own numbers hold: at 256 cases, two points a tolerance apart (`Fault::Split` EmptySubEdge, `Fault::CommonBlock`) 114, a section edge ending where nothing else does (`Split` Dangling) 899, two curves or a section and a seam crossing with no vertex there (`Split` Turn, `Fault::Seam`) 360, a fit that will not come within the tolerance 81. The attribution is by the fault's name, not a diagnosis; each is a pose the closure, the block verdict or the fit meets beside a contact a hair off parallel or tangent, and the first question per class is whether it is that mechanism's or the no-verdict line's above (`regression/flush-union-a-tolerance-off`, `tangent-cylinders-a-tolerance-in`, `pin-in-bore-a-tolerance-off`, `coaxial-fuse-tilted-seam`, `pipe-elbow-posed-fuse`, `tangent-outside-tilted-posed-fuse`, `tangent-hole-tilted-posed-cut`; `crates/arris-ops/tests/tolerance_band.txt` holds each at the fixtures' numbers) (plans/c3-tolerance-apart step 9 finding)
- A shell touching itself at a vertex — a wall left two pieces that meet only at a singular point of a section, pinched between a drill's two exits where the drill touches the wall from inside — is refused as `InputReason::NonManifold` naming the vertex, where Open CASCADE builds the body. Admitting it is a data-model change with the `General` body (every vertex-fan walk downstream assumes one fan), taken when a consumer's regression asks (`regression/singular-bore-cut`, plans/c3-tolerance-apart step 7)
- The differential's first findings at 1000 draws of the fixed seed (plans/measuring-harness step 5b), each a shrunk fixture under `regression/` and, where the draw reaches it, a named exclusion in `differential::EXCLUSIONS` that the fix lifts: seven `OpError::Internal(Split)` (`three-cylinders-fuse-split-fault`) and one `Internal(Geometry)`, a section fit left 3.2e-8 off (`box-revolve-cylinder-chamfer-fuse-geometry-fault`); two more faults the shrinker drifted into, `Internal(Lumps)`, an undecided cylinder-against-cone nesting (`box-revolve-cylinder-fuse-lumps-fault`), and `Internal(Builder)`, an edge with one coedge (`box-revolve-cylinder-common-fuse-builder-fault`); an L5 self-crossing loop after a cut (`revolve-fuse-extrude-cut-loop-crosses-itself`); a fuse missing the cavity shell Open CASCADE keeps (`revolve-cylinder-extrude-fuse-misses-a-shell`); a full revolve cut by an elliptic extrusion with more faces than Open CASCADE's (`revolve-cut-by-extrusion-extra-faces`); and a fuse whose tessellation is not closed (`revolve-box-fuse-mesh-not-closed`); and, from CI's 1000 draws on 2026-10-01 (run 36786571173, case 790), `Internal(Seam)`: a mirrored revolve and an elliptic extrusion intersected with a mirrored cylinder, a section edge crossing a seam with no pave there, pose-sensitive to the last digit of the draw (`mirrored-revolve-common-seam-fault`, excluded as `seam-fault`); and, from the nightly of 2026-10-04 (case 328), a fuse whose planar cap, bounded by an ellipse and two fitted section edges, has a loop polygon that crosses itself at chord 0.001, so the mesh is refused (`prism-mirror-revolve-fuse-mesh-crossing`, excluded as `mesh-polygon-crosses`)
- A touch within tolerance of a face's own rim rebuilds what it touches under new ids: a cylinder tangent to a box face along a ruling within `√(4 R tol)` of the face's corner puts the corner on the wall, and a cap's rim grazing the face's edge does the same to that edge, and `cut(box, cylinder)` returns the box with that vertex, its edges and faces remade where it should keep every id — the touch paves an existing vertex instead of reusing it. `boolean_prop` excludes both by name (`touch_at_the_face_rim`; `a_touch_at_a_box_corner_keeps_its_ids`, `a_rim_grazing_the_face_edge_keeps_its_ids`, ignored) (plans/measuring-harness step 6 finding)
- `Provenance::then` breaks ADR-0009's nesting across a composition: an origin split into pieces, then a later record generating from one piece and another from another, lists the generated outputs in a different order under each bracketing — the same sets — because the flat generated list of the composed record no longer says which piece each came through. `Split(k)` over a chain of a split then a blend is where a consumer meets it. Keeping the piece each output stands for through `then` is a representation change to `Provenance` and an ADR-0009 amendment (`then_nests_what_later_records_generate_from_pieces`, ignored; the property excludes the symptom by name) (plans/measuring-harness step 6 finding)
- The first nightly seed (`9492b872…05f880c5`, 5000 cases) reaches `Fault::Split` in a boolean the differential's draw does not: an elliptic prism cut by a pipe nearly along its minor axis, and the pipe fused back, has a face whose arrangement holds a cycle that does not turn once. `quadric_operands_obey_every_identity` now holds the differential's exclusions for a typed fault as well as for the checker guard's panic (`differential::exclusion_of_error`), so the `split-fault` exclusion covers it, and one fix lifts both (`an_elliptic_prism_cut_then_fused_back_by_a_pipe`, ignored) (plans/measuring-harness step 7 finding)
- A section traced against a very thin elliptic cylinder takes minutes: a torus of major radius 1000 against an elliptic cylinder of semi-axes 990 and 0.5 is 6 min in `intersect_surfaces` (twice, for the determinism check), and one of 0.036 is 2 min. The fuzz targets' hour met 218 inputs over 5 s, median 13 s, among them fitted sections of hundreds of control points against a surface or a line. No crash or timeout at libFuzzer's 20 minutes, so it is a time finding for the breadth-and-speed cycle (it is interruptible now: a poll stops it within milliseconds, ADR-0030, but the six minutes themselves remain); libFuzzer writes each such input as `fuzz/artifacts/<target>/slow-unit-*`, which `fuzz/show.rs` decodes (plans/measuring-harness step 11 finding)
- `crossing_cylinders` solves for the axes' nearest points over `1 − c²`, which rounds to zero for axes a hair from parallel, the fault `plane_plane` had (15449a4, the nightly's `intersect_curves` fuzz job). Taking it as `|a × b|²` there moves the last digits of `boolean/short-cross-cylinders-fuse`'s dump and the tolerance band's record, so it waits for a fix with a failing case of its own rather than riding along (plans/measuring-harness step 12 finding)
- A cone against a cylinder beside its apex defeats the section fit: on the second nightly seed (`e4bc2ddf…`, 5000 cases) a cone of half-angle 80.5° and a cylinder of radius 8.9 across it fit to 7.6e-8 at 3472 spans, the most `fit_curve` may use, and `intersect_surfaces` refuses with `FitError::Diverged` (`a_flat_cone_and_a_cylinder_fit_within_the_span_cap`, ignored; the property's `fit-diverged` exclusion) (plans/measuring-harness step 7 finding)
- Two cones on parallel axes with the same half-angle meet in a traced section whose isolated point lies 0.37 off the second cone: a cone of radius 2 and one of 3.06, both 30°, 1.9 apart across their shared axis direction (the nightly's `intersect_surfaces` fuzz job, run 36091499165; `fuzz/show.rs` decodes the crash input the run uploaded). Found at the plan's retirement, not yet shrunk to a test (plans/measuring-harness step 12 finding); the job met the family again on 10-14 and 10-17 (runs 38529547057 and 39011778086, commit `cd10106`): two 30° cones of radius 2 on parallel axes whose touch point lies 0.031 off the second, which still fails on `29f6c6b`, and one 14 off, which passes there
- A mesh point off its face on the fetched tier: FTC-10 AP242's solid meshes at chord 0.001 with a point of f95 1.4e-4 from where its (u, v) evaluates, past the face's and its boundary's 4.6e-6 (`regression/nist-ftc-10-ap242-mesh-off-face`); CTC-04 AP242's, read healed since the healing cycle, a point of f410 6.5e-4 off where its 1.5e-4 allows (`regression/nist-ctc-04-ap242-mesh-off-face`). Excluded in `tools/real-parts.waits`.
- A split fault on the healed parts' battery: FTC-11 AP242's box cut
  still returns `OpError::Internal(Fault::Split)` where Open CASCADE
  builds it (`regression/nist-ftc-11-ap242-box-cut-split-fault`).
  The C13 survey at `282761c2` found that FTC-07 AP242's box cut and
  three drills now agree. The survey still reports the fillet count
  disagreement (348 Arris faces and 953 edges against 340 and 929).
  Its ignored fixture
  `regression/nist-ftc-07-ap242-box-cut-split-fault` stops at the fillet
  with no blocking cycle where it records `blend network`. Both
  exclusions remain in `tools/real-parts.waits` (ADR-0058, ADR-0060).
- Slow B-spline fits on CTC-02 AP203: with its gap healed, the read reaches the refusal of a NURBS band whose seam has no exact curve in 176 s, past ADR-0026 §6's 60 s: the pcurves of edges #5818 and #5831 on B-spline faces #1167 and #1169 take 72 s and 84 s to fit under the read cap, and do (`regression/nist-ctc-02-ap203-slow-band-fits`). Excluded in `tools/real-parts.waits` (gap-and-orientation-healing step 5 finding)
- A drill's geometry fault on the fetched tier: CTC-04 AP203's battery drill along its second principal axis returns `OpError::Internal(Fault::Geometry)` where Open CASCADE builds the drilled part (`regression/nist-ctc-04-ap203-drill-geometry-fault`). Excluded in `tools/real-parts.waits`.
- The checker at `Fast` is 0.98 s of the corpus benchmark's 25.68 s of reading, where it was 0.074 s of 20.99 s when ARCHITECTURE first recorded it (measured 2026-10-02); `git bisect` the benchmark, `L4`'s loop discretisation (`bfe62da`) being the first suspect, and see whether the face's domain chord can be shared with the classifier's rather than recomputed (close-cycle drift review)
- The whole-model native format adopts body bytes' migration machinery: today a file of another `NATIVE_VERSION` is refused, which is right until a consumer comes to store whole models (ADR-0029 decision 9; body-bytes non-goal)
- A dedicated wire schema for body bytes (flat tables rather than `serde` of the model's types), so a consumer in another language can write them: taken when a second consumer asks for one (ADR-0029 option B; body-bytes non-goal)
- The STEP reader builds no outer loop (`L4 f0: no outer loop`) for the torus face of Open CASCADE's STEP of a mirrored ring, whose torus frame is left-handed: it reads left-handed surface frames (a `Mirror`'s image, `BRepBuilderAPI_Transform` with a reflection) as if right-handed; a fixture at `tests/fixtures/regression/mirror-torus-ring` holds the desired read-back (mirror step 4)
- Coincident quadrics under different frames are not one surface to the boolean's split: a ball united with a copy of itself turned half a turn about its axis (and so a body mirrored in a plane through its centre) fails with `kernel bug: the face arrangement is not a subdivision: a section edge of f0 ends at a node nothing else reaches`, where Open CASCADE returns the ball; `tests/fixtures/regression/coincident-spheres-rotated-frame` holds the desired result (mirror step 5)
- `turned::ends_fillet_as_their_sections` (shard 3 of 4) draws a torus against a cylinder that `fillet` refuses with "no closed form" (nightly 37188921465, 2026-10-04, commit `99d62f2`, seed `3549c46a3bbfd1f05533dd68eaf3d366417cc144c7893ef277c02e7312a83909`, 5000 cases; still fails on `main` at that seed); not investigated It failed again in nightly 37287480847 (2026-10-05, seed `d4a556f7dbf159f188099ef40f99e1d5e30251d293acdcece479a68d0e8179ce`, 5000 cases, shard 0 of its split); the 10-06 nightly was green; not investigated
- `a_random_line_crosses_a_quadric_where_its_distance_changes_sign` (`arris-geom/tests/intersect_curve_surface.rs`) fails on a line against a cone of radius 2.0 and half-angle 0.634 whose root lies at t = −933342.92, a crossing a million units from the origin where the distance shows no sign change (nightly 37287480847, 2026-10-05, seed `d4a556f7dbf159f188099ef40f99e1d5e30251d293acdcece479a68d0e8179ce`, 5000 cases, `workspace-rest`; the 10-06 nightly was green; `arris-geom`'s intersector was not touched by C7; not investigated)
- A sort-and-sweep over face boxes for the multi-tool boolean's face-pair search, once a pattern of a thousand tools is asked for: `cut_many` is 23× the chain on a 10×10 grid already, so it is not taken unmeasured (multi-tool-boolean step 7)
- `common` of N operands, and the General Fuse's cells output (every region of the arrangement kept, labelled by the operands it lies in), for the consumer that asks (multi-tool-boolean non-goals)
- `cut_many` and the chain of `cut`s disagree by one NURBS section edge and one vertex on three skew cylinders through a cylinder (`multi_cut` draw, `cut_many_is_the_chain_of_cuts`, volume, area, faces and checker equal): the chain splits a traced section where the call keeps it whole; find which splits it without a vertex the section needs (multi-tool-boolean step 8)
- `offset_faces` and `shell` of a body cut by skew cylinders fail the checker or fault (`projection … onto a ellipse curve is ambiguous`, pcurve jumps at section vertices) on the chain's result as on the one call's, and `fillet`/`chamfer` of an arbitrary edge of one fault with `the corner edge's curve through the trim point was not found`; shrink to fixtures when the blend cycle opens (multi-tool-boolean step 8, `a_multi_tool_result_is_an_operand_of_every_operation`)
- A multi-tool `fuse` of revolves and extrusions has 3 shells and 46 faces where Open CASCADE's has 2 and 55, volume and area aside: `tests/fixtures/regression/multi-tool-fuse-counts-differ` (the differential's multi-tool draw, case 46 of the default seed at 200 recipes) holds the desired counts; not yet known whether Arris keeps a lump apart that the oracle joins or the reverse (multi-tool-boolean step 8)
- A full revolve cut in one call by a box and an extrusion has one vertex, one edge and two loops more than Open CASCADE's result, the faces (26) and the shell agreeing: a closed edge of one vertex lying as an inner loop on two faces, so Arris's genus is 5 against the oracle's 4 (`tests/fixtures/regression/revolve-cut-many-box-extrusion-counts-differ`, the multi-tool differential's case 230 of the fixed seed, reached since sweep and loft joined the draw on 10-16 and 10-17; the same counts at `cd10106`, so older than C10; excluded as `extra-ring-edges`; found by C10's close)
- A multi-tool `fuse` of a cylinder, a box and three revolves has 54 faces and 57 loops where Open CASCADE's has 84 and 88, the shells agreeing at 3 (the differential's case 46 of the fixed seed at 1000 recipes, CI run 37537615402, commit `814e94c`; `regression/multi-tool-fuse-fewer-faces`, `#[ignore]`d, the differential's `fewer-faces` exclusion); not investigated: Open CASCADE may split faces Arris keeps whole, as in `oracle-subdivides-faces`, or Arris may be dropping faces
- A multi-tool `cut` of a pentagonal prism by a cylinder and an overlapping box returns `OpError::Internal(Builder)`, an edge with one coedge, where the chain of the two cuts builds (the differential's case 428 of the fixed seed at 1000 recipes, CI run 37537615402, commit `814e94c`, drawn as a hollow cylinder and a filleted box and shrunk by hand to plain ones, so neither `shell` nor `fillet` is in it; `regression/cut-many-prism-cylinder-box-builder-fault`, `#[ignore]`d, the differential's `builder-fault` exclusion beside the older `box-revolve-cylinder-common-fuse-builder-fault`). Narrow: invariant under the tools' order and under any rigid motion, gone in a fully axis-aligned pose, a square prism, a cylinder or a box alone, or the cylinder moved a unit either way; present for the cylinder's radius 2 to 3.79 where the cylinder crosses the prism's side face and its axis lies 1.2 from the box's corner. The tools overlap each other inside the target (ADR-0050's triple point), so the suspect is a section edge of the two tools meeting the target's bottom face; not yet attributed to a pave or a selection
- A fillet and a chamfer of a rim of a multi-tool cut fail the checker at L5 (a face's loops 0 and 1 intersect): a cylinder (radius 2.51, height 9.12) cut in one call by a skew cylinder and a thin one along x, its bottom rim circle filleted at 0.05 (`a_multi_tool_result_is_an_operand_of_every_operation`, shards 2 and 3 at the fixed seed and 1000 cases, CI run 37582971995, commit `b3f3b97`; `regression/cut-many-cylinder-rim-fillet-not-clean`, `#[ignore]`d, Open CASCADE builds it); axis-aligned pose changes nothing, so it is the blend cycle's residue on a body with traced faces, not yet attributed to the cut; the property now lets a blend of the result fail the checker and holds every other flaw
- `offset_faces` of the first face of a box cut in one call by two skew cylinders that meet inside it returns `Internal` (the output fails the checker at V2, V3 and L2: a vertex 3.8e-2 off its edge's curve, pcurves jumping 8.6e-3 in (u, v)) where the chain of the two cuts offsets clean (`a_multi_tool_result_is_an_operand_of_every_operation`, shard 1, same run; `regression/cut-many-two-skew-cylinders-offset-checker-fault`, `#[ignore]`d, Open CASCADE builds it); the triple point of ADR-0050 again, so the section edge of the tools' mutual curve is the suspect, as in `cut-many-prism-cylinder-box-builder-fault`; the property now skips `operation_of` when the one call's offset is `Internal`
- A fillet of an ellipse edge of a multi-tool cut measures 2.0e-4 more volume than Open CASCADE's (5.1e-8 of the body, 0.34% of the 6.0e-2 the blend removes) and 3.9e-3 more area, the counts agreeing at 10/15/6: a cylinder (radius 9.38, height 16.73) in a skew pose cut in one call by two thin skew cylinders, the ellipse one leaves on its side filleted at 0.05 (`a_multi_tool_result_is_an_operand_of_every_operation`, shard 3 at the fixed seed and 1000 cases, CI run 41395171280, commit `bbcea93`; `regression/cut-many-cylinder-ellipse-fillet-measure-differs`, `#[ignore]`d). The fillet and the chamfer each leave one S5 pair of two NURBS blend faces undecided, which the corpus accepts of a blend and the property now accepts too; the same before `walked-seam-junction` step 3. Not known which kernel's walked blend is the nearer: a second oracle's record (ADR-0073) would decide it
- `a_multi_tool_result_is_an_operand_of_every_operation` takes 877 s in its slowest shard at 1000 cases on the dev machine (the other three failed in 286 to 419 s, shrinking included), and a failing run's shrinking took CI's `test` job to its 6 h limit and a cancel at 12:42Z; the cases are unprofiled — find which operation of the property dominates (an offset or a shell of a multi-tool result on traced faces) before CI's gate has to carry it again
- A section block touching a face's boundary at its midpoint is dropped: a plate with a through hole intersected with a box whose face is tangent to the hole's wall off its seam, the box away from the hole, has its section line across the plate tangent to the rim at the middle of its one block, and the common is `Fault::Split` (Dangling) where the desired is the block beside the hole (`regression/tangent-hole-rim-midpoint-common`). Deciding such a block at its check points fixes it but flips 31 held outcomes of `tolerance_band`'s near-tangent poses, whose midpoints sit in a boundary band; at the seam the rim's own vertex paves the line and it builds (split-by-plane step 4 finding)
- Two ignored regression fixtures pass whole on `main` at `d4a9f2c`, fixed by an earlier commit and never moved: `regression/mirrored-revolve-common-seam-fault` and `regression/revolve-fuse-extrude-cut-loop-crosses-itself`; find the commit that fixed each, move them to `boolean/` with their dumps and drop their ignores (split-by-plane step 4 finding)
- `offset_faces` of the cut face of a split side whose section is a traced curve fails the checker (`Fault` at V2, V3 and L2: vertices 2.6e-7 off their edges' curves, pcurves jumping 1.5e-2 in (u, v)) — 64 of 80 planes through a rounded bar posed 100 out, 8 of 80 posed at the origin — where the same body made as `common` with a half-space box offsets clean in 40 of 40 (`regression/split-cap-offset-checker-fault`; the section edge of the side runs the other way along its curve and is fitted over other knots than the common's). `split_prop`'s operand property tolerates a named fault from `offset_faces` and `shell` through the cap, as it does one from a blend, and holds the rest to `Full` (plans/split-by-plane step 6 finding)
- Open CASCADE's `BRepAlgoAPI_Splitter` measures a body of two lumps, one a box thickened outward and open on a face, at a half of its cup's volume less its other lump's: the unit box thickened by 0.05 open on x = -0.5 beside a unit box 1.9 away, split by x = 0, is 0.3345 on the positive side where the cup alone is 0.1655 and the whole body 1.2705, so the side is 0.6655 as Arris has it (three of the differential's 1000 split recipes at the default seed, cases 290, 707 and 932). `prop::recipe::split_recipe` keeps such cups out; find whether the splitter or the recipe's compound of the two lumps is at fault, and what `analytic.measure_differs` would hold it to (plans/split-by-plane step 6 finding)
- A JS binding over the facade for browser and Node callers, its ADR first checking wasm-bindgen under `forbid(unsafe_code)` as ADR-0034 checked pyo3; ranked after the MCP server (ideas/developer-first-positioning, Q10)
- The `parallel` shard of `hash:3/4` takes 113 minutes against 63–70 for the others (ci-reuse-gate step 5): a few long tests land together under the name hash. Find which and split or speed them (`sweep_sweep_thread_chamfer` alone is 22 minutes locally) before adding shards, which would not shorten a run while `test`'s shards are longer (plans/ci-reuse-gate step 5 finding)
- The reuse gate's `gh api` parse (`total_count` of successful `push` runs for a sha) is exercised only in CI, never by `--self-test`; a recorded response replayed through the lookup function would hold it (plans/ci-reuse-gate review)
- A public `Orientation` constructor from a direction flag in `arris-topo`, so the hand-written `if … { Forward } else { Reversed }` left in `sweep/`, `boolean/pieces.rs`, `arris-io`'s STEP assembly and `arris-debug` (outside `rebuild::along`'s crate-private reach) can go; with it, `offset/faces.rs` stops converting an `Orientation` to a flag and back (the review of the rewrite seams).
- Three copies of `cross` (7 lines each) in `arris-debug/src/render.rs`, `arris-io/src/stl.rs` and `arris-mesh/src/trimesh.rs` (three crates, so a shared one has a layer to find), which `duplicates.py` now lists since its parser counts functions with an array in the signature.
- `copy_body` (`transform`, `mirror`) adds the moved coordinates' rounding to each measured tolerance on every copy, so a part moved back and forth many times keeps widening them, by tiny amounts; a bound or a reset to the file's measure, with a mirror case far from the origin as its test (plans/nightly-panics review)
- A rigid copy far from the world origin can panic in the debug output checker. Rotate the box from `(2**28 + 2, 3, 4)` to `(2**28 + 4, 7, 10)` about `(1, 2, 6)` by π in a default Python `Model`. The unscaled axis passes Full after native read-back. Scaling the axis by exactly `1.25390625` or `2**900` produces the same V3 violation, with the surface at the pcurve end of vertex v15 on face f10 off by `1.498e-7` at a linear tolerance of `1e-7`. Pin an oracle-backed fixture and investigate how the rigid copy accounts for rounding at large coordinates.
- The near-parallel verdict of two NURBS lines has no property since `MIN_SKEW` keeps `two_skew_lines…` off parallel: one that only asserts not-`Coincident` within a tolerance of parallel (`crates/arris-geom/tests/intersect_nurbs_curves.rs`; plans/nightly-panics review)
- `tools/nightly-known.txt` keys that depend on drawn values or are shared can hide or re-read failures: `the point the line was drawn through is not among [CurveSurfaceHit { t` carries a drawn hit, the bare `(left == right)` stem covers any `assert_eq!` of its test, and `trace::random_cone_pairs_trace assert -` covers any assert whose message opens with a brace; a stronger key per signature (ADR-0086 §3)
- Coverage tests on `prop::check`, such as `the_general_profile_sweeps_every_surface_kind` (`crates/arris-ops/tests/revolve.rs:717`), can fail falsely when the nightly budget stops a shard before it has drawn every kind, as the oblique floor did (fixed in `4853bec1`): count the cases run, or take the budget out of them
- `crates/arris-ops/tests/revolve.rs:754` calls `prop::try_check` directly, so it ignores `ARRIS_PROPTEST_BUDGET` and runs 4 x 5000 cases at night: route it through the budgeted entry points
- `interferences` and `interferences_many` pass operands that share entities by id (a body and its split sides fused back) straight to the pave model, which reads each shared face as both operands' and faults on the face against itself; the booleans and `interference` copy the later operand first (`boolean/shared.rs`, ADR-0087), so the two public pave-model calls want the same, with the copy's ids mapped back in the value they return (plans/flat-edge-read-as-tangent-contact review)
- `shared::apart` meters its `copy_body` on a `Meter` of its own, not the boolean's, so a budget set on the call does not count the copy of an operand that shares entities: thread the boolean's meter through (`crates/arris-ops/src/boolean/shared.rs`; plans/flat-edge-read-as-tangent-contact review)
- `same_curve` in `boolean/pieces.rs` (the arrangement's "one curve entered twice" guard) holds two half-edges' midpoints to a 3D `min_tolerance` measured as a (u, v) distance, at the parameter midpoint: on a cylinder an angle scales by the radius, and two pcurves of one curve parameterised differently miss each other's midpoint, so such a pair falls back to `TangentContact`; convert the tolerance through the face's `bands` (`docs/DATA-MODEL.md` §Pcurves) and compare a point of one against the other curve (plans/flat-edge-read-as-tangent-contact review)
- Add oracle-backed public cut fixtures that bracket the torus ruling's half-chord and pave-distance limits (ADR-0107), and a fitted edge image on cylinders that pair within face tolerance but fail the rounding-level support check (ADR-0108).
- `coplanar_prop`'s chained-fuse property accepts "both refuse" when the chain and `fuse_many` both refuse, without comparing the refusals: hold them to the same reason and entities (plans/flat-edge-read-as-tangent-contact review)
- Two blends on different axes whose bands overlap on one face (adjacent holes in a plate, say) are not compared by the crowded-contacts check (`blend/crowd.rs` reads only coaxial closed edges on a plane, a cylinder or a cone): the overlap reaches the build rather than a refusal naming both edges (tangency-faults review)
- A tilt's volume bound is an absolute value, so a TangentHole tilt body that did not change at all passes it: `BandPair::volume_bound` (`prop/body.rs`) adds the swept volume `sweep · 2δ/lever` as a magnitude, where the expected volume shifted by the signed sweep would hold the body to the side it moved. Found completing the bound for the tangency faults' fix, where the kernel matched the closed form to 1e-8 from ±¼ to ±256 tolerances; also `PipeElbow` Tilt at −½ of a tolerance, which now reads as the "plane against plane, a hair off parallel" refusal where it was `Split(Turn)`, is neither held nor gained

## Findings

**Last contiguous Nightly run reviewed:** `48597705697` (2026-12-10).

C13 selection reviewed the available artifacts from four completed
Nightlies. The 2026-11-23 differential job
[`137639038202`](https://github.com/arris-labs/arris/actions/runs/45158930788/job/137639038202)
concluded failure. Its JUnit was missing, its logs were unavailable, and
the job API identified no failed step. Selection held the marker at
11-22 and used the available evidence from later runs.

At the retainer plate selection (2026-11-27), the 11-23 differential
artifact was still absent and the job log endpoint returned HTTP 404.
The 11-26 run below is the latest completed one. Its bench, fuzz and
differential jobs passed. Three property jobs were red for recurrences
recorded below, and real-parts was red for the CTC-02 counts disagreement.

At the notched arc selection (2026-11-27), the Nightly list still ended
at 11-26. The 11-23 differential artifact remained absent and the log
endpoint still returned HTTP 404. The contiguous marker stayed at 11-22.

At the left-edge cut selection (2026-11-27),
[`45985475560`](https://github.com/arris-labs/arris/actions/runs/45985475560)
was in progress. The 11-26 run remained the latest completed run. The
11-23 differential JUnit was still absent and the log endpoint returned
HTTP 404 again. The contiguous marker stayed at 11-22.

At the edge and vertex contact selection, `45985475560` had completed.
Bench, fuzz and differential passed. `blend-seam-high+ops-rest` was red
for the chained tangent-boss fuse, `boolean-crossing+workspace-rest`
for the NURBS grid and twin assertions, and `real-parts` for the counts
disagreement below. The other property jobs passed with the known
signatures recorded under their findings. The 11-23 differential JUnit
was still absent and the job log endpoint still returned HTTP 404. The
contiguous marker stayed at 11-22.

At the dangling-section union selection (2026-11-28), the 11-27 Nightly
was still the latest completed run. The 11-23 differential artifact was
still absent and the job log endpoint again returned HTTP 404. The
contiguous marker stayed at 11-22.

The C13 checkpoint reviewed the five completed runs after 11-22. The
[11-23 differential check annotation](https://github.com/arris-labs/arris/actions/runs/45158930788/job/137639038202)
reports that the hosted runner lost communication with the server. The
job API shows nextest in progress when the job failed and JUnit upload
and triage pending. The job is accounted for under the named exclusion
`hosted-runner-lost-communication`. The differential's test results
from that run are unavailable.

Across 11-23 through 11-27, 64 JUnit reports and five real-part
reports account for the other 20 failing jobs. This covers 13 property
jobs, two differential jobs and five occurrences of the [CTC-02
survey finding](#ctc-02-ap242-e2-survey-timeout-and-drill-counts). The same
review checked known signatures in green jobs. All bench and fuzz jobs
passed. The [11-28 run](https://github.com/arris-labs/arris/actions/runs/46135104871)
was still in progress at this review.

The first C14 selection reviewed all 13 JUnit reports and the real-part
report from 11-28. Bench, fuzz and differential passed. The two red
property jobs reported a repeated tangent-boss arrangement fault and a
torus turning-point refusal. Real-parts was red for the CTC-02 drill
counts. Known signatures in green jobs are recorded below. The
[11-29 run](https://github.com/arris-labs/arris/actions/runs/46251923125)
was still in progress at selection.

The bucket selection reviewed all 13 JUnit reports and the 11-29
real-part report. Bench, differential and four fuzz targets passed.
`fuzz (body_read)` ran past the job's four-hour limit during `cargo
fuzz run`. The job's annotation accounts for the cancellation under
`fuzz-job-time-limit`. The run has no crash artifact for that job.
Two property jobs were red for the chained tangent-boss turn and the
rational-curve bounds assertion below. Real-parts was red for the
CTC-02 survey timeout. The known property signatures are recorded
under their findings.
[Cancelled fuzz job](https://github.com/arris-labs/arris/actions/runs/46251923125/job/141311846988)

The C14 checkpoint reviewed all 13 JUnit reports and the 11-30
real-part report. Bench, differential and four fuzz targets passed.
The [body-read fuzz job](https://github.com/arris-labs/arris/actions/runs/46410379211/job/141819436651)
was cancelled during `cargo fuzz run`. The job annotation reports the
four-hour execution limit, so `fuzz-job-time-limit` accounts for the
cancellation. The run has no crash artifact for the job. The two red
property jobs repeated the [tangent-boss dangling edge](#face-arrangement-is-not-a-subdivision-in-split-and-multi-tool-properties)
in `blend-seam-high+ops-rest` and the [rational-curve bounds assertion](#tight-bounds-of-a-trimmed-rational-curve-exceed-sampled-extremum)
in `boolean-crossing+workspace-rest`.
Real-parts was red for the [CTC-02 survey timeout](#ctc-02-ap242-e2-survey-timeout-and-drill-counts).
Nightly triage flags two signatures outside its known list. Both
match earlier findings. The finding blocks also record the 16
known property failures, including six in the red workspace-rest job.

| Nightly run | Main commit | Property and differential seed |
|---|---|---|
| [`45009073945`](https://github.com/arris-labs/arris/actions/runs/45009073945) (11-22) | `f36198c57397c886461f049192a89cb3b52bbf5c` | `df8e31284b7270530f6b0c4ef892509a2228c765cf5c609e4198670a7ed787e0` |
| [`45158930788`](https://github.com/arris-labs/arris/actions/runs/45158930788) (11-23) | `4408202aa415c12134241461bcc128a94ef987f9` | `f09b63beda3ca17a3ef6df924d251ace32f79abab7bc9f5a4cad14ffc75a1d0f` |
| [`45393678202`](https://github.com/arris-labs/arris/actions/runs/45393678202) (11-24) | `4408202aa415c12134241461bcc128a94ef987f9` | `a433c8ba83101c75c5b5b9199a033e85a6b3d665ef460418c99e77abffb6fded` |
| [`45602865976`](https://github.com/arris-labs/arris/actions/runs/45602865976) (11-25) | `4408202aa415c12134241461bcc128a94ef987f9` | `059da136dbf487af96e836ebb9e751b446402f1865b6089b797505d77749ae92` |
| [`45805317439`](https://github.com/arris-labs/arris/actions/runs/45805317439) (11-26) | `4408202aa415c12134241461bcc128a94ef987f9` | `e472dc53b936ab404a8bab0bdc186d249d298975cabf26e63ecb8ebd08feb24a` |
| [`45985475560`](https://github.com/arris-labs/arris/actions/runs/45985475560) (11-27) | `4408202aa415c12134241461bcc128a94ef987f9` | `1630c263a1ca99d273e4319092f2eb6bc265dc208988f8d49db60a24ebed4d42` |
| [`46135104871`](https://github.com/arris-labs/arris/actions/runs/46135104871) (11-28) | `4408202aa415c12134241461bcc128a94ef987f9` | `4c0d617c974a763f9f8f3bc12947409d1ac8da48216a58e4f2c41d85a0735141` |
| [`46251923125`](https://github.com/arris-labs/arris/actions/runs/46251923125) (11-29) | `d2a8cda27dfe03dce08679e16b9ac75950e9d248` | `86009cc361823fe705c2609f1be27298d949f513fba96aa7114f7b9b79eeffca` |
| [`46410379211`](https://github.com/arris-labs/arris/actions/runs/46410379211) (11-30) | `d2a8cda27dfe03dce08679e16b9ac75950e9d248` | `e0b7c44611a45c9d5d063bcbe6cd59728fd22547b001f20631d3fa8a6a18af17` |

The following finding updates use these run dates and commits. Use the
row's `ARRIS_PROPTEST_SEED`, `ARRIS_PROPTEST_CASES=5000` and the named
`ARRIS_PROPTEST_CHUNK` for a property, or `ARRIS_DIFF_CASES=1000` and
`ARRIS_ORACLE_CACHE=off` for a differential. The run's `junit-*`
artifacts carry the original test, report and failing input.

C15 opening review (2026-12-02): the [Dec 1 run](https://github.com/arris-labs/arris/actions/runs/46724009680)
on `263156f1829bb8138973d1eb23c06f9a3869924d` is still in progress.
The five differential tests and four fuzz jobs pass, and bench reports
zero shared cases past 3×. Real-parts repeats the known [CTC-02 drill-count
disagreement](#ctc-02-ap242-e2-survey-timeout-and-drill-counts) and seven
existing waits.

At dovetail selection, the Dec 1 run is still in progress. The five
available JUnit reports have no new triage signature. The
`boolean-quadric+split` job repeats four
[split-side blend failures](#split-side-of-a-body-is-not-an-operand-clean-at-full)
and one [split area disagreement](#split-sides-differ-from-the-body-by-1e-8).
The other four reports contain zero failures. Body-read fuzz and the
remaining property jobs are still in flight, so the contiguous reviewed
marker stays at Nov 30.

At uniform body scale selection, the Dec 1 run had completed. The
review covers all 13 JUnit reports and the real-part report. Bench,
differential and four fuzz targets passed. The
[body-read fuzz job](https://github.com/arris-labs/arris/actions/runs/46724009680/job/142916837605)
hit its four-hour limit during `cargo fuzz run` and has no crash
artifact. The C15 review records a coverage exclusion for that job.
Real-parts repeated the counts disagreement and seven waits above.
The marker advances to Dec 1.

Of 25 property failures, 21 match the known list. Replay uses the
seed below with 5000 cases and the indicated shard and chunk.

| Finding | Dec 1 draws |
|---|---|
| [Split-side blend Full check](#split-side-of-a-body-is-not-an-operand-clean-at-full) | shard/chunk pairs 0/102, 1/11, 2/12, 3/89 |
| [Split area](#split-sides-differ-from-the-body-by-1e-8) | shard 1, chunk 102 |
| [Oblique blend unchecked](#blend-properties-leave-s5-undecided) | shard/chunk pairs 1/50 and 2/95 |
| [Cusp corner torus pair](#cusp-corner-complement-fillets-no-closed-form-torus-pair) | shard/chunk pairs 0/236 and 1/225 |
| [Analytic twins](#nurbs-twin-and-spline-equalities-fail) | equality at shard 2, chunk 64 |
| [Sweep S5](#sweep-props-leave-faces-crossing-away-from-their-edges) | checker property shard 1, chunk 7 |
| [Timeouts](#nightly-tests-time-out-at-four-hours) | sweep STEP shard 1 and `every_other_pair_is_unsupported` |
| [Extrema](#extrema-surfaces-and-neighbours-fail-on-nurbs-grids) | `random_nurbs_pairs::n3` 65, `nurbs_feet::n0/n1/n2` 13/42/122, `random_pairs::s3` 127 |
| [Torus traces](#nurbs-trace-and-section-properties) | horn/spindle chunk 191 and torus/cone chunk 309 |
| [Plane intersection origin](#two-random-planes-line-origin-off-the-frame) | chunk 528 |

Triage also flags four signatures outside the known list. Local chunk
replays reproduce the [tangent-bore arrangement fault](#face-arrangement-is-not-a-subdivision-in-split-and-multi-tool-properties),
the [analytic twin fit limit](#nurbs-twin-and-spline-equalities-fail)
and the [CDT area mismatch](#cdt-area-mismatch-for-a-star-with-a-hole).
The [meridian twin checker panic and timeout](#meridian-twin-blend-reports-invalid-edge-ranges)
has a checker report and shard in the artifact. The C15 checkpoint
replays the checker panic on shard 6, chunk 2.

| Nightly run | Main commit | Property and differential seed |
|---|---|---|
| [`46724009680`](https://github.com/arris-labs/arris/actions/runs/46724009680) (12-01) | `263156f1829bb8138973d1eb23c06f9a3869924d` | `50282632e318d12a748762e16b408ef6de64b4e3c2f987ac1e247a27c9314de7` |
| [`47003281338`](https://github.com/arris-labs/arris/actions/runs/47003281338) (12-03) | `f13c1f8513e0f177adc7463d321636e7fc304951` | `3efe4bf19de852e6d576009d86c39f6573e0ce708b388a3a9bdc73e8f6cab8e5` |
| [`47257112183`](https://github.com/arris-labs/arris/actions/runs/47257112183) (12-04) | `f13c1f8513e0f177adc7463d321636e7fc304951` | `e90c73e27bd79b14730c1a372126017313caf42e60233c927616dd8474cdb5f8` |
| [`47510597776`](https://github.com/arris-labs/arris/actions/runs/47510597776) (12-05) | `f13c1f8513e0f177adc7463d321636e7fc304951` | `5f535dda81b1c5d00e384fc73c76a75f4ceab01ca4fe99733eeab8ff91e41496` |

Tangent-bore plan selection reviewed all 13 JUnit reports and the
real-part and bench reports from Dec 3. Triage matched 13 failures
to the known list and reported three unmatched signatures. Local
chunk replays matched all three. Two extend the [face arrangement
finding](#face-arrangement-is-not-a-subdivision-in-split-and-multi-tool-properties)
and one extends the [extrema finding](#extrema-surfaces-and-neighbours-fail-on-nurbs-grids).
The real-part report repeats the [CTC-02 AP242 survey timeout](#ctc-02-ap242-e2-survey-timeout-and-drill-counts)
and the seven named waits. The bench report has zero shared cases past
3×. Four fuzz jobs passed. The [body-read job](https://github.com/arris-labs/arris/actions/runs/47003281338/job/143901461514)
was cancelled during `cargo fuzz run` after about four hours and skipped
artifact upload. The review counts that job as a coverage exclusion.

| Finding | Dec 3 known reports |
|---|---|
| [Analytic twins](#nurbs-twin-and-spline-equalities-fail) | Shard 0, chunk 74 |
| [Oblique blend unchecked](#blend-properties-leave-s5-undecided) | Shard 2, chunk 22 |
| [Sweep STEP timeout](#nightly-tests-time-out-at-four-hours) and [sweep S5](#sweep-props-leave-faces-crossing-away-from-their-edges) | Shard 3 for both, S5 chunk 7 |
| [Extrema](#extrema-surfaces-and-neighbours-fail-on-nurbs-grids) | `nurbs_feet::n0/n2` chunks 95 and 165, `random_pairs::s2` chunk 43 |
| [Torus traces](#nurbs-trace-and-section-properties) | Horn/spindle chunk 18 |
| [Split-side blend Full check](#split-side-of-a-body-is-not-an-operand-clean-at-full) | Shard/chunk pairs 0/18, 2/21 and 3/100 |
| [Differential counts](#differential-multi-tool-disagreements) and [cut-many counts](#cut-many-differs-from-the-chain-of-cuts) | Case 324 and shard 6, chunk 57, respectively |

At the C16 shared checkpoint, Dec 3 run `47003281338` was still the
latest on `main`. The marker stays there. A second triage of all 13 JUnit
reports found 13 known failures and confirmed the three unmatched
signatures above. The two unmatched tangent draws now pass on the C16
code. The NURBS height minimum remains open. [CTC-02](#ctc-02-ap242-e2-survey-timeout-and-drill-counts)
accounts for the red real-parts job. The four-hour `fuzz-job-time-limit`
exclusion accounts for the cancelled body-read fuzz job, whose artifact
upload was skipped.

At the meridian twin blend selection, the [Dec 4 Nightly](https://github.com/arris-labs/arris/actions/runs/47257112183)
on `f13c1f8513e0f177adc7463d321636e7fc304951` was still running. Six
available JUnit reports had two known [sweep S5 failures](#sweep-props-leave-faces-crossing-away-from-their-edges)
and no unmatched signature. The real-part report repeated the [CTC-02
drill counts](#ctc-02-ap242-e2-survey-timeout-and-drill-counts) and the
seven named waits. The bench report had zero shared cases past 3×.
The contiguous marker stays at Dec 3 pending the remaining reports.

At the Python provenance lookup selection, Dec 4 completed and was the
latest run on `main`. Review covered all 13 JUnit reports and the real-part
and bench reports. Triage matched 12 failures to existing findings. The
red property job had two unmatched signatures on the pre-C16 source.
On `79b3db61`, bore chunk 423 passes and first-boss chunk 201 repeats the
dangling section on `f16`. Differential, bench and four fuzz jobs passed.
Bench reported zero shared cases past 3×. The real-part job was red for
the CTC-02 drill counts and recorded the seven named waits. The
[body-read fuzz job](https://github.com/arris-labs/arris/actions/runs/47257112183/job/144787076539)
hit the annotated four-hour limit during fuzzing and skipped artifact
upload. The `fuzz-job-time-limit` coverage exclusion accounts for that
job. The contiguous marker advances to Dec 4.
[Property job](https://github.com/arris-labs/arris/actions/runs/47257112183/job/144787110190) ·
[CTC-02 finding](#ctc-02-ap242-e2-survey-timeout-and-drill-counts)

Cylinder-bridge selection reviewed the 12 available JUnit reports and
the real-part and bench reports from Dec 5. Triage matched six known
failures and reported two unmatched signatures. On `5eaa8c17`, the
bore chunk 206 passes and the four-edge fillet chunk 31 still leaves
cylinder `f26` against torus `f36` undecided at S5. Differential,
bench and four fuzz jobs passed. Bench reports zero shared cases past
3×. The real-part report repeats the CTC-02 drill counts and seven
named waits. The body-read fuzz job exceeded its annotated four-hour
limit and has no crash artifact (`fuzz-job-time-limit`).
`boolean-crossing+workspace-rest` is still running. The contiguous
review marker remains Dec 4.
[Dec 5 Nightly](https://github.com/arris-labs/arris/actions/runs/47510597776) ·
[Body-read fuzz job](https://github.com/arris-labs/arris/actions/runs/47510597776/job/145644725967)

The I-beam follow-up review covered all 13 completed Dec 5 JUnit reports.
The final `boolean-crossing+workspace-rest` report adds five known
surface-extrema failures, one torus trace refusal and one 7200 s
timeout. Across the run, triage totals 13 known failures and the two
unmatched draws already replayed above. The real-part report has 146
agreements and seven mutual refusals across 27 parts, zero kernel-row
blockers and the CTC-02 drill-count disagreement. The body-read
`fuzz-job-time-limit` exclusion accounts for the cancelled job, so the
contiguous marker advances to Dec 5.
[Dec 5 Nightly](https://github.com/arris-labs/arris/actions/runs/47510597776)

At the Dec 6 sketch contact 394 selection, Nightly `47637956723` on
`f13c1f85` is in progress. The available IO JUnit has zero failures or
errors. The real-part report repeats the CTC-02 AP242 survey timeout
and seven named waits. The excluded CTC-02 AP203 read took 500.3 s.
The contiguous marker stays at Dec 5.
[Dec 6 Nightly](https://github.com/arris-labs/arris/actions/runs/47637956723)

Stem 71 selection reviewed the 11 available Dec 6 JUnit reports.
Triage matched eight failures to existing findings and flagged three
signatures absent from the known list. The [tangent chunk replays](#face-arrangement-is-not-a-subdivision-in-split-and-multi-tool-properties)
and [differential replays](#differential-multi-tool-disagreements) below
account for the three. The other known reports are the split-side fillets
(shard/chunk 0/124 and 1/75), split area (0/85), cut-many counts
(3/2), cusp-corner torus pair (0/74), two sweep timeouts (shard 0)
and the multi-tool differential counts (case 44). The seed is
`7aa86fb75bec8ea55d1b848d1c95fd5be50355d52667995d3680403dfc981cc7`.
The real-part result is unchanged from the 394 selection. Bench has no
shared case past 3×. Four fuzz jobs passed. The body-read fuzz job hit
its annotated four-hour limit during fuzzing and skipped artifact upload
(`fuzz-job-time-limit`). The `boolean-crossing+workspace-rest` and
`blend-named+corpus` jobs are still in progress. Dec 5 remains the
contiguous review marker.
[Body-read fuzz job](https://github.com/arris-labs/arris/actions/runs/47637956723/job/146045416665)

Stem 317 selection reviewed all 13 JUnit reports from the completed Dec 6
run. The two late reports account for ten more failures: two
[oblique-chain S5 draws](#blend-properties-leave-s5-undecided), three
[grid minima](#extrema-surfaces-and-neighbours-fail-on-nurbs-grids), two
[line–NURBS hits](#nurbs-twin-and-spline-equalities-fail), the
[horn-torus coverage assertion](#torus-horn-and-spindle-section-test-panics),
a [torus–cone refusal](#nurbs-trace-and-section-properties) and the
[`every_other_pair_is_unsupported` timeout](#nightly-tests-time-out-at-four-hours).
The late reports add no new triage signature. The real-part timeout
and body-read fuzz cancellation remain as recorded above. The
contiguous marker advances to Dec 6, the latest listed main Nightly.
[Dec 6 Nightly](https://github.com/arris-labs/arris/actions/runs/47637956723)

At helical gear selection, Dec 7 Nightly `47810941546` on
`f13c1f85` is in progress. The ten available JUnit reports have
13 failures: eight matched known signatures and five new triage
keys belong to the existing tangent arrangement, NURBS twin,
NURBS extrema and differential findings below. The replay seed is
`b90a0e1b6b84f3d973436d87e3c61bf96bc1e26f0580b07a028a91a1a1325a3d`.
The real-part report completed 27 surveys with zero kernel-row blockers,
one CTC-02 AP242 drill-count disagreement and seven named waits.
Bench has no shared case past 3×. Four fuzz jobs passed. Body-read fuzz
and three property jobs were still running. Dec 6 remains the contiguous
review marker.
[Dec 7 Nightly](https://github.com/arris-labs/arris/actions/runs/47810941546)

Split-side chamfer selection reviewed all 13 JUnit reports from the
completed Dec 7 run. The three late reports (`boolean-rest+loft`,
`boolean-quartic+multi-tool-operands` and `multi-tool-rest+twin-rest`)
had no failures. Across the run, eight failures matched known signatures
and five new keys mapped to existing findings for
[tangent arrangements](#face-arrangement-is-not-a-subdivision-in-split-and-multi-tool-properties),
[NURBS twins](#nurbs-twin-and-spline-equalities-fail),
[surface extrema](#extrema-surfaces-and-neighbours-fail-on-nurbs-grids)
and [differential counts](#differential-multi-tool-disagreements).
The green split job retained the known positive-side chamfer failure.
The real-part report confirms the CTC-02 drill-count disagreement and
the seven named waits. Bench has no shared case past 3×. Four fuzz jobs
passed. The body-read fuzz job hit its annotated four-hour limit during
fuzzing and skipped artifact upload (`fuzz-job-time-limit`). The
contiguous marker advances to Dec 7, the latest listed main Nightly.
[Dec 7 Nightly](https://github.com/arris-labs/arris/actions/runs/47810941546) ·
[Body-read fuzz job](https://github.com/arris-labs/arris/actions/runs/47810941546/job/146600842071)

Thin-box selection reviewed all 13 JUnit reports and the real-part
report for each of Dec 8 and Dec 9. Both differential jobs passed. Dec 8
recorded 15 known failures and three new triage keys for existing
findings. Dec 9 recorded 17 known failures. The table maps the failing
draws to their existing findings. The JUnit artifacts retain the exact
test names, shrunk inputs and replay commands. Use 5,000 cases for the
property chunks below.

| Nightly run | Main commit | Property and differential seed |
|---|---|---|
| [`48067503678`](https://github.com/arris-labs/arris/actions/runs/48067503678) (Dec 8) | `f13c1f8513e0f177adc7463d321636e7fc304951` | `83c79fdf587a2227a38a1156b9493155ace8c65f62d1294ae99dff196b8d8bc6` |
| [`48328746495`](https://github.com/arris-labs/arris/actions/runs/48328746495) (Dec 9) | `af8a24ec0ad475fdce94872a9ffc5d90c9468fbb` | `772ec56887c924a0c593d07bcd7c9d20fc8a2278eb8ee3aa860c285145720df5` |

| Finding | Dec 8 draws | Dec 9 draws |
|---|---|---|
| [Cusp complement fillets](#cusp-corner-complement-fillets-no-closed-form-torus-pair) | rollback shard 0 chunk 225, mutual trim shard 2 chunk 3 | rollback shard 1 chunk 127, mutual trim shard 2 chunk 14 |
| [Undecided blend pairs](#blend-properties-leave-s5-undecided) | four-edge fillet shard 1 chunk 61, torus pair f35/f36 (new triage key) | oblique chain shard 3 chunk 29, plane/NURBS f64/f72 |
| [Turned-end edge](#turned-end-fillet-edge-self-intersects) | shard 0 chunk 127, E8 on e55 near parameter 1.14850697 | — |
| [Tangent arrangement](#face-arrangement-is-not-a-subdivision-in-split-and-multi-tool-properties) | tangent column chunk 8, dangling section on f29 (new triage key on the pre-fix nightly commit) | — |
| [Extrema](#extrema-surfaces-and-neighbours-fail-on-nurbs-grids) | feet n0/201, n1/145, n2/33, heights h0/23 (new triage key), h1/50, pairs s1/67 | feet n0/19, n1/11, pairs s3/22 |
| [NURBS twins and line hits](#nurbs-twin-and-spline-equalities-fail) | line against NURBS shard 0 chunk 152 | analytic twins shard 0 chunk 40, line against NURBS shard 0 chunk 45 |
| [Section turning points](#nurbs-trace-and-section-properties) | horn/spindle chunk 343, torus/cone chunk 346 | horn/spindle chunk 549 |
| [Split measures](#split-sides-differ-from-the-body-by-1e-8) | reversed plane area shard 0 chunk 133 | — |
| [Split-side Full](#split-side-of-a-body-is-not-an-operand-clean-at-full) | fillet shard 1 chunk 13, L5/S5 | fillet shards 1/58 and 2/10 undecided, shard 3/59 L5/S5 |
| [Multi-tool counts](#cut-many-differs-from-the-chain-of-cuts) | shards 2/44 and 6/35 | — |
| [Sweep S5](#sweep-props-leave-faces-crossing-away-from-their-edges) | — | both properties, shards 0 and 2 chunk 4 |
| [Timeout](#nightly-tests-time-out-at-four-hours) | — | `every_other_pair_is_unsupported` |

The real-part jobs retained seven named waits and zero kernel-row
blockers. Dec 8 recorded 153 battery stages across 27 surveys and the
CTC-02 AP242 drill-count disagreement. Dec 9 recorded 146 stages across
26 completed surveys and the CTC-02 AP242 survey timeout. Both bench
reports have zero shared cases past 3×. Four fuzz jobs passed on each
run; each body-read fuzz job exceeded its annotated four-hour limit
during fuzzing (`fuzz-job-time-limit`), with no crash artifact.
[Dec 8 body-read job](https://github.com/arris-labs/arris/actions/runs/48067503678/job/147481261885) ·
[Dec 9 body-read job](https://github.com/arris-labs/arris/actions/runs/48328746495/job/148391004463)

Same-domain selection reviewed the available artifacts from the
in-progress Dec 10 run `48597705697` on
`af8a24ec0ad475fdce94872a9ffc5d90c9468fbb`. The real-part report repeats
the [CTC-02 drill count disagreement](#ctc-02-ap242-e2-survey-timeout-and-drill-counts).
The [differential probe disagreement](https://github.com/arris-labs/arris/actions/runs/48597705697/job/149334935180)
has a saved reduction. The available blend-seam-low and sweep-rest JUnit
has no failures. The contiguous marker remains at Dec 9.
[Dec 10 Nightly](https://github.com/arris-labs/arris/actions/runs/48597705697)

Binary-cut selection reviewed all 12 available JUnit reports, the
real-part report and the bench comparison. The differential disagrees
on one probe in 1,000 draws. Nine property failures match known
signatures. Three new triage keys cover a recurring NURBS minimum
miss, a split cap area discrepancy and a torus section refusal. The
real-part report has 153 battery stages across 27 surveys, with zero
kernel-row blockers, the CTC-02 AP242 drill-count disagreement and
seven named waits. Bench has zero shared cases past 3×. Four fuzz jobs
passed. Body-read fuzz hit the annotated four-hour limit during fuzzing
(`fuzz-job-time-limit`) with no crash artifact. `blend-named+corpus`
is still running, so the contiguous marker stays at Dec 9.
[Dec 10 Nightly](https://github.com/arris-labs/arris/actions/runs/48597705697) ·
[Body-read fuzz job](https://github.com/arris-labs/arris/actions/runs/48597705697/job/149334874293)

Tilted-circle loft selection reviewed all 13 JUnit reports from the
completed Dec 10 run. The final `blend-named+corpus` job passed triage
with one known oblique-chain S5? result. The final totals are ten known
property failures, the three property triage keys below and the binary-cut
differential disagreement. The completed jobs retain the real-part, bench
and fuzz results above. The binary-cut replay accounts for the differential
on the local tip. The contiguous marker advances to Dec 10.
[Final blend job](https://github.com/arris-labs/arris/actions/runs/48597705697/job/149334935567) ·
[Binary-cut replay](#dec-10-binary-cut-probe)

Replay the property draws with `ARRIS_PROPTEST_CASES=5000`,
the indicated `ARRIS_PROPTEST_CHUNK` and Dec 10 seed
`5aa6a647a19bb7850d14659588adcaed41ccab02772c51d4c6d1936c0117cd52`.
The JUnit reports retain the exact tests and shrunk inputs.

| Finding | Dec 10 draws |
|---|---|
| [Undecided blend pairs](#blend-properties-leave-s5-undecided) | `run_over_edge::oblique_chains_meet_on_the_rulings_offset::shard_1`, chunk 46, plane/NURBS f43/f53 |
| [Turned-end edge](#turned-end-fillet-edge-self-intersects) | `turned::ends_fillet_as_their_sections::shard_1`, chunk 88, E8 on e55 near parameter 1.27625817 |
| [Extrema](#extrema-surfaces-and-neighbours-fail-on-nurbs-grids) | `nurbs_feet` n0/24 and n2/39; `nurbs_heights` h0/169 (new triage key), minimum at UV `[1.8268229166667507, 1.4462890625]` missing from three reported points |
| [Section turning points](#nurbs-trace-and-section-properties) | `random_horn_and_spindle_sections_keep_their_band`, chunk 365 |
| [Torus and elliptic cylinder](#torus-and-elliptic-cylinder-section-refuses-as-curve-tangent) | `every_quadric_pair_meets_on_both_surfaces::shard_1`, chunk 24 (new triage key) |
| [Split measures](#split-sides-differ-from-the-body-by-1e-8) | `a_section_is_the_splits_cap::shard_0`, chunk 7 (new triage key), area `101.53991413747444` against `101.53991370685668` |
| [Split-side Full](#split-side-of-a-body-is-not-an-operand-clean-at-full) | `a_side_is_an_operand_of_every_operation` fillet shard 3/5 (L5 and S5), 0/91 and 1/117 (S5?) |
| [Multi-tool counts](#cut-many-differs-from-the-chain-of-cuts) | `cut_many_is_the_chain_of_cuts::shard_1`, chunk 29, counts `[1, 9, 36, 24]` against `[1, 9, 38, 26]` |
| [Timeout](#nightly-tests-time-out-at-four-hours) | `every_other_pair_is_unsupported` |

On 2026-12-12 the [Dec 11 run](https://github.com/arris-labs/arris/actions/runs/48844036096)
at `af8a24ec` still had two property jobs running and body_read fuzz
cancelled. Differential passed. Keep the marker at Dec 10. Replay with
5000 cases and seed
`8cf7e84e772af381bbdb0fbfa849bc4a11aa576b02ba494abe2a71c4cfafad12`.
The available JUnits include four known failures (shard/chunk).

- [Split Full](#split-side-of-a-body-is-not-an-operand-clean-at-full),
  positive side, boolean-quadric+split. Fillet 2/12 S5? f66/f67,
  chamfer 0/96 E8 e114, fillet 3/72 L5 f73 and f76 and S5 f29/f78.
- [Cusp corner](#cusp-corner-complement-fillets-no-closed-form-torus-pair),
  blend-rest mutual trim 3/131, no closed form for torus edges e15/e22.

During the continuous flow pilot (ADR-0094, ADR-0121), the author
selecting the next plan reviews new Nightly runs on `main` after the
contiguous marker above, in order of creation. Extend
`gh run list --workflow nightly.yml --branch main` with a limit that
reaches the marker. Account for failing jobs and signatures reported as
known in green jobs. Append replay evidence to an existing block for the
same signature or open a new block with the run, commit and seed or
artifact. Record new evidence even when
both plan slots are occupied. Advance the marker only through the last
contiguous reviewed run. An in-progress run or a run without enough
evidence to account for its jobs leaves a gap. At the shared checkpoint,
`/close-cycle` reconciles the runs after the marker and reviews the state
and replay evidence of open blocks.

A defect a nightly, a fuzz target or the differential *measured*, written
down the moment it is seen so the night's draw is not the only record of
it. One block per finding, in this shape:

```
### <slug>
- What: <one line: the wrong output>
- Where: <the test or target that reported it>
- Seen: <workflow run>, commit <sha>, seed <64 hex>, <cases> cases
- Reproduce: <the command, or the artifact and where to get it>
- Evidence: <the measured numbers, and the fixture once shrunk>
- State: raw | measured | fixture <regression/slug> | excluded <name> | open <why>, a finding a cycle closed around by the human's decision
- The fix is: <one line>
```

`Seen` and `Reproduce` are the load-bearing fields: without the seed and
the commit a finding cannot be replayed after the run's artifacts age out,
and it is a note rather than technical debt. `State` says what the next
step is — `raw` needs shrinking to a fixture, `measured` has the numbers
but no fixture yet, `fixture` and `excluded` are pinned somewhere that
fails when the bug moves. Any of these three becomes a fixture and a line
above when it wants a fix; the block moves or is deleted then.

On `6bd8932d`, the ignored collar seam, I-beam STEP
transfer, two tangent-boss cap slivers, two-cylinder rim pave, two CAD-Recode
near-contact reductions, posed through-bore, near-pole cut, four coplanar
fuses, six retainer controls and turned-dome STEP import reproduce the
failures below. The C14 checkpoint candidate `263156f1` changes only
interruption assertions in the tangent-boss corpus tests.

On the C15 checkpoint code `a968dece`, the ignored collar seam,
I-beam STEP transfer, two tangent-boss cap slivers, two-cylinder rim
pave, two CAD-Recode near-contact reductions, posed through-bore,
near-pole cut, six retainer controls and turned-dome STEP import
still reproduce their recorded failures.

Those 16 cases and the four coplanar-solids fixture cases reproduce
their failures on C16 candidate `bc07c586` with the oracle cache off.
The swept-thread regression still takes minutes and reaches the
existing centroid disagreement recorded below.

### Cylinder bridge retains an exposed ruling in one lump

- What: a bridge cylinder joins two tangent lumps while their contact ruling remains on the boundary of the resulting lump. ADR-0088 requires `TangentContact`.
- Where: `regression/fuse-cylinder-bridge-over-tangent-pair-exposed`.
- Seen: `9b428dde`, Open CASCADE 8.0.1.
- Reproduce: `ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus --run-ignored only -E 'test(=regression_fuse_cylinder_bridge_over_tangent_pair_exposed)'`.
- Evidence: at bridge center `y = 0.26`, the left wall's seam touches the right wall's interior. Arris reports 14 vertices, 29 edges and 17 faces, with no Full findings. Open CASCADE reports 14 vertices, 31 edges and 18 faces and imprints a four-use ruling. Its STEP returns `not a closed shell` in Arris. Open CASCADE reads the Arris STEP with Arris's trim counts and agrees on measures and probes. [Fixture evidence](../tests/fixtures/boolean/fuse-cylinder-bridge-over-tangent-pair/README.md#controls)
- State: ignored regression with the desired `TangentContact` refusal.

### Gym knob bore call and reduction comparison

- What: the frozen Matched Luna knob stops at Gym's `UnsupportedApi: Solid.cut(Solid)`. The pinned reduction's pytest comparison raises `KeyError: 'area'` after a successful build.
- Where: Gym `lobed_knob_008476_s20260505` and `cq-fuse-cylinder-bridge`.
- Seen: Arris `9b428dde`, Gym `901a1cffee90df1e6acbf6dd4b1e04e9e54bc3e2`.
- Reproduce: replay the frozen knob and run `python -m pytest --runxfail tests/test_regression.py -k cq-fuse-cylinder-bridge` in the pinned Gym environment. [Replay commands and evidence](../tests/fixtures/boolean/fuse-cylinder-bridge-over-tangent-pair/README.md#frozen-gym-prediction)
- Evidence: the fourth lobe and boss agree with the oracle and pass Full after native read-back. The bore call leaves zero paired scores and reward −1.0. Filling the reduction's missing area, centroid, shell count and genus from the oracle in scratch lets pytest pass.
- State: open in the Gym adapter and regression fixture.

### BenchCAD wing fillet oracle STEP trim

- What: Arris's STEP reader reports a gap past the cap on the single-arc upper fillet reduction exported by Open CASCADE.
- Where: `blend/benchcad-wing-fillet-contact-single-rim`.
- Seen: `64769b02`, Open CASCADE 8.0.1.
- Reproduce: `ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus -E 'test(=blend_benchcad_wing_fillet_contact_single_rim)'`.
- Evidence: the reader reports a gap of `5.444560248716591` on entity #146. The live oracle and its reading of the Arris STEP agree on the measured result. The Arris result passes Full before and after native read-back. [Reduced fixture](../tests/fixtures/blend/benchcad-wing-fillet-contact-single-rim/fixture.json)
- State: excluded from the fixture's plain oracle STEP read-back stage.

### Analytic elbow tolerance sewing retains the written trim convention

- What: `boolean/pipe-elbow-fuse-band-ends` joins the cylinder's end to the torus while its inherited seam starts one axial shift away from that ring. Including the chart gaps in the integration changes the default volume by `−2πd/3` and the area by `−2πd` for `d = 2.5e−8`.
- Where: the native seam and the same seam written to STEP. [Fixture](../tests/fixtures/boolean/pipe-elbow-fuse-band-ends/fixture.json)
- Seen: `b4486a4a` with the full gate. All four native dumps and STEP outputs match the pre-fillet-plan source `5cbf3491`.
- Reproduce: `cargo nextest run -p arris --test corpus -E 'test(=boolean_pipe_elbow_fuse_band_ends)'` on `b4486a4a`.
- Evidence: the default volume is `27.3707771374534` with the gaps included and `27.37077718981327` under the written trim convention. Open CASCADE reproduces the latter on the unchanged Arris STEP. Moving the operand end to the shared ring while keeping the free end fixed reproduces the closed-section measures.
- State: open. Keep the written-trim measure convention for analytic sewings until the retained seam can agree with both native and STEP geometry.

### coplanar-solids-property-finds-four-faults

- What: four kernel faults the coplanar-solids property found in unposed boxes and cylinders standing on z = 0: two boxes with coplanar bottoms refused as plane against line `Unsupported` for some numbers (and a chain of three boxes and a cylinder refused at its last step where the n-ary call builds); `fuse_many` of two coaxial cylinders of one radius and a box stopping at the step 5 guard (`Fault::Invariant`, one curve entered twice) where the chain builds; and `interference` of a box against itself split by a plane and fused back failing in the common's builder (`EdgeUses`, an edge of no coedge) for every box.
- Where: `the_chained_fuse_on_a_shared_plane_is_fuse_many` and `a_box_split_and_fused_back_overlaps_the_box_in_its_volume`, `crates/arris-ops/tests/coplanar_prop.rs`; the first `#[ignore]`d until its fixtures pass, the second passing since the fourth's fix.
- Seen: plans/flat-edge-read-as-tangent-contact step 6, default seed, 1000 cases (the chain property passes at 16), the tip after step 5.
- Reproduce: `ARRIS_PROPTEST_CASES=1000 cargo nextest run -p arris-ops --test coplanar_prop --run-ignored all`.
- Evidence: the four shrunk draws are the fixtures `regression/two-boxes-on-one-plane-fuse-unsupported`, `regression/chained-fuse-three-boxes-and-cylinder-unsupported`, `boolean/fuse-many-coaxial-cylinders-and-box` (fixed) and `query/interference-box-against-its-split-and-fused-sides` (fixed). The strategy (`prop::body::standing`) draws the tangent walls too since the retired tangency-faults plan, and the chain can now build touching lumps under ADR-0088, so the property no longer excuses a chain-only `TangentContact` for an external curve touch. The n-ary call still refuses a cylinder tangent inside a slab's side, along a line in a third solid's interior, `Unsupported` (cylinder against plane), where every pair and the chain build. The property reproduces `regression/fuse-many-tangent-cylinder-plane-unsupported` at 16 cases. Posing the draws (a flush plane to the pose's rounding) hits the tolerance band's `Unsupported` for generic numbers (two boxes, tilted) and, for a cylinder tangent to a face, a builder fault where the unposed refusal is by name; the strategy is unposed.
- At 1000 cases the chain property stops at
  `regression/fuse-many-three-boxes-plane-against-plane-unsupported`.
  Three boxes lie on z = 0, two share the top plane z = 1, and the tall
  one's wall crosses both. Every pair and the chain fuse. The n-ary call
  refuses the low top against the tall wall as plane–plane
  `Unsupported`.
- State: fixture `regression/two-boxes-on-one-plane-fuse-unsupported`,
  `regression/chained-fuse-three-boxes-and-cylinder-unsupported`,
  `regression/fuse-many-tangent-cylinder-plane-unsupported` and
  `regression/fuse-many-three-boxes-plane-against-plane-unsupported`.
- The fix is: for the first two, find what makes `Build::coincident` or the pave step ask a plane for its section with a line that lies in it for these numbers. Then the chain property becomes `prop_shards!`.

### split-side-of-a-body-is-not-an-operand-clean-at-full

- What: a fillet or chamfer of a split's side leaves a body the checker does not clean at `Full`: a fillet gives `L5 loop 0 intersects itself` (16 shards over the nights) or `S5 … intersect away from their shared edges` (11) or an NURBS pair `S5?` undecided (9); a chamfer gives `E8` (the output edge self-intersects at t near 2.9 to 3.4 or 6.0 to 6.6, 13 times).
- Where: `a_side_is_an_operand_of_every_operation`, `crates/arris-ops/tests/split_prop.rs`, shards 0 to 3 of 4 (at the harness's `prop.rs:271`; no panic in the kernel).
- Seen: 12 of the 14 nightlies from 10-22 to 11-04 (runs 39741382716, 40073513937, 40173291134, 40287906018, 40469593843, 40842304608, 41027790791, 41184510611, 41292271476, 41421013263, 41611704820, 41805224954), commits `52b039f5`, `83b4152d`, `0514ac15`, `bbcea937`, `d398a43b`; the latest seed `5078719ef4595b8e11268bd4e2f6ee8e06947062f001f3e0e3c472c2a34fff81` (11-03, 5000 cases, shards 1, 2, 3); a night's seed is the sha256 of its UTC date.; and 11-07 (run 42356866658, seed `5f5f0065…29df`, `split` job: `a_side_is_an_operand_of_every_operation` shards 0, 1 and 3 report fillet or chamfer `not clean at Full`) Reconciled at C12 close (2026-11-22): red again on 11-11, 11-13, 11-14, 11-15, 11-16, 11-18, 11-19 and 11-20 (runs 42994822093, 43401805679, 43578225814, 43699077305, 43841975501, 44282488347, 44504517451, 44715397671; seeds `4e9c38ed…`, `6f779483…`, `57cac9f8…`, `3b2aee34…`, `af40659f…`, `43db3cb9…`, `089e3699…`, `87069b0c…`), `boolean-quadric+split` job: a chamfer gives `E` or `L` on either side, a fillet `L` on either side, and on 11-20 a chamfer of the positive side `S`.
- C13 selection: Known signatures in 11-22 `junit-boolean-quadric+split` ×2; 11-23 `junit-boolean-quadric+split` ×2; 11-24 `junit-boolean-quadric+split` ×2; 11-25 `junit-boolean-quadric+split` ×2. On 11-25, `split_prop` chunk 58 reported S5? for a chamfer of the negative side: NURBS f93 against NURBS f94 was undecided. On 11-26 `junit-boolean-quadric+split` had one known failure (S5? s14, NURBS f57/f58) and one new triage signature for this finding. In chunk 0, `a_side_is_an_operand_of_every_operation` reported S5 s12 after chamfering the positive side, f3 and f45 intersecting away from their shared edges. On 11-27, `junit-boolean-quadric+split` had two known signatures. The negative-side fillet in chunk 11 produced L5 on f89 and an S5 intersection of f3 and f93. The positive-side fillet in chunk 14 left NURBS f79 and f80 undecided at S5.
- C14 selection: 11-28 repeated three known signatures. Negative-side
  chamfer (shard 3, chunk 7) gave L5 on f95 and f98 and S5 on f51/f99.
  Positive-side chamfer (shard 0, chunk 78) gave E8 on e154 and L5 on
  f82. Positive-side fillet (shard 2, chunk 95) gave L5 on f79 and S5
  on f33/f80. Chunk 7 reproduced the same three violations on
  `f5f0432a` in 52 s. It returned a body before Full rejected it.
  Replay that draw with the 11-28 seed and case count above,
  `ARRIS_PROPTEST_CHUNK=7`, and
  `cargo nextest run -p arris-ops --test split_prop -E 'test(=a_side_is_an_operand_of_every_operation::shard_3)'`.
- Bucket selection: 11-29 `junit-boolean-quadric+split` had one known
  signature. The positive-side fillet in shard 3, chunk 31 leaves
  cylinder `f67` against NURBS `f68` undecided at S5 in `s13`. The
  same verdict reproduces on `0ce5007e` with the 11-29 seed, chunk 31
  and the shard-3 command above.
- C14 checkpoint: 11-30 `junit-boolean-quadric+split` had three known
  signatures. Negative-side chamfer (shard 1, chunk 22) gives L5 on f39
  and S5 on f40/f43. Positive-side chamfer (shard 3, chunk 5) gives L5
  on f55 and S5 on f5/f58. Positive-side fillet (shard 2, chunk 20)
  gives L5 on f91 and S5 on f35/f100. The same three signatures
  reproduced on `263156f1` in 185 s, 321 s and 391 s, respectively.
  The Nightly JUnit retains all three shrunk inputs and checker reports.
- Dovetail selection: Dec 1 `junit-boolean-quadric+split` records four
  known signatures. Positive-side chamfer (shard 0, chunk 102) gives
  E8 on e159. Negative-side fillet (shard 1, chunk 11) leaves NURBS
  f98/f99 undecided at S5. Negative-side fillet (shard 2, chunk 12)
  gives L5 on f123 and S5 on f35/f128. Positive-side fillet (shard 3,
  chunk 89) leaves cylinder f79 and NURBS f80 undecided at S5. Use the
  Dec 1 seed and each chunk and shard to replay. The JUnit holds the
  shrunk inputs and reports.
- Reproduce: `ARRIS_PROPTEST_SEED=5078719ef4595b8e11268bd4e2f6ee8e06947062f001f3e0e3c472c2a34fff81 ARRIS_PROPTEST_CASES=5000 cargo nextest run -p arris-ops --test split_prop -E 'test(/a_side_is_an_operand_of_every_operation/)'` (a shard takes 3 to 130 minutes).
  To replay the newer draws, use the seed for the run, its chunk and
  the exact `a_side_is_an_operand_of_every_operation::shard_N` above.
- Dec 4 `junit-boolean-quadric+split`: all three reports concern the
  negative side. Fillet leaves NURBS pairs undecided at S5 in shard 1,
  chunk 3 (`s16`, `f118/f119`) and shard 3, chunk 100 (`s15`, `f83/f84`).
  Chamfer reports L5 on `f103` in shard 2, chunk 84. Replay with the
  Dec 4 seed, 5000 cases and the same exact-test filters.
- Dec 5 `junit-boolean-quadric+split`: the positive-side chamfer in
  shard 1, chunk 2 reports L5 on `f81` and S5 on `f32/f84`. Fillets
  leave `f69/f70` undecided in positive-side shard 0, chunk 135 and
  negative-side shard 2, chunk 131. Replay using the Dec 5 seed and
  the exact shard filters above at 5000 cases.
- Evidence: 10-31 shard 2 fillets the negative side of a drilled rounded box (extent 9.98 x 6.45 x 19.90, corner 1.84) and leaves `f117` (plane) against `f135` (NURBS) undecided, shard 3 chamfers the positive side with E8 `e129` self-intersecting at t = 2.66 and 3.62; 11-04 shards 0, 2, 3 (cylinder of radius 7.87, height 13.2 with a multi-cut): `L5 f48`, `S5 s12: f3 and f52`. No shrunk case.
- Dec 7 `junit-boolean-quadric+split` repeats the Full refusal on the
  positive side's chamfer in `a_side_is_an_operand_of_every_operation::shard_3`,
  chunk 33. The returned body has L5 on `f55` and an S5 intersection
  between `f5/f57`. Use the Dec 7 seed and 5000 cases with that exact test.
  The JUnit's shrunk input is a plain cylinder of radius
  `7.942762901327879` and height `10.262734661187167`, cut by a posed plane.
  The property chamfers the first rim edge of the positive split cap at
  `0.05`. The artifact retains the cylinder pose and the split origin
  fractions and rotation needed to reproduce the cap chart and selection.
  [Split JUnit artifact](https://github.com/arris-labs/arris/actions/runs/47810941546/artifacts/16072575622)
- Dec 8 and Dec 9: the fillet path repeats L5 and S5 after successful
  construction on drilled cylinders. Dec 8 shard 1 chunk 13 reports
  L5 f87 and S5 f44/f88 on the positive side. Dec 9 shard 3 chunk 59
  reports L5 f86 and S5 f3/f89 on the negative side. Dec 9 shards 1 and
  2 (chunks 58 and 10) leave one S5 pair undecided each. Use the
  respective run seeds and exact `a_side_is_an_operand_of_every_operation`
  shards with 5,000 cases.
  [Dec 8 split JUnit](https://github.com/arris-labs/arris/actions/runs/48067503678/artifacts/16195104167) ·
  [Dec 9 split JUnit](https://github.com/arris-labs/arris/actions/runs/48328746495/artifacts/16315910983)
- State: the Dec 7 positive-side chamfer returns `BlendTooLarge` at
  the out-of-range distance. The Dec 5 and Nov 30 same-cause replays pass.
  The admitted control passes Full live and after native read-back.
  [Chamfer evidence](../tests/fixtures/blend/split-side-chamfer-full/README.md)
- The independent fillet and chamfer draws listed below stay open.
  Reduce the L5, S5 and E8 cases separately and preserve the matching
  triage keys in `tools/nightly-known.txt` while they cover other draws.
- The Dec 7 chunk continues past the chamfer and reports the positive-side
  fillet's undecided NURBS pair `f52/f53` in `s12`. The
  [posed cylinder reduction](../tests/fixtures/blend/split-cap-fillet-seam/README.md)
  reproduces on `c09e6c8b` and `d1b9cec0`. It now passes Full live and
  after native read-back with the singular descent limited to the
  surfaces' open parameter domains.
- Split-side fillet selection (2026-12-11): the Dec 10 split JUnit
  retains three shrunk inputs. Positive-side shard 3, chunk 5 gives
  L5 on `f49` and S5 on `f5/f52` from a plain cylinder of radius
  `7.058587205821759` and height `18.537847701573632`. Negative-side
  shard 0, chunk 91 leaves `f89/f90` undecided from a drilled cylinder.
  Positive-side shard 1, chunk 117 leaves `f52/f53` undecided from a
  plain cylinder. The Dec 7 posed-cylinder fixture still reports
  `S5? s2g1` on `f9g1/f10g1` at `b4502c69`. Dec 10 is still the
  latest Nightly on main and the contiguous marker remains there.
  [Dec 10 split JUnit](https://github.com/arris-labs/arris/actions/runs/48597705697/artifacts/16454895587)
- Split-side fillet acceptance covers the Dec 10 far-cap overrun and
  the Dec 7 and Dec 10 seam pairs. Keep the four fillet Nightly keys
  for L and S on both sides. The Dec 8 and Dec 9 drilled-cylinder
  draws and the Dec 4 and Dec 5 undecided seam draws still require
  independent replays. The chamfer L and E keys also stay in place.
  [Fillet acceptance](../tests/fixtures/blend/split-side-fillet-full/README.md#candidate-acceptance)

### cut-many-differs-from-the-chain-of-cuts

- What: `cut_many` and the chain of single cuts disagree on counts or
  volume. Counts are ordered as `[shells, faces, edges, vertices]`, for
  example `[3, 26, 63, 42]` against `[3, 26, 65, 44]`. The relative
  volume differences range from `1e-8` to `1e-7`. The tool-order property
  also reports a volume disagreement.
- Where: `cut_many_is_the_chain_of_cuts` shards 0 to 7 of 8 and
  `the_geometry_is_independent_of_the_order_of_the_tools` in
  `crates/arris-ops/tests/multi_tool_prop.rs`.
- Seen: eight nightlies for the chain (10-24, 10-26, 10-27, 10-29, 10-31, 11-01, 11-02, 11-03; runs 40073513937, 40287906018, 40469593843, 40842304608, 41184510611, 41292271476, 41421013263, 41611704820) and three for the order property (10-27, 10-29, 10-31), commits `83b4152d` to `bbcea937`; latest seed `5078719ef4595b8e11268bd4e2f6ee8e06947062f001f3e0e3c472c2a34fff81` (11-03, shards 2 and 5), 10-31 `95d17cab42b9c0ff1c9a10c44cef534e01e57635ffe1d795124538a8ba8575d5` (shards 1 and 2: `[1, 8, 30, 20]` against `[1, 8, 32, 22]`, 419.10710508 against 419.10710742). Reconciled at C12 close: also 11-12 (run 43194870920, `multi-tool-rest+twin-rest`: `cut_many` volume 155.24602540978952 against 155.24602342227095, and `fuse_many_is_the_chain_of_fuses` volume 248.8597334831754 against 248.85973166727598, seed `c0fbeb50…`, chunk 24), 11-15 (43699077305, counts `[1, 12, 42, 28]` against `[1, 12, 44, 30]`, seed `3b2aee34…`, chunk 36), 11-16 (43841975501, volume 1585.9331777435157 against 1585.9331705739762, chunk 59) and 11-19 (44504517451, volume 274.96126944140656 against 274.961267715902, chunk 48); `multi_tool_prop.rs:110` and `:130`. The `fuse_many` chain is the same family.
- C13 selection: Known signatures in 11-22 `junit-multi-tool-rest+twin-rest` ×2; 11-24 `junit-multi-tool-rest+twin-rest` ×1; 11-25 `junit-multi-tool-rest+twin-rest` ×2.
- C14 selection: On 11-28, shard 5 chunk 28 gave counts
  `[1, 14, 57, 38]` versus `[1, 14, 59, 40]` for the chain.
- C16 checkpoint: Dec 3 shard 6, chunk 57 reproduces on `bc07c586`
  with counts `[1, 7, 33, 22]` against `[1, 7, 35, 24]` for the chain.
  The 11-20 seed `87069b0c5b390896ef8fa40ad644380a3e4210a0f0bc17df665b64431599ed14`
  in shard 3, chunk 8 reports `[1, 11, 39, 26]` against
  `[1, 11, 41, 28]` on the same candidate.
- Reproduce: `ARRIS_PROPTEST_SEED=95d17cab42b9c0ff1c9a10c44cef534e01e57635ffe1d795124538a8ba8575d5 ARRIS_PROPTEST_CASES=5000 cargo nextest run -p arris-ops --test multi_tool_prop -E 'test(/cut_many_is_the_chain_of_cuts/)'` (about ten minutes a shard).
  For the 11-28 draw use that run's seed, chunk 28 and
  `-E 'test(=cut_many_is_the_chain_of_cuts::shard_5)'`. For the checkpoint
  draws choose `::shard_6` or `::shard_3` and set the corresponding seed
  and `ARRIS_PROPTEST_CHUNK` above.
- Evidence: the chain has two more edges and two more vertices in
  the reported counts failures. The differential also records counts
  disagreements with Open CASCADE. [Differential findings](#differential-multi-tool-disagreements)
- State: measured.
- The fix is: pin a counts case and a volume case in `regression/`
  fixtures. Trace the section split responsible for the extra edges.

### face-arrangement-is-not-a-subdivision-in-split-and-multi-tool-properties

- What: `Internal` "kernel bug: the face arrangement is not a subdivision" returned by a split, a section or a reversed `fuse_many` (a typed error, not a panic): `a cycle of f21's arrangement does not turn once` (split and section, 10-24, shard 6 of 8), `a cycle of f10's arrangement does not turn once` (`fuse_many` reversed, 10-27), `a cycle of f16's` (10-31), `a section edge of f27 ends at a node nothing else reaches` (cut of the positive side, 10-31).
- Where: `the_geometry_is_independent_of_the_order_of_the_tools::shard_3` (`multi_tool_prop.rs`), `a_section_is_the_splits_cap`, `the_sides_add_up_to_the_body`, `each_side_is_the_common_with_its_half_space::shard_6`, `a_side_is_an_operand_of_every_operation::shard_2` (`split_prop.rs`).
- Seen: runs 40073513937 (10-24, `83b4152d`, seed `fe6225c1ad164429bd7e859f969988ee04d71f0f58f18274bb4ce4fb20077e53`), 40469593843 (10-27, seed `7491dd33aafb5e7c3e75d9fbd1a0f704030f9370d9ab33dbf4ff3dccf59101af`), 41184510611 (10-31, seed `95d17cab42b9c0ff1c9a10c44cef534e01e57635ffe1d795124538a8ba8575d5`), 5000 cases. Reconciled at C12 close: again on 11-20 (run 44715397671, seed `87069b0c5b390896ef8fa40ad644380a3e4210a0f0bc17df665b64431599ed14`): `cut_many_is_the_chain_of_cuts` chunk 8, `a cycle of f4's arrangement does not turn once`, and `tangency_prop::a_bar_with_bosses_tangent_to_its_ends_matches_its_closed_forms` chunk 311, `fuse(bar, boss)`: `a section edge of f16 ends at a node nothing else reaches`; and 11-21 (run 44891309220, seed `82f092903953279ea0c40b5afd8d0b2a07b20e89fb811fc07bdd1596b1ce6ccd`) the same tangency property, chunk 421, `a section edge of f9 ends at a node nothing else reaches`, replayed by `ARRIS_PROPTEST_SEED=82f092903953279ea0c40b5afd8d0b2a07b20e89fb811fc07bdd1596b1ce6ccd ARRIS_PROPTEST_CHUNK=421 ARRIS_PROPTEST_CASES=5000 cargo nextest run -p arris-ops --test tangency_prop`. The tangency property is a second reporter of this block (the `blend-seam-high+ops-rest` job).
- C13 selection: The same `tangency_prop` assertion returned a dangling edge on 11-22 (chunk 123, f9), 11-23 (chunk 223, f9) and 11-24 (chunk 107, f16). On 11-25, `boolean_prop::a_plane_through_an_apex_or_a_pole_cuts_additively` (chunk 41) returned an arrangement cycle that does not turn once in `common(a, b)`, f1. Replay with `cargo nextest run -p arris-ops --test boolean_prop -E 'test(/a_plane_through_an_apex_or_a_pole_cuts_additively/)'`. On 11-26 `junit-blend-seam-high+ops-rest` repeated the tangent-boss dangling section on f16 in chunk 592, under the same test and replay command as above. On 11-27, `junit-blend-seam-high+ops-rest` reported a new signature in the same tangent-boss property. Chunk 233 returned a cycle of f6 that does not turn once in `fuse(fuse(bar, first), second)`. The artifact preserves the shrunk input and the tangent-boss command below replays it.
- Dec 1 scale selection: `a_column_tangent_to_a_bore_matches_its_closed_forms`
  in `junit-blend-seam-high+ops-rest`, chunk 300, returns a dangling
  section on `f26` in `cut(bored, column)`. The artifact and local
  replay give the same shrunk bore radius 0.4 and turn
  1.57065983722179 rad. Use the Dec 1 seed and chunk with
  `cargo nextest run -p arris-ops --test tangency_prop -E 'test(=a_column_tangent_to_a_bore_matches_its_closed_forms)'`.
- Dec 3 [property job](https://github.com/arris-labs/arris/actions/runs/47003281338/job/143901500749)
  and local replays on `f13c1f85`: the same bore property, chunk 444,
  returns a dangling section on `f28` in `cut(bored, column)`. The
  radius is 0.4 and the turn is `4.712688975812453` rad. The Dec 1
  draw still fails with its earlier face and turn on this revision.
  `a_bar_with_bosses_tangent_to_its_ends_matches_its_closed_forms`,
  chunk 280, fails in `fuse(fuse(bar, first), second)` with a dangling
  section on `f22`. Both Dec 3 replays use the run table's seed, the
  named chunk and 5000 cases with `cargo nextest run -p arris-ops
  --test tangency_prop -E 'test(=<property>)'`. The artifact preserves
  each shrunk input.
- C16 bore acceptance on `1393a181`: both saved bore chunks pass, and the
  two signed fixture cuts build and agree with the accepted measures.
  In boss chunk 280, `fuse(fuse(bar, first), second)` still returns
  `Internal` because a section edge of `f22` ends at a node nothing
  else reaches. It shrinks to the same posed bar and two bosses as
  the Dec 3 artifact. The second boss has radius 1, an across offset
  of `-1.7581576648753987` on a bar of half-width `1.758861808003254`,
  and spans `z = 0` to `3.8544014739698933` in bar coordinates.
  The cause of the dangling section remains open.
  [Bore fixture evidence](adr/0122-keep-a-tangent-bore-seam-out-of-the-column-wall.md#evidence)
- Reproduce: the 11-25 seed, `ARRIS_PROPTEST_CASES=5000` and
  `ARRIS_PROPTEST_CHUNK=41` with `cargo nextest run -p arris-ops
  --test boolean_prop -E 'test(=a_plane_through_an_apex_or_a_pole_cuts_additively::shard_0)'`
  still report the cycle-turn fault on `f1` in `common(a, b)` on
  `bc07c586`. The 10-24 split draws use the earlier seed above and
  shard 6 of the 8-way `split_prop` properties.
- Evidence: four draws on three nights, each naming a different face.
  The backlog's coincident-quadric finding records the same error
  under different surface frames.
- C16 checkpoint: the 11-20 seed in shard 3, chunk 8 of
  `cut_many_is_the_chain_of_cuts` now reports a counts mismatch on
  `bc07c586`. The historical cycle-turn fault did not recur in this
  chunk replay. [Counts finding](#cut-many-differs-from-the-chain-of-cuts)
- C13 tangent-boss replay. Run `cargo nextest run -p arris-ops --test tangency_prop -E 'test(a_bar_with_bosses_tangent_to_its_ends_matches_its_closed_forms)'` with `ARRIS_PROPTEST_CASES=5000` and the run's seed and chunk above. The baseline `2c626718` and the candidate `431761bb` report the same shrunk inputs and dangling-edge refusals for all three draws. The traces show two causes outside [ADR-0095](adr/0095-planar-edge-images-read-the-two-trims.md).
  - Chunks 123 and 223 dangle on the bar end `f9`. The plane–plane sections of the end and the two boss caps run from the side–end edge to the tangent ruling. `pave/sections.rs` `along_block` reads those short blocks as pieces of the curved boss rims. The rim images `e27#2` and `e29#2` extend to the tangent seam at nodes with no other incident edge on `f9`. [One unposed boss](../tests/fixtures/boolean/fuse-tangent-boss-near-bar-edge/fixture.json) reproduces the fault on `f3` before ADR-0115. Its rim arc spans about `1e-4` rad. Open CASCADE gives one 10-face solid with volume `16.7852981625` and area `43.7118889804`.
  - Chunk 107 dangles on the cylinder wall `f16`. The pave has zero images. The bar cap's circular section is paved at the side crossings and the cylinder seam, but discards the short arc from the near crossing to the seam. In the [unposed reduction](../tests/fixtures/boolean/fuse-tangent-boss-past-bar-cap/fixture.json) the arc spans about `5e-4` rad. Its midpoint is classified on the cap boundary and both ends are claimed by cap edges, so `inside_block` discards the arc and the side's vertical section ends alone on the cylinder `f7`. Open CASCADE gives one 10-face solid with volume `19.1405926536` and area `47.4217782109`.
  - Chunk 233 returns `SplitFault::Turn` on the planar cap `f6`. Its
    coplanar pair places images `e33#0` and `e33#2` on `f6`. The near
    crossing merges into the bar's corner, about `1.2e-8` away, while the
    circle touches the bar end about `1.6e-4` from the corner. A
    [single boss on an unposed bar](../tests/fixtures/boolean/fuse-tangent-boss-coplanar-cap-corner/fixture.json)
    reproduces the fault. Open CASCADE gives one genus-0 shell of volume
    `19.14099265` and area `45.42357798`.
- C14 selection: 11-28 chunk 359 fails with the same dangling section
  on the bar end `f9` in `fuse(bar, boss)` on `4408202a` and
  `f5f0432a`. The shrunk pose and input are in
  `junit-blend-seam-high+ops-rest`. A radius-1 boss centre is
  `1.00330300572e-4` from the bar's side in its unposed coordinates.
  Replay with the 11-28 seed and cases above, `ARRIS_PROPTEST_CHUNK=359`,
  and the `tangency_prop` command. The signature matches chunks 123
  and 223. Trace its incidence before treating it as the same cause.
- Bucket selection: 11-29 `junit-blend-seam-high+ops-rest` reports a
  cycle of `f6` that fails to turn once in `fuse(fuse(bar, first), second)`.
  The same signature as 11-27 chunk 233 reproduces on `0ce5007e`. Use
  the 11-29 seed and cases above, `ARRIS_PROPTEST_CHUNK=617` and the
  `tangency_prop` command. The second boss is `5.66600784e-4` from the
  bar's side by its unposed coordinates. Compare its incidence with
  the coplanar cap corner reduction.
- Bucket acceptance on `c4ace373`: the three ignored fixtures still
  return `SplitFault`. The near-bar-edge and past-bar-cap fixtures
  report a dangling section edge on `f3` and `f7`, respectively.
  The coplanar-cap-corner fixture reports a cycle that does not turn
  once on `f0`. The 11-28 replay at chunk 359 and its recorded seed
  fails in `fuse(bar, boss)` with a dangling section edge on `f9`.
  The 11-29 replay at chunk 617 and its recorded seed fails in
  `fuse(fuse(bar, first), second)` with a cycle that does not turn
  once on `f6`. Each chunk was replayed with `ARRIS_PROPTEST_CASES=5000`.
- The I-beam acceptance run on `8562d1db` reproduces the same
  `SplitFault` signatures and faces for the three ignored fixtures.
  Both Nightly chunks preserve their shrunk inputs and faults.
  [Focused replay](../tests/fixtures/regression/benchcad-i-beams.md#kernel-checks-and-tangent-boss-controls).
- Tangent-boss inspection on `02e6dd04` reproduced all five failures.
  Every operand passed Full with zero unchecked rows, including chunk
  617's first union before and after native read-back. Its second union
  reproduced the same failure after that read-back.
  - **Coplanar cap corner.** On pair `f0/f6`, the transverse hit
    `h0` and crossing `x0` put the rim `e12` on the side edge `e0`
    at `1.125e-8` from the bar corner. Hit `h3` on the corner ruling
    `e4` and crossing `x2` on end edge `e3` join the same component.
    Canonical `v0` takes the operand corner and its tolerance grows from
    `1e-7` to `1.1125e-7`. The corner is already the end of both bar
    edges and the rim keeps its own pave at `t=3.1417426535903554`.
    Both in-cap rim images `e12#0` and `e12#2` are present and there
    are zero common blocks. In the written `f0` chart, `e12#0` ends at
    `(1.125e-8, 0)` and shares the node at `(0, 0)`. The arc stays on
    the inner side of the end trim `u=0` and touches it at `t=π`.
    Reading the raw rim derivative at its pave gives angle
    `4.712238980384127`, outside the node's interior wedge. The actual
    order is rim ray, end-edge ray at `4.712388980384690`, then the side
    stub at `0`. The rim's incoming twin chooses that stub clockwise
    and returns `Turn` before a cycle is measured.
  - **Chunk 617.** The same incidence appears in pair `f6/f21` of
    the second fuse. `h1/x1` put `e33` on side edge `e14` at
    `5.36415e-8` from the corner. `x2` on end edge `e15` joins
    the component at operand `v11`. Canonical section vertex `v1`
    has tolerance `1.53642e-7`. `e33#2` (its pave is at
    `t=3.14140330862205`) and `e33#0` are both imaged on `f6`,
    with zero common blocks. The long arc starts near
    `(5.36415e-8, -3.62313684282399)` and shares the corner node at
    `(0, -3.62313684282399)`. The order is side ray at `0`, end
    stub at `1.570796326794897`, then the departing rim ray at
    `1.570985671762640`. Again its clockwise successor is the stub.
    In both draws a diagnostic change to use the end-trim tangent for
    this rim departure and keep the rim's signed curvature restored
    both cap walks and yielded Full-clean unions with zero unchecked
    rows. The probe kept the canonical vertices, paves and images.
  - **Near bar edge and chunk 359.** `along_block` accepts short
    plane–plane sections as circular rim blocks because the canonical
    endpoints match and the sampled gap is within `1e-7`. In the
    unposed reduction it substitutes `e12#2/e14#2` on `f3`, with
    rim span `1.00000000167e-4` rad. In chunk 359 it substitutes
    `e27#0/e29#0` on `f9`, with span `1.00330301138e-4` rad.
    In both written end charts the imaged arcs each have a degree-one
    node at the contact ruling. The public pave model records that
    ruling as a contact. Bypassing this substitution in a diagnostic
    run left the straight blocks to the existing boundary verdict in
    `inside_block`, which declined them. Both unions passed Full with
    zero unchecked rows.
  - **Past bar cap.** `p0 f1/f7` paves the short circular block
    from side crossing `v0` at `6.2826853071587525` to seam vertex
    `v4` at `2π`. Its midpoint at `(3.99999996875, 0.000249999992)`
    in the planar cap chart winds inside. `inside_block` reads it
    in the boundary band and the ends are claimed by `e8` and `e9`,
    so it drops the block. In the written cylinder chart the near
    crossing at `(6.2826853071587525, 1)` has one incident block, the
    vertical section `s2`. The seam has a separate node at `(2π, 1)`.
    The circular section that would join them is absent.
    Retaining just this missing block in a diagnostic run closed both
    walks. The assembled cap piece `f10` from `f1`, bounded by
    `e8#0`, `e9#1` and the short arc, then failed L4. Its area is
    about `2.08e-11` over a perimeter of `1.000125e-3`. The oracle's
    ten-face STEP shares the bar's corner ruling and short end-trim
    line with the cylinder at a measured gap of about `1.25e-7`.
    Its top cap uses the long arc from the seam to the far crossing.
    Arris reads this STEP as a genus-zero solid with 14 vertices,
    22 edges and 10 faces, clean at Full with zero unchecked rows.
- ADR-0114 repairs the corner walk. The original 11-face reduction and
  the merged, exact and separate-corner controls agree with Open
  CASCADE. The two posed fuses from chunk 617 build through native
  read-back and agree with the closed forms. The 5000-case replays of
  chunks 617 and 233 pass.
- ADR-0115 repairs the bar-end incidence. The original near-edge fuse
  agrees with the Open CASCADE measures and probes. Arris builds one
  nine-face genus-zero shell and Open CASCADE adds a coplanar imprint
  to the end. The saved noncoplanar draws from 359, 421, 123 and 223
  succeed through public `fuse` and agree with the closed forms
  after native read-back. All four 5000-case chunk replays pass.
  [Incidence and imprint](adr/0115-a-tangent-rim-meets-a-planar-section-at-one-point.md)
- ADR-0116 keeps the exact short circle in the pave. At default chart
  clearance the fuse shares the short end trim with the cylinder and
  keeps the crossing ruling up to the cap corner. The committed
  volume, area, centroid and probes agree. The exact circular-segment
  inertia resolves two discrepancies in the direct Open CASCADE
  measurement. The saved posed fuses from chunks 107, 311 and 592 pass
  Full after native read-back and agree with their closed forms.
  [Cap crossing and L4](adr/0116-preserve-the-cap-crossing-beside-a-tangent-end.md)
- On the reviewed tangent-boss candidate `585ff65d`, the recorded draws
  from chunks 107, 123, 223, 233, 311, 359, 421, 592 and 617 pass their
  Nightly replays with `ARRIS_PROPTEST_CASES=5000` and the recorded
  seeds. Each saved failing fuse also succeeds in its recorded pose and
  agrees with its closed-form volume. For both chained draws, the second
  fuse also builds after native read-back of the first.
  [Replay and fixture evidence](../tests/fixtures/regression/tangent-boss-arrangements.md)
- The 11-30 Nightly on `d2a8cda2` repeats the bar-end dangling section
  on f9 in `fuse(bar, boss)`, chunk 277 from
  `junit-blend-seam-high+ops-rest`. The radius-1 boss centre is
  `1.262198656166e-4` inboard of the bar's side. The same seed, chunk
  and 5000-case count pass the focused `tangency_prop` replay on
  `6bd8932d` and `263156f1`.
- [ADR-0123](adr/0123-preserve-a-cap-crossing-at-an-interior-tangency.md)
  restores the cap crossing when the tangent pave lies inside the
  cylinder's written chart. The saved posed chain builds both fuses
  through native read-back. Both results pass Full with zero unchecked
  rows, agree with their reference measures and pass the provenance
  audit. The bare-bar reduction shows the same incidence. The imprinted
  cap control exercises the repair with a circular trim left by the
  first boss.
- On the C16 candidate `73b53a94603adf89b30ce2b1085306949dc48339`,
  boss chunks 280, 311, 421, 123, 223, 107, 592, 233, 359, 617 and 277
  and bore chunks 300 and 444 pass with their original Nightly seeds
  and `ARRIS_PROPTEST_CASES=5000`. The focused corpus passes with the
  oracle cache disabled. The live and read-back second fuse write
  identical native bytes. Budget and caller-poll interruption each
  restore the input bytes. The operation-wide cancellation check
  passes with the recorded step counts.
  [Fixture and replay evidence](../tests/fixtures/regression/tangent-boss-arrangements.md#c16-candidate-replay)
- Dec 4 `junit-blend-seam-high+ops-rest`: chunk 201 fails in
  `fuse(bar, boss)` with a dangling section on `f16`. The one posed boss
  has radius `2.241910904048649` and sits `0.0010083533107403` inboard
  of the bar side. The same shrunk case and fault reproduce on
  `79b3db61`. Chunk 423 fails on `f28` in `cut(bored, column)` in the
  artifact, with bore radius 0.4 and turn `4.7123621497121935`, and
  passes on `79b3db61`. Replay both with the Dec 4 seed, 5000 cases and
  the exact `tangency_prop` filters above.
- Dec 5 `junit-blend-seam-high+ops-rest`: bore chunk 206 fails
  `cut(bored, column)` with a dangling section on `f29` at radius 0.4
  and turn `3.141323315462728`. The exact
  `a_column_tangent_to_a_bore_matches_its_closed_forms` replay with
  the Dec 5 seed and 5000 cases passes on `5eaa8c17`.
  [Property job](https://github.com/arris-labs/arris/actions/runs/47510597776/job/145644747033)
- Dec 6 `junit-blend-seam-high+ops-rest`: on `e46b0d79`, bore chunk
  458 passes and boss chunk 387 reproduces the first-fuse dangling
  section on `f16`. The latter shrinks to a posed first boss of radius
  1 at across `-3.2313688445335114` on a bar of half-width
  `3.232120732684979`. Replay with the Dec 6 seed, 5000 cases and
  the exact `tangency_prop` test filters above.
  [Property job](https://github.com/arris-labs/arris/actions/runs/47637956723/job/146045440716)
- Dec 7 `junit-blend-seam-high+ops-rest` retains two shrunk draws:
  `a_column_tangent_to_a_bore_matches_its_closed_forms` chunk 22
  refuses the cut on dangling section `f27` (bore radius 0.4, turn
  `6.28297426751867`), and
  `a_bar_with_bosses_tangent_to_its_ends_matches_its_closed_forms`
  chunk 253 refuses the second fuse on `f22` (bar half-width
  `1.5619323485112933`, second boss across `-1.5604802217762583`).
  Use the Dec 7 seed and 5000 cases with those exact `tangency_prop` tests.
- State: measured for the split, section and multi-tool reports, which
  still need independent reductions. Passing tangent-boss and
  tangent-bore fixtures from C16 are in `boolean/`. The Dec 4
  first-boss draw remains open and needs a reduction.

### a-narrow-unmerged-cap-piece-has-no-selection-verdict

- What: Separate crossings on the side and end trims close a small cap
  piece between the two trims and the boss rim. Its interior sample is
  classified on the rim. Piece selection has no transverse side verdict
  for the loop made of two trim stubs and a coplanar image, and `fuse`
  returns a typed `Unsupported` naming the cap and circular edge.
- Evidence: At the default incident tolerance `1e-7`, tested boss
  offsets from `0.00045` through `0.0008` reach this refusal. Offsets
  `0.0009` and `0.001` build and pass Full. At `0.001`, raising just
  the incident tolerance to `1.4e-7` reproduces the refusal with the
  positive control's oracle measures and topology. The side crossing
  stays about `5e-7` from the corner. The selection fault occurs
  before a retained loop can be checked by L4.
- Reproduce: `cargo nextest run -p arris --test corpus --run-ignored only
  -E 'test(/^regression_fuse_tangent_boss_coplanar_cap_corner_(narrow|short_seam)$/)'`.
- State: fixture `regression/fuse-tangent-boss-coplanar-cap-corner-narrow`
  and `regression/fuse-tangent-boss-coplanar-cap-corner-short-seam`.
  [Narrow reduction](../tests/fixtures/regression/fuse-tangent-boss-coplanar-cap-corner-narrow/fixture.json)
  The merged-corner order is resolved by [ADR-0114](adr/0114-order-a-circular-image-at-a-merged-planar-corner.md).
- A tangency at the boss seam can end both the short rim image and
  the adjoining end-trim piece. Closed endpoint comparisons to
  rounding restore the cap walk. When the two-coedge loop has no
  interior sample, a written junction beyond L2 or a mean width
  below L4 yields the same named refusal. The short-seam reduction
  exercises both reasons with identical paves and images.
  [Merged short-seam reduction](../tests/fixtures/regression/fuse-tangent-boss-coplanar-cap-corner-short-seam/fixture.json)

### drill-seam-within-the-collar-cap-tolerance

- What: A transverse drill seam half a face tolerance below a filleted collar's cap gives `SplitFault::Turn` on the drill wall, with both operands clean at Full.
- Evidence: The cap receives an image of the drill seam between two torus hits within tolerance. The same drill cuts successfully with the seam on its exposed side. Its Open CASCADE measures preserve the result's symmetry.
- Reproduce: `cargo nextest run -p arris --test corpus --run-ignored only
  -E 'test(=regression_benchcad_shaft_collar_seam_within_tolerance)'`.
- State: fixture `regression/benchcad-shaft-collar-seam-within-tolerance`.
  [One-flank regression](../tests/fixtures/regression/benchcad-shaft-collar-seam-within-tolerance/fixture.json)
- The fix is: resolve near-cap seam images and section crossings consistently when the ruling and the cap plane are separated.

### narrow-i-beam-strip-changes-in-step-transfer

- What: A filleted beam cut with a `5e-8` inboard seam gap passes Full at
  `4.9e-8` parametric tolerance. Open CASCADE reads the Arris STEP as two
  shells with volume `912.1347160619`. Its direct recipe gives one shell
  with volume `935.8714080355`. Arris measures `935.8712429465` in memory.
- Reproduce: `ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus --run-ignored only -E 'test(=regression_benchcad_i_beam_fillet_seam_narrow_chart_step)'`.
- State: fixture `regression/benchcad-i-beam-fillet-seam-narrow-chart`.
  [Reduction and Open CASCADE record](../tests/fixtures/regression/benchcad-i-beam-fillet-seam-narrow-chart/fixture.json)
- The fix is: trace the narrow drill-wall strip through STEP transfer and compare the resulting topology against the direct recipe.

### cylinder-rim-pave-off-tangent-ruling

- What: An off-centre fitted cylinder crossing yields `SplitFault::Turn`
  at its tangent rim.
- Reproduce: `cargo nextest run -p arris --test corpus --run-ignored only
  -E 'test(=regression_fuse_cylinder_rim_pave_off_ruling)'`.
  [Two-cylinder fixture](../tests/fixtures/regression/fuse-cylinder-rim-pave-off-ruling/fixture.json)
- Evidence: The edge–face touch is on the exact ruling. The resolved
  rim pave lies `1.37e-7` across the ruling, outside both `1e-7` face
  tolerances. The order certificate in ADR-0104 requires a pave within
  the face tolerance. Open CASCADE gives one genus-0 shell with volume
  `321.294142` and area `292.4311376`.
- State: fixture `regression/fuse-cylinder-rim-pave-off-ruling`.
- The fix is: place the resolved hit on both supports at the tangent
  ruling before ordering the section rays.

### near-cap-arc-wall-crossings-refuse-fuse

- A plate cap half a model tolerance below the ruling between two
  circular prism walls leaves short crossings near that ruling. The
  arrangement returns `TangentContact` on the cap. Open CASCADE gives
  one shell of genus 1 and volume `75516.38824`.
- Reproduce: `cargo nextest run -p arris --test corpus --run-ignored only
  -E 'test(=regression_cad_recode_edge_vertex_contact_670_near_cap)'`.
- State: fixture `regression/cad-recode-edge-vertex-contact-670-near-cap`.
  Resolve the nearby crossing blocks independently of the one-sided
  ruling image rule in [ADR-0102](adr/0102-axial-trims-decide-planar-ruling-images.md).
  [Reduction](../tests/fixtures/regression/cad-recode-edge-vertex-contact-670-near-cap/fixture.json)

### near-wall-planar-corner-refuses-cut

- A rectangular through-cut whose corner is displaced half a model
  tolerance from a slanted prism wall still reports plane–line
  `Unsupported`. At four tolerances the inward offset leaves connected
  material and the outward offset separates it. Open CASCADE 8.0.1
  treats both half-tolerance offsets as a shared edge contact.
- Reproduce: `cargo nextest run -p arris --test corpus --run-ignored only
  -E 'test(=regression_cad_recode_edge_vertex_contact_167_near_wall)'`.
- State: fixture `regression/cad-recode-edge-vertex-contact-167-near-wall`.
  Resolve the offset crossings in the coincidence band independently of
  the exact planar split in [ADR-0103](adr/0103-a-planar-corner-can-span-a-wall.md).
  The [translated reduction](../tests/fixtures/boolean/cad-recode-edge-vertex-contact-167-far-wall/fixture.json)
  pins `Unsupported` for both signs after a common translation.
  [Reduction](../tests/fixtures/regression/cad-recode-edge-vertex-contact-167-near-wall/fixture.json)

### tangent-through-bore-far-pose-arrangement

- A cut whose bore touches two side walls fails at f10 because the face
  arrangement has a cycle that does not turn once. Both operands pass
  Full after a shared 90° rotation about `(1, 2, 3)` and translation by
  `(10000, 0, 0)`. The [ignored fixture](../tests/fixtures/regression/tangent-through-bore-far-pose/fixture.json)
  reproduces the fault before and after ADR-0101. Open CASCADE builds
  two solids with combined volume `17.71681469281793` and area
  `62.28318530716295`.
- Reproduce: `cargo nextest run -p arris --test corpus --run-ignored only
  -E 'test(=regression_tangent_through_bore_far_pose)'`.
- State: fixture `regression/tangent-through-bore-far-pose`.

### pull-handle-cylinder-section-incidences

- A common 15° turn about `y` leaves a dangling section on the crossbar
  wall. Its lower rim touch stays unpaved and both section blocks at
  that end are dropped before cap selection. The
  [turned reduction](../tests/fixtures/regression/fuse-pull-handle-cylinder-tangency-turned/fixture.json)
  records the same Open CASCADE solid and measures as the unturned fuse.
- A penetration of two entity tolerances leaves a piece of the upright
  top cap with no interior point at its chart clearance. The
  [shallow-overlap reduction](../tests/fixtures/regression/fuse-pull-handle-cylinder-tangency-narrow/fixture.json)
  records the Open CASCADE result, including touching wires on the
  crossbar wall. Four tolerances clear the arrangement band.
- Reproduce with `cargo nextest run -p arris --test corpus --run-ignored only
  -E 'test(/regression_fuse_pull_handle_cylinder_tangency_(turned|narrow)/)'`.

### cad-recode-sketch-contacts-after-the-bottom-edge-cut-audit

- Seen: the [C13 bottom-edge slice](../tests/fixtures/boolean/tangent-sketch-cut-from-bottom/README.md#bottom-edge-cut-replay). The
  [prefix audit](../tests/fixtures/boolean/tangent-sketch-cut-from-bottom/README.md#cad-recode-prefix-audit)
  gives the first refusing calls, original program hashes and oracle
  prefix records on the pinned wheel.
- Reproduce: replay the exact refusals for stems `71` and `317` using the
  candidate-wheel recipe and prefix procedure in the audit.
- The C13 wheel at `282761c2` and the C14 checkpoint wheel at
  `263156f1` build and agree with the pinned oracle on `47`, `322` and
  `791`. The other four rows still refuse with `OpDegenerateError`.
- In the prefix audit, `71` and `366` refuse during an interference
  query for a subtractive sketch region. The oracle's `71` shell has a
  four-use edge with nonparallel incident normals. The `366` oracle
  shell has two uses per edge throughout.
- The `394` prefix originally refused on an interference query. Its
  oracle has two shells sharing a ruling with two uses in each shell.
- `317` refuses at the second union with `NonManifold` naming `+v44`
  and `+v45`. Both operands build in isolation. The oracle's larger
  result shell has three three-use edges and one four-use edge around
  the cylinder in the square hole. The three odd counts include
  internal cylinder trim uses, each of which resolves into two
  oriented boundary uses.
- In the C16 checkpoint table on `bc07c586`, all four returned
  `OpDegenerateError`.
- At the Dec 6 selection, the `a2a9a327` wheel
  (`81dcf0b2681c54f6ccde9990f940149f1717d14a297df128260c0fd4c8350800`)
  repeats `TangentContact` in stem `366`: `+f2`, `+e2`, `+f6` in the
  isolated prefix and `+f5`, `+e5`, `+f9` in the complete program.
  The prefix program hash is
  `ca00ac4cd24282e2a13537df66839d743fea91e9b4df7253337a7d264c34654d`.
  The pinned Gym oracle reproduces both STEP hashes and measures. It
  also measures a shared volume of `149.08888333824103` when intersecting
  the isolated disc prism with the extended polygon prism used by the
  sketch query. The common's STEP hash is
  `608767ca6bf0741f20b886158e61a37984b00f7a0e89208279f9576196d289e0`.
- State: stem `366` is an agreement. A shared common block represents
  the cylinder seam and planar corner once. The common, cut and final
  union agree with Open CASCADE and pass Full after native read-back.
  [Fixture and replay evidence](../tests/fixtures/boolean/cad-recode-sketch-contact-366/README.md#acceptance-replay)
- At 394 selection the 366 retirement wheel at `0aff9ab9` repeats
  `TangentContact` in the full replay (`+f11`, `+e19`, `+f17`) and in
  the isolated right-hand extrusion (`+f2`, `+e4`, `+f8`).
  Isolate the call at `3:127–261` as `r` with the first two lines
  and a trailing newline. Its program SHA-256 is
  `a99f343cde6b0e61c76464dbbf3c487eac1942f2fe36e1f1156e93c7d10671a3`.
  The pinned Gym oracle reproduces the audited prefix STEP hash and
  measures volume `6291.0755638739565`, area `3238.5455969526984`,
  centroid `(23.735502632151924, 6.510261862518677, 4.000000000000001)`
  and bounds `[(14.187871218802542, -3.612128781197426, -9),
  (34.81212878119738, 18.207106781186546, 17)]`. The pinned full
  oracle row has four solids, 19 faces, volume `15755.942581490403`,
  and STEP SHA-256
  `6b784521efa6a0f484b00dd5b8ad0394da0a61a5b13a0d9201035e47eb8aff21`.
  [Prefix audit](../tests/fixtures/boolean/tangent-sketch-cut-from-bottom/README.md#cad-recode-prefix-audit) ·
  [Wheel and baseline](../tests/fixtures/boolean/cad-recode-sketch-contact-366/README.md#acceptance-replay)
- State: stem `394` is an agreement. A scoped common block lets the
  interference query measure the shared volume and the cut keep two
  touching lumps. The common, cut prefix and full stem pass Full after
  native read-back.
  [Fixture and replay evidence](../tests/fixtures/boolean/cad-recode-sketch-contact-394/README.md#acceptance-replay)
- At stem 71 selection, the 394 retirement wheel on `78159b3e`
  repeats `TangentContact (+f12, +e49, +f23)` in both the full
  program and the isolated prefix through the second sketch region.
  The prefix program SHA-256 is
  `4750723adfcf7fb43d9fd44836d55e63571114c44508a3fb4d37cf35107e8c31`.
  The pinned Gym oracle reproduces the audited prefix STEP hash.
  The prefix measures volume `169356.34139579334`, area
  `35766.00553001142`, centroid `(-6.80382195698734, -15.054990318030251, -0.5)`
  and bounds `[(-44, -50, -29), (44, 28, 28)]`.
  The full oracle has two solids and 38 faces, volume `178400.76176622068`,
  area `39602.78996646768`, centroid
  `(-6.154703943248971, -11.996231805967518, -0.5)` and bounds
  `[(-44, -50, -29), (44, 50, 28)]`. Its STEP SHA-256 is
  `cb05228937e2fc040645ebb21159668371e84096e1d7c38ccb21239a718f54d2`.
- Stem `71` now passes interference and common. The common matches
  Open CASCADE and passes Full live and after native read-back. The exact
  cut returns `NonManifold (+e49)` under S2 because its two material
  sectors reconnect through each cap in one lump. Supporting the exact
  cut requires a separate Solid contract decision.
  [Captured pair and independent oracle](../tests/fixtures/regression/cad-recode-sketch-contact-71/README.md)
- At 317 selection, the reviewed 71 wheel's fidelity row still names
  `+v44` and `+v45` in the same `OpDegenerateError`. The pinned full
  oracle has two solids and 49 faces, volume `69415.29031094382`,
  area `17525.970642851917` and normalized STEP data SHA-256
  `6820d690f7944d55736e5a34dffc89b9a65314e1a809c20a01f7c7de7e8e4a17`.
  [71 replay baseline](../tests/fixtures/regression/cad-recode-sketch-contact-71/README.md#acceptance-replay)
- State: the exact stem `317` union preserves its typed refusal in
  `inherited_contact`. The bridge puts the plate rim and pin seam in one
  lump. Ordinary edges keep the boundary connected with the four
  contact rulings removed from face adjacency. The reconstructed
  boundary violates S2 at each ruling, and the links at opposite ends
  require different pairings. Both signed radius offsets build and
  pass Full. Supporting the exact union requires a Solid contract
  decision.
  [Fixture and replay evidence](../tests/fixtures/regression/cad-recode-sketch-contact-317/README.md#acceptance-replay)
- Clarify Python `Model.fuse`'s docstring to cover source edges and
  vertices named by same-lump contact refusals.

### cad-recode-380-oracle-mass-properties-at-the-second-union

- What: The pinned Open CASCADE measurement differs from Arris after
  the second union. Both results build with 32 faces and two pieces.
- Where: CAD-Recode validation stem `380`, program SHA-256
  `ab67e1a7621aa0ed7dd60e4a40d27629d67f90989dd614f6e1a84242a6c407d1`.
- Seen: the [notched arc replay](../tests/fixtures/sweep/assemble-notched-arc/README.md#notched-arc-release-wheel-replay) at Arris
  `a48dea105995808ff34d93588776ecfc894b8dbc` and confirmed at
  `af306aec7d43acdc9b7dc276b6598f4149152996` with arris-gym
  `90051d8c7f3f08ebb36f6a6a1c92ac60a042d84e`.
- Reproduce: Run the [C13 candidate-wheel recipe](../.agents/skills/close-cycle/SKILL.md#cad-recode-on-the-c13-candidate)
  with a slice containing `380`. Read the program with
  `arris_gym.census.cadrecode.read()`. Replay the first union (omit the
  last `.union(...)`) and the last union's cylinder argument separately
  with the sandbox and `tools/oracle_run.py`'s `run_many`. Both operands
  agree. The mismatch survives removing the intermediate union with the
  disjoint rectangular prism and the `.push([(-1,13)]).circle(1,mode='s')`
  bore from the prism sketch. That two-operand program (using `r = ` and
  a final LF) has SHA-256
  `976d63da1e196bb69a6865010dc38019fb2d471e679931321b7c6302a1ffc085`.
- Evidence: The full result measures volume `76583.00599186412` and area
  `19670.05692438963` in Arris and `76583.02304399748` and
  `19670.0594658019` in the pinned oracle. In the oracle environment,
  measure the CadQuery result shape with the adaptive overloads of
  `BRepGProp.VolumeProperties_s` and `SurfaceProperties_s`, passing
  `1e-10` as the third argument. They return volume
  `76583.00599080056` and area `19670.05692407572`. The relative
  differences from Arris are `1.39e-11` (volume), `1.60e-11` (area)
  and `1.77e-12` (centroid normalized by the bounds diagonal), within the
  existing `1e-9` limits. The adaptive results agree across requested
  precisions `1e-8`, `1e-10` and `1e-12`. Reading the oracle's fresh
  STEP back into Open CASCADE and repeating those measurements also agrees.
- State: measured. The C14 wheel at `6bd8932d` and the C16 checkpoint
  wheel at `bc07c586` build the program. Both comparisons with the
  frozen oracle remain `unclassified`.
- The fix is: validate adaptive integration on the consumer oracle and
  regenerate the affected reference measures.

### benchcad-retainer-cap-near-contacts

- What: Full reports L5 on signed plate offsets of `±5e-8`. At `+1e-7`
  the cylinder face split has a dangling edge. At a mesh chord of `0.001`,
  the `±1e-5` offsets and a cylinder seam at 100° leave cap chords crossing.
- Where: the retainer near-contact and seam-mesh corpus regressions.
- Seen: the [C13 retainer plate replay](../tests/fixtures/boolean/retainer-plate-arc-union/README.md#retainer-plate-arc-union-replay)
  closes the 24 original programs. The offset and seam controls expose
  these separate failures at `b85a5ad0`.
- Reproduce: `cargo nextest run -p arris --test corpus --run-ignored only
  -E 'test(/regression_retainer_plate_arc_union_(near|offset|separated|intersecting|seam)/)'`.
- Evidence: Open CASCADE builds the intermediate offsets as one genus-zero
  solid. The finer `1e-5` chord closes the mesh for the `±1e-5` offsets.
  See the [near-contact cases](../tests/fixtures/boolean/retainer-plate-arc-union/README.md#remaining-near-contact-cases).
- State: fixture `regression/retainer-plate-arc-union-near-contact` and
  `regression/retainer-plate-arc-union-seam-mesh`.
- The fix is: reconstruct and split the near circular intersections and
  keep the valid cap boundaries ordered at coarse chords.

### Tilted Venturi loft measures and admission

- The explicit three-circle prefix meets Gym's padded bounds limit
  and passes Full live and after native read-back. The frozen prediction
  still receives `unsupported_api` at `Solid.makeLoft`.
- Against Gym's frozen Open CASCADE measures, the explicit
  loft's relative volume and area gaps are `2.37084e-7` and `2.71171e-9`.
  Its centroid distance over the oracle diagonal is `9.91782e-6`.
  Converged integration of the stored surfaces gives `3.91810e-9`,
  `2.71171e-9` and `9.45335e-10`. The unresolved Z first-moment
  interval is `[-3.72e-16, 3.72e-16]`.
  [Measure replay](../tests/fixtures/query/gym-tilted-circle-loft/README.md#measure-error-budget)
- The frozen CadQuery factory remains a Gym admission question.
  The eight-section outer loft still has a 0.151% volume gap.

### benchcad-cross-hole-bounds-on-the-pinned-baseline

- What: the same Arris 0.12.0 baseline records 198 `arris_bug` bounds
  verdicts backed by `cq-cross-hole-bounds`. Both sides build all 198
  programs. The recorded bounds deltas range from `1.3963e-4` to
  `4.7018e-3`, against a `1e-6` comparison limit.
- Seen: 126 clevis pins and 72 shaft collars. The pinned fidelity
  and oracle rows agree on every program hash. For example,
  `clevis_pin_000209_s20260507` has hash
  `bdcb1f751246b206dbc1a46ddd68bfacb084b6fb655032711a9acda7f8dfad34`
  and `shaft_collar_000067_s20260507` has hash
  `ed1e4b4337aa6b15d14813a3ec99f25dc4fa3e306346a952a50fcbebcc4e0023`.
  [Pinned fidelity table][benchcad-c14-pinned-fidelity]
- Reproduce: select fidelity rows whose verdict evidence path is
  `tests/fixtures/regression/cq-cross-hole-bounds` and use their stems
  in `--slice` with the pinned oracle. The consumer reduction gives
  exact bounds `[-2, -2, 0]` to `[2, 2, 2]` for a cross-drilled
  cylinder. [Pinned replay][benchcad-c14-pinned-replay] ·
  [Consumer reduction](https://github.com/arris-labs/arris-gym/tree/1d577e97620336a122099bce4d01f66d7b4abe82/tests/fixtures/regression/cq-cross-hole-bounds)
- C15 opening replay (2026-12-02): Arris `263156f1` and locked
  arris-gym `fe5a8446`. All 198 programs build with hashes matching the
  baseline and oracle. Read each native body back and compare
  `Model.tight_bounds` against the pinned oracle. All 126 clevis pins
  and 72 collars meet the `1e-6` absolute limit, with a maximum delta
  of `1.24e-7`. The historical verdicts used ordinary bounds.
- State: reconciled. The current wheel builds all 198 programs, and
  every body passes Full after native read-back with zero violations
  and zero unchecked rows. Both queries meet the `1e-6` bounds limit.
  The largest tight delta is `+1.236316977681895e-7` on `max_z` of
  `clevis_pin_015960_s20260505`.
  [Replay report](../tests/fixtures/query/tight-bounds-cross-hole/report.json)
- Follow-up: measure the 198 residual Gym outcomes with independent
  references matched by stem and source hash. Volume and normalized
  centroid exceed Gym's limits for all 198 programs, and area exceeds
  its limit for 197. Both scoring passes classify all 198 as
  `unclassified`. Four additional collars listed in Gym 0.13.0 are
  outside the historical slice.

[benchcad-c14-pinned-report]: https://github.com/arris-labs/arris-gym/blob/1d577e97620336a122099bce4d01f66d7b4abe82/tests/fixtures/c2/benchcad/arris-report.md
[benchcad-c14-pinned-replay]: https://github.com/arris-labs/arris-gym/tree/1d577e97620336a122099bce4d01f66d7b4abe82/tests/fixtures/c2/benchcad
[benchcad-c14-pinned-fidelity]: https://github.com/arris-labs/arris-gym/blob/1d577e97620336a122099bce4d01f66d7b4abe82/tests/fixtures/c2/benchcad/fidelity.json.gz

### benchcad-piston-bounds-after-a-transverse-bore

- Seen: 56 piston rows in the pinned BenchCAD fidelity table cite
  `cq-through-side-bore-cylinder-bounds`. The reduction of
  `piston_000251_s20260505` revolves a radius-6 blank from Y = 0 to 12
  and drills along Z with radius 2 at Y = 5. All six extrema survive.
  [Reduction and independent measures](https://github.com/arris-labs/arris-gym/tree/1d577e97620336a122099bce4d01f66d7b4abe82/tests/fixtures/regression/cq-through-side-bore-cylinder-bounds) ·
  [Pinned fidelity table][benchcad-c14-pinned-fidelity]
- Replay: on Dec 5, all 56 pinned hashes matched the fidelity and oracle
  archives. The 0.13.0 and `da1c6faa` development wheels built all 56
  with Full after native read-back, zero violations and zero unchecked
  rows. Padded bounds miss the `1e-6` limit on all 56, with a maximum
  coordinate delta of `0.011918`. Tight bounds meet that limit on all
  56, with a maximum delta of `1.16e-7`. The frozen oracle also differs
  on non-bounds measures, including a relative volume delta of
  `3.24e-6` on the source piston.
- State: resolved for padded bounds. With the release wheel, the Gym
  reduction and all 56 pinned pistons meet the bounds limit. The
  largest piston delta is `2.0000000234e-7`, and all 56 pass Full after
  native read-back. The non-bounds measures and native body digests
  match the development baseline. The 56 frozen verdicts remain
  unclassified with measure differences.
  [Reduction and replay](../tests/fixtures/query/cq-through-side-bore-cylinder-bounds/README.md#release-wheel-replay)

### benchcad-rounded-rim-bounds

- What: the padded box extends above the retained cap of
  `cam_001007_s20260505` by `0.0004628821772632914`. Its Gym
  reduction, `cq-keyway-through-filleted-rim-bounds`, has the same
  excess. The slot on `spacer_ring_002522_s20260505` leaves its highest
  Y at the edge of the full-radius wall, `52.39509137314296`. Arris
  reports `52.4100001`. Its Gym fixture is
  `cq-slot-into-rounded-rim-bounds`.
- Seen: the frozen Gym report for Arris 0.13.0 has two successful builds.
  Their maximum bounds deltas from the oracle are `0.0004627821772632914`
  and `0.014908626857035756`, respectively, against a `1e-6` limit.
  The full cam also has relative volume and area deltas of approximately
  `0.001505` and `0.003129`. The ring's relative volume delta is
  `9.15e-7`; its section integral supplies the independent measure.
  [Frozen Gym 0.13.0 report](https://github.com/arris-labs/arris-gym/blob/abecaa23b8fc61ddcabf0a8d40d081c1c1f07e87/tests/fixtures/c2/benchcad/arris-report.md)
- State: resolved for padded bounds. Both pinned programs and both Gym
  reductions meet the `1e-6` bounds limit on all six sides and pass Full
  before and after native read-back. Both programs keep their baseline
  native bodies and non-bounds measures. The full cam's volume, area,
  centroid and face-count differences from Open CASCADE remain open.
  [Reduction fixtures and replay report](../tests/fixtures/query/benchcad-rounded-rim-bounds/README.md)

### keyway-tangent-to-the-cylindrical-bore-wall

- What: a 1-wide through keyway ending at `y = 2.0` touches the
  radius-2 cylindrical bore along a ruling below the top chamfer. The
  original cut raises `OpInternalError` because a cycle of face `f22`
  does not turn once.
- Seen: Arris 0.13.0 and the release-mode development wheel from
  `71215b8d`, with Gym `abecaa23b8fc61ddcabf0a8d40d081c1c1f07e87`.
- Reproduce: in the [pinned Gym reduction][gym-tangent-keyway], change
  `.center(0.0, 1.25)` to `.center(0.0, 1.0)` and `.rect(1.0, 2.5)` to
  `.rect(1.0, 2.0)`. Run the resulting source through
  `arris_gym.Sandbox().run(program, dialect="cq", timeout=60)`.
  Program SHA-256 `b15de75c839a00108e4cbd2300a3a6c46b5a1ae518ae678fb672c9d2013569c2`.
- Evidence: Gym's `tools/oracle_run.py` with CadQuery 2.3.0 and Open
  CASCADE 7.9.3.0 builds one solid with 15 faces, volume
  `3862.6010589298494`, area `1674.408591787047` and centroid
  `(2.3020982314786e-14, -0.00010267922335524054, -0.014421101476686689)`.
  Its STEP SHA-256 is
  `9c5248f336613505839a25be372cd2558eb79f1f828b232e640fa5b81c29486a`.
  Arris and the oracle build the `1.99` and `2.01` controls.
- State: resolved 2026-12-06. The exact cone–plane conic orders the
  section rays at the chamfer junction. The cut and both controls
  match the pinned measures and probes and pass Full before and after
  native read-back. The exact cut retains one far wall and both
  contact vertices.
  [Bore-wall fixture and replay](../tests/fixtures/boolean/benchcad-bore-wall-keyway/README.md) ·
  [ADR-0134](adr/0134-an-exact-conic-orders-a-section-in-the-cone-chart.md) ·
  [Chamfer rim fixture](../tests/fixtures/boolean/benchcad-tangent-keyway/README.md)

[gym-tangent-keyway]: https://github.com/arris-labs/arris-gym/tree/abecaa23b8fc61ddcabf0a8d40d081c1c1f07e87/tests/fixtures/regression/cq-keyway-tangent-to-bore-chamfer-rim

### split-sides-differ-from-the-body-by-1e-8

- What: the two sides of a split do not add up to the body (or fused, return it) within the property's bound: volume `137.24890858034738` against `137.24890677390906` (1.3e-8 relative), `92.18650840929413` against `92.18650763835187` (8e-9), and an area `44.072387211050064` against `44.07238750630362` (7e-9).
- Where: `the_sides_add_up_to_the_body::shard_1`, `the_sides_fused_are_the_body::shard_1`, `a_reversed_plane_turns_the_sheet::shard_1` (`crates/arris-ops/tests/split_prop.rs:236`).
- Seen: runs 40469593843 (10-27, area), 40842304608 (10-29, fused volume), 41611704820 (11-03, both volumes), commits `83b4152d` and `bbcea937`; 11-03 seed `5078719ef4595b8e11268bd4e2f6ee8e06947062f001f3e0e3c472c2a34fff81`, 5000 cases; and 11-10 (run 42771888324, commit `148e0bfa`, seed `146a623ac4a8012181e40b52ebd863a16cb1f15e5f3c8cbb3699e78c13516055`, job 129681410953): `the_sides_fused_are_the_body`, fused volume `777.4528383997541` against `777.4528420883281` (4e-6 absolute, 5e-9 relative) at `split_prop.rs:236`. Reconciled at C12 close: `a_reversed_plane_turns_the_sheet` area 38.17746939497706 against 38.17746957138968 (11-11, run 42994822093, chunk 92) and 15.860802020619927 against 15.860802161608358 (11-18, run 44282488347, chunk 96), `split_prop.rs:236`, 4.6e-9 and 8.9e-9 relative.
- C14 checkpoint: 11-30 `junit-boolean-quadric+split` reported two
  known signatures in shard 0. Chunk 140 of
  `a_reversed_plane_turns_the_sheet` reports area `36.213635965306366`
  against `36.213635684556436` (relative gap `7.75e-9`). Chunk 110 of
  `the_sides_fused_are_the_body` reports volume `591.1488295300647`
  against `591.1488245454838` (relative gap `8.43e-9`). Both chunks
  reproduce with identical measurements on `6bd8932d`.
- Dovetail selection: Dec 1 `junit-boolean-quadric+split` repeats the
  known reversed-plane area signature in shard 1, chunk 102.
  The areas are `87.42638128922853` and `87.4263816573626`.
  Replay with the Dec 1 seed, `ARRIS_PROPTEST_CASES=5000`,
  `ARRIS_PROPTEST_CHUNK=102` and
  `cargo nextest run -p arris-ops --test split_prop -E 'test(=a_reversed_plane_turns_the_sheet::shard_1)'`.
- Reproduce: use the 11-30 seed, case count and either chunk with
  `cargo nextest run -p arris-ops --test split_prop -E 'test(/^(a_reversed_plane_turns_the_sheet|the_sides_fused_are_the_body)::shard_0$/)'`.
  The 11-10 fused-volume draw uses its seed above, chunk 122 and
  `test(/the_sides_fused_are_the_body/)`.
- Evidence: the three differences are of one size, 7e-9 to 1.3e-8, near the walked blends' measure error (`mass-properties-of-a-thick-torus-inertia` and the fit tolerance), not a missing face.
- State: measured.
- The fix is: shrink to a fixture and decide whether the bound or the measure of a NURBS face (the surface grid) is at fault.

### blend-properties-leave-s5-undecided

- What: `nothing unchecked` fails on a blend: `S5?` plane against NURBS (`run_over_edge::oblique_chains_meet_on_the_rulings_offset`, `blend_prop/support.rs`), torus against torus and cylinder against torus (`four_edge_vertex::fillets_through_a_vertex_of_four_edges_match_their_closed_forms`, `blend_prop/four_edge_vertex.rs`).
- Where: `crates/arris-ops/tests/blend_prop/`, shards 0 to 3 of 4.
- Seen: runs 39741382716 (10-22), 40073513937 (10-24), 40842304608 (10-29), 41292271476 (11-01), 41421013263 (11-02), 41611704820 (11-03: plane against NURBS twice, torus against torus once), commits `52b039f5` to `bbcea937`; 11-03 seed `5078719ef4595b8e11268bd4e2f6ee8e06947062f001f3e0e3c472c2a34fff81`, 5000 cases. Reconciled at C12 close: `four_edge_vertex::fillets_through_a_vertex_of_four_edges_match_their_closed_forms` `nothing unchecked` again on 11-11, 11-13 and 11-20 (runs 42994822093, 43401805679, 44715397671, `blend-rest`), and `oblique_chains_meet_on_the_rulings_offset` ended by the job limit, `process aborted with signal 15`, on 11-20 (`blend-named+corpus`).
- C13 selection: Known signatures in 11-22 `junit-blend-named+corpus` ×2; 11-23 `junit-blend-named+corpus` ×1; 11-25 `junit-blend-named+corpus` ×2. The four-edge fillet property also reported the same undecided torus pair f35/f36 on 11-22 (chunk 64), 11-23 (chunk 23) and 11-25 (chunk 9) in `junit-blend-rest`. On 11-26 `junit-blend-named+corpus` reported three known signatures.
- Bucket selection: 11-29 `junit-blend-named+corpus` repeated three
  known signatures for `oblique_chains_meet_on_the_rulings_offset` in
  shards 0, 1 and 3 (chunks 5, 18 and 24).
- C14 checkpoint: 11-30 `junit-blend-named+corpus` reported
  `oblique_chains_meet_on_the_rulings_offset` in shard 2 chunk 28
  (plane/NURBS f64/f72 and f68/f78 undecided) and shard 3 chunk 38
  (f43/f53 and f47/f55). Both chunks reproduce the same pairs on
  `263156f1`.
- Reproduce: `ARRIS_PROPTEST_SEED=5078719ef4595b8e11268bd4e2f6ee8e06947062f001f3e0e3c472c2a34fff81 ARRIS_PROPTEST_CASES=5000 cargo nextest run -p arris-ops --test blend_prop -E 'test(/^(run_over_edge::oblique_chains_meet_on_the_rulings_offset|four_edge_vertex::fillets_through_a_vertex_of_four_edges)/)'`.
  To replay the 11-30 oblique-chain draws, use that run's seed, the
  respective chunk and the exact `run_over_edge::oblique_chains_meet_on_the_rulings_offset::shard_N`.
- Dec 4 `junit-blend-named+corpus`: shard 1, chunk 46 leaves the same
  plane/NURBS pairs `f43/f53` and `f47/f55` undecided at S5. Replay with
  the Dec 4 seed and the shard-1 filter above.
- Dec 5 `junit-blend-named+corpus`: the oblique chains leave
  plane/NURBS pairs `f43/f53` undecided in shards 0 and 2, chunks 40
  and 72, and `f64/f72` in shard 1, chunk 23. `junit-blend-rest`
  leaves cylinder `f26` against torus `f36` undecided in `s3` on
  `four_edge_vertex::fillets_through_a_vertex_of_four_edges_match_their_closed_forms::shard_2`,
  chunk 31. The latter reproduces on `5eaa8c17` with that exact
  test name, the Dec 5 seed and 5000 cases.
  [Four-edge fillet job](https://github.com/arris-labs/arris/actions/runs/47510597776/job/145644747068)
- At `282761c2`, 11-23 chunk 23 still leaves the torus pair undecided in
  `four_edge_vertex::fillets_through_a_vertex_of_four_edges_match_their_closed_forms::shard_0`.
- Evidence: the same S5 gaps the backlog lines on two faces of one torus and on a plane against a torus in a far pose describe; the oblique chains' shards ran 473 s to 15,793 s and were cancelled by the job limit on 11-01 to 11-03.
- Dec 6: shard 0 chunk 36 leaves plane/NURBS `f43/f53` undecided.
  Shard 2 chunk 74 also leaves `f47/f55` undecided. Replay the exact
  oblique-chain shard with the Dec 6 seed and 5000 cases.
- Dec 7 `junit-blend-named+corpus` repeats the oblique-chain S5 failure,
  shard 0 chunk 8 and shard 1 chunk 109. The shrunk inputs and exact test
  names are in the artifact. Replay with the Dec 7 seed and 5000 cases.
- State: measured.
- The fix is: S5 decides a NURBS blend face against its plane/torus neighbours (one of the backlog lines above); the properties then drop their exclusion.

### extrema-surfaces-and-neighbours-fail-on-nurbs-grids

- What: `arris-geom::extrema_surfaces` fails its NURBS shards and `random_pairs` on all 13 nightlies from 10-22 to 11-03: the grid's or the sample's extremum is not among the reported points (a degree-1 or degree-2 NURBS surface or a cone); also `extrema_surface::random_nurbs_pairs::n1`/`n3` (10-24, 10-28).
- Where: `nurbs_feet::n0`..`n2`, `nurbs_heights::h0`..`h2`, `random_pairs::s0`..`s3` (`crates/arris-geom/tests/extrema_surfaces.rs`).
- Seen: every night 10-22 to 11-03 (runs 39741382716 to 41611704820); earlier seeds `05c5e3bc…d965466` and `f39a418b…71da79d` (10-16 and 10-20, `cd10106`); latest `5078719ef4595b8e11268bd4e2f6ee8e06947062f001f3e0e3c472c2a34fff81` (11-03, `bbcea937`, run 41611704820), 5000 cases.; 11-07 (run 42356866658, seed `5f5f0065…29df`): `extrema_surfaces` `nurbs_feet::n0` and `n2`, and `line_nurbs`'s `a_random_nurbs_is_met_where_its_grid_is_pierced::shard_3`; and 11-10 (run 42771888324, commit `148e0bfa`, seed `146a623ac4a8012181e40b52ebd863a16cb1f15e5f3c8cbb3699e78c13516055`, job 129681411106): `nurbs_heights`, the grid's maximum at uv [0.4231770833333426, 0.026367187500003903], point [8.49, -29.71, -37.44], is not among the 2 reported points (chunk 8, `ARRIS_PROPTEST_SEED=146a623ac4a8012181e40b52ebd863a16cb1f15e5f3c8cbb3699e78c13516055 ARRIS_PROPTEST_CHUNK=8 ARRIS_PROPTEST_CASES=5000 cargo nextest run -p arris-geom --test extrema_surfaces`) Reconciled at C12 close: still failing on 11-11 (`nurbs_heights`, the grid's minimum at [0.9189, 1.2705] not among 5 reported points), 11-13 (`nurbs_feet`, maximum at [0.4531, 1.3333], 1 reported), 11-14 (`random_nurbs_pairs`, chunk 38), 11-18 (`nurbs_feet`, maximum at [0.6774, 1.4502], 5 reported) and 11-19 (`random_nurbs_pairs`, chunk 17), runs 42994822093, 43401805679, 43578225814, 44282488347, 44504517451.
- C13 selection: Known signatures in 11-22 `junit-boolean-crossing+workspace-rest` ×3; 11-23 `junit-boolean-crossing+workspace-rest` ×5; 11-24 `junit-boolean-crossing+workspace-rest` ×4; 11-25 `junit-boolean-crossing+workspace-rest` ×4. `nurbs_heights` reported missing grid minima on 11-22 (chunk 116), 11-23 (chunks 96 and 181) and 11-24 (chunks 134 and 6). On 11-26 `junit-boolean-crossing+workspace-rest` reported four known signatures and one new triage signature for this finding. In `nurbs_heights` chunk 92 the grid minimum at (0.2333984375, 0.806640625) was missing from six reported points. On 11-27, `junit-boolean-crossing+workspace-rest` reported five known signatures (feet in chunks 29, 41 and 175 and heights in chunks 14 and 148). The new heights minimum signature in chunk 90 missed the grid point at (0.739990234375, 0.6944986979167075) with one reported extremum.
- C14 selection: 11-28 repeated five signatures in `extrema_surfaces`.
  The grid missed extrema in `nurbs_feet` shards 0, 1 and 2
  (chunks 131, 80 and 20). `random_pairs` missed sampled minima
  in shards 0 and 3 (chunks 135 and 118).
- Bucket selection: 11-29 `junit-boolean-crossing+workspace-rest` had
  four known signatures in `nurbs_feet` shards 0, 1 and 2 (chunks 3,
  135 and 5) and `random_pairs` shard 0 (chunk 137).
- C14 checkpoint: 11-30 `junit-boolean-crossing+workspace-rest`
  reported missed minima in `nurbs_feet::n0` chunk 119 at
  `[0.48339843750003697, 2.99951171875]` and `nurbs_feet::n2` chunk 45
  at `[1.9704182942708341, 0.5401407877604167]`, and a missed maximum in
  `nurbs_heights::h0` chunk 178 at `[2.040283203125, 0.9320882161458757]`.
  All three replay with the same witnesses on `263156f1`.
- Dec 3 [property job](https://github.com/arris-labs/arris/actions/runs/47003281338/job/143901500742):
  `nurbs_heights::h2` misses the sampled minimum at
  `[1.59277343749997, 0.7930094401042014]` among three reported points.
  Chunk 16 reproduces on `f13c1f85` and the C16 candidate `bc07c586`
  with the run table's seed and 5000 cases using the exact-test filter
  below. The artifact has its shrunk surface and frame.
- Dec 4 `junit-boolean-crossing+workspace-rest`: `nurbs_feet::n0` and
  `::n2` miss grid minima in chunks 31 and 21 and `::n1` misses a grid
  maximum in chunk 117. `random_pairs::s3` misses a sampled minimum at
  approximately `[-995, -765]` in chunk 38. Replay each exact test with
  the Dec 4 seed and 5000 cases.
- Dec 5 `junit-boolean-crossing+workspace-rest`: `nurbs_feet::n0`,
  `::n1` and `::n2` miss grid minima in chunks 4, 79 and 24.
  `nurbs_heights::h1` misses a grid maximum in chunk 55, and
  `random_pairs::s1` misses a sampled minimum in chunk 21. Replay
  each exact test with the Dec 5 seed and 5000 cases.
- Reproduce: `ARRIS_PROPTEST_SEED=5078719ef4595b8e11268bd4e2f6ee8e06947062f001f3e0e3c472c2a34fff81 ARRIS_PROPTEST_CASES=5000 cargo nextest run -p arris-geom --test extrema_surfaces`.
  For a focused replay, set the run's seed and chunk and use
  `-E 'test(=nurbs_feet::n0)'` or the other exact test name above.
- At `282761c2`, 11-27 chunk 90 still misses the same grid minimum in
  `nurbs_heights::h1`.
- Evidence: 11-03 `random_pairs::s3`: the sample's local minimum at [4.9131, 189.479] (39.2667) is not in `SurfaceExtrema`; 10-31 `random_pairs::s2`: [2.0153, -196.0547] (13.0301); 10-25: `isolated: []` for a minimum at 14.818. None panics; none shrunk. (The line this replaces recorded 10-16 and 10-20.)
- Dec 6: `nurbs_feet::n0`, `::n1` and `::n2` miss grid minima in
  chunks 143, 72 and 40. Replay each exact test with the Dec 6 seed and
  5000 cases.
- Dec 7 `junit-boolean-crossing+workspace-rest` misses grid minima in
  `nurbs_feet` shards `n0`, `n1` and `n2` (chunks 45, 17 and 39)
  and `nurbs_heights::h2` chunk 8, the latter at
  `[0.6178385416666661, 0.789713541666655]`. The artifact retains the
  shrunk inputs. Use the Dec 7 seed and 5000 cases.
- State: measured.
- The fix is: shrink one NURBS case to a `regression/` fixture; the grid seeds miss a minimum on a long NURBS domain.

### nurbs-trace-and-section-properties

- What: three signatures in `workspace-rest`: `refused: the section of the torus surface and the cone surface is degenerate: turning points of the section that cannot be told apart` (`trace_torus` `random_torus_and_cone_pairs_trace` and `random_horn_and_spindle_sections_keep_their_band`, five nights 10-29 to 11-03; `trace_nurbs` `random_nurbs_and_torus_pairs_trace`, `random_nurbs_and_cone_pairs_trace`, six nights 10-23 to 11-01; `trace::random_cone_pairs_trace`, `random_cylinder_and_cone_pairs_trace` on 10-23); a traced point `0.0063` off the other surface (`trace_nurbs.rs:1208`, 10-31); and `fit: the fit still deviates` past 3704 to 4028 spans (`intersect_surfaces::every_other_pair_is_unsupported`, 10-22, 10-24, 10-27, which runs 10,907 s to 19,236 s).
- Where: `crates/arris-geom/tests/{trace_torus,trace_nurbs,trace,intersect_surfaces}.rs`.
- Seen: 12 of the 14 nightlies (`trace::` every night to 11-03); 11-02 `bb2adb029f2f2ba0f9f8f5bb45346089ce64fde4c649e8b2309a7b96ed72c9cc` (`random_horn_and_spindle_sections_keep_their_band`, 40 s), 10-31 `95d17cab42b9c0ff1c9a10c44cef534e01e57635ffe1d795124538a8ba8575d5` (`random_nurbs_and_cone_pairs_trace`), 5000 cases.; 11-07 (run 42356866658, seed `5f5f0065…29df`, `trace_torus::random_horn_and_spindle_sections_keep_their_band`, 181 s) Reconciled at C12 close: the torus-and-cone refusal again on 11-11 and 11-19 (`random_torus_and_cone_pairs_trace`, chunks 532 and 359), the NURBS-and-cone one on 11-16 (chunk 455); `every_other_pair_is_unsupported` timed out on 11-11, 11-14, 11-17 and 11-19; and on 11-12 (run 43194870920, seed `c0fbeb5078d4b7e20262d61a0442100c3c13b6405d3436bb319a3cc96a2baa52`, chunk 283) `trace::random_cylinder_and_cone_pairs_trace`: a traced point 3.54e-6 off a surface, `trace.rs:580`.
- C13 selection: Known signatures in 11-23 `junit-boolean-crossing+workspace-rest` ×1; 11-24 `junit-boolean-crossing+workspace-rest` ×2; 11-25 `junit-boolean-crossing+workspace-rest` ×1. `trace::random_cylinder_and_cone_pairs_trace` points were 1.60e-5 and 9.58e-7 off a surface on 11-22 (chunk 496) and 11-24 (chunk 480). Run `cargo nextest run -p arris-geom --test trace -E 'test(/random_cylinder_and_cone_pairs_trace/)'`. `trace_torus::random_horn_and_spindle_sections_keep_their_band` returned a torus–torus degeneracy on 11-22 (chunk 86): three or more turning points within tolerance. On 11-27, `junit-boolean-crossing+workspace-rest` reported one known `trace_torus::random_horn_and_spindle_sections_keep_their_band` signature in chunk 532.
- C14 selection: 11-28 `junit-boolean-crossing+workspace-rest` reported
  the known torus–cone refusal in `random_torus_and_cone_pairs_trace`
  chunk 424. The red signature was a recurrence of 11-22's torus–torus
  refusal in `random_horn_and_spindle_sections_keep_their_band`:
  three or more turning points within tolerance. Replay with the
  11-28 seed and case count above, `ARRIS_PROPTEST_CHUNK=97`, and
  `cargo nextest run -p arris-geom --test trace_torus -E 'test(random_horn_and_spindle_sections_keep_their_band)'`.
- Bucket selection: 11-29 `junit-boolean-crossing+workspace-rest`
  repeated the known NURBS and cone turning-point refusal in
  `random_nurbs_and_cone_pairs_trace`, chunk 472.
- C14 checkpoint: 11-30 `junit-boolean-crossing+workspace-rest`
  repeated the torus–torus turning-point refusal in
  `random_horn_and_spindle_sections_keep_their_band`, chunk 21. The
  focused replay reproduces the same refusal on `6bd8932d`.
- Dec 4 `junit-boolean-crossing+workspace-rest`: the same torus–torus
  refusal recurs in `random_horn_and_spindle_sections_keep_their_band`,
  chunk 139. Replay with the Dec 4 seed and the exact filter below.
- Dec 5 `junit-boolean-crossing+workspace-rest`: the same torus–torus
  refusal recurs in chunk 40 of that test. Replay with the Dec 5 seed.
- Reproduce: `ARRIS_PROPTEST_SEED=bb2adb029f2f2ba0f9f8f5bb45346089ce64fde4c649e8b2309a7b96ed72c9cc ARRIS_PROPTEST_CASES=5000 cargo nextest run -p arris-geom --test trace_torus --test trace_nurbs`.
  For chunk 21 use the 11-30 seed and
  `--test trace_torus -E 'test(=random_horn_and_spindle_sections_keep_their_band)'`.
- Evidence: the backlog's lines on the tracer's turning points (ADR-0061 amendments), on the crease and `MAX_FIT_SPANS` (`every_other_pair_is_unsupported` exempts a creased operand) name the same refusals; here the property draws them anyway. Not shrunk.
- Dec 6: `random_torus_and_cone_pairs_trace` repeats the turning-point
  refusal in chunk 569. Replay the exact `trace_torus` test with the
  Dec 6 seed and 5000 cases.
- Dec 7 `junit-boolean-crossing+workspace-rest` repeats the fit limit in
  `every_other_pair_is_unsupported` (chunk 20, deviation
  `0.0006714880074490638` with 3992 spans) and the torus–torus turning-point
  refusal in `random_horn_and_spindle_sections_keep_their_band` (chunk 231).
  The artifact retains both shrunk inputs for the Dec 7 seed at 5000 cases.
- State: measured.
- The fix is: shrink each signature; the properties reject the named refusal, or the tracer decides the pair.

### tight-bounds-of-a-trimmed-rational-curve-exceed-sampled-extremum

- What: the tight-bounds property searches near its best grid sample.
  That sample can be the trim endpoint even when the curve reaches a
  larger coordinate at a stationary point elsewhere in the span.
- Where: `tight_bounds_of_rational_curves_hold_on_trimmed_ranges` in
  `crates/arris-geom/tests/bounds.rs`, `junit-boolean-crossing+workspace-rest`.
- Seen: 11-29 Nightly `46251923125` chunk 217 and 11-30 Nightly
  `46410379211` chunk 77, with the commits and seeds in the table.
  Both assertions reproduce on `6bd8932d` with the same reported bounds.
- Reproduce: set either run's seed, `ARRIS_PROPTEST_CASES=5000` and
  its chunk, then run `cargo nextest run -p arris-geom
  --test bounds -E 'test(tight_bounds_of_rational_curves_hold_on_trimmed_ranges)'`.
- Evidence: both JUnit reports give degree-4 curves. For each trimmed
  span, an independent calculation builds the homogeneous numerator
  and denominator from the reported knots, controls and weights with
  rational Cox–de Boor polynomials. It isolates the roots of
  `N' D − N D'` and evaluates `N / D` at each root and span endpoint.
  - Chunk 217 reports upper Y `61.487342230369094` versus the
    test witness `61.42194491823669`. The maximum is
    `61.487342075550236` at `t=0.98124337773998755`, within
    `1.55e-7` of the returned upper bound.
  - Chunk 77 reports upper X `-3.446629292177741` versus the
    test witness `-3.460090021741561`. The maximum is
    `-3.4466300478393461` at `t=0.66880177927914936`, within
    `7.56e-7` of the returned upper bound.
- State: measured. Both bounds meet the requested `1e-6` tolerance
  on the reported axis. The independently evaluated minima are
  within `9.73e-8` and `7.38e-8` of the returned lower bounds.
- The fix is: find witnesses for every stationary extremum in the
  property's trimmed spans. Retain the independently evaluated maxima
  as regression references.

### nurbs-twin-and-spline-equalities-fail

- What: three properties fail on `assertion failed: (left == right)`: `the_twins_of_two_analytic_surfaces_meet_where_the_pair_does` (the section count: `3` against `2`, a NURBS curve of degree 5 in the report; 10-22 (shard 4), 10-23 (4, 5), 10-25 (7), 10-28 (0), 11-01 (0)), `two_nurbs_curves_are_the_same_spline_apart_or_over_other_knots` (`Ok(false)` against `Ok(true)`, `intersect_spline_curves.rs:458`; 10-22 and 10-26), and `a_random_nurbs_is_met_where_its_grid_is_pierced` (the point the line was drawn through is not among the hits, 10-23, 10-26, 10-27, 11-02).
- Where: `crates/arris-geom/tests/{nurbs_nurbs_prop,intersect_spline_curves,line_nurbs}.rs`.
- Seen: 10-22 to 11-02 (runs 39741382716, 39918290175, 40173291134, 40287906018, 40469593843, 40657209795, 41292271476, 41421013263); 11-01 seed `fc72dc4e5cf7e6f0cd4773a1e32cf26574d0a31f2ff33a98d7de0b643169db98` (the twins of a cone and a torus, `corpus` job), 10-26 `bf044a2c29d5517b948859ab76ed6188b3229b18cca50d6f512f47e34cefa2bc` (spline), 5000 cases.; 11-07 (run 42356866658, seed `5f5f0065…29df`, corpus job: `the_twins_of_two_analytic_surfaces_meet_where_the_pair_does::shard_6`, `assertion failed: left == right`) Reconciled at C12 close: and 11-12 (run 43194870920, seed `c0fbeb5078d4b7e20262d61a0442100c3c13b6405d3436bb319a3cc96a2baa52`, chunk 46) `line_nurbs::a_twin_is_grazed_where_its_surface_is`: a hit of the surface, `tangent: false`, is in no reported range of the twin (the same `line_nurbs.rs` family, not in the known list).
- C13 selection: Known signatures in 11-23 `junit-blend-named+corpus` ×2, `junit-boolean-crossing+workspace-rest` ×1; 11-25 `junit-blend-named+corpus` ×1. On 11-27, `junit-blend-named+corpus` reported the known analytic twin equality in chunk 5. In `junit-boolean-crossing+workspace-rest`, `line_nurbs::a_twin_is_grazed_where_its_surface_is` had a new signature in chunk 74. The twin's hit at t=4.999988400442244 has no matching surface hit. Replay with `cargo nextest run -p arris-geom --test line_nurbs -E 'test(/a_twin_is_grazed_where_its_surface_is/)'`.
- C14 selection: 11-28 `junit-blend-named+corpus` repeated the analytic
  twin equality (3 sections against 2) in shard 1, chunk 2.
- C14 checkpoint: 11-30 `junit-boolean-crossing+workspace-rest` repeated
  the known `line_nurbs::a_random_nurbs_is_met_where_its_grid_is_pierced`
  signature in shard 0 chunk 96 (nearest reported hit at
  `t=100.00019363885137`, marked tangent) and shard 3 chunk 142
  (nearest reported hit at `t=100.00000000031088`, marked transverse).
  Both chunks replay with the same hits on `263156f1`.
- Dec 1 scale selection: shard 5, chunk 33 of the analytic twin
  property reaches a cone–cylinder section fit limit at 3729 spans and
  residual `1.8868967426893694e-8`. The JUnit holds the shrunk pair and
  the local replay returns the same residual. Use the Dec 1 seed and
  chunk with `cargo nextest run -p arris-geom --test nurbs_nurbs_prop
  -E 'test(=the_twins_of_two_analytic_surfaces_meet_where_the_pair_does::shard_5)'`.
- Reproduce: `ARRIS_PROPTEST_SEED=fc72dc4e5cf7e6f0cd4773a1e32cf26574d0a31f2ff33a98d7de0b643169db98 ARRIS_PROPTEST_CASES=5000 cargo nextest run -p arris-geom --test nurbs_nurbs_prop`.
  For the 11-30 draws use that run's seed and the named chunk with
  `--test line_nurbs -E 'test(=a_random_nurbs_is_met_where_its_grid_is_pierced::shard_0)'`
  or `::shard_3`.
- The 11-27 chunk 74 replay on `282761c2` and `263156f1` gives a
  crossing at `t=4.999988400442244` on the sphere's twin. The analytic
  sphere gives a tangency at `t=5`. Use the 11-27 seed and chunk with
  `--test line_nurbs -E 'test(=a_twin_is_grazed_where_its_surface_is::shard_3)'`.
- Evidence: a backlog line gives the `CrowdedSingularity` family of the twins; the equality failures here are a different count, not a refusal. The shrunk input is printed in each failure. Not shrunk to a fixture.
- Dec 6: `a_random_nurbs_is_met_where_its_grid_is_pierced` reports
  the drawn point missing from the hits in shard 1 chunk 2 and shard 3
  chunk 105. Replay the exact `line_nurbs` shard with the Dec 6 seed
  and 5000 cases.
- Dec 7 `junit-blend-named+corpus` records a cone–cone twin fit limit,
  `the_twins_of_two_analytic_surfaces_meet_where_the_pair_does::shard_6`,
  chunk 70, deviation `2.4927753312863157e-8` with 3919 spans. Replay the
  exact test with the Dec 7 seed and 5000 cases. The shrunk pair is in JUnit.
- State: measured.
- The fix is: shrink each to a `regression/` fixture and fix the count (a missed or a doubled branch).

### differential-multi-tool-disagreements

- What: the multi-tool differential finds one disagreement with Open CASCADE almost every night: counts (Arris two vertices and two edges more: case 594 of 10-28, `38/57/23` against `36/55/23`; case 576 of 10-30, `42/63/25` against `40/61/25`; case 598 of 11-03, `118/177/65` against `117/176/65`), a volume (case 90 of 10-24: 1.0e-4 relative, `393.95399` against `393.91428`; case 872 of 10-26: 1.0e-5 relative), or Open CASCADE records no solid and Arris builds one (case 230 of 10-22, case 560 of 10-29).
- Where: `arris_and_the_oracle_agree_on_multi_tool_booleans` (and `arris_and_the_oracle_agree_on_drawn_recipes` on 10-26), `crates/arris/tests/differential.rs:82`/`:19`.
- Seen: seven nightlies, runs 39741382716, 40073513937, 40287906018, 40657209795, 40842304608, 41027790791, 41611704820 (10-22, 10-24, 10-26, 10-28, 10-29, 10-30, 11-03); 1000 cases; seeds `06e45b4d…` (10-22), `fe6225c1ad164429bd7e859f969988ee04d71f0f58f18274bb4ce4fb20077e53` (10-24), `bf044a2c29d5517b948859ab76ed6188b3229b18cca50d6f512f47e34cefa2bc` (10-26), `58beca76ab87ec9701346cceaabd6bd8c4a439e3743d30395910ba1de3631845` (10-28), `5ef2d8c8a905e88171c9291a4a8a70c6024e770c24466438bc20edeff4becc96` (10-29), `c9c37f3f041ea4694d0764b4b1dbf3d53551e7be57c4a4823ed2b6981db13c90` (10-30), `5078719ef4595b8e11268bd4e2f6ee8e06947062f001f3e0e3c472c2a34fff81` (11-03). Reconciled at C12 close: also 11-12 (run 43194870920, seed `c0fbeb5078d4b7e20262d61a0442100c3c13b6405d3436bb319a3cc96a2baa52`: `arris_and_the_oracle_agree_on_drawn_recipes` `Disagree(counts)` and the multi-tool `Disagree(measure)`) and 11-21 (run 44891309220, seed `82f092903953279ea0c40b5afd8d0b2a07b20e89fb811fc07bdd1596b1ce6ccd`: `arris_and_the_oracle_agree_on_drawn_recipes` `Disagree(counts)`, one of 1000). The drawn-recipes signature is not in `tools/nightly-known.txt`, so the job is red.
- C13 selection: Known signatures in 11-24 `junit-boolean-crossing+workspace-rest` ×1, `junit-differential` ×1. The 11-24 differential artifact records `Disagree(counts)` on multi-tool case 26 (29 vertices/44 edges versus 21/35) and drawn recipe 860 (12/18 versus 11/17).
- C16 checkpoint: Dec 3 case 324 reports 51 vertices and 79 edges
  against 45 and 73. The shrunk recipe in `junit-differential` reports
  49 vertices and 76 edges against 43 and 70, with 34 faces and 35
  loops on both sides. Extract that recipe and run `corpus::build` and
  a Full check. `bc07c586` reproduces the shrunk Arris counts with zero
  unchecked rows.
- Dec 6 `junit-differential` reports multi-tool case 44 and drawn
  recipe 429. Extract each printed shrunk recipe and replay with
  `differential::judge` and cache-off pinned Open CASCADE expectations.
  On `e46b0d79`, both repeat `Disagree(counts)`: case 44 has 56 vertices
  and 85 edges versus 50 and 79, and case 429 has 17 and 29 versus
  16 and 28. Face and loop counts agree in each pair.
  [Differential job](https://github.com/arris-labs/arris/actions/runs/47637956723/job/146045440511)
- Reproduce: `ARRIS_PROPTEST_SEED=c9c37f3f041ea4694d0764b4b1dbf3d53551e7be57c4a4823ed2b6981db13c90 ARRIS_DIFF_CASES=1000 cargo nextest run -p arris --test differential --no-capture` (an hour; the failure prints the shrunk recipe, case 576 shrinks to 14/21/9 against 12/19/9).
- Evidence: three of the five counts failures are +2 vertices and +2 edges at equal faces and loops; `regression/revolve-cut-many-box-extrusion-counts-differ` is the +1 vertex form. Not committed as fixtures.
- Dec 7 `junit-differential` case 793 reports `Disagree(counts)`.
  The retained shrunk recipe gives 38 vertices, 57 edges, 24 faces and
  25 loops against 30, 50, 24 and 24. Replay the artifact recipe with
  `differential::judge` and cache-off pinned Open CASCADE expectations.
- State: measured.
- The fix is: commit the shrunk case 576 and case 598 as `regression/` fixtures; the extra vertices look like a point of the section Open CASCADE merges.

### sweep-props-leave-faces-crossing-away-from-their-edges

- What: `the_checker_is_green_or_the_sweep_is_a_named_refusal` and `a_swept_body_round_trips_through_step` report `S5 s0: fA and fB intersect away from their shared edges` for a random G1 sweep.
- Where: `crates/arris-ops/tests/sweep_prop.rs`, shards 0, 1, 2, 3 of 4.
- Seen: runs 39741382716 (10-22: shards 1 and 3), 39918290175 (10-23: shard 2), 41292271476 (11-01: shard 0, cancelled at the job limit after 14,775 s and 16,005 s); seeds `06e45b4dfbddf8fce396407ebb876b0307f800f43cb9104ccad6df07b3bcca0c`, `9a5028763b8b5525e18ac9a5a598a4d9994aa77acdcb1e81aac966d11bfa5a5c`, `fc72dc4e5cf7e6f0cd4773a1e32cf26574d0a31f2ff33a98d7de0b643169db98`, 5000 cases. Reconciled at C12 close: again 11-15 (run 43699077305, seed `3b2aee34f2a1e2594a7e34025d968a377cc0bfb3df4738d7ee7c94d9ab4fd28d`, chunk 4, both properties, `S5 s0: f1 and f2`) and 11-19 (run 44504517451, seed `089e3699fe7f6a61be3e4b84016bbd5e19699ac5f2d61dd718ac968d5ca17a31`, chunks 1 and 3, `f0 and f11`, `f2 and f10`).
- C13 selection: Known signatures in 11-23 `junit-blend-standoff+sweep-bodies` ×1; 11-24 `junit-blend-standoff+sweep-bodies` ×2.
- Dec 4 run `47257112183`, `junit-blend-standoff+sweep-bodies`: both
  properties reported `S5 s0: f2 and f6 intersect away from their shared
  edges` in shard 0, chunk 1, with 5,000 cases and seed
  `e90c73e27bd79b14730c1a372126017313caf42e60233c927616dd8474cdb5f8`.
- Reproduce: `ARRIS_PROPTEST_SEED=9a5028763b8b5525e18ac9a5a598a4d9994aa77acdcb1e81aac966d11bfa5a5c ARRIS_PROPTEST_CASES=5000 cargo nextest run -p arris-ops --test sweep_prop` (a shard takes 4 hours).
- Evidence: both properties draw the same case on a shard (the two report the same face pair); the shard runs 8,000 to 16,500 s, which is why `sweep-bodies` is cancelled at 350 minutes on most nights. Not shrunk.
- Dec 9: both properties reproduce two inputs at chunk 4. Shard 2's
  arc/helix/helix disc sweep reports three S5 pairs, starting at f0/f4.
  Shard 0's three-helix rectangular sweep reports six S5 pairs, starting
  at f2/f11, and seventeen undecided pairs. Use the Dec 9 seed, 5,000 cases
  and the exact shard filter from the JUnit.
  [Sweep JUnit](https://github.com/arris-labs/arris/actions/runs/48328746495/artifacts/16316969573)
- State: measured.
- The fix is: shrink the pair, then fix S5's verdict or the sweep; `sweep_prop`'s per-case cost has its own backlog line.

### inward-shell-below-the-chamfered-rim-transition

- Where: inward shell of a 10 × 8 × 6 box with the four top edges
  chamfered by 3.9 and the top face selected.
- Evidence: thickness 0.05 builds an open shell of volume 13.2248646994.
  The opposing planes meet the opening at thickness 0.1 / √2. At that
  transition the inward shell returns `OffsetReason::Vanishes`. At
  thicknesses 0.1 and 1 the cavity clears the opening and keeps the cap.
- State: the sealed cavity is supported (ADR-0127). Topology-changing
  inward shells with a surviving opening remain outside the rewrite's
  support.

### offset-and-inverse-no-exact-offset

- What: `an_offset_and_its_inverse_return_the_body` draws an offset of every face by 0.0928919459890184 that is refused `degenerate result: the face's surface has no exact offset of its own kind (+e140)`.
- Where: `offset_prop.rs`, shard 2 of 4 (`ops-rest`).
- Seen: run 41027790791 (10-30, `83b4152d`), seed `c9c37f3f041ea4694d0764b4b1dbf3d53551e7be57c4a4823ed2b6981db13c90`, 5000 cases; once.
- Reproduce: `ARRIS_PROPTEST_SEED=c9c37f3f041ea4694d0764b4b1dbf3d53551e7be57c4a4823ed2b6981db13c90 ARRIS_PROPTEST_CASES=5000 cargo nextest run -p arris-ops --test offset_prop -E 'test(/an_offset_and_its_inverse/)'` (about 70 s).
- Evidence: the refusal names an edge, not a face.
- State: measured.
- The fix is: shrink; the property rejects that named refusal, or the offset of the face is built.

### twin-ruling-edges-blend-no-closed-form-nurbs-pair

- What: `ruling_edges_blend_as_their_twins` draws a half disc whose two NURBS twin faces the twin fillet refuses (`no closed form for +f10 (NURBS surface) against +f11 (NURBS surface)`).
- Where: `twin_prop.rs`, shard 0 of 2 (`twin-rest`), after 12,579 s.
- Seen: run 41027790791 (10-30, `83b4152d`), seed `c9c37f3f041ea4694d0764b4b1dbf3d53551e7be57c4a4823ed2b6981db13c90`, 5000 cases; once (the job ran to the end).
- Reproduce: `ARRIS_PROPTEST_SEED=c9c37f3f041ea4694d0764b4b1dbf3d53551e7be57c4a4823ed2b6981db13c90 ARRIS_PROPTEST_CASES=5000 cargo nextest run -p arris-ops --test twin_prop -E 'test(/ruling_edges_blend_as_their_twins/)'`.
- Evidence: `HalfDisc { radius: 1.0, height: 1.0, far: false }` at 0.34709188265045926 on faces 6 and 7.
- State: measured.
- The fix is: the property rejects the refusal by name, or the twinned ruling is blended (the backlog's line on a NURBS face against a coaxial cylinder is the nearest).

### flush-walked-skins-at-a-square-seam-junction-are-undecided

- What: two walked fillet skins meeting at a seam junction in the vertex's normal plane (the loop crossing the seam square, no slide) overlap as surfaces past their faces, so the NURBS march refuses them as `is_flush` (`Unsupported`) and S5 leaves the pair unchecked (`S5? … is not decided`); the slid junction's skins, cut at one ball, are decided since plans/walked-seam-junction step 3a.
- Where: `two_skins_adjoining_on_a_slid_seam_junction_are_decided`'s case (`crates/arris-ops/tests/multi_tool_prop.rs`) with the second pin turned 0.0710581 rad about its own axis, so its seam crosses the top face's loop square.
- Seen: 2026-11-01, local, no seed (deterministic; measure zero in the random draw).
- Reproduce: in that test, `transform` the second tool by a rotation of 0.0710581 about its cylinder's axis before `cut_many`, fillet the first edge at 0.05, check at `Full`.
- Evidence: skins' `v` domains [3.0549, 5.3091] and [0.4331, 3.2283] overlap over 0.17; the march's `is_flush` is true; `unchecked` holds `S5?` for the pair.
- State: measured.
- The fix is: S5 for two NURBS faces flush over part of their surfaces reads the faces' regions on the shared part (as `regions_overlap` does for coincident analytic surfaces) and marches the rest, or the walked junction trims both skins at its ball as the slid one does.

### provenance-origins-misses-a-body-face-read-back-with-its-orientation

- What: `Provenance.origins(face)` returns `[]` for a face taken from `Model.faces(body)` when the body holds it reversed, though `generated` and `modified` list the face as an output: the lookup compares the shape with its orientation, the record stores outputs forward.
- Where: seen building `crates/arris-py/examples/bracket.py`; the example reads `generated` and `modified` instead.
- Seen: 2026-10-17, local, no seed (deterministic).
- Reproduce: `model.cut_many(extruded_L, [cylinder])`, then `record.origins(f)` for each `f` in `model.faces(body)` against `record.modified`: the faces with `f.reversed` are empty, the forward one answers.
- Evidence: output `Face(13)` `reversed=False` answers `[('generated', Face(9))]`; the body's own `Face(13)` has `reversed=True` and answers `[]`.
  The `6bd8932d` wheel reproduces this with the bracket's L polygon
  extruded 40 along z and a radius-2 cylinder from `(40, 4, -1)` to
  `(40, 4, 41)`. The reversed lower cap and cylinder wall give empty
  lists despite their modification and generation records. The
  `bc07c586` wheel reproduces both empty lists on the same cut.
  The local development extension reproduces both misses. Its existing
  blind-hole fixture also exposes a reversed wall whose `Generated`
  origin appears in the bulk record and is absent from `origins`.
- State: fixed. The Python lookup methods use entity identity across
  orientations (ADR-0126). The blind-hole fixture checks the reversed
  wall and modified cap, and the native body round trip checks the bulk
  and inverse records with imported ids.

### strip-pcurve-fit-deviates-in-occts-step-of-a-blend

- What: the reader refuses Open CASCADE's STEP of the turned dome's three-rim fillet: `#773 on face #769: fit: the fit still deviates by 2.4383 with 3673 spans, the most it may use` (replayed 2026-10-12: 2.4383 with 3589 spans; 2026-10-22 on `29f6c6b`: 2.4383 with 3617).
- Where: `regression_turned_dome_three_rim_fillet` (`#[ignore]`d), the corpus's read-back stage of Open CASCADE's own STEP of the fixture.
- Seen: reached by `/work` on 2026-10-04 (plans/nightly-failures step 8) once the seam edge `#139` reads; commit after `610c11c`, no seed (a fixture).
- Reproduce: `cargo nextest run -p arris --test corpus --run-ignored only -E 'test(regression_turned_dome_three_rim_fillet)'`; the STEP is `target/inspect/occt-regression-turned-dome-three-rim-fillet-default.step`.
- Evidence: the edge's curve `#143` is a rational degree-14 B-spline of one piece, domain [1.5e-16, 7.66], poles within 3e-11 of unit weight, closed; its pcurve on the strip's B-spline face does not fit within 3673 spans, 2.4 off.
- State: fixture `regression/turned-dome-three-rim-fillet`.
- The fix is: decide whether a pcurve for a closed high-degree strip edge is fitted from the face's own parameterisation (the projection jumping over the face's seam is the candidate) before more spans; then the fixture moves to `blend/` and the `oracle-subdivides-faces` exclusion is lifted if the lint asks.

### step-round-trip-meets-a-section-beside-a-pole

- What: a ball cut by a box whose face passes the ball's pole without running through it is refused `OpError::Degenerate` (`BooleanReason::BesideSingularity`), and the STEP round-trip property, which treats every typed refusal that is not an excluded `Internal` as a failure, fails on it.
- Where: `a_written_body_reads_back_as_itself::shard_3`, `crates/arris-io/tests/step_round_trip.rs`, `Shape::build`'s `fail(e)` arm; the failure is `crates/arris-debug/src/prop.rs:236`.
- Seen: Nightly [36690407229](https://github.com/arris-labs/arris/actions/runs/36690407229), commit `69273fc`, seed `9f2abc6e8bb0893aeca81e91a6ffa64ac8c9a2fc23360734ad01637b19b6f9ad`, 5000 cases, shard 3 of 8.
- Reproduce: `cargo nextest run -p arris --test corpus --run-ignored only -E 'test(regression_ball_beside_pole_slice_cut)'`.
  The historical round-trip shard 3 failed in 17 s on `613f564`. The
  property now skips this refusal by name, verified at the original
  seed on `bc8225d` and `09b7a8c`.
- Evidence: shrunk to `Boolean(0, QuadricPair { solid: Ball { radius: 0.5 }, tool: Box { min [-0.183051, -0.625, -0.65], max [0.183051, 0.625, 0.65], rotation [-0.335223, 0.769555, 0.517768, 0.165301], translation [0.017776, -0.048635, -0.189086] }, pose: rotation [0, 1, 0, 0] })`. The message is "a section passes a face's apex or pole without running through it, nearer than the face's (u, v) resolves (+f1, +f11, +v3)": the refusal `regression/ball-beside-pole-slice-cut` already holds, ignored, as its desired result is the built body (the backlog's line on polygons by span and chords in length).
- State: fixture `regression/ball-beside-pole-slice-cut`.
- The fix is: resolve a section beside a pole in the (u, v) polygons, which moves `ball-beside-pole-slice-cut` out of `regression/`. The round trip rejects the refusal by name meanwhile (done), so a night no longer fails on it; the case is still a refusal a consumer meets.

### mass-properties-of-a-many-faced-prism

- What: `measure::mass_properties` costs about 0.2 ms per face even on planar faces, so a prism of a 20-tooth spur gear (240 side faces, 200 of them cylinders) takes 90 ms, against 38 ms for fusing it with a plate. The plugin CAD measures every feature's body, so a width edit of its acceptance part spends 190 of its 315 ms here (asked by ArriX, its C1 benchmark: the 150 ms budget for the first coarse mesh after an edit is missed at 324 ms).
- Where: ArriX's `crates/arrix-cli/tests/c1_benchmark.rs`, the evaluation of its bracket; replayed here through `arris_debug::corpus::build` and `measure::mass_properties` with `Control::NONE`.
- Seen: ArriX commit `9fba374` on `arris` 0.5.0; replayed 2026-10-08 on `v0.5.0` and on `a83751b` (0.7.0-dev), release build, Ryzen 9 7950X, median of 9.
- Reproduce: from Arris alone, a regular n-gon of radius 10 mm extruded 5 mm (`profile` of n `line_to`, `extrude`), measured; or ArriX's recipe `crates/arrix-kernel/tests/recipes/bracket-mass-properties/fixture.json` (the bracket's last body, the gear joined and an edge filleted) built and its result measured.
- Evidence: n-gon prisms, all faces planar: 30 sides 7.9 ms, 60 15.6, 120 31.2, 240 53.9, 480 107.6 (linear, about 0.22 ms a face). The gear's prism 90.8 ms on `a83751b`, 53.8 with its 200 arcs made lines; ArriX's recipe 103.0 ms on `a83751b`, 90.2 on `v0.5.0`, where its fuse takes 31 ms and its fillet 7. A 40 × 30 × 5 box measures in about 1 ms.
  The `6bd8932d` release wheel took 5.09, 10.43, 20.73, 41.42 and
  73.84 ms for the same planar prisms, with nine calls per median.
  The `bc07c586` wheel's nine-call medians were 4.64, 9.47, 18.53,
  37.00 and 74.85 ms for the same side counts.
- State: measured.
- The fix is: profile `integrate_faces` on the 240-gon first; a planar face's integrals have a closed form over its boundary (and a cylinder's over its rulings), so the per-face cost should not be a quadrature's. A `regression/` fixture wants a time budget the corpus runner does not yet assert.

### mass-properties-of-a-thick-torus-inertia

- What: `measure::mass_properties` gives the inertia tensor of a quarter turn of a disc of radius 0.95 about an axis 1 from its centre 4.3e-9 of itself off the closed form, above the corpus's `inertia_rel` default of 1e-9; volume, area and centroid agree to 1e-12.
- Where: `sweep/sweep-fold-near-limit`, whose exact build is that torus, and `revolve` of the same disc; found by `/work sweep` step 5, which gave the fixture `inertia_rel` 1e-8.
- Seen: `/work` on 2026-10-15, commit after `8b8f07bf`, no seed (a fixture).
- Reproduce: `cargo nextest run -p arris --test corpus -E 'test(sweep_sweep_fold_near_limit)'` with the fixture's `tolerances` removed; or `revolve` of `Profile` circle `(1, 0)` radius 0.95 in the xy plane about y through `(2, 0, 0)` by π/2, `mass_properties`, `inertia[0][0]`.
- Evidence: Arris 2.0275787696491587, the oracle 2.0275787784535417, a Gauss–Legendre quadrature of the torus wedge 2.0275787784535177 (minor/major 0.95, so the tube's `(R + r cos v)` factor is nearly singular).
  The `6bd8932d` and `bc07c586` wheels return the same Arris inertia for
  the direct quarter-turn revolve.
- State: measured.
- The fix is: refine the torus's grid in `v` (`surface_grid` splits `u` only) where `minor/major` is near 1, then `sweep-fold-near-limit` returns to the default tolerance.

### check-full-of-a-swept-thread-takes-minutes
- What: `check(thread, "full")` on the script corpus's `bottle-cap` takes 464 s where it took 0.6 s, and the fused and filleted bodies about 156 s each; `test_part[bottle-cap]` is 40 min locally and CI's `python` job went from about 2 to about 71 min. The verdict is right: the three NURBS × NURBS face pairs it left unchecked are now decided, green.
- Where: `crates/arris-py/tests/test_script_corpus.py::test_part[bottle-cap]`.
- Seen: the 0.9.0 release's local run, commit 52b039f5; bisected over 751524ca..52b039f5 to ef6371e6 (`feat(geom): dispatch and fit the marched section`, which routed NURBS × NURBS pairs to the marcher), 8621d107 before it fast. Deterministic, no seed.
- Reproduce: `tools/py-test.sh tests/test_script_corpus.py -k bottle-cap --durations=1`.
- Evidence: the time is the checker's S5 on the 2.5-turn helical sweep's faces against each other; sweep, fuse and fillet each take a second or less.
- Seen again 2026-11-17 at flat-edge-read-as-tangent-contact's retirement: a run killed at 25 min read as a hang; the same at the plan's parent b4186b63, so not the plan's. A stack at the `thread` stage's `check(…, "full")`: `Checker::s5_face_pairs` → `nurbs_pair_meets` → `section::trace_nurbs_nurbs` → `Marcher::boundary_seeds` → `spline_nurbs::isolate` (Bernstein subdivision).
- Fixture: `regression/swept-thread-full-check-slow` (`regression_swept_thread_full_check_slow`, ignored), the thread stage alone with Open CASCADE's values.
- C16 checkpoint: the ignored Rust fixture reaches its measure stage
  after about 293 s and reports a centroid gap of `1.1598168892e-7`
  against a `1e-7` tolerance. The C15 release and C16 checkpoint wheels
  give the same centroid for this sweep, with `y = 1.7119069010344385`
  against the oracle's `1.7119070170161275`.
- State: fixture `regression/swept-thread-full-check-slow`.
- The fix is: find why the march takes hundreds of seconds on long helical spans (the seed search in `isolate` or the step count), un-ignore the fixture, and `SLOW` in `test_script_corpus.py` loses `bottle-cap`.

### cusp-corner-complement-fillets-no-closed-form-torus-pair

- What: a fillet of a cusp corner whose two faces are tori is refused `no closed form` for torus against torus, and the property reports that refusal as a failure: `Fillet of both edges of the cusp: no closed form for +e15 (torus surface) against +e22 (torus surface)`. The same refusal reaches `turned::ends_fillet_as_their_sections` on 11-05 as `no closed form for +e42 (torus surface) against +f26 (cylinder surface)`.
- Where: `cusp_corner::cusp_corner_complement_fillets_are_the_mutual_trim` (`crates/arris-ops/tests/blend_prop/`, shards 0 and 2) and `cusp_corner::cusp_corner_complement_fillet_cancel_and_refusal_roll_back` (shard 0); `turned::ends_fillet_as_their_sections` shard 3.
- Seen: runs 42002718510 (11-05, seed `cd3af2c65bc838d00637730aa75aa2389d0873d6dc560ca2017ccd9da51f1bc4`), 42194578709 (11-06, seed `7c4060bc63013af77e926b9724be6b65abd9c3d3d9b8f627fe93ecabbc6d81d7`) and 42356866658 (11-07, seed `5f5f00655a43300dd98229aff1e3274c8a8bf1f185b5647b95a5c01de04e29df`), commit `1a7bc1e6`, 5000 cases; three nights running, and new to this list; and 11-10 (run 42771888324, commit `148e0bfa`, seed `146a623ac4a8012181e40b52ebd863a16cb1f15e5f3c8cbb3699e78c13516055`, job 129681411029): `turned::ends_fillet_as_their_sections`, `Fillet of the posed scene: no closed form for +e` (torus `+e42` against cylinder `+f26`), chunk 93, replayed alone by `ARRIS_PROPTEST_SEED=146a623ac4a8012181e40b52ebd863a16cb1f15e5f3c8cbb3699e78c13516055 ARRIS_PROPTEST_CHUNK=93 ARRIS_PROPTEST_CASES=5000 cargo nextest run -p arris-ops --test blend_prop -E 'test(/turned::ends_fillet_as_their_sections/)'`.
- C13 selection: Known signatures in 11-24 `junit-blend-rest` ×1; 11-25 `junit-blend-rest` ×2. On 11-26 `junit-blend-rest` reported one known signature. On 11-27, `junit-blend-rest` reported two known cusp refusals. The cancellation and rollback test failed in chunk 137 and the mutual trim test in chunk 49.
- C14 selection: 11-28 `junit-blend-rest` repeated the torus–torus
  refusal in the cancel-and-refusal test (shard 0 chunk 155 and
  shard 1 chunk 26).
- C14 checkpoint: 11-30 `junit-blend-rest` repeated the torus–torus
  refusal on +e15/+e22 in the cancel-and-refusal property (shard 0,
  chunk 45 and shard 1, chunk 69) and the mutual trim property
  (shard 0, chunk 45). Both chunk 45 reports give the same crescent with
  radii `1.5` and `0.5539126696223748` and height `1.4893333664444617`.
- Reproduce: set the 11-30 seed, case count and chunk above. Run
  `cargo nextest run -p arris-ops --test blend_prop
  -E 'test(=cusp_corner::cusp_corner_complement_fillet_cancel_and_refusal_roll_back::shard_0)'`
  for the chunk 45 rollback draw. Select `::shard_1` for chunk 69 or
  `cusp_corner::cusp_corner_complement_fillets_are_the_mutual_trim::shard_0`
  for the chunk 45 mutual-trim draw.
- Evidence: the artifact retains both failing crescent geometries.
  All three 11-30 chunks replay with the same refusal on `263156f1`.
- State: measured.
- The fix is: either a closed form for torus against torus at a cusp, or the property rejects that refusal by name, as the end-family properties do (blend-residue step 8); the shrunk case becomes a `regression/` fixture first.

### every-quadric-pair-torus-cone-section-turning-points

- What: the section of a torus against a cone is refused as degenerate, `the section of the torus surface and the cone surface is degenerate: turning points of the section that cannot be told apart`, and `every_quadric_pair_meets_on_both_surfaces` panics on it.
- Where: `arris-geom` test `intersect_surfaces`, `every_quadric_pair_meets_on_both_surfaces::shard_2` (of 8).
- Seen: run 42356866658 (11-07, `1a7bc1e6`, seed `5f5f00655a43300dd98229aff1e3274c8a8bf1f185b5647b95a5c01de04e29df`), workspace-rest job, 5000 cases; failed at 633 s.
- Reproduce: `ARRIS_PROPTEST_SEED=5f5f00655a43300dd98229aff1e3274c8a8bf1f185b5647b95a5c01de04e29df ARRIS_PROPTEST_CASES=5000 cargo nextest run -p arris-geom --test intersect_surfaces -E 'test(=every_quadric_pair_meets_on_both_surfaces::shard_2)'`.
- Evidence: the failure names the pair: a torus (major radius 3.2003, minor 3.1003) against a cone (radius 0.1, half angle 0.774). The shrunk input is not read.
- State: measured.
- The fix is: review the tracer's turning-point rule for a torus
  against a cone, covered by the [trace finding](#nurbs-trace-and-section-properties).
  Pin the shrunk pair in a `regression/` fixture first.

### torus-and-elliptic-cylinder-section-refuses-as-curve-tangent

- What: a torus against an elliptic cylinder returns a degenerate section
  because it reports the surfaces tangent along a curve. The property
  fails on the typed refusal.
- Where: `arris-geom` test `intersect_surfaces`,
  `every_quadric_pair_meets_on_both_surfaces::shard_1`.
- Seen: [Dec 10 Nightly property job](https://github.com/arris-labs/arris/actions/runs/48597705697/job/149334935863),
  commit `af8a24ec0ad475fdce94872a9ffc5d90c9468fbb`.
  `junit-boolean-crossing+workspace-rest` retains the shrunk pair.
- Reproduce: use the Dec 10 seed, `ARRIS_PROPTEST_CASES=5000` and
  `ARRIS_PROPTEST_CHUNK=24` with
  `cargo nextest run -p arris-geom --test intersect_surfaces -E 'test(=every_quadric_pair_meets_on_both_surfaces::shard_1)'`.
- State: measured in Nightly. Local replay and diagnosis are pending.

### Meridian twin blend reports invalid edge ranges

- What: a debug output-check panic reported `E1 e26` and
  `E1 e27: no curve or an invalid range`. The original Nightly shard
  timed out at 7200 s.
- Where: `meridian_rows_blend_as_their_twins::shard_6` in
  `crates/arris-ops/tests/twin_prop.rs`.
- Seen: Dec 1 Nightly above, `junit-blend-rest`.
  [Job](https://github.com/arris-labs/arris/actions/runs/46724009680/job/142916918498)
- Replay the draw: use the Dec 1 seed and 5000 cases with
  `ARRIS_PROPTEST_CHUNK=2 PROPTEST_VERBOSE=2 PROPTEST_MAX_SHRINK_TIME=1000
  cargo nextest run -p arris-ops --test twin_prop
  -E 'test(=meridian_rows_blend_as_their_twins::shard_6)' --no-capture`.
- Evidence: `junit-blend-rest` retains the checker panic. The timeout
  left no chunk or shrunk input in Nightly. The first draw of chunk 2
  prints the same `E1` rows, including on C16 candidate `bc07c586`.
  It fillets corner 3 of a turned part with both faces twinned and
  fraction `0.07098228651492282`.
- Dec 4 local replay at `45cf66dc` repeated both rows on the first draw.
  The debugger showed a closed reflected skin starting its two contact
  edges at `1.5987211554602254e-14` while their shared fitted domain starts
  at `1.6009964071562788e-14`. Their upper endpoints agree.
- State: the fitted endpoints fix both E1 rows. The
  [pinned fixture](../tests/fixtures/blend/meridian-twin-blend-invalid-edge-ranges/README.md)
  has zero Full violations before and after native read-back, with
  three recorded undecided S5 pairs. All four draws in chunk 2 pass at
  the 5,000-case setting. The original full-shard timeout remains open.

### CDT area mismatch for a star with a hole

- What: triangulated area is 1.810193359837562 against polygon area
  1.8112234259395341.
- Where: `random_stars_with_holes_and_interior_points_triangulate_validly`
  in `crates/arris-mesh/tests/cdt.rs`.
- Seen: Dec 1 Nightly above, `junit-boolean-crossing+workspace-rest`,
  chunk 276.
- Reproduce: use the Dec 1 seed, `ARRIS_PROPTEST_CASES=5000` and
  `ARRIS_PROPTEST_CHUNK=276` with
  `cargo nextest run -p arris-mesh --test cdt
  -E 'test(=random_stars_with_holes_and_interior_points_triangulate_validly)'`.
- Evidence: the JUnit and local replays, including on `bc07c586`,
  shrink to an eight-vertex outer ring with a triangular hole and no
  interior points.
- State: measured, fixture pending.

### nightly-tests-time-out-at-four-hours

- What: two `arris-ops::sweep_prop` tests, `a_swept_body_round_trips_through_step` and `the_checker_is_green_or_the_sweep_is_a_named_refusal` (shard 3 of each), run past nextest's per-test cap (2 h in the nightly profile, 4 h under the default) inside their first chunk of 8 cases, which the budget cannot stop, and are reported `TIMEOUT`, so their remaining shards report nothing. `arris-geom::intersect_surfaces::every_other_pair_is_unsupported` times out the same way (11-14, 11-17, 11-19), and a sweep shard ended by the job's own limit reports `process aborted with signal 15 (SIGTERM)` (11-16).
- Where: `crates/arris-ops/tests/sweep_prop.rs`, job `properties (blend-standoff+sweep-bodies)` in `.github/workflows/nightly.yml`.
- Seen: run 42724063416 (11-10, 2 h cap, `TIMEOUT 7200 s`) and run 42522745189 (11-08, one of them at 4 h); 5000 cases. Reconciled at C12 close: the same cancellation by the job limit, `process aborted with signal 15`, reached `boolean_prop::crossing_cylinders_obey_every_identity` on 11-15 (run 43699077305, `boolean-crossing+workspace-rest`, x4) and `blend_prop::run_over_edge::oblique_chains_meet_on_the_rulings_offset` on 11-20 (run 44715397671, `blend-named+corpus`); neither abort signature is in the known list.
- C13 selection: Known signatures in 11-22 `junit-boolean-crossing+workspace-rest` ×1; 11-24 `junit-boolean-crossing+workspace-rest` ×1; 11-25 `junit-blend-standoff+sweep-bodies` ×4, `junit-boolean-crossing+workspace-rest` ×1. On 11-27, `junit-blend-standoff+sweep-bodies` reported two known signatures. The STEP round-trip timed out and the checker-or-refusal test ended on SIGTERM, both in shard 3.
- Dec 4 `junit-boolean-crossing+workspace-rest`: `every_other_pair_is_unsupported`
  times out at 7200 s. Replay with the Dec 4 seed, 5000 cases and
  `cargo nextest run --profile nightly -p arris-geom --test intersect_surfaces
  -E 'test(=every_other_pair_is_unsupported)'`.
- Dec 5 `junit-boolean-crossing+workspace-rest`: the same test times
  out at 7200 s. Replay with the command above and the Dec 5 seed.
- Reproduce: `gh run download 47003281338 -n junit-blend-standoff+sweep-bodies`
  for the Dec 3 STEP round-trip timeout. For a local replay use the Dec 3
  seed, `ARRIS_PROPTEST_CASES=5000` and `cargo nextest run --profile nightly
  -p arris-ops --test sweep_prop -E 'test(=a_swept_body_round_trips_through_step::shard_3)'`.
- Evidence: the `TIMEOUT` lines; both are listed in `tools/nightly-known.txt` under this finding, so the job is green; a chunk of 8 swept bodies costs more than the cap.
- Dec 6: `every_other_pair_is_unsupported` and both sweep shard-0
  tests time out at the 7200 s cap.
- State: measured; open.
- The fix is: find which pass of a random G1 sweep costs minutes a case and lower it (the backlog line on these two tests' cost), or give the two shards a smaller chunk; until then the listing keeps the job green.

### differential-multi-tool-booleans-fail-with-internal-lumps

- What: the differential's multi-tool booleans return a typed `Internal(Lumps)` error on some of 1000 recipes, where the oracle returns a body; the test fails.
- Where: `arris_and_the_oracle_agree_on_multi_tool_booleans`, `crates/arris/tests/differential.rs`.
- Seen: run 42771888324 (11-10), commit `148e0bfa`, seed `146a623ac4a8012181e40b52ebd863a16cb1f15e5f3c8cbb3699e78c13516055`, 1000 cases (job 129681410801).
- Reproduce: `ARRIS_PROPTEST_SEED=146a623ac4a8012181e40b52ebd863a16cb1f15e5f3c8cbb3699e78c13516055 ARRIS_DIFF_CASES=1000 cargo nextest run -p arris --test differential`; the JUnit is the artifact `junit-differential` of the run.
- Evidence: case 323 is the sole `Internal(Lumps)` in the 1000-recipe
  report. The artifact retains the recipe after the differential's
  64-candidate shrink. Its final step `r2` fuses a shelled cylinder, a
  partial revolve and a posed cylinder. Replaying that JSON recipe
  through `corpus::build` on `6bd8932d` and `bc07c586` returns
  `Internal(Lumps(Undecided))` on cone f58 against cylinder f85.
- State: measured.
- The fix is: pin the shrunk recipe in a `regression/` fixture and
  trace the result's lump construction at the final fuse.

### torus-horn-and-spindle-section-test-panics

- What: `random_horn_and_spindle_sections_keep_their_band` fails at `crates/arris-geom/tests/trace_torus.rs:563`, the test's own geometric `assert!(d <= 2.0 * across, ...)`: a cell of the torus's band, where the section passes through it, lies farther than twice the cell's diagonals from the trace of the other surface. It is an assertion about the trace's coverage, not a kernel panic, and apart from the known `refused:` signature of the same test (`nurbs-trace-and-section-properties`), which is a typed refusal. The triage key is `file:line`, so an edit above line 563 reads this failure as new.
- Where: `random_horn_and_spindle_sections_keep_their_band`, `crates/arris-geom/tests/trace_torus.rs:563`.
- Seen: run 42771888324 (11-10), commit `148e0bfa`, seed `146a623ac4a8012181e40b52ebd863a16cb1f15e5f3c8cbb3699e78c13516055`, 5000 cases, chunk 63 (job 129681411106).
- Reproduce: `ARRIS_PROPTEST_SEED=146a623ac4a8012181e40b52ebd863a16cb1f15e5f3c8cbb3699e78c13516055 ARRIS_PROPTEST_CHUNK=63 ARRIS_PROPTEST_CASES=5000 cargo nextest run -p arris-geom --test trace_torus -E 'test(/random_horn_and_spindle_sections_keep_their_band/)'`.
- Evidence: The triage key is `panic crates/arris-geom/tests/trace_torus.rs:563`.
  On `282761c2` and `263156f1` the replay reports that cell (0, 0) of
  a horn torus of radius 5.917397341 is 8.355747936 from the trace of a
  second horn torus of radius 7.119366254.
- Dec 6: chunk 123 reports cell (0, 0) about 4.912 units from the
  trace. Replay with the Dec 6 seed and the filter above.
- State: measured.
- The fix is: shrink the case to a `regression/` fixture, then decide whether the trace misses a branch of the section near the horn or spindle (a kernel defect) or the band test's bound is wrong.

### turned-end-fillet-edge-self-intersects

- What: `turned::ends_fillet_as_their_sections` fillets a turned end whose output edge fails the checker: `E8 e55: self-intersects at t = 0.9888273288845362 and t = 0.9888273314615901`, two parameters 2.6e-9 apart near the edge's end.
- Where: `crates/arris-ops/tests/blend_prop/`, shard 2 of 4 (job `properties (blend-rest)`), at the harness's `prop.rs:609`; no panic in the kernel.
- Seen: run 44504517451 (11-19), commit `85a71a62`, seed `089e3699fe7f6a61be3e4b84016bbd5e19699ac5f2d61dd718ac968d5ca17a31`, 5000 cases, chunk 36.
- C13 selection: Known signatures in 11-22 `junit-blend-rest` ×1.
- Reproduce: `ARRIS_PROPTEST_SEED=089e3699fe7f6a61be3e4b84016bbd5e19699ac5f2d61dd718ac968d5ca17a31 ARRIS_PROPTEST_CHUNK=36 ARRIS_PROPTEST_CASES=5000 cargo nextest run -p arris-ops --test blend_prop -E 'test(/turned::ends_fillet_as_their_sections::shard_2/)'`.
- Evidence: the failure prints the minimal `EndCase`; not read further. Once in seven nights; the blend commits of 11-17 (`c3ac1729`, `60ed9a19`) came before it.
- State: measured.
- The fix is: shrink the `EndCase` to a `regression/` fixture, then decide whether the self-intersection is a real fold near the edge's end or the E8 sampling reads two near points as a crossing.
### two-random-planes-line-origin-off-the-frame

- What: `two_random_planes_meet_along_a_line_on_both` fails its own `assert!((origin - a.frame().unwrap().origin()).dot(direction).abs() <= EXACT)`: the line where two planes meet does not start at the foot of the first plane's origin within `EXACT`.
- Where: `crates/arris-geom/tests/intersect_surfaces.rs:690`, shard 0 of 1 (job `properties (boolean-crossing+workspace-rest)`), at the harness's `prop.rs:607`.
- Seen: run 44282488347 (11-18), commit `4596f5fd`, seed `43db3cb95c2941e29ec982f2ece5013251a48de9e99763392a364919f1f2145e`, 5000 cases, chunk 214.
- Reproduce: `ARRIS_PROPTEST_SEED=43db3cb95c2941e29ec982f2ece5013251a48de9e99763392a364919f1f2145e ARRIS_PROPTEST_CHUNK=214 ARRIS_PROPTEST_CASES=5000 cargo nextest run -p arris-geom --test intersect_surfaces -E 'test(/two_random_planes_meet_along_a_line_on_both/)'`.
- Evidence: once in seven nights. The same assertion fails at
  `282761c2` and `6bd8932d`. Rebuilding the reported frames with
  `Frame::from_orthonormal` and calling `intersect_surfaces` gives
  planes `3.7651e-3` rad apart and a line origin `2.3137e4` from the
  first frame's origin. Its along-line offset is `1.1823e-10` against
  the property's bound of `1e-10`.
- State: measured.
- The fix is: pin the reported frames and compare the origin against a
  higher-precision evaluation of the foot before choosing a bound.

### a-line-through-a-conics-point-misses-it

- What: `a_line_through_a_conics_point_hits_it_there` reports "the hit is not the first curve's point at ta": a line drawn through a point of a circle (radius 8.5437, origin [-99.676, 0, -57.849]) gives a hit that is not that point.
- Where: `crates/arris-geom/tests/intersect_curves.rs:46` (harness `prop.rs:609`), shard 0 of 1, job `properties (boolean-crossing+workspace-rest)`.
- Seen: run 44891309220 (11-21), seed `82f092903953279ea0c40b5afd8d0b2a07b20e89fb811fc07bdd1596b1ce6ccd`, 5000 cases, chunk 296; once; the property failed in 0.035 s. No recent commit touches `intersect_curves` (the commits since 11-14 in `crates/arris-geom/src` are revolve work).
- Reproduce: `ARRIS_PROPTEST_SEED=82f092903953279ea0c40b5afd8d0b2a07b20e89fb811fc07bdd1596b1ce6ccd ARRIS_PROPTEST_CHUNK=296 ARRIS_PROPTEST_CASES=5000 cargo nextest run -p arris-geom --test intersect_curves -E 'test(/a_line_through_a_conics_point_hits_it_there/)'`.
- Evidence: The same assertion fails at `282761c2` and `6bd8932d`. The minimal input
  in the failure is a line from [-98.44, -9.88, -58.35] along
  [0.152, 0.976, 0.159] and the circle. This signature makes the job red.
- State: measured.
- The fix is: replay the chunk and read the hit: a line that meets the circle at a tangent or near it where the hit is a neighbour of the drawn point (the bound wants scaling), or a missed root.

### nurbs-plane-and-sphere-traces-miss-the-section-grid

- What: grid cells containing the section are farther from the trace than the test's coverage bound.
- Where: `crates/arris-geom/tests/trace_nurbs.rs:1220`, a test assertion.
- Seen: run `45158930788` (11-23, commit and seed above), `junit-boolean-crossing+workspace-rest`, 5000 cases.
- Reproduce: `cargo nextest run -p arris-geom --test trace_nurbs -E 'test(/random_nurbs_and_(plane|sphere)_pairs_trace/)'` with chunk 618 for the plane and 441 for the sphere.
- Evidence: Both chunks replay at `282761c2` and `263156f1` with the same distances.
  The plane's cell (34, 8) is 1.40768 from the trace and the sphere's
  cell (95, 27) is 1.52364 away.
- State: measured.
- The fix is: shrink both examples and localise the missed part of each section.

### dec-10-binary-cut-probe

- What: Arris reports `Outside` where Open CASCADE reports `In` at one
  binary-cut probe.
- Where: `arris_and_the_oracle_agree_on_drawn_recipes` in
  `crates/arris/tests/differential.rs`.
- Seen: Dec 10 Nightly run `48597705697` on
  `af8a24ec0ad475fdce94872a9ffc5d90c9468fbb`, case 237 of 1,000 draws.
- Reproduce: use the Dec 10 seed and the commands in the
  [binary-cut fixture](../tests/fixtures/boolean/differential-binary-cut-classification/README.md#differential-replay).
- Evidence: Open CASCADE first disagrees on the ellipse prism before its
  pose. Inverse poses put the saved probe beyond both fuse operands'
  upper caps, and the measured trimmed-boundary clearance on every
  operand and prefix is at least 8.0895 units. The two cap controls
  agree on both kernels. Dec 10 case 237 is the sole known oracle
  disagreement and the three original exclusions hold. The fixed seed
  has 722 agreements, zero exclusions and zero known disagreements.
  Both replays pass, and the BenchCAD and CAD-Recode continuity rows
  match the same-domain baseline.
- State: pinned oracle disagreement under ADR-0015. The fixture
  requires `Outside` live and after native read-back.

### differential-multi-tool-probe-classifies-out-instead-of-in

- What: the multi-tool differential classified a probe as Out where Open CASCADE reported In.
- Where: `arris_and_the_oracle_agree_on_multi_tool_booleans` in `crates/arris/tests/differential.rs`.
- Seen: run `45602865976` (11-25, commit and seed above), `junit-differential`, case 276 of 1000.
- Reproduce: `cargo nextest run -p arris --test differential -E 'test(/arris_and_the_oracle_agree_on_multi_tool_booleans/)' --no-capture` with the differential settings above.
- Evidence: the artifact retains the 64-candidate shrink and prints
  the `o2-x+-in` probe at `[-87.56098577850292, 49.00743808918173,
  5.684550737906425]`. Build that JSON through `corpus::build` and
  classify the probe with `query::classify_points`. On `263156f1` and
  `bc07c586` the result still reports `Outside`.
- State: measured.
- The fix is: shrink the recipe and pinpoint where its result or probe classification diverges.

### ctc-02-ap242-e2-survey-timeout-and-drill-counts

- What: CTC-02 AP242 e2 sometimes exceeds the survey timeout. When it
  finishes, its first-axis drill returns 643 faces and 1446 edges where
  Open CASCADE returns 649 faces and 1452 edges.
- Where: `nist_ctc_02_asme1_ap242-e2`, solid `#14911[0]`, in the Nightly
  `real-parts` job.
- Seen: Every night from 10-22 to 11-27. C12 confirmed counts failures on
  11-06, 11-07, 11-12, 11-16, 11-17 and 11-20, and no survey report on
  11-03, 11-05, 11-08 to 11-11, 11-13 to 11-15, 11-18, 11-19 and 11-21.
  For C13, the run table above pins the reports. The 11-22, 11-26 and
  11-27 artifacts report the counts disagreement. The 11-23 to 11-25
  artifacts report the survey timeout. Seven other parts are covered by
  existing waits in each of the five reviewed runs. The 11-28 artifact
  repeats the drill counts and the seven waits. Its survey covers
  27 parts and 149 battery stages (142 agree and 7 both refuse).
  The 11-29 artifact reports the survey timeout and the seven waits.
  Its 26 parts have zero kernel-row blockers, with 139 of 146 battery
  stages agreeing and seven where both refuse. The 11-30 artifact
  gives the same timeout, seven waits, part count and battery verdicts.
  The local C14 checkpoint at `263156f1` completed all 27 surveys
  and reproduced the drill counts. Across 153 battery stages,
  146 agree and seven both refuse. The Dec 1 artifact at the same
  commit repeats the drill-count disagreement and those totals
  across 27 parts.
  [Dec 1 Nightly](https://github.com/arris-labs/arris/actions/runs/46724009680)
- Dec 3 [real-parts report](https://github.com/arris-labs/arris/actions/runs/47003281338/job/143901461613)
  records the survey timeout and the seven existing waits. The 26
  finished surveys have zero kernel-row blockers, with 139 agreements
  and seven mutual refusals across 146 stages.
- Dec 4 [real-parts report](https://github.com/arris-labs/arris/actions/runs/47257112183/job/144787076407)
  repeats the drill-count disagreement and the seven waits. Its 27
  surveys give 146 agreements and seven mutual refusals across 153 stages.
- Dec 5 [real-parts report](https://github.com/arris-labs/arris/actions/runs/47510597776/job/145644725924)
  repeats the drill counts and seven waits. Its 27 surveys give 146
  agreements and seven mutual refusals across 153 stages.
- Dec 6 on `f13c1f85` repeats the 1200 s survey timeout and seven waits.
  The 26 completed surveys give 139 agreements and seven mutual
  refusals across 146 stages, with zero kernel-row blockers.
  [Real-parts report](https://github.com/arris-labs/arris/actions/runs/47637956723/job/146045416473)
- The C16 checkpoint candidate `bc07c586` finished all 27 surveys.
  `drill_x` again yields 643 faces and 1446 edges against Open CASCADE's
  649 faces and 1452 edges. The seven named waits remain.
- Reproduce: `ARRIS_ORACLE_CACHE=off tools/real-parts.sh --jobs 4`.
  Read the `real-parts` artifact's `failures.md` and `histogram.md`, or the
  current files of the same name under `target/real-parts/`.
- Evidence: The histogram shows zero parts blocked by a kernel row
  among 27 surveyed on 11-22, 11-26 and 11-27, and among 26 surveyed on
  11-23 to 11-25. The CTC-02 row remains a red job with no
  `tools/real-parts.waits` entry. The backlog's first-axis drill entry
  records the independent classifier samples that place the oracle's
  removed volume at issue.
- Dec 7 finishes all 27 surveys, with 146 agreements and seven mutual
  refusals across 153 battery stages. The unexcluded CTC-02 drill again
  reports 643 faces and 1446 edges against 649 and 1452. Seven named
  waits remain, including the AP203 read at 397.7 s.
- Dec 10 repeats the drill count disagreement and all seven waits.
  Across 27 surveys and 153 battery stages, 146 agree and seven are
  mutual refusals, with zero kernel-row blockers.
  [Dec 10 real-part report](https://github.com/arris-labs/arris/actions/runs/48597705697/job/149334874133)
- State: measured, open. The maintainer closed C11 with this finding
  open on 2026-11-04. The [ignored cylinder-drill reduction](../tests/fixtures/regression/nist-ctc-02-ap242-drill-x-nurbs-cylinder/fixture.json)
  gives the candidate for a named exclusion or an exact oracle.

## Resolved finding evidence

### benchcad-internal-faults-outside-the-c14-slice

The 17,900-program BenchCAD baseline at arris-gym
`1d577e97620336a122099bce4d01f66d7b4abe82` recorded 18 internal errors
with Arris 0.12.0. The pinned oracle built all three programs outside
the C14 arrangement signatures. [Pinned BenchCAD report][benchcad-c14-pinned-report]

| Stem | Program SHA-256 | Historical Arris refusal |
|---|---|---|
| `cable_routing_panel_010569_s20260505` | `9f34121d8659d3b10d74e29abd3ecfd2580366b5f7ad7d2704460e9eeec21931` | One coedge uses e12. |
| `double_simplex_sprocket_006913_s20260505` | `6bbf8daa9497bf7315cd776eecd76a8bb21c68d9101d97918acebda24dfe5d9f` | A shared-face point contact is missing. |
| `dovetail_slide_019418_s20260505` | `ac06d30d97ca0f1198036e61732c104f2d668a52f43fb92051467cb6a6aabcfd` | A face arrangement enters one curve twice. |

The C15 opening replay on 2026-12-02 used Arris `263156f1`, locked
arris-gym `fe5a8446` and the same pinned oracle rows. All hashes matched.
The panel agreed and the sprocket and dovetail repeated their original
faults. The opening fidelity table SHA-256 is
`be0f996be4e324528289c86e22e0ba268849e24cd0e725b89562bb4d9b35220f`.
[Pinned replay][benchcad-c14-pinned-replay]

The C15 candidate `db787eb8` passes the 42-program replay including
the panel control and both oracle-backed reductions.
[C15 acceptance](ROADMAP.md#c15--benchcads-remaining-pinned-boolean-faults) ·
[Dovetail fixture](../tests/fixtures/boolean/benchcad-dovetail-duplicate-curve/README.md) ·
[Sprocket fixture](../tests/fixtures/blend/benchcad-sprocket-point-contact/README.md)

## Rejected

None yet.
- A browser playground in this repository: its viewer is UI, a `SEED.md` §4 non-goal; it belongs to a consumer (ideas/developer-first-positioning, Q10)
- The modelling layer as a build123d backend: build123d is written against OCP's classes throughout, so it is a port, not an adapter, and its selectors are positional where provenance makes them unnecessary (ideas/developer-first-positioning, Q2)
- Neighbours that share an edge between two NURBS faces are refused by the intersector (the S-bend under an oblique top, `blend/s-bend-oblique-top-fillet`, leaves its f37/f38 `UnresolvedTurning` in `march/walk.rs`), so S5 leaves them `Unchecked::FacePair` and `twin_prop` and `loft_prop` keep their exemptions: `Unsupported` for a flush split (a twinned cylinder cut at its seam), `DegenerateSection` `TubeCircle`, `UnresolvedTurning` and `CrowdedSingularity` along the shared edge, and unbounded sections of twinned planes (nurbs-nurbs-operands step 3, 32 cases of `twin_prop` with the exemption off)
- A twin boolean whose lumps B1 cannot prove apart: a B-spline frustum cut by a slab 0.04 thick tilted across its wall leaves the wall's two pieces on one surface, the tracer refuses the pair and the box proof (`patches_apart`, 20 000 boxes) spends its budget along the tilted strip before the boxes are thinner than the gap, so the cut is `Internal(Lumps(Undecided))` where Open CASCADE builds two solids (`regression/nurbs-frustum-thin-slab-cut-lumps-undecided`; `twin_prop`'s quadric shards 1 and 4 at 16 cases, tolerated there as undecided NURBS pairs only). A tighter bound than an axis-aligned box per patch (oriented boxes, or the patches' distance by `extrema_surface_surface`) would decide it (nurbs-nurbs-operands review)
- `patches_clear` (`arris-check` `full.rs`) bounds every quarter of the second patch again for each quarter of the first, a knot insertion per clip, so a refused pair can spend seconds of its 20 000-box budget on boxes it has bounded; bound each level's quarters once (nurbs-nurbs-operands review)
- `sweep/sweep-thread-chamfer` and `loft/loft-twisted-square-edge-fillet` cover Open CASCADE's walked-blend miss by widened tolerances (the thread's removed volume `1.4e-3` short of its closed form `1.0538990`, the loft's radius held to 0.25): the thread's whole volume in closed form would let `analytic.measure_differs` hold it to the exact value instead (ADR-0015; nurbs-nurbs-operands review)
- `tolerance_band.rs`'s `fault_kind` strips a `Builder` fault's group by trimming up to the first `(`: it would mangle `BuildError::NotFound(..)` and `Invariant { face }` keys if the band ever reaches them; match the group instead (plans/builder-split review)
- `FitError::Degenerate(String)` still carries free text, so `tests/fit.rs` matches a substring of it; type it as `DegenerateReason` was if `FitError` is next touched (plans/builder-split review)
- `revolve`'s *chain* (a run of a loop's segments off the axis) collides with the glossary's blend *Chain*; rename it in `ARCHITECTURE.md` and `revolve.rs` (plans/sweep-skeleton review)
- `skeleton::unmade_slot` reports a missing ring vertex as `Fault::Invariant` where revolve returned `Fault::Unmade { segment }`; unreachable, but `ring_edges` and `rails` could take the loop and index and name the segment again (plans/sweep-skeleton review)
- A lean far enough that `c*` lies past the walked spine's reach was looked for with the rounded block's recipe at tilts of 45° to 70° (step 4 of plans/three-edge-run-vertex): none is `VertexBlend`. At 45° the fillet is `degenerate result: the blend leaves its face through an edge that is not the corner's own`, from 50° `no closed form for` the corner cylinder against the cut plane, and Open CASCADE's cut leaves two solids even at 30° to 40° for that recipe, so the recipe wants shrinking before either is a fixture; no `VertexBlend` fixture of the reach exists yet
- What `VertexBlend` leaves on CTC-02 AP242 e2 (the census after plans/three-edge-run-vertex step 7; FTC-07 AP242 has none): 36 edges in four sites. A vertex of three edges where two cylinders meet, 12 edges, Open CASCADE refuses all 12; a vertex of three edges at a cylinder × plane edge, 20 edges of which 10 were asked, Open CASCADE builds 4 and refuses 6; a vertex of four edges, cylinder × cylinder (2) and plane × plane (2), Open CASCADE builds all 4 (the four-edge lean of the idea's non-goals, with its count)
- A leaning junction's reach is held only by `leaning`'s tolerance comparison of the spine's foot and `walked_cut` clamps `within` to the domain; an explicit `REACH_RADII` test returning `VertexBlend` for a `c*` past it, and `leaning` building both runs' ends before it writes either, would make the bound and the all-or-nothing visible (plans/three-edge-run-vertex review)
- ADR-0061's 2026-10-28 amendment decides a candidate, turning box or singular point as the isoline's or the touch's when a `CIRCLE_SAMPLES` grid stays within `tol.linear` of the other surface; a narrow crossing between samples would be dropped: a property that poses a real crossing beside such a touch would hold it (plans/three-edge-run-vertex review)
- A chain's walked blend past the fit's span cap (found by plans/tolerant-tangency step 8's census): CTC-05 AP242's plane-and-torus edges at (-140.35, 69.85, 44.85) and (-135.91, 70.81, 46.89), filleted alone at 0.978, and their mirror and AP203 copies (12 edges), chain through a kink and refuse `OpError::Internal` where the fit stays 6.6e-8 off at 3363 spans; they were `TangentChain` before, and Open CASCADE builds them valid (`regression/nist-ctc-05-ap242-chain-fit-span-cap`)
- A kink's junction that is not found (same census): STC-08 AP242's #9306 plane-and-torus edge at (67.31, 39.69, 48.26) alone at r 0.5 refuses `OpError::Internal` ("a kink's junction of two runs was not found"), where it was `Unsupported end` before; Open CASCADE builds it valid (`regression/nist-stc-08-ap242-kink-junction-not-found`)
- A fitted NURBS part's volume is not pose-independent: FTC-11's slot part read and moved by a random rotation measures 1e-6 of itself different (5135.0762 against 5135.0752), a hundred times the fillet's 1e-4 share, so `result − part` differs 5e-4 between poses; found by `real_part_kinks::slot_chain_through_its_kink_is_pose_independent`, which holds counts instead
- CTC-05 AP203's e256 is built at r 0.889 and refused (`no closed form for +f265 (NURBS surface) against +f267 (torus surface)`) at r 0.8895 and 0.895, while 0.885, 0.8881, 0.8885 and 0.8899 build: the vanishing end's radius window is not contiguous; found by `real_part_kinks::an_elbows_vanishing_end_is_pose_independent`, which holds the file's radius
- The two new `Internal` refusals of plans/tolerant-tangency's census (the walked fit's span cap, a kink's junction not found) name no entities: map them to `TangentChain` naming the edges and vertex, as the junction's own `refused` does, until their fixtures build; `end_meets_nothing` re-raises an `Internal` from its probe and aborts the build rather than declining the chain.
- ADR-0077's sample skip (a vertex stands for the samples inside its tolerance) and ADR-0076's ceiling (a new vertex up to an operand vertex's tolerance) are each exercised by one healed part: a property over a loosely healed vertex (5e-2) holding the mesh's chord deviation and the vertex bound, and a small closed edge on a loose vertex that E2 (relaxed for a short edge between two vertices) must still flag.
- The two FTC-06 convex overhang ends Open CASCADE builds are held only to checker-green: their volume and area change against the oracle is uncompared, since the census verdict carries no measures (`overhang-tip-cap` review); `regression/nist-ftc-06-concave-overhang-fillet/census.json`, read by a passing census test, moves beside the real part when that regression is fixed; and the census test's uncached time in CI is unmeasured
- The parallel-cylinder blend's untested corners (parallel-cylinder-blend review): a mixed pair (a concave wall against a convex one, a crescent tip, unequal radii) is in neither the `ruling_ball` property nor the operation property, so the `σ = −1` branch is unexercised; the chamfer's `d ≥ 2R` refusal has no test and compares a sine to `tol.angular`; the `ruling_ball` property is a bare `proptest!`, not a seeded `prop_shards!`; a coaxial pair reads `BlendTooLarge`
- The parallel-cylinder ruling edges of STC-10, concave between tori, are refused `Unsupported` torus × torus at their ends, where the plan's acceptance wanted a cause other than `Unsupported`; Open CASCADE refuses them too, so it is a census residue, not a regression
- `blend/sphere-cylinder-shallow-seam-fillet` holds `BlendTooLarge` where Open CASCADE builds: the seam ball lies past the spine's reach (`REACH_RADII`), a limit to lift by carrying the spines on farther, not a refusal by design (walked-seam-junction review)
- A fixture for `slide`'s far-end refusal (a run shorter than r·cot θ between the seam vertex and the run's next vertex, `BlendTooLarge`) and a `slide`-level test of two disagreeing seams giving `VertexBlend`: both are held only at the helper level (walked-seam-junction review)
- `seam_ball` reports a failed `Surface::project` at a sample (a contact at a sphere's pole, any projection fault) as no root, so `slide` says `BlendTooLarge` where the cause is a fault: distinguish the two (walked-seam-junction review)
- The step-3a march change (`crates/arris-geom/src/march/walk.rs`) drops a singular point that projects within `tol.linear` of an exact isocurve and an edge-line hit on one, even a transversal: a third section branch crossing the shared isocurve loses its seed. No test holds a branch through the isocurve (walked-seam-junction review)
- `multi_tool_prop`'s seam-independence property (`walked_blend_is_independent_of_the_seam`) costs 132 s a shard at 16 cases, about 35 min at the full gate's 256 and 2.3 h at CI's 1000: cut its per-case cost or its case count before CI runs it (walked-seam-junction review)
- A walked fillet or chamfer of the ball-and-pin loop (the truncated ball of `regression/sphere-cylinder-oblique-seam-fillet`, pin at y 0.3 to 0.7, r 0.05 to 0.15) whose ball seam does not cross the loop is refused `degenerate result: the blend leaves its face through an edge that is not the corner's own` (the loop is then a ring with the pin's seam vertex alone): found by the seam-independence property (plans/walked-seam-junction step 7), whose seams all cross the loop; a fixture with an oracle comes with its fix.
- A walked chamfer of the same loop with the ball's seam through it at the pin's axis height (`y = off`, the seam at azimuth `asin(off / 2)`, off 0.3 and 0.7, r 0.09) is refused `degenerate result: the blend leaves its face through an edge that is not the corner's own`, where the fillet and every other seam height build: found by plans/walked-seam-junction step 7; the property's reference seam stays off that height. The fillet is refused near it too, at isolated heights within 0.03 of a pin radius of the axis (off 0.3, r 0.144, seam at `y = off` and 0.015 radius above; off 0.4576, r 0.05, 0.03 above; the neighbouring heights build), found by the property's gate at 256 cases; the property skips `t` in (-0.1, 0.1).

- `tools/gate-test.sh` scratch repositories inherit `GIT_INDEX_FILE`, so their `git add` can corrupt the temporary index of `git commit --only`; clear that variable for scratch Git commands and cover the inherited-index case in the tooling tests.
