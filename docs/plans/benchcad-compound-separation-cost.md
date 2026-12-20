# Plan: benchcad-compound-separation-cost

- Started: 2026-12-20
- Size: Medium (ADR-0143). Two steps, private reuse of existing data in
  one query, in-session implementation and independent review.
- Milestone: [Beside the cycles](../ROADMAP.md#active-work), after C16
- Idea: [benchcad-compound-separation-cost](../ideas/benchcad-compound-separation-cost.md)
  (impeller and spur gear pair query absorbed)

## Goal

Reduce the cost of proving two STEP solids apart by building each visited
face's trim domain once during distance candidate evaluation. Preserve the
complete answer and refusal behavior. Measure the effect on Gym admission
under its default shared five-second deadline.

### Selection evidence
[Complete uncached results](../evidence/benchcad-compound-separation-cost/README.md).

Arris `3fd09c8768d24c4586915e8c3ac16faa1490c28b`, release, Gym
`2f0626a56a733decac4deaec9da37a16ab02f434`. File order, one process
per STEP, 30 s and 512 MiB per run. Baseline times exclude STEP read.
In a separate timed build, count first and subsequent `FaceDomain::of`
calls by FaceId in the four candidate evaluation sites. Repeat time
occupied 89.6–92.7% of the instrumented pair call. Full printed results
matched baseline. Times are single observations.

| STEP | Baseline s | First / repeat builds | Repeat s / timed pair s | Distance steps |
| --- | ---: | ---: | ---: | ---: |
| Impeller 002257 | 2.152 | 47 / 3097 | 1.972 / 2.175 | 32028 |
| Impeller 007795 | 4.251 | 56 / 4392 | 3.710 / 4.003 | 42240 |
| Spur gear 000005 | 3.276 | 122 / 9783 | 2.948 / 3.289 | 111427 |
| Spur gear 000825 | 4.733 | 14 / 6512 | 4.347 / 4.757 | 96596 |
| Gridfinity 003403 | 0.00252 | 13 / 819 | 0.00057 / 0.00332 | 6688 |

All five were apart. Both hinge fixtures gave curve contact in both orders.
[Gym's 33 x86-64 deadline losses](../../../arris-gym/docs/reports/benchcad-compound-step-targets.md#full-replay-comparison)
are historical exposure. The calibrated replay already admits these five.

## Non-goals

No new separation predicate, pruning, changes to Gym limits, spring mass
properties, global cache, wire change or claim of 33 new admissions.

## Design deltas

[Distance and interference](../architecture/queries.md#distance), ADR-0054,
ADR-0055 and ADR-0030 retain their contracts. In `arris-ops/src/query/distance.rs`
give a single immutable model and its parametric tolerance a lazy table
keyed by generational FaceId. Share successful domains between
`face_candidates`, `edge_face` and both sides of `face_face`. Borrow both
domains after insertion or use shared handles. Avoid polygon copies.
Discard the table on every exit. Leave `parts_of`, FaceTree, classification
and the checker alone. Preserve first-use errors, orientations, entity
tolerances, held refusals, traversal, candidate ties and meter ticks.
No public signatures, crate edges or new geometric decisions change.

## Steps

Grades **[1]** routine, **[2]** careful, **[3]** unproven.

- [x] Step 1 **[2]** — Pin the uncached comparison in distance tests.
  Use existing query fixtures and analytic solids with known gaps and
  contacts. Capture candidate-domain builds and distance steps in tests,
  plus the full public results on the frozen inputs below. Run the focused
  tests. Stop if current answers differ from the expected verdicts or
  repeated construction no longer dominates either family.
- [x] Step 2 **[2]** — Implement lazy reuse with an uncached test mode.
  Assert one successful construction per visited face, separate lifetimes
  across calls and unchanged results and steps. Run all acceptance below,
  record before/after time and peak memory, and add the Unreleased bullet.

## Acceptance

- Compare cached and uncached paths on both orders of point, edge, face
  and body examples, including loose unequal entity tolerances, overlapping
  boxes with a gap, tied feet, containment, point/curve/face contact,
  overlap and a held unsupported pair. Compare every foot, parameter,
  flag, contact witness, volume and typed error with entities as applicable.
  Check interruption at step 1 and a later tick through public distance
  and interference, unchanged native model bytes and successful retries.
- Run the new unit tests and the existing suites from Arris.

```sh
export ARRIS_PROPTEST_CASES=16
cargo nextest run -p arris-ops --lib --test distance --test distance_prop \
  --test interference --test interference_prop --test cancel
cargo nextest run -p arris --test corpus -E 'test(step_hinge_tangency) | test(query_interference_)'
```

- In a scratch Gym checkout at the pin above, use the [release wheel
  procedure](../../tests/fixtures/regression/step-hinge-tangency/README.md#final-acceptance)
  for baseline and candidate separately. Use the same host, one worker
  and the locked interpreter. Verify decompressed STEP SHA-256 against
  each manifest `export.file_sha256`. Compare the five frozen rows at 30 s
  and record default 5 s outcomes separately. Use a fresh output per run.

```bash
bundle=tests/fixtures/benchcad-compound-targets
ids=(gridfinity_bin_003403_s20260505 impeller_002257_s20260505
     impeller_007795_s20260505 spur_gear_000005_s20260507 spur_gear_000825_s20260505)
args=()
for id in "${ids[@]}"; do args+=(--stem "$id"); done
for limit in 30 5; do
  "$PYTHON" tools/benchcad/compound_targets.py replay --bundle "$bundle" \
    --out "$(mktemp -d)/rows" --target-timeout "$limit" "${args[@]}"
done
```

- Require five checked targets at 30 s with unchanged body hashes, counts
  and measures. Retain every baseline 5 s success. Report timing variation
  separately from verdict changes. Repeat the direct release query three
  times per input per revision in fresh processes under the probe limits.
  Read STEP with defaults, time only `interference` on solids 0 and 1,
  compare complete results and steps to baseline and report peak RSS.
  Require a lower median on each slow pair and investigate any sustained
  Gridfinity slowdown. Check both hinges both ways. Stop on memory failure,
  changed geometry, lost admission or missing evidence.

## Docs to update on completion

- `docs/architecture/queries.md` §Distance, table scope and lifetime.
- Roadmap milestone and AGENTS current state, measured gains and deferrals.
  Link the replay evidence from the remaining idea.

## Open questions

None. Retained memory and the five-second admission count are measurements
for step 2. Revisit scope if the memory limit fails.
