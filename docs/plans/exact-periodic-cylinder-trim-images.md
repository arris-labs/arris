# Plan: exact-periodic-cylinder-trim-images

- Started: 2026-12-21
- Size: Large under ADR-0143. New geometric proof and public contract.
- Milestone: [Side work after C16](../ROADMAP.md#active-work)
- Idea: docs/ideas/exact-periodic-cylinder-trim-images.md (cardinal frames absorbed)
- [Shared decision A](../ideas/exact-world-space-trim-evidence.md#decision), cylinder first at the maintainer's request.

## Goal

Give Gym authoritative oriented regions for every wall and cap of the
pinned vertical cylinders after native import. Preserve seams, angular
and axial subdivisions, frame changes and distinct binary64 dimensions.
See the [original reproductions](../evidence/backlog/cylinder-trim-images.md).
First establish whether the stored data uniquely supports this contract.
Only proceed to an on-demand query if that proof succeeds.

[Gym ADR-0062](../../../arris-gym/docs/adr/0062-defer-cylinder-grading-with-rounded-angular-trims.md)
records four undecided comparisons across two families and one syntax
failure. The gain is evidence usable by the comparison worker. No score
gain is assumed. The frozen grader still owns its admission decision.

## Non-goals

- Gym changes, shell tiling, shape equality, grading, publication or cycle opening.
- Inward walls, bores, general frames, arbitrary curved boundaries or new
  construction metadata. A wire change would need a separate decision.
- Changing raw radian evaluation, pcurves, Full, topology or tolerances.

## Design deltas

- Step 2 ADR under [Data model](../DATA-MODEL.md) Geometry, Topology and
  Invariants. E4/E7/L2/S2, ADR-0100 and ADR-0136 establish incidence
  within precision. They cannot certify exact equality. Define the authoritative
  region only for uniquely decodable analytic uses. Keep raw evaluation intact.
- Use exact dyadic values of finite spatial supports, signed zeros equal.
  Normalize signed cardinal frames to world axes. Check plane, circle,
  cylinder, generator, endpoint and height identities without rounded sums.
  Compare complete analytic coefficients and ranges against a specified
  forward encoding in every chart. Reject ambiguous encodings, unsupported
  arithmetic and unproved winding. Never infer a turn from π bits, close
  endpoints, provenance, sample agreement or shared edge IDs alone.
- [Architecture](../ARCHITECTURE.md) Operations and layer rule. Add
  `arris_ops::query::world_trim_images(&Model, Body, &Control<'_>) -> Result<TrimEvidence, OpError>`
  through the existing `arris::ops` export. No new dependency on IO.
  `TrimEvidence` is either complete ordered `TrimRegion` records
  or uncertified with an entity and typed `TrimReason`. Keep invalid handles
  and interruption as errors. No partial success or implicit validity claim.
- Regions identify shell and face occurrence, support, material side, disc or
  wall, exact world heights, ordered loops and roles. Each `TrimUse` identifies
  loop and coedge position, edge, effective direction, bounded world interval,
  start/end rays, signed sweep and turns where applicable, and opposite
  occurrence. Preserve both seam uses. Include every component. Recompute
  on demand. Callers independently require Full and check coverage.
- Coordinate with `exact-planar-bore-trim-images`. Define the shared record
  vocabulary here for bounded lines, circular arcs, planar regions with
  outer and inner loops, and inward or outward walls. Certify only the
  cylinder subset in this plan. Keep plate inputs uncertified until the
  plate extension lands. Preserve the replay instructions in docs/evidence.
- ADR-0034 thin binding `Model.world_trim_images(body, *, cancel=None, budget=None) -> TrimEvidence`
  with matching immutable records, model-bound handles, stubs and examples.
  Keep exact values lossless across the binding. No new serialized format.

## Steps

**[1]** routine, **[2]** careful within a given design, **[3]** unproven.
Grades set delegated tiers. Each step is one commit.

- [x] Step 1 **[3]** — Bound feasibility to the ten programs below and one
  each of complementary arc, perturbed seam, gap and overlap, plus the two
  adjacent bore centers from the [shared evidence](../ideas/exact-world-space-trim-evidence.md#evidence).
  The bore pair only tests distinct supports. Defer cap projection to the
  plate plan. Trace cylinder uses from fresh bytes. Enumerate decodings,
  prove uniqueness or exhibit a collision. Record the derivation, counterexamples
  and replay in docs/evidence. Stop before an ADR or API if any required use
  needs guessing, distinct regions collapse or a required control fails.
  Report the missing information and leave acceptance open.
- [x] Step 2 **[3]** — Record the ADR, eligibility proof, exact arithmetic
  limits and encoding table from step 1. Add oracle-backed cylinder fixtures
  under tests/fixtures/query and check their native occurrence tables live
  and on import. Verify the glossary definition in the same commit.
- [x] Step 3 **[3]** — Implement private exact support and directed interval
  decoding in ops. Test complementary semicircles, reversed axes, equivalent
  chart translates, one-step support changes and arithmetic limits against
  independent exact values. Reject altered ranges and false full turns.
- [ ] Step 4 **[3]** — Validate entire wall and cap loops and pair opposite
  uses. Test the primitive seam, both half walls, axial rim, cap arcs and
  multiple shells. Detect missing or repeated occurrences. Keep gaps and
  overlaps visible in distinct intervals or return uncertified.
- [ ] Step 5 **[2]** — Expose the metered Rust query with rustdoc, examples
  and Unreleased entry. Exercise the public fixture corpus, unsupported
  bodies, cancellation, budget and retry immediately. Check unchanged bytes.
- [ ] Step 6 **[2]** — Bind the query, document it and update Unreleased.
  Add the Python replay below and compare all ten programs on the candidate
  wheel. Check cross-model handles, cancellation and exact value round trips.

## Acceptance

Gym pin `2f0626a56a733decac4deaec9da37a16ab02f434`. With GYM pointing to
its checkout and a fresh temporary directory D, extract the pinned programs.

```sh
git -C "$GYM" archive 2f0626a56a733decac4deaec9da37a16ab02f434 -- \
  'tests/fixtures/reconstruction/cylinder*/program.py' \
  'tests/fixtures/regression/arris-cylinder-*/program.py' > "$D/cylinders.tar"
(cd "$D" && echo 'de417f25adb6f7a0b49c6d25aadc57ecdb85cad9db8d0ab2a5aaf9478f5a48a7  cylinders.tar' | sha256sum --check --strict)
tar -xf "$D/cylinders.tar" -C "$D"
cargo nextest run -p arris-ops --test cylinder_trim_images
GYM_FIXTURES="$D/tests/fixtures" python -m pytest -q crates/arris-py/tests/test_cylinder_trim_images.py
```

- Baseline on main `01621798` using the reviewed extension from the
  code-equivalent `89b84e1e`. Run each program with runpy, take result,
  write_body, read_body in a fresh Model, inspect write_body_json. All ten
  pass Full twice with zero unchecked rows within 30 s total. Two angular
  programs retain ±π charts. The axial split retains four faces. The next
  radius survives as 2.0000000000000004. No exact query exists.
- Require complete evidence on all ten live and imported bodies. Compare
  by world regions independent of IDs. Check radius 2, caps at 0 and 3,
  outward wall, volume 12π, area 20π and centroid (0,0,1.5) on equivalent
  builds. Use OCCT fixture measures at model precision and exact interval
  oracles for the proof. Require opposing rim and generator uses, one turn
  or two complementary halves, and [0,1] plus [1,3] at the shared axial rim.
- In a test-only consumer check, compare both orders against the primitive.
  Reversed axis, turned seam, both angular builds and axial split must tile
  identically. Expose shift (1,−2), height 2, next radius and the extra
  radius-1 component at x=8 distinctly. Never drop a shell.
- Seed properties over cardinal frame changes and chart shifts. Include
  Full-clean sub-tolerance discrepancies, loose unequal tolerances, a
  non-cylinder and the step 1 adversarial cases. No false certification.
  Repeat interrupted calls with unchanged inputs and deterministic results.
  Gym ADR-0061 cross-platform grade admission stays downstream.

## Docs to update on completion

- Architecture Operations, Data model Geometry, query docs, ADR index,
  GLOSSARY.md, ROADMAP active work and measured deferrals, AGENTS.md current
  state and shared trim idea. Record the remaining Gym admission work.

## Feasibility

**Settled in step 1.** The [cardinal enumeration](../evidence/backlog/cylinder-trim-images.md#cardinal-feasibility-on-01621798)
is unique on the pinned uses under a bounded analytic encoding. Step 2
must grant the decoded regions authority and bound any additional chart
translations. Raw evaluation and construction intent remain separate.
