# Plan: retainer-plate-arc-union

- Started: 2026-11-27
- Milestone: C13, [the harness's sketch contacts](../ROADMAP.md#c13--the-harnesss-sketch-contacts)
- Idea: `docs/ideas/retainer-plate-arc-union.md` (absorbed)
- Decision: [ADR-0004](../adr/0004-booleans-by-general-fuse-over-coedges.md) and [ADR-0022](../adr/0022-the-same-within-a-tolerance-is-an-equivalence.md)

## Goal

The reduced bearing retainer plate and its cylinder fuse into one
checker-clean solid, agree with Open CASCADE, and survive STEP read-back.
Arris reads Open CASCADE's STEP of the same construction with the same
verdict. The first union in all 24 affected BenchCAD programs passes
the same checks. A full-program replay measures how many now complete.

## Non-goals

- General STEP healing, same-domain face merging and new contact types.
- Fixes to downstream cuts or blends, unrelated L5 failures, and the
  coarser mesh and profile cusp cases in the backlog.
- The full BenchCAD and CAD-Recode runs.

## Design deltas

- Apply ARCHITECTURE §§Operations, The checker and Formats and tools,
  and DATA-MODEL §§Pcurves, Tolerances and Invariants (L2, L5, E4 and S2).
  The plate spans Z = -10.075 to -3.195 and the cylinder spans Z = -9.575
  to 9.575. The plate arc through `(0, 28.19)` has radius about 28.1934543.
  It is tangent to the cylinder's circle at that point and its endpoints
  are about 0.00024544 outside the circle. Preserve the distinct trims
  and their order at the touch. Preserve L5's ordinary vertex-ball
  check. For planar circular trims with a common vertex, allow the
  rounded contact only when it meets both the radial and normal-sagitta
  bounds in ADR-0096. Keep reporting candidates outside those bounds
  when they also fail the ordinary vertex-ball check.
- The current wheel reads the independent oracle STEP with healing off
  or on. A separate Full check reports L5 on f1 and f4 in both cases.
  Open CASCADE reads the same STEP as one 14-face shell with 35 edges,
  each used twice. Use the pcurve intervals and vertex tolerances to distinguish
  a crossing of the curves from a crossing of their sampled chords.
  Compare against the existing cylinder seam cusp reduction before
  changing shared face-domain logic. Fix the earliest stage whose
  output contradicts the measured geometry. A shared sampling change
  must also preserve classification of the neighboring material and void.
- Keep the Rust `fuse(&mut Model, Body, Body, &Control) -> Result<(Body,
  Provenance), OpError>` and `step::read(&mut Model, &str, &ReadOptions,
  &Control) -> Result<Read, ReadError>` contracts and the existing Python
  bindings. Changes stay within the existing crate dependencies. Use the
  entity tolerances and existing provenance and cancellation rules.
- The pinned reduction oracle (CadQuery 2.3.0 / Open CASCADE 7.9.3.0)
  records one solid, 14 faces, volume 59683.574124586376, area
  12099.627666532504, centroid (0, 0.006353925167984791,
  -1.3860704551598926) and bounds [(-49.933, -28.19, -10.075),
  (49.933, 28.19, 9.575)]. Pin the edge incidence and genus in step 1.
  Compare geometric measures at the corpus tolerances. Explain topology
  count differences with the explicit Arris and oracle incidence.

## Steps

Complexity grades are the tiers in `.agents/tiers.md`. **[1]** routine,
the design and checks are prescribed. **[2]** careful, a geometric or
numeric case within a given design. **[3]** unproven, an algorithm whose
robustness or bound needs to be established.

- [x] Step 1 **[3]** — Pin the exact Rust construction and a fresh oracle
  STEP as regressions, with the source program hash, oracle measures and
  incidence. Use the inspect skill to compare operands, the raw fused
  body, Arris STEP read-back and the oracle STEP with healing off and on.
  Trace each L5 candidate to its coedges, trim ranges, chart and vertex
  tolerances. Compare the exact arcs, sampled chords and the existing
  seam cusp case. Record the first divergent stage on each route.
- [x] Step 2 **[3]** — Fix the stage established by step 1. If the
  curves are sound and the chords cross, resolve the L5 candidate using
  the bounded trimmed curves or a subdivision that certifies their
  order. If the curves cross, correct their construction or
  reconstruction. Promote each now-passing fixture. Require Full, the
  oracle measures, provenance on fuse and rollback on a caller stop.
  Keep the corpus mesh closed at its fixture chord. Record any new
  geometric rule and its stopping bound in an ADR.
- [x] Step 3 **[2]** — Exercise both public routes. Fix a separate STEP
  reconstruction fault if step 1 isolates one in this geometry. Add
  oracle-backed controls for the touch and small offsets on either side
  that resolve within and beyond the relevant tolerance bands, plus a
  rigid pose and an equivalent cylinder chart with the seam moved past
  the touch. Keep the genuine crossing and permitted vertex contact
  verdicts in the focused checker run.
- [x] Step 4 **[2]** — Replay the 24 original first-union prefixes against
  fresh oracle prefixes, including the seven with four reported loops.
  Use the candidate wheel on the reduction and the 24 full programs.
  Record statuses and digests in C13 and file any downstream first
  failure with its prefix, program hash and oracle evidence.

## Acceptance

```sh
cargo nextest run -p arris --test corpus \
  -E 'test(/(retainer_plate_arc_union|boolean_fuse_arc_plate_tangent_inside_cylinder|boolean_fuse_cylinder_tangent_inside|real_loop_crossing_inside_a_vertex)/)'
cargo nextest run -p arris-check --test full \
  -E 'test(l5_a_loop_that_crosses_itself)'
cargo nextest run -p arris-io --test step_read \
  -E 'test(/(retainer_plate_arc_union|boolean_fixtures_read_back)/)'
cargo nextest run -p arris-ops --test cancel \
  -E 'test(a_budget_stops_every_operation)'
```

Both public routes yield one manifold solid, pass Full, and agree in
volume, area, centroid, bounds and inside/outside probes on either side
of the nearby trims. Use the corpus dump, oracle and provenance checks
and bless the fuse cancellation count. For shared loop handling run
`cargo nextest run -p arris-ops --test tangency_prop -E 'test(a_cylinder_tangent_inside_another_matches_its_closed_forms)'`.
Recheck the seam cusp fixture in step 1 and promote it if the same
repair covers it.

Use the [candidate-wheel setup](../../.agents/skills/close-cycle/SKILL.md#cad-recode-on-the-c13-candidate)
with arris-gym `096137d7005cbac41528f38c62efcf36a0dcc3e7`. Run its helper
on `tests/fixtures/regression/cq-retainer-plate-arc-loop-intersection` for
five fresh successes. In that checkout select the 24 stems and replay.

```sh
root=tests/fixtures/c2/benchcad
gzip -dc "$root/fidelity.json.gz" | jq -r '.entries[] |
  select((.name | startswith("bearing_retainer_cap_")) and
    .row.status == "checker_fail" and .row.oracle_status == "ok") |
  .name' > "$checkpoint_dir/stems.txt"
test "$(wc -l < "$checkpoint_dir/stems.txt")" -eq 24
.venv/bin/python -E -s tools/cq_corpus.py --corpus benchcad \
  --slice "$checkpoint_dir/stems.txt" --oracle-rows "$root/oracle.jsonl.gz" \
  --out-dir "$checkpoint_dir/out-retainer"
```

Replay the prefixes by returning the first `union` call in each original
program as `result`, with its original operands and preceding statements.
Compare those 24 prefixes in `Sandbox.run` and `oracle_run.run_many`.
Require 24 checker-clean, oracle-agreeing first unions and no recurrence
of their loop fault in the full rows. Record every full-program outcome.

**Retirement review:** Verify a circular cusp whose exact root lies
outside its vertex ball but inside the rounded contact cap. Verify that
the nearly concentric circular loops with a root outside that cap still
report L5. Step 4 used the wheel built before the retirement review.
Repeat the candidate-wheel replay on the reviewed runtime.

```sh
cargo nextest run -p arris-check --test full \
  -E 'test(l5_accepts_a_circular_cusp_inside_the_rounding_cap) | test(l5_nearly_concentric_circular_loops_cross_away_from_their_vertex)'
```

## Docs to update on completion

- ARCHITECTURE and DATA-MODEL sections above, where behavior changes.
- CHANGELOG Unreleased in the fixing commit, and ROADMAP §C13,
  BACKLOG §Findings and AGENTS.md current state at retirement.

## Open questions

- **Settled (step 1):** L5 first diverges on the sampled chords in all
  three routes, as in the seam cusp. The exported circles also carry a
  `2.13e-13` rounding overlap at the tangent. Account for it when
  resolving candidates. The corpus mesh hits the chord crossing too.
  [Trim, chord and incidence evidence](../../tests/fixtures/boolean/retainer-plate-arc-union/README.md).
- **Settled (step 2):** [ADR-0096](../adr/0096-tangent-circular-trims-keep-their-order.md)
  bounds the radial ambiguity at an internal circular contact and adds
  shared samples on the outer mesh edge. The fuse, both analytic exports
  and the Arris STEP read-back pass. The two retainer corpus routes mesh
  closed at `0.001`. The seam cusp passes Full, mesh and oracle geometry
  checks in Rust. Its Open CASCADE read-back volume is `7.634061487980539`
  versus `7.634070148223195` for the closed form, so the full seam fixture
  stays in `regression/`. The all-NURBS STEP conversion of the retainer
  still reports L5 and has its own regression. The fresh analytic export
  is checked explicitly beside the pinned STEP and Arris read-back.
- **Settled (step 3):** Both analytic STEP routes agree with the oracle
  on the tangent and on either side at `±1e-12`. At `±1e-5`, outside
  the vertex band, Full distinguishes separated trims from a split at
  two crossings, with closed meshes at that offset's scale. The tilted
  pose and the 115° seam pass at the original chord. The focused L5 test
  keeps a true crossing outside the vertex ball and permits it inside.
  The intermediate offsets at `±5e-8`, the split at `+1e-7`, and the
  coarser chord crossings are pinned in separate ignored cases for
  [follow-up](../../tests/fixtures/boolean/retainer-plate-arc-union/README.md#remaining-near-contact-cases).
- **Settled (retirement review):** A planar sheet has one loop of two
  quarter-circle trims meeting at `(32, 0)` and joined by a line at
  their far ends. The outer radius is `32`, the inner radius is
  `32 − 2⁻¹¹`, and the centres are `2⁻¹¹ + 2⁻⁴⁰` apart. The
  positive root of the two circle equations is inside both trims
  about `0.00195311` from the shared vertex. Its sagitta is about
  `5.96e-8`, inside that vertex's `1e-7` tolerance. Full accepts the
  loop. The sweep compares the first chord of one trim with the
  second of the other. The first chords bracket the root and are
  consecutive at the shared vertex. The retainer's positive
  `1e-12` Arris STEP control likewise has a root inside both trims
  on each cap, about `0.00067835` from the shared vertex and outside
  the sweep's candidate intervals. The stored circles and loop order
  alone give no evidence that a root is due to rounding or an
  intentional overlap. Splitting the retainer trims at the exact roots
  changes the incidence pinned by the oracle. Translating a shared
  analytic support on STEP import would be geometry healing beyond
  pcurve reconstruction. ADR-0096 treats these shared-vertex
  intersections as rounded contact within both bounds. This preserves
  the stored STEP supports and the pinned incidence. A second dyadic
  control with gap `2⁻¹⁷` and the same overlap puts the roots about
  `0.015625` from the vertex with a sagitta of `3.81e-6`. Full reports L5.
