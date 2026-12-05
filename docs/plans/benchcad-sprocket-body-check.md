# Plan — BenchCAD sprocket body-check profiling

- Started: 2026-12-06
- Milestone: beside the cycles, [roadmap selection](../ROADMAP.md#benchcad-sprocket-body-check-profiling)
- Idea: [benchcad-through-cut-follow-ups](../ideas/benchcad-through-cut-follow-ups.md) (sprocket profiling absorbed from option A)

## Goal

Measure where four BenchCAD keyway sprockets spend their shared program
and body-worker deadline. Compare the published Arris 0.13.0 wheel and
a pinned development wheel on the same host. Identify which stages
account for the elapsed time, how concurrency affects the deadline
margin, and whether the measurements justify a bounded follow-up.

## Non-goals

This plan delivers profiling evidence and a recommendation. Kernel
optimisations and deadline policy are follow-up decisions. The retained
idea covers the rounded-rim bounds and tangent keyway cases.

## Design deltas

- The Gym program worker constructs and writes the body. `Model.read_body`
  decodes, imports and runs Full, so its timing includes the import's
  check. The body worker then calls `Model.check(body, "full")` and
  collects mass properties, bounds and topology. Time those calls
  separately and account for worker overhead against the shared wall
  deadline. [Native format](../DATA-MODEL.md#native-format) ·
  [The checker](../ARCHITECTURE.md#the-checker) ·
  [ADR-0029](../adr/0029-body-bytes.md)
- Use these existing Rust and Python entry points with temporary timing
  probes in scratch checkouts. Preserve the sandbox worker boundaries in
  the replay and record timing outside the canonical fidelity table.
  Report both wall and process CPU time per stage so contention is
  visible. Include the explicit Full report's unchecked rows in the
  comparison because Gym's `ok` status alone does not count them.

## Steps

Complexity grades also set the tier. **[1]** routine with mechanical
checks. **[2]** careful geometric or numerical work within the design.
**[3]** a robustness or bounding argument to establish.

- [x] Step 1 **[1]** — Run the pinned five-stem slice on both wheels, first
  at 240 s for complete results and then at the historical 30 s limit.
  Record three runs per worker setting, timeout worker and deadline
  margin. Check the release replay against the frozen rows and record
  any development-wheel fidelity difference alongside its timing.
- [x] Step 2 **[2]** — On both wheels, profile `009154` after the second
  union, after the bore and after the keyway. Use the other three complete
  programs and `006913` to check whether the same stages dominate. Time
  construction, body writing, native read including its Full check,
  explicit Full, measurement and worker overhead. If the read dominates,
  use a sampled profile or scratch Rust spans to distinguish decoding and
  import from the internal Full check. Validate the timing probe against
  uninstrumented outputs from the same wheel.
- [ ] Step 3 **[1]** — Record per-stem timing ranges, phase shares and
  deadline margins in the replay report. Compare isolated and concurrent
  runs and name the narrowest follow-up the data supports. If the old
  deadline miss does not recur, record the observed margins and the
  limits of the comparison. If a geometric failure is found, record the
  reproducer and oracle evidence for a separate fix.

## Acceptance

- Use the locked Gym checkout at
  `40556060e28b91b6b678492731cb5837d4cbcdd0` and BenchCAD `code_gen`
  `5919f578ab09ec283603a082fab07c7639ab56eb` (CC-BY-4.0). Use
  `oracle.jsonl.gz`, `fidelity.json.gz` and `verdicts.json` from that Gym
  commit under `tests/fixtures/c2/benchcad/`. The oracle archive's
  uncompressed SHA-256 is
  `db298f073af368bc5a73f6856134cd0c8bcafa4bb3a9f6a7911de668fd49136b`.
  Set `slice` to the absolute path of a file with these five stems,
  each written as `double_simplex_sprocket_<number>_s20260505`.

  | Number | Program SHA-256 | Independent volume | Independent area |
  | --- | --- | ---: | ---: |
  | `009108` | `d9ab53a723093f12d67ba2cd4681e6232ee10f728aac2ac6ec856745c99f852e` | 3255566.6679703263 | 377324.79773513693 |
  | `009154` | `d3341a18d538b2b404248f49b7917740412d4f724ed59988ed067fc5e257ba14` | 4431750.149412653 | 469225.3371573093 |
  | `011623` | `536c1c1ceedfa148ed7f6e5b748314db5c082b3e62d62f802a40775a7e42acbc` | 1192001.5803563155 | 214409.0271885097 |
  | `013358` | `3cf7a62ba2c7fd276214d105ea99ebae3c086732ad1e07af66c7b1a34a2ef73c` | 237419.80068095255 | 70203.71371444745 |
  | `006913` (control) | `6bbf8daa9497bf7315cd776eecd76a8bb21c68d9101d97918acebda24dfe5d9f` | 48864.3438513469 | 15467.475758088663 |

- In the locked Gym environment, run the slice with the published
  wheel, then install the `maturin build --release --locked` wheel from
  Arris `c7d5f96196cdc586809086a6d4b37f540f6cb53d` into a separate copy
  of the environment. Record both wheel hashes, the Arris commit, CPU,
  affinity or quota, Python version and worker limits. For each wheel,
  use one and four workers at both deadlines. Use fresh output, timing
  and chunk paths for each repetition so cached successes cannot hide
  timeouts.

  ```sh
  benchcad=tests/fixtures/c2/benchcad
  mkdir -p "$run"
  .venv/bin/python -E -s tools/cq_corpus.py --corpus benchcad \
    --slice "$slice" --replay-oracle-rows "$benchcad/oracle.jsonl.gz" \
    --verdicts "$benchcad/verdicts.json" --out-dir "$run/out" \
    --work-dir "$run/chunks" --timings "$run/timings.jsonl" \
    --workers "$workers" --timeout "$deadline"
  ```

- Match all five hashes to the source, fidelity and oracle rows. The
  240 s release replay gives five `ok` builds and five `occt_wrong`
  verdicts. For completed outputs compare the one-solid count, volume,
  area, centroid and bounds against the pinned closed forms at Gym's
  existing agreement limits. Require zero Full violations after native
  read-back and record face counts and unchecked rows. For matched
  profile and uninstrumented runs on the same wheel, require identical
  full-program body digests, Full reports and measurements. Record any
  new development-wheel failure with its program and oracle row.
- At 30 s retain each timing and verdict, including which worker timed
  out. In the 240 s profiles account for the difference between summed
  wall stages and elapsed time as worker overhead. Use the repeated
  CPU and wall results to support any claim about the dominant stage or
  concurrency. The 30 s observations are evidence for the recommendation.

## Docs to update on completion

- Put replay commands, phase timings and the recommendation in
  `tests/fixtures/regression/benchcad-sprocket-body-check.md`.
- Link that report from the roadmap selection and update `AGENTS.md`
  Current state. Replace the active-plan reference in the retained idea
  with the completed replay reference at retirement.

## Open questions

None for the maintainer. The profiling evidence determines the follow-up
recommendation in the last step.
