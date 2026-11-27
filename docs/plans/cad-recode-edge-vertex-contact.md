# Plan: cad-recode-edge-vertex-contact

- Started 2026-11-27
- Milestone C13, [the harness's sketch contacts](../ROADMAP.md#c13--the-harnesss-sketch-contacts)
- Idea absorbed in full, option A of `docs/ideas/cad-recode-sketch-prism-contacts.md`
- Baseline and stems in the [edge and vertex contact selection](../ROADMAP.md#edge-and-vertex-contact-selection-2026-11-27)

## Goal

Resolve all fifteen CAD-Recode programs originally refused for shell contact
along an edge or at a vertex. Each program builds at Full and agrees with
Open CASCADE, or stops at a typed refusal whose source entities and audited
incidence show a contact within one lump. The corner reduction and valid
touching-lump results keep distinct contact topology and provenance.

## Non-goals

- `General` or sheet booleans, checker exemptions, tolerance nudges, and
  general same-domain face merging.
- The seven open bottom-edge rows, unrelated BenchCAD and Nightly findings,
  and the 968-program C13 checkpoint.

## Design deltas

- Apply [ADR-0088](../adr/0088-lumps-of-one-solid-may-touch.md) through
  [ADR-0090](../adr/0090-a-shared-contact-is-copied-per-shell.md). Trace each
  deciding operation through its paves, selected face pieces, edge-use
  pairing, vertex fans and connectivity away from the contact. Distinct
  lump interiors may touch. Each shell owns its contact edge and vertex
  ids. A shared edge or pinched vertex within one lump returns
  `Reason::Input(InputReason::NonManifold)`. Two surviving trims touching
  away from shared topology within one lump return
  `Reason::Boolean(BooleanReason::TangentContact)`. Both name source
  entities. A bridge covering the whole contact may join the lumps.
- Cite Architecture §Operations (General Fuse) and §Errors for any change
  to section construction, selection or shell grouping. Use Data Model
  §Invariants (including V4, S2, S4, S5 and B1) and §Provenance to check
  closure, distinct contact ids and the mapping of every copy. Record a
  new geometric decision and its limits in an ADR with the fixing step.
- Kernel changes start in `arris-ops` at the stage shown by the trace.
  Use existing `arris-check` trim and lump queries and `arris-topo` assembly.
  Use entity tolerances, deterministic traversal and the operation's
  `Control` and model transaction. The public contract is the existing
  `Result<(Body, Provenance), OpError>` and its Python exception mapping.
  Crate dependencies follow the existing layer rule.

## Steps

**[1]** routine, specified design and mechanical checks. **[2]** careful,
a geometric or numeric case within a given design. **[3]** unproven, an
algorithm whose robustness or bound must be established here. The grade
is the execution tier.

- [x] Step 1 **[3]** — Audit the deciding prefixes with `inspect`, starting
  with `670`, `167` and `565`. Record the first bad operation, source span,
  original and prefix hashes, Full on the operands, and fresh oracle
  incidence and measures. Use the original contact operation as the prefix
  for rows already agreeing. Pin oracle-backed reductions and register
  desired assertions under `regression/` for red cases. Record the audit
  in the contact fixture README.
- [x] Step 2 **[3]** — Resolve `670`'s dangling section at its first cause.
  Promote the reduction and compare the original prefix through the public
  operation. Check whether the result also covers the audited `167` case.
- [x] Step 3 **[3]** — Resolve `167`'s plane–line `Unsupported` at the deciding
  operation. Promote its reduction and compare its prefix with the fresh
  oracle. Any retained contact refusal needs the audited source entities
  and same-lump evidence.
- [x] Step 4 **[3]** — Pin the two lumps `565` now builds under ADR-0103
  against the deciding prefix and oracle incidence. Promote its reduction,
  with membership probes and a STEP read-back of the shell partition.
- [x] Step 5 **[2]** — Pin `337`'s earlier same-lump refusal with source
  topology and oracle incidence. Reconcile the historical final-union
  measurement divergence using fresh Open CASCADE and an independent boundary
  integral where applicable, using arris-gym's `sketch_boundary.py` from
  `0fc0547`. Hold the distinguishing geometry to its fixture and retain the
  frozen oracle values under [ADR-0015](../adr/0015-a-fixture-may-declare-the-oracle-wrong.md).
- [x] Step 6 **[3]** — Settle the vertex refusals in `14`, `384`, `691` and
  the audited bore-rim vertex in `447`. Assert `NonManifold` on the source
  vertices and on the earlier ruling in `447` exposed by ADR-0103. In each
  case the incident faces are connected through ordinary edges in one lump.
- [x] Step 7 **[2]** — Settle the edge refusals (`918`, `987`) using the retained
  coedges and material sectors. Promote or assert each reduction and run
  the corner, edge and bridge controls. Hold the five already agreeing
  programs to their prefix and full-program oracles.
- [x] Step 8 **[1]** — Run Rust and Python acceptance and the pinned
  15-program wheel replay. Record each verdict with the prefix oracle,
  Full and STEP results, wheel and fidelity digests, and any supported
  explanation for a frozen-oracle disagreement.
  [Pinned candidate evidence](../../tests/fixtures/boolean/cad-recode-edge-vertex-contact/README.md#pinned-candidate-acceptance)

## Acceptance

- Use the [prefix audit procedure](../../tests/fixtures/boolean/tangent-sketch-cut-from-bottom/README.md#cad-recode-prefix-audit).
  Compare volume, area, centroid, bounds, point probes, shell and lump count
  and genus at the documented corpus tolerances. Count coedge occurrences
  per shell, including both seam uses, and follow each disputed vertex fan
  or paired edge to the shells it connects. Explain representation-driven
  entity count differences. Each successful analytic fixture passes Full
  with zero unchecked pairs and survives analytic STEP read-back with
  healing off. Check each solid separately if STEP writes several roots.
  An internal error or generic unsupported-pair diagnostic fails acceptance.
- Register new tests with `cad_recode_edge_vertex_contact` in the name. Run
  `cargo nextest run -p arris --test corpus -E 'test(/cad_recode_edge_vertex_contact|boolean_edge_touching|pockets_touching_edge_cut_many|torus_box_point_fuse|frustum_box_rim_point/)'`
  and `cargo nextest run -p arris-ops --test boolean_prop -E 'test(a_cylinder_tangent_to_a_box_face_fuses_to_touching_lumps)'`.
  Keep clearance, overlap, covered and exposed joins as controls. For any
  new geometric certificate, add checker-valid cases across the tolerance
  band, under rigid motion and in equivalent periodic charts where
  applicable. Check the stopping bound and rollback on interruption
  through the first public operation using `Control`.
- Run `tools/py-test.sh tests/test_tangency.py`. Use the
  [candidate-wheel recipe](../../.agents/skills/close-cycle/SKILL.md#cad-recode-on-the-c13-candidate)
  with `--slice stems.txt` for the fifteen listed stems, one per line.
  Replay `cq-sketch-corner-contact` five times with the recipe's helper
  and assert two lumps with separate topology along the common edge.
  Its oracle gives volume 4, area 20, centroid `(0.5, 0.5, 1)` and
  bounds `[(-0.5, -0.5, 0), (1.5, 1.5, 2)]`. Require zero internal errors,
  checker failures, timeouts or crashes across the slice. Resolve any
  disagreement with fresh prefix and full-program evidence and report
  both the frozen and independently evidenced verdicts.

## Docs to update on completion

- `docs/ARCHITECTURE.md` §Operations and §Errors for any changed rule.
  Record any new ADR in `docs/adr/README.md`.
- `CHANGELOG.md` Unreleased in each consumer-visible fixing commit.
- `docs/ROADMAP.md` C13 replay, `docs/BACKLOG.md` §Findings and `AGENTS.md`
  current state. Preserve the audit and replay commands with the fixtures.

## Open questions

- *Settled in step 3.* The exact planar corner at `167` spans the target
  wall and images onto it under [ADR-0103](../adr/0103-a-planar-corner-can-span-a-wall.md).
  The two surviving sectors belong to separate lumps, with independent
  edges and vertices. The same rule gives `565` two lumps and makes `337`
  refuse its audited shared edge, `e101` at `(-6, -22, z)`, in one lump.
  Step 4 pins the two `565` lumps. Step 5 pins the `337` refusal.
  [565 replay](../../tests/fixtures/boolean/cad-recode-edge-vertex-contact/README.md#resolved-prefix-565)
  and [337 replay](../../tests/fixtures/boolean/cad-recode-edge-vertex-contact/README.md#resolved-prefix-337).
- *Settled in step 2.* Both trims at `670`'s dangling coincident image
  leave the cap into the plate. [ADR-0102](../adr/0102-axial-trims-decide-planar-ruling-images.md)
  omits that image. The source ruling survives beyond the plate, and
  the covered portion lies in the cap's interior. The reduction builds
  one shell and the later fuse builds two lumps from captured operands.
  Step 8 pins the original program's earlier same-lump refusal on the
  thin prism's tool ruling under ADR-0103.
- *Settled in step 1.* The six contact refusals have incidence within
  one lump at each named contact. The reductions assert those locations
  and typed reasons.
- *Settled in step 1.* `565`'s through-cut separates two open interior
  regions. Its two contact rulings have opposite pairs in each oracle
  shell. The checker-approved baseline Arris shell lacked the wall
  subdivisions.
- *Settled in step 5.* The frozen CadQuery deltas come from the default
  Open CASCADE 7.9.3 integration of the trimmed cylindrical faces.
  Adaptive integration on the same shape and independent boundary
  integration agree with the direct 8.0.1 fixture. The covered notch
  leaves the final material set invariant.
  [Evidence and replay](../../tests/fixtures/boolean/cad-recode-edge-vertex-contact/README.md#historical-final-union)
- *Settled in step 6.* `447` first refuses its subtractive triangle under
  ADR-0103, at the tool ruling `e44` in one lump. The separate rim-vertex
  reduction remains a same-lump refusal. The other three original prefixes
  still name their audited source vertices.
  [Replay](../../tests/fixtures/boolean/cad-recode-edge-vertex-contact/README.md#vertex-refusal-replays)
- *Settled in step 7.* Both edge refusals name the audited source edge.
  `918` has two radially paired sectors connected through the cap overlap.
  `987` has coincident cusp rays and both sectors connect around the ring.
  The reductions assert the common block and the imaged ruling, and the
  five building rows agree at both the prefix and the full program.
  [Replay](../../tests/fixtures/boolean/cad-recode-edge-vertex-contact/README.md#edge-refusal-replays)
