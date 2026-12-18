# Plan: cadrecode-prediction-score-tessellation

- Started: 2026-12-18
- Size: Large under ADR-0143. Shared edge sampling needs a termination
  bound and consistent results across face subsets.
- Milestone: [CAD-Recode prediction score tessellation](../ROADMAP.md#active-work)
- Idea: docs/ideas/cadrecode-prediction-score-tessellation.md (absorbed).
  [Original report and replay](../evidence/backlog/cadrecode-prediction-score-tessellation.md)

## Goal

Recover three Gym scores for CAD-Recode predictions 26, 297 and 954.
At `fe275067` all three original rows fail only at scoring with reward
−1. Their Full-clean reductions must each self-score at exact IoU and
reward 1. The original prediction and reference can differ. Keep their
measured scores. Count three recovered workflows once.

## Non-goals

No Gym changes, score-specific chord, new CAD-Recode builds, general
repair of invalid trims, global mesh densification or relaxation of
CDT constraints. Stem 394 is a related observation outside acceptance.
Leave the [conic hit](../BACKLOG.md#a-line-through-a-conics-point-misses-it)
independent.

## Design deltas

- Extend [Mesh guarantees and construction](../architecture/tessellation.md#mesh-guarantees-and-construction)
  inside `arris-mesh`. Keep `tessellate`, `tessellate_with`,
  `tessellate_faces`, `TriMesh::weld`, Python and crate boundaries unchanged.
  Preserve [E4, E7, L4 and L5](../DATA-MODEL.md#invariants) and ADR-0003.
- Before emitting positions, retain each relevant planar polygon segment's
  coedge and edge parameter interval. Use the same endpoint filtering,
  loop order and repeated vertex handling as `loop_ring`. Confirm actual
  constraint crossings with robust predicates. Limit candidate work with
  segment bounds. Keep the existing ADR-0096 tangent-circle pass.
- For demonstrated chord artifacts, subdivide the implicated curved
  intervals on their stored edge curves. Resolve requests in stable edge
  and parameter order. Share each parameter across incident faces, rerun
  affected contact dependencies and check newly affected rings. Preserve
  ADR-0077 endpoint balls. Never split a straight constraint to conceal
  a true crossing, snap a vertex or discard a hole.
- Define the dependency closure for subsets under ADR-0052 and ADR-0096.
  Require the whole body's samples on selected edges without forcing
  unrelated faces through CDT. Meter candidate search and propagation.
  Bound rounds, storage and per-edge samples by explicit limits justified
  in the ADR, respecting `MAX_SEGMENTS_PER_PIECE`. On no representable
  progress or exhausted refinement retain a typed failure naming the face
  and crossing. Propagate interruption immediately.

## Steps

Grades set delegated tiers. **[1]** routine, **[2]** careful geometric
work, **[3]** unproven algorithm or bound. Each step is one commit.

- [x] Step 1 **[2]** — Trace the first failing segments in the three
  reductions to their stored pcurves, ranges and shared edges. Compare
  the scoring, half and 0.05 chords from the replay table. Stop after
  these nine calls plus the original slice. If the true trims cross,
  the CDT reports a spurious crossing or an original requires another
  mechanism, record the witness and rescope before choosing a rule.
  Otherwise pin the two loop configurations and all distinct causes
  under `tests/fixtures/regression/` with ignored desired assertions.
  Use independent analytic constructions, generated Open CASCADE
  expectations and a mapping to the original crossing intervals.
  Confirm the desired assertions fail for the recorded reason.
- [x] Step 2 **[3]** — Record an ADR extending ADR-0052 and ADR-0096
  with the measured cases, work bound, subset dependencies and failure
  semantics. Implement bounded shared refinement in the sequential
  sampling pass. Exercise same-loop and outer/hole crossings through
  the public entry points, including cancellation and an exhausted
  bound. Promote the passing fixtures to their corpus areas with dumps.
  Run both Gym commands below, inspect all rows and add the Unreleased
  bullet in this commit. Stop on a remaining scoring failure and trace
  its stage before expanding scope.
- [x] Step 3 **[2]** — Test shared samples and welded partitions across
  neighboring faces, reversed uses, seam charts, unequal tolerances
  and a chain of refinements. Check deterministic serial and parallel
  results, exact budget and one step short. Keep the existing tangent
  circle, genuine crossing and unchanged sampling controls. Justify
  any changed metering records. Run the mesh tests in both modes.

## Acceptance

Use [Candidate replay](../evidence/backlog/cadrecode-prediction-score-tessellation.md#candidate-replay)
on a fresh candidate wheel at the final revision. Gym pin
`f59ba27b0aebad1b63e02b15705646c2261fa6b6` includes the attributed
CC-BY-NC-4.0 inputs at CAD-Recode `17d554bbc50a23de6cf6a742a3e0ed867f000153`.
Keep the source programs in Gym. Check the reduction archive in its
pinned checkout before running.

```sh
git archive --format=tar HEAD tests/fixtures/regression/cadrecode-prediction-score > reductions.tar
echo '87676594500b4e03abb0ae7c732bf34a0b374a5c8e3ee99c83cac94baea93f0d  reductions.tar' | sha256sum --check --strict
```

- Require four passing pytest cases with xfail disabled, including
  the unchanged self-score control. For each original row require
  execution, alignment and scoring success, finite IoU in [0,1] and
  finite reward. Record route, IoU, reward and candidate wheel SHA-256.
  A timeout or another refusal leaves acceptance open.
- Recheck all nine reduced meshes via native read-back. Require Full
  with zero unchecked rows, closed outward meshes and deterministic
  shared indices. Hold local corpus fixtures to their generated B-Rep
  volume, area, centroid, counts and probes, and closed positive mesh
  signed volume at the fixture chord within its recorded tolerance.
  Verify unchanged cases against their pre-change meshes.
- From the Arris root run the following and the promoted corpus tests
  named in step 1. Keep raw CDT crossing errors intact.

```sh
cargo nextest run --locked -p arris-mesh
cargo nextest run --locked -p arris-mesh --features parallel
```

## Docs to update on completion

Update the tessellation architecture page, sampling ADR references,
fixture evidence, replay record, backlog, roadmap and AGENTS.md current
state. Report recovered scores separately from construction continuity.

## Open questions

- Settled: the first refusals are proper crossings in the sampled rings.
  The bounded pcurves do not cross in the implicated intervals. Keep both
  same-loop and outer/hole refinement. Use the curved side of circle/line
  crossings and consider curved sides of circle/circle crossings. Carry
  the [interval witnesses and three corpus cases](../evidence/backlog/cadrecode-prediction-score-tessellation.md#first-crossing-witnesses)
  into step 2.
- Settled: [ADR-0151](../adr/0151-refine-crossing-planar-trim-chords-on-shared-edges.md)
  closes over circular planar rings and incident edges, with eight
  insertion rounds, the existing per-edge sample cap and metered
  candidate work. Subsets run CDT only on selected faces.
