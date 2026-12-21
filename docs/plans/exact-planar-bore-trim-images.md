# Plan: exact-planar-bore-trim-images

- Started: 2026-12-21
- Size: Large under ADR-0143. New exact proof for projected holes and inward walls.
- Milestone: [Side work after C16](../ROADMAP.md#active-work)
- Idea: docs/ideas/exact-planar-bore-trim-images.md (cardinal plates absorbed)
- [Shared decision A](../ideas/exact-world-space-trim-evidence.md#decision).
  Step 1 can run independently. Steps 2–5 require the retired
  [cylinder query](../architecture/queries.md#exact-world-space-trim-images), ADR and replay corpus.

## Goal

Let Gym recover authoritative oriented regions for every face of the
pinned one- and two-bore plates through the same query as cylinders.
Prove that a planar hole and its inward wall use the same world rim in
opposite directions after native read-back. Preserve complementary arcs
and adjacent world centers even when the local charts coincide.
[Gym ADR-0061](../../../arris-gym/docs/adr/0061-grade-proven-reconstruction-boundary-agreement.md#plate-proof-deferred)
leaves plate comparisons undecided. Gym retains whole-shell coverage and grading.

## Baseline and first check

At Arris `01621798` with the reviewed release-mode extension from
code-equivalent `89b84e1e`, all four programs below and the adjacent
single bore passed Full live and after fresh import with no unchecked
rows within 30 s total. Run each program via Python runpy, take result,
write_body, read_body in a new Model, then inspect write_body_json.
Repeat the single cut with x = nextafter(4.001, +∞). For each cap
coedge follow its pcurve and 3D edge. Subtract the spatial circle x
from the exact rational sum of plane origin x and local circle x.

| Input | Faces | Right cap error on both caps (mm) |
| --- | ---: | ---: |
| Single bore | 7 | +2⁻⁵⁰ |
| Adjacent single bore | 7 | 0 |
| plate-4001 | 8 | +2⁻⁵⁰ |
| plate-4002 | 8 | −2⁻⁵⁰ |
| plate-split-bore | 9 | +2⁻⁵⁰ |

The left cap errors are zero. Both single cuts store local x
`0x1.c0083126e978ep+3`. Their 3D rims and axes retain distinct x values
`0x1.0010624dd2f1bp+2` and `0x1.0010624dd2f1cp+2`.
[Original reproducer](../evidence/backlog/planar-bore-trim-images.md)

## Non-goals

No second query, wire changes, snapping, changes to Full, grading or
Gym edits. General frames, arbitrary profiles, blind holes and cavities
are outside positive coverage. Never silently omit unsupported material.

## Design deltas

- Extend the cylinder ADR with a plate ADR. Under [Data model](../DATA-MODEL.md)
  Geometry, Topology and Invariants, preserve E4/E7/L2/S2. Exact spatial
  circle and cylinder supports must agree and lie at the cap intersection.
  The stored pcurve must match a documented forward projection of that
  specific rim, including basis, radius, parameter range and winding.
  Prove the rounding rule from the producer and validate it on import.
  Never invert a rounded cap center or grant one step of slack.
- Reuse the cylinder plan's exact arithmetic, directed intervals, occurrence
  pairing and refusal reasons. Check exterior rectangular planes and bounded
  line segments, outer loops, circular holes, opposite cap normals, inward
  walls and seam multiplicity. Distinguish effective orientation from chart
  winding. Check strict interior and disjointness of holes per cap exactly.
- [Architecture](../ARCHITECTURE.md) Operations and layer rule. Extend
  `arris_ops::query::world_trim_images(&Model, Body, &Control<'_>) -> Result<TrimEvidence, OpError>`
  via `arris::ops` and ADR-0034
  `Model.world_trim_images(body, *, cancel=None, budget=None) -> TrimEvidence`.
  Use existing `TrimRegion`, `TrimUse` and `TrimReason` records. Add
  `TrimRegionKind::VerticalPlanar` and Python `TrimVerticalPlanar` for
  a support origin and signed cardinal horizontal normal. The existing
  horizontal `Planar` and `TrimPlanar` encodings and query signatures stay
  the same. Return complete evidence for every use or
  an entity-specific uncertified result. Preserve errors and interruption.

## Steps

**[1]** routine, **[2]** careful within a given design, **[3]** unproven.
Grades set delegated tiers. Each step is one commit.

- [x] Step 1 **[3]** — In scratch trace the five baseline bodies, a reversed
  cut order and one deliberately altered cap pcurve. Reuse the cylinder
  collision control if available. Derive forward encoding for both cap
  orientations, all rim arcs, generators and exterior lines. Record the
  proof and [replay](../evidence/backlog/planar-bore-trim-images.md#pinned-plan-entry-replay) in docs/evidence. Stop before implementation if a
  required use is ambiguous, needs tolerance or defeats the shared contract.
- [x] Step 2 **[3]** — Write the plate ADR and freeze oracle fixtures under
  tests/fixtures/query. Check stored supports, local projections, loop roles
  and arc ranges against independent exact occurrence tables live and after
  import. Reuse the cylinder fixture harness and its native read-back checks.
- [x] Step 3 **[3]** — Implement private planar validation and inward wall
  matching. Test the five fixtures, complementary arcs, altered center and
  basis, mismatched spatial supports and duplicate, missing or inverted uses.
  Reject inconsistent encodings even when Full accepts them.
- [x] Step 4 **[2]** — Enable plate evidence through the shared Rust query.
  Expose the vertical record in the existing Python query for the wheel replay.
  Update rustdoc and Unreleased, including Breaking for exhaustive Rust matches.
  Run the public corpus, cylinder controls,
  budget, cancellation and retry tests. Replay all four Gym programs on
  the candidate wheel now because the existing binding forwards the query.
- [x] Step 5 **[2]** — Add Python consumer assertions and examples. Check
  lossless records, both comparison orders, fresh handles, interrupted
  calls and exact center preservation. Run both families together.

## Acceptance

With GYM the Gym checkout, D a fresh temporary directory and the candidate
wheel installed, use the same revision as the cylinder plan. Extract both archives into D.

```sh
git -C "$GYM" archive 2f0626a56a733decac4deaec9da37a16ab02f434 -- \
  'tests/fixtures/reconstruction/cylinder*/program.py' \
  'tests/fixtures/regression/arris-cylinder-*/program.py' > "$D/cylinders.tar"
(cd "$D" && echo 'de417f25adb6f7a0b49c6d25aadc57ecdb85cad9db8d0ab2a5aaf9478f5a48a7  cylinders.tar' | sha256sum --check --strict)
tar -xf "$D/cylinders.tar" -C "$D"
git -C "$GYM" archive 2f0626a56a733decac4deaec9da37a16ab02f434 -- \
  'tests/fixtures/reconstruction/plate-*/program.py' \
  'tests/fixtures/regression/arris-bore-cap-trim-center/program.py' > "$D/plates.tar"
(cd "$D" && echo 'b9dc5b53616288d2ae827c97958ad5fe1219431f129dcb5a8ce798535a1900f0  plates.tar' | sha256sum --check --strict)
tar -xf "$D/plates.tar" -C "$D"
cargo nextest run -p arris-ops --test planar_bore_trim_images --test cylinder_trim_images
GYM_FIXTURES="$D/tests/fixtures" python -m pytest -q crates/arris-py/tests/test_{planar_bore,cylinder}_trim_images.py
```

- Require complete evidence on the five baseline bodies and reordered cuts
  live and imported. Assert each exterior side at x or y = ±10, caps z = ±1,
  radius 1, exact input centers, material sides and opposing uses. Verify
  each split half separately and their full turn together over z ∈ [−1,1].
  Compare OCCT volume, area, centroid, counts and point classifications at
  fixture precision. Check volume 800 − 2πn and area 960 + 2πn for n holes.
- Independently reconstruct coverage in tests. Require identical regions
  for 4001, reordered and split builds, distinct regions for 4002 and
  distinct single cuts. Blind and hidden-cavity controls must retain their
  differences or be uncertified. Never treat refusal as proof of difference.
- Seed properties varying exact centers, cardinal frames and chart shifts.
  Exercise loose unequal tolerances, Full-clean projection mismatches,
  arithmetic limits and deterministic retry with unchanged bytes. Preserve
  all ten cylinder verdicts. No score or cross-platform admission claim.

## Docs to update on completion

Architecture Operations, Data model Geometry, query docs, ADR index,
ROADMAP, AGENTS.md current state and shared idea. Record Gym work separately.

## Open questions

*Settled in step 1.* Forward projection from each spatial rim reproduces
both cap chart encodings without slack. Decode the split wall charts using
ADR-0152 and retain each rim's directed spatial range. The existing
horizontal plane record cannot describe the four exterior planes, whose
normals lie on ±X and ±Y. The maintainer approved a distinct vertical
region kind and Python record with the existing query and cylinder
behavior preserved. The public route admits plate evidence for single-shell
solids. The blind hole and the hidden cavity controls both refuse.

Step 4 wheel replay: from the Arris checkout with the candidate wheel
installed, run
`python docs/evidence/planar-bore-trim-images/replay.py "$D/tests/fixtures" --candidate`.
The four pinned programs and both derived controls certify live and after
native read-back. The altered cap passes Full and returns a chart refusal.
