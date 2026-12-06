# Plan: benchcad-cross-hole-bounds-rescore

- Started 2026-12-06
- Milestone [BenchCAD cross-hole bounds rescore](../ROADMAP.md#benchcad-cross-hole-bounds-rescore), beside C16
- Selection requested by the maintainer in `AGENTS.md`

## Goal

Reconcile all 198 historical BenchCAD `arris_bug` bounds verdicts using
`Model.tight_bounds` after native read-back on the same pinned programs
and oracle rows. Each result passes Full with zero violations and zero
unchecked rows, meets the `1e-6` absolute limit on all six sides, and
has a replay verdict backed by the existing fidelity rules and any
applicable independent measure evidence.

## Non-goals

- Bounds algorithms, tolerances, Rust and Python APIs, native format,
  Gym's general scoring path, wheel pin and publication.
- The four additional end-drilled collars first listed under this
  fixture in Gym's 0.13.0 table, the two gear-loft volume deltas,
  and the full cam's non-bounds measure differences.

## Design deltas

- Use the existing tight-box contract in Architecture §Operations and
  Data Model §Geometry (ADR-0093). ADR-0130 still governs the tolerance
  envelope. The replay is a fixture tool in Arris, with zero changes to
  public types, signatures, crate dependencies or the scoring defaults.
- Load BenchCAD `code_gen` at `5919f578ab09ec283603a082fab07c7639ab56eb`
  with locked Gym `fe5a8446823e3e9d144b012dd5b1fc7a4d59708e`. Read
  `tests/fixtures/c2/benchcad/{fidelity.json.gz,oracle.jsonl.gz}` from
  Gym `1d577e97620336a122099bce4d01f66d7b4abe82`. Select the old
  `arris_bug` rows with evidence path
  `tests/fixtures/regression/cq-cross-hole-bounds`. Require unique
  stem and matching source SHA-256, family, licence and revision.
- Reuse Gym's pinned corpus loader, strict oracle replay and sandbox.
  Query both boxes from the same retained native bytes in the fixture
  audit, following the [42-row native audit](../../tests/fixtures/blend/benchcad-sprocket-point-contact/README.md#pinned-42-row-replay).
  Check Full explicitly since a worker's `ok` alone does not count
  unchecked rows. Retain the native digest, solid and face counts, volume,
  area and centroid. Use Gym's `compare` with only the bounds field
  substituted and the frozen report as reference. Record the ordinary
  replay verdict and six signed deltas for each box alongside the rescore.
- Use `agree` only when all judged measures and solid counts pass Gym's
  existing rules. Use `occt_wrong` only with stem- and hash-matched
  independent reference measures validated by `compare` against both
  results. Keep remaining measure differences `unclassified` and name
  the failing quantities. Historical bounds evidence stays in the
  frozen archive. A failed build, Full check or tight query fails the
  acceptance run and is recorded with its stem and typed reason.

## Steps

Complexity and tier scale. **[1]** routine work with mechanical checks.
**[2]** careful geometric or numerical work within the design.
**[3]** unproven algorithm or bound.

- [x] Step 1 **[2]** — Write the fixture replay and verify the pin, slice
  and paired measurements. Run the existing cylinder and clevis pin reductions and
  the pinned `clevis_pin_000209_s20260507` and
  `shaft_collar_000067_s20260507` with a release-mode candidate wheel.
  Verify all six sides, Full and that the paired results differ only
  in the bounds supplied to scoring. Exercise a tight-query failure
  and check that it fails the replay.
- [x] Step 2 **[2]** — Replay the full slice and commit a deterministic
  per-stem report with archived verdict, ordinary replay, tight rescore,
  limits and provenance. Use applicable independent references and
  account for every residual discrepancy. Rerun the report generation
  from the captured measurements and compare the normalized results.
- [ ] Step 3 **[1]** — Run the pinned 42-row C16 continuity replay on the
  same wheel and check the existing Python bounds probes. Add commands,
  input digests, verdict totals and Full evidence to the fixture README.

## Acceptance

- Run `cargo nextest run -p arris --test corpus -E 'test(=query_tight_bounds_cross_hole) | test(=query_tight_bounds_clevis_pin)'`.
  The radius-2, height-2 cross-drilled cylinder reaches
  `[-2, -2, 0]` and `[2, 2, 2]`. The chamfered pin reaches
  `[-5.94, -21.385, -5.94]` and `[5.94, 21.385, 5.94]`. Use the
  fixtures' `1e-6` allowance against their independent boxes and
  pinned Open CASCADE records.
- Run `tools/py-test.sh tests/test_queries.py -k 'tight_bounds_of_a_shaft_collar or tight_bounds_of_a_clevis_pin or tight_bounds_checks_handle_ownership_and_accepts_controls'`.
  Keep the existing Python limits and interruption checks.
- Build the wheel with `maturin build --release --locked` from
  `crates/arris-py`. Install it in the locked Gym replay environment
  as in the 42-row instructions. From the Gym checkout run the Step 1
  audit with its Python and `PYTHONPATH=tools`:

  ```sh
  PYTHONPATH=tools "$gym_python" -s "$fixture/rescore.py" --fidelity "$frozen/fidelity.json.gz" \
    --oracle "$frozen/oracle.jsonl.gz" --out "$replay"
  ```

  Here `fixture` is Arris's `tests/fixtures/query/tight-bounds-cross-hole`,
  `gym_python` is the locked environment's absolute Python path, and
  `frozen` and `replay` hold the extracted archives and fresh output.
  Reuse the pinned 30 s Gym deadline. Require 198 successful builds
  (126 pins and 72 collars), 198 Full native reports with zero violations
  and zero unchecked rows, and 198 tight boxes inside the absolute
  `1e-6` limit. Record the worst side with its stem and compare it with
  the earlier observed maximum of `1.24e-7`. Check the archive and
  sorted newline-terminated slice SHA-256 values:

  | Input | SHA-256 |
  | --- | --- |
  | Fidelity archive | `1ecd08b9e7134af41ee5ec0e62b4dbfa22c81867f494f372810de3ccdefc6620` |
  | Oracle archive | `dbe87e0dc897e0d2eaf505a34a26f5503a4f2b1c24a4d5abefff78fc58961a8d` |
  | Slice | `8fa4a057923e6b3ee9967258b03188e213a803aa792efc527aff223df82cdd5a` |

- Follow the [C16 replay commands](../../tests/fixtures/blend/benchcad-sprocket-point-contact/README.md#pinned-42-row-replay)
  with fresh output and chunk directories and the ordinary query.
  Preserve all 42 verdicts and native body digests against the
  [contact 317 baseline](../../tests/fixtures/regression/cad-recode-sketch-contact-317/README.md#acceptance-replay),
  including the 33 agreements and nine unclassified outcomes that meet
  their independent acceptance comparisons.

## Docs to update on completion

- Add replay commands, report and digests under
  `tests/fixtures/query/tight-bounds-cross-hole/`.
- Update Backlog §Findings and the roadmap selection with the tight
  bounds result and the residual measure findings. Refresh the
  `AGENTS.md` current state at retirement.

## Settled

- The [per-stem report](../../tests/fixtures/query/tight-bounds-cross-hole/report.json)
  records 198 successful builds and Full native passes. Both queries meet
  the bounds limit on every row. The largest tight delta is
  `+1.236316977681895e-7` on `max_z` of
  `clevis_pin_015960_s20260505`, consistent with the earlier rounded
  maximum of `1.24e-7`. The largest ordinary delta is `2.0000004496978363e-7`.
- Both scoring passes return 198 `unclassified` outcomes. Relative volume
  and normalized centroid exceed Gym's limits on all 198 programs.
  Relative area also exceeds its limit on 197, with
  `shaft_collar_017997_s20260505` the exception. Solid counts agree on
  every row.
- No applicable independent measures match both stem and source hash.
  The pinned Gym verdict files supply only the historical bounds evidence
  for the slice. The two reductions use different programs. The seven
  independently integrated collars in the C16 continuity replay and Gym's
  independently integrated `shaft_collar_004924_s20260505` are outside the
  slice. The per-stem report records the excess measures for all unresolved
  rows.
