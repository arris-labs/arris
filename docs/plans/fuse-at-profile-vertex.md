# Plan: fuse-at-profile-vertex

- Started: 2026-11-26
- Milestone: C13, the harness's sketch contacts ([roadmap](../ROADMAP.md#c13--the-harnesss-sketch-contacts))
- Idea: [CAD-Recode sketch prism contacts](../ideas/cad-recode-sketch-prism-contacts.md#decision)
  (prism join absorbed, option A). Selection follows ADR-0020 and ADR-0094.

## Goal

The slanted prism fuses with the taller box through the existing Rust and
Python operations. The reduction and CAD-Recode stem `236` build solids
that pass the full checker and match Open CASCADE's geometry. Establish
which other dangling-section reports share the same defect and verify
the fix on those cases.

## Non-goals

Other sketch reductions, BenchCAD retainer caps, and Nightly arrangement
failures with independent causes. Same-domain face merging and new
contact policies. The 968-program rerun belongs to the C13 checkpoint.

## Design deltas

- `ARCHITECTURE.md` §Operations, General Fuse decomposition (ADR-0004).
  Establish the first incorrect incidence in `crates/arris-ops/src/boolean/`.
  Inspect the edge–face hits, section vertices, paves and common blocks
  in `pave/{hits,coincident,sections}.rs`, then the endpoint's (u, v)
  node and incident half-edges in `pieces.rs`. Distinguish a missing
  boundary pave or inconsistent vertex identity from an extra section
  block along a boundary. Correct the producer identified by the trace.
  The arrangement still checks for dangling half-edges.
- Use the existing `boolean::interferences`, `fuse`, `fuse_many` and
  Python `Model.fuse` entry points. Keep the fix within the boolean
  implementation in `arris-ops`. Apply the tolerance rules in
  `DATA-MODEL.md` §Tolerances and the ownership and origin rules in
  §Provenance. ADR-0016 governs resolution through section curves.
  ADR-0088 to ADR-0090 govern actual shell contacts. A correction to
  an existing rule needs a code and fixture change. A new incidence
  rule gets an ADR in the fixing commit.
- The pinned arris-gym reduction at `90051d8c7f3f08ebb36f6a6a1c92ac60a042d84e`
  uses a prism with XY vertices `(-4,4)`, `(-2,0)`, `(0,1)`, `(-2,5)`
  and height 3. The box spans `(-12,-1,0)` to `(0,3,19)`. The profile
  vertex lies on the box's outer wall while the solids overlap. The
  stored oracle reports one solid, 10 faces, volume 923.25, area
  720.7705098312484, centroid `(-5.9573517465, 1.0338478202, 9.4025182778)`
  and bounds from `(-12,-1,0)` to `(0,5,19)`. Capture the full kernel
  oracle record with `tools/oracle/expected.py` and add inside and outside
  probes on both sides of the joint. Use the consumer's scaled `1e-6`
  comparison for its replay and the fixture's calibrated tolerances in Rust.

## Steps

**[1]** routine, the design and checks are mechanical. **[2]** careful,
a geometric or numeric case within an established design. **[3]**
unproven, an algorithm or bound to establish here.

- [x] Step 1 **[3]** — Pin the prism as `regression/fuse-at-profile-vertex`
  with the oracle and an ignored desired-result test in
  `crates/arris/tests/corpus.rs`. Run it explicitly to reproduce the
  refusal. Use `/inspect` to trace the first incorrect incidence. Record
  which incident faces and edges should meet there and where that
  expectation first fails. Compare with the failing union in stem `236`.
- [x] Step 2 **[3]** — Fix the confirmed incidence defect and document
  the rule in the fixing commit. Move the fixture to `boolean/`, enable
  the test and bless the dump and cancellation count. Through `fuse`,
  verify full checking, provenance and deterministic rollback at an
  interruption. Add the consumer-visible `Unreleased` entry.
- [x] Step 3 **[2]** — Add oracle-backed variants for an exact vertex
  under a rigid pose, the wall displaced either side of the vertex at
  resolvable distances near the tolerance band, and reversed operands.
  Check attachment of genuine cuts and agreement with the oracle. Run
  the existing covered-join and touching-lump controls.
- [x] Step 4 **[2]** — Replay the three pinned tangent-boss draws below
  against baseline and fix. For the same incidence defect, shrink a
  failing draw to a fixture with an oracle and verify its success.
  If the repair reaches periodic faces, exercise equivalent cylinder
  charts. Record independent causes and replay evidence in §Findings.
- [x] Step 5 **[1]** — Build a candidate wheel and replay the reduction
  and the six pinned CAD-Recode stems. Record their statuses and oracle
  comparisons in the roadmap, including which additional stems reach
  the repaired incidence and which need further investigation.

## Acceptance

- Run `ARRIS_ORACLE_CACHE=off cargo test -p arris --test corpus boolean_`
  with the oracle environment ready. Require full checking, the fixture
  measures, counts and probes, provenance audit and stable dumps. The
  existing corpus includes `edge-touching-fuse`,
  `edge-touching-covered-join`, `fuse-end-disc-tangent-to-wall` and
  `fuse-bar-end-bosses-tangent`.
- Run `cargo nextest run -p arris-ops --test cancel`, then repeat with
  `--features parallel`. The new fuse stops with `Interrupted` at the
  tested budgets, preserves the model's native bytes, and completes at
  the recorded budget with the same result.
- For each row below, run `cargo nextest run -p arris-ops --test tangency_prop
  -E 'test(a_bar_with_bosses_tangent_to_its_ends_matches_its_closed_forms)'`
  with `ARRIS_PROPTEST_CASES=5000`, `ARRIS_PROPTEST_SEED` and
  `ARRIS_PROPTEST_CHUNK`. Matched defects pass the closed forms and full
  checker. Keep replay evidence for independent failures.

  | Nightly | Seed | Chunk |
  |---|---|---:|
  | `45009073945` | `df8e31284b7270530f6b0c4ef892509a2228c765cf5c609e4198670a7ed787e0` | 123 |
  | `45158930788` | `f09b63beda3ca17a3ef6df924d251ace32f79abab7bc9f5a4cad14ffc75a1d0f` | 223 |
  | `45393678202` | `a433c8ba83101c75c5b5b9199a033e85a6b3d665ef460418c99e77abffb6fded` | 107 |

- Use the [C13 candidate-wheel recipe](../../.agents/skills/close-cycle/SKILL.md#cad-recode-on-the-c13-candidate).
  In that pinned checkout run `.venv/bin/python -m pytest --runxfail
  tests/test_regression.py -k cq-sketch-fuse-at-profile-vertex`.
  Compare the same sandbox result's shared measures with the reduction's
  `oracle.json` at the consumer tolerance above.
  In the `cq_corpus.py` invocation add `--slice "$checkpoint_dir/stems"`
  with `236`, `287`, `370`, `453`, `476`, `614` on separate lines.
  Stem `236` and cases traced to the repaired incidence must be `ok` and
  agree with the pinned oracle. All six must avoid checker failures and
  crashes. Record both the Arris commit and wheel SHA-256.

## Docs to update on completion

- `ARCHITECTURE.md` §Operations and `DATA-MODEL.md` §§Tolerances and
  Provenance for the confirmed behavior. Update the glossary if the
  rule sharpens a term and add an ADR if it adds a rule.
- C13 in `ROADMAP.md`, §Findings in `BACKLOG.md`, and `AGENTS.md` current
  state. Replace the idea's active-plan link with the outcome at retirement.
- `CHANGELOG.md` under `Unreleased` in the fixing commit.

## Open questions

- **Settled in step 1.** Both fail when the pass over coincident edge–face
  pairs in `pave/coincident.rs` places the ruling as a two-sided image.
  In the reduction, prism walls `f3` and `f4` own `e10` and their trims
  both recede into `x < 0` from the box wall `f9`. Their supporting
  planes cross `f9` along `e10`, so the surface-only `touches_along`
  check admits the image. The section pass recognizes both curves as
  operand-edge blocks and the hits share the ruling's operand vertices.
  The lower end `(0,1,0)` paves box rim `e13` at wall coordinates
  `(2,0)` for the coincident caps. The upper end `(0,1,3)` lies at
  `(2,3)` inside the wall. Only the image's twin leaves that node in
  `pieces.rs`, so its walk reports `SplitFault::Dangling`. The ruling
  belongs to the prism's wall loops. The true section edges are on the
  box's `y = 3` wall.
- The pinned stem `236` on Arris 0.11.1 reports the same fault on `f12`.
  Reimporting its final union operands as native bodies for the Rust trace
  renumbers the wall to `f10`. There the ruling runs from
  `(16,-9,-4)` on rim `e16` to `(16,-6,-4)` at interior wall
  coordinates `(9,3)`, and both prism trims recede into `z < -4`.
  The operand hits, wall rim pave, and lone `e10` image follow the same
  sequence. A diagnostic run omitting the image passes the full checker
  and matches oracle volume, area, centroid and bounds for both unions.
  The reduction passes the corpus checks with 13 raw Open CASCADE faces.
  The stem builds three shells with 20 faces. CadQuery's clean yields
  10 faces for the reduction and 17 for stem `236`.
- **Settled in step 2.** [ADR-0095](../adr/0095-planar-edge-images-read-the-two-trims.md)
  uses the signed directions into the two planar trims to decide whether
  a coincident straight edge splits the other plane. Both directions are
  constant along the edge. The repaired reduction has three section edges
  on the crossed wall, no image of the ruling on the outer wall, and a
  70-step fuse budget with or without `parallel`.
- **Settled in step 3.** Open CASCADE resolves both wall offsets at
  `±2e-6` (20 times the default linear tolerance), using the corpus
  defaults. The inward wall meets the two prism trims at
  `y = 0.999999` and `y = 1.000004`, with both vertical cuts attached
  to the wall. The outward wall clears the ruling. Both offsets, the
  60-degree diagonal rotation with translation, and the reversed fuse
  retain the three attached cuts on the crossed wall.
- **Settled in step 4.** Each pinned tangent draw reports the same
  dangling-edge refusal on the baseline and candidate. Chunks 123 and 223 place
  curved rim images on the bar end. Chunk 107 drops a short circular
  section at the bar cap. [Findings](../BACKLOG.md#face-arrangement-is-not-a-subdivision-in-split-and-multi-tool-properties)
  holds the two reductions and replay evidence. The planar repair stays
  confined to straight edges between planes.
- **Settled in step 5.** Stem `370` also builds and agrees with the
  pinned oracle after ADR-0095. It had the same dangling-section refusal
  as stem `236` on the pre-rule wheel. The four other refusals retain
  their original faces and need their own incidence traces. The raw
  reduction pytest hits an incomplete pinned fixture expectation after
  a successful build. Supplying the pinned oracle measures to the
  existing comparison checks the same five sandbox results.
  [Roadmap](../ROADMAP.md#c13--the-harnesss-sketch-contacts) records the
  wheel and slice evidence.
