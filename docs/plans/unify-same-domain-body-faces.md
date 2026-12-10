# Plan: unify-same-domain-body-faces

- Started: 2026-12-10
- Milestone: [Same-domain body unification](../ROADMAP.md#same-domain-body-unification), beside C16
- Idea: docs/ideas/unify-same-domain-body-faces.md (absorbed). Decision: explicit operation over the split-cylinder controls.

## Goal

An explicit operation turns Gym's five-face cut cylinder into one checked
solid with four faces, one edge per circular rim, preserved geometry and
provenance. Its positive-X rim takes the pinned chamfer. A second cut keeps
one cylindrical side and takes the parallel-edge chamfer without another cleanup.

## Non-goals

Implicit cleanup, general planar or spline unions, merging across shells,
full-period re-seaming, vertex welding, invalid-body repair and unfiltered blends.

## Design deltas

- Architecture §Operations gains `arris::ops::unify_same_domain(
  m: &mut Model, body: Body, control: &Control<'_>) -> Result<(Body, Provenance), OpError>`.
  The `arris-py` wrapper adds `Model.unify_same_domain(body: Body, *, cancel: Cancel | None = None,
  budget: int | None = None) -> tuple[Body, Provenance]`. Reuse existing error types and crate boundaries.
- Start at the shared interior edge of two single-loop circular cylinder
  trims in one shell with agreeing material sides. Prove common support
  to rounding and map the bounded pcurves to one deterministic chart,
  allowing angular offsets, period lifts and reversed axes. A tolerance
  overlap or tangent dihedral alone is insufficient. Remove opposing
  interior uses only when the union forms one simple, non-winding outer
  loop. Verify the remapped boundary. Preserve true seams and shell membership.
- After removing the divider, join rim fragments at degree-two junctions
  with matching circle supports, consecutive bounded intervals and the
  same two incident faces. Keep the external endpoints and opposed uses.
  Rebuild both pcurves and bound residuals over the interval. Apply Data
  Model §Seams and closed faces and §Tolerances, including source tolerance
  floors, incidence ordering and the model cap. Skip unproven candidates.
- Use the existing topology builder. Meter candidate traversal and trim
  work with `Control`. Check rewritten bodies at Full inside the
  transaction, including unchecked rows. A failed result or stop rolls
  back with a typed error and preserves the next ids. With no admitted
  merge, return the original body and empty provenance.
- Data Model §Provenance gains many-to-one `Modified` for both source
  faces and each pair of rim fragments, with `Deleted` only for entities
  with no image, including the interior divider and orphan junctions.
  Record changed caps and trace rebuilt entities to their origins.
  Order traversal and choose representatives by source id. Write an ADR
  for admission, checking and provenance.

## Steps

Grades set the tier (`.agents/tiers.md`). **[1]** routine and mechanical.
**[2]** careful geometry within the design. **[3]** unproven robustness or bounds.

- [x] Step 1 **[2]** — Pin the three Gym programs and the exact native
  cut/trim prefixes as oracle-backed regressions. Use `/inspect` to record
  supports, pcurve intervals, and the divider and rim uses in the reduction.
- [x] Step 2 **[3]** — Prove the face and rim merge together through the
  public Rust operation. Bless the four-face fixture and test the
  positive-X rim through `ops::chamfer` in the same step. Exercise
  recharting, near-but-distinct supports, provenance and interruption.
  Write the ADR, public Rust example and Unreleased changelog entry.
- [x] Step 3 **[2]** — Run the pinned second cut and parallel-edge chamfer
  on the cleaned body. Assert one cylindrical side immediately after the
  cut. If a divider returns, isolate it and fix the local assembly or
  apply the scope decision below.
- [x] Step 4 **[1]** — Add the Python binding, stub and example. Test
  provenance and cancellation with `tools/py-test.sh tests/test_operations.py`.
  Run the five-attempt Gym replay with the candidate wheel and isolated adapter.
- [x] Step 5 **[1]** — Run the pinned BenchCAD and CAD-Recode replays
  with the same wheel. Record digests and verdicts in the fixture README.

## Acceptance

- Run `ARRIS_ORACLE_CACHE=off cargo test -p arris --test same_domain`
  against the pinned fixture records. Cleanup yields one solid, one shell,
  genus zero, Euler residual zero, one cylindrical wall, three planar
  faces and one joined arc on each cap. Check public measures and point
  classification around the old divider and rim junctions. Assert source
  bytes and ids, deterministic output and provenance, idempotence, and
  poll and budget rollback including next ids. Check cleanup, cut and
  chamfers at Full live and after native read-back, with zero violations
  and zero unchecked rows.
- Test checker-valid posed and equivalent periodic charts, including
  opposite axis and curve directions. Include an ordinary periodic
  cylinder with its true seam, separate shells, a real crease and
  nearby distinct supports inside and outside the tolerance band with
  unequal entity tolerances. The latter controls keep their topology.
- Compare native queries with locked CadQuery 2.3.0 / OCP 7.9.3.0
  BRepGProp measures and BRepBndLib AddOptimal bounds without triangulation
  or shape tolerance. Use the pinned Gym threshold
  `abs(got - want) <= 1e-6 * max(1, abs(want))` per component. The three
  volumes are 117.34792265819115 (cleanup), 116.63380282604507 (rim) and
  87.82666238875672 (post-cut chamfer). Check each cleanup face's public
  tight bounds against the analytic segment and check the body union separately.
- Use Gym `2d225b163aad41004c370cfd7ce09e8a99a3344a` for the working
  standalone cleanup baseline and runner. The three fixture triples
  are byte-identical there and at `31d3eefd02a87e1dfeed4af522d5e6aacbc499ea`.
  In an isolated locked checkout, install the candidate wheel. Route only
  `Solid.clean()` through the new operation via `Solid.apply` and let
  ordinary selectors read the returned topology. Preserve bounds and seam
  metadata for surviving seams. Run all five attempts per pinned case.

  ```sh
  uv run --no-sync pytest --runxfail tests/test_regression.py \
    -k 'cq-solid-clean-split-topology or cq-solid-clean-joined-rim or cq-solid-clean-after-new-cut'
  ```
- Follow the [continuity recipes](../../tests/fixtures/blend/split-side-chamfer-full/README.md#consumer-replay).
  Match 42 BenchCAD native digests and Full read-back reports by stem
  and source hash, with 33 agreements and nine unclassified outcomes.
  Match 940 CAD-Recode builds (918 agreements and 22 unclassified),
  28 typed refusals and zero checker failures, internal errors or timeouts.
  Replay all 968 frozen oracle rows.
- Verify extracted bytes with `sha256sum --check --strict`. Gym's fixture
  directory names are prefixed `cq-solid-clean-` and the table prefixes
  identify the renamed triples. Extract the stage report at the runner
  pin, the slice from Arris `af8a24ec`, the BenchCAD archives from Gym
  `1d577e97620336a122099bce4d01f66d7b4abe82` and the CAD-Recode oracle
  from Gym `90051d8c7f3f08ebb36f6a6a1c92ac60a042d84e`.

  | Extracted input | SHA-256 |
  | --- | --- |
  | `after-new-cut-expected.json` | `9a0749cbbf111f99ea9c845e8c2a1775bc426d5a5c7190f2a1a687b2b86c5f48` |
  | `after-new-cut-oracle.json` | `5c99dc0e5b5749ea79cb89a1d4be3fc50f4e94543e41e08683da4aedc13d3c25` |
  | `after-new-cut-program.py` | `8c3cf3a2a62c454514640ff5e958bdbc326f73948108953f5eb58f890bf8f756` |
  | `benchcad-baseline-fidelity.json.gz` | `1ecd08b9e7134af41ee5ec0e62b4dbfa22c81867f494f372810de3ccdefc6620` |
  | `benchcad-oracle.jsonl.gz` | `dbe87e0dc897e0d2eaf505a34a26f5503a4f2b1c24a4d5abefff78fc58961a8d` |
  | `benchcad-slice.txt` | `05ef942843acdc1a147d6266d0ebaad05089fc4cd94f53da007268bed9745c5c` |
  | `cadrecode-oracle.jsonl.gz` | `023832778e951a7901c1ba1c75d6f11ad0bf83b94266156bec4cbca6b3989bd3` |
  | `joined-rim-expected.json` | `6eba9812cb7fd66810d06e02cdb6c5fc2466a24fdf91e66af5fa7ba913ba1663` |
  | `joined-rim-oracle.json` | `6cc42857caffd917ad0a7189db1e9bfb9a7fddfb2100f74c9cd71d495bb96ddb` |
  | `joined-rim-program.py` | `b1c1b291e1862dca8558c50634b6c7b18cbe88f7fc1b0138999ff6026e9faffb` |
  | `solid-cut-stages.jsonl` | `b3bde3106828cda8e8f027a41a2847ba9e8b51af9f9788fa446466c4431faaf6` |
  | `split-topology-expected.json` | `9186b16a9664e8e7102ab0bd7faba47d6344cba8b7338841c969625c768f1491` |
  | `split-topology-oracle.json` | `dd97755d35812104a947c33b803d41fdbb7183c1be9e10f3d04705e8e10ff549` |
  | `split-topology-program.py` | `7a57947c221b2f331a9532183d2599f1ce3bcb326e5d9541f56474a513fbd161` |

## Docs to update on completion

- Architecture §Operations, Data Model §Seams and closed faces and
  §Provenance, Glossary (same-domain faces), and the admission ADR.
- Roadmap and AGENTS.md with checked topology, downstream results and
  consumer replay. Record the new operation under Unreleased.

## Open questions

- Settled in Step 2. Gym's positive-X selector takes the joined arc and
  the chord. The square cap uses the existing cone–plane mutual trim at
  the two convex axial corners ([ADR-0141](../adr/0141-unify-same-domain-circular-cylinder-trims.md)).
- Settled in Step 3. The second cut keeps one cylindrical face with one
  arc on each cap. The two boundary rulings selected by `|X` take the
  existing chamfer operation. Both results match their pinned Gym
  measures and pass Full live and after native read-back.
- Settled in Step 4. The Python padded bounds certify the fitted cone
  trim of the joined-rim chamfer within the existing work limit. The
  pinned Gym replay meets its unchanged bounds limit in all five attempts.
