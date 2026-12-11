# Geometry replays

The [backlog findings](../../BACKLOG.md#findings) give current state.
Use the [Nightly records](nightly-runs.md) for shared run IDs, seeds and case counts.

## extrema-surfaces-and-neighbours-fail-on-nurbs-grids

- What: `arris-geom::extrema_surfaces` fails its NURBS shards and `random_pairs` on all 13 nightlies from 10-22 to 11-03: the grid's or the sample's extremum is not among the reported points (a degree-1 or degree-2 NURBS surface or a cone); also `extrema_surface::random_nurbs_pairs::n1`/`n3` (10-24, 10-28).
- Where: `nurbs_feet::n0`..`n2`, `nurbs_heights::h0`..`h2`, `random_pairs::s0`..`s3` (`crates/arris-geom/tests/extrema_surfaces.rs`).
- Seen: every night 10-22 to 11-03 (runs 39741382716 to 41611704820); earlier seeds `05c5e3bc…d965466` and `f39a418b…71da79d` (10-16 and 10-20, `cd10106`); latest `5078719ef4595b8e11268bd4e2f6ee8e06947062f001f3e0e3c472c2a34fff81` (11-03, `bbcea937`, run 41611704820), 5000 cases.; 11-07 (run 42356866658, seed `5f5f0065…29df`): `extrema_surfaces` `nurbs_feet::n0` and `n2`, and `line_nurbs`'s `a_random_nurbs_is_met_where_its_grid_is_pierced::shard_3`; and 11-10 (run 42771888324, commit `148e0bfa`, seed `146a623ac4a8012181e40b52ebd863a16cb1f15e5f3c8cbb3699e78c13516055`, job 129681411106): `nurbs_heights`, the grid's maximum at uv [0.4231770833333426, 0.026367187500003903], point [8.49, -29.71, -37.44], is not among the 2 reported points (chunk 8, `ARRIS_PROPTEST_SEED=146a623ac4a8012181e40b52ebd863a16cb1f15e5f3c8cbb3699e78c13516055 ARRIS_PROPTEST_CHUNK=8 ARRIS_PROPTEST_CASES=5000 cargo nextest run -p arris-geom --test extrema_surfaces`) Reconciled at C12 close: still failing on 11-11 (`nurbs_heights`, the grid's minimum at [0.9189, 1.2705] not among 5 reported points), 11-13 (`nurbs_feet`, maximum at [0.4531, 1.3333], 1 reported), 11-14 (`random_nurbs_pairs`, chunk 38), 11-18 (`nurbs_feet`, maximum at [0.6774, 1.4502], 5 reported) and 11-19 (`random_nurbs_pairs`, chunk 17), runs 42994822093, 43401805679, 43578225814, 44282488347, 44504517451.
- C13 selection: Known signatures in 11-22 `junit-boolean-crossing+workspace-rest` ×3; 11-23 `junit-boolean-crossing+workspace-rest` ×5; 11-24 `junit-boolean-crossing+workspace-rest` ×4; 11-25 `junit-boolean-crossing+workspace-rest` ×4. `nurbs_heights` reported missing grid minima on 11-22 (chunk 116), 11-23 (chunks 96 and 181) and 11-24 (chunks 134 and 6). On 11-26 `junit-boolean-crossing+workspace-rest` reported four known signatures and one new triage signature for this finding. In `nurbs_heights` chunk 92 the grid minimum at (0.2333984375, 0.806640625) was missing from six reported points. On 11-27, `junit-boolean-crossing+workspace-rest` reported five known signatures (feet in chunks 29, 41 and 175 and heights in chunks 14 and 148). The new heights minimum signature in chunk 90 missed the grid point at (0.739990234375, 0.6944986979167075) with one reported extremum.
- C14 selection: 11-28 repeated five signatures in `extrema_surfaces`.
  The grid missed extrema in `nurbs_feet` shards 0, 1 and 2
  (chunks 131, 80 and 20). `random_pairs` missed sampled minima
  in shards 0 and 3 (chunks 135 and 118).
- Bucket selection: 11-29 `junit-boolean-crossing+workspace-rest` had
  four known signatures in `nurbs_feet` shards 0, 1 and 2 (chunks 3,
  135 and 5) and `random_pairs` shard 0 (chunk 137).
- C14 checkpoint: 11-30 `junit-boolean-crossing+workspace-rest`
  reported missed minima in `nurbs_feet::n0` chunk 119 at
  `[0.48339843750003697, 2.99951171875]` and `nurbs_feet::n2` chunk 45
  at `[1.9704182942708341, 0.5401407877604167]`, and a missed maximum in
  `nurbs_heights::h0` chunk 178 at `[2.040283203125, 0.9320882161458757]`.
  All three replay with the same witnesses on `263156f1`.
- Dec 3 [property job](https://github.com/arris-labs/arris/actions/runs/47003281338/job/143901500742):
  `nurbs_heights::h2` misses the sampled minimum at
  `[1.59277343749997, 0.7930094401042014]` among three reported points.
  Chunk 16 reproduces on `f13c1f85` and the C16 candidate `bc07c586`
  with the run table's seed and 5000 cases using the exact-test filter
  below. The artifact has its shrunk surface and frame.
- Dec 4 `junit-boolean-crossing+workspace-rest`: `nurbs_feet::n0` and
  `::n2` miss grid minima in chunks 31 and 21 and `::n1` misses a grid
  maximum in chunk 117. `random_pairs::s3` misses a sampled minimum at
  approximately `[-995, -765]` in chunk 38. Replay each exact test with
  the Dec 4 seed and 5000 cases.
- Dec 5 `junit-boolean-crossing+workspace-rest`: `nurbs_feet::n0`,
  `::n1` and `::n2` miss grid minima in chunks 4, 79 and 24.
  `nurbs_heights::h1` misses a grid maximum in chunk 55, and
  `random_pairs::s1` misses a sampled minimum in chunk 21. Replay
  each exact test with the Dec 5 seed and 5000 cases.
- Reproduce: `ARRIS_PROPTEST_SEED=5078719ef4595b8e11268bd4e2f6ee8e06947062f001f3e0e3c472c2a34fff81 ARRIS_PROPTEST_CASES=5000 cargo nextest run -p arris-geom --test extrema_surfaces`.
  For a focused replay, set the run's seed and chunk and use
  `-E 'test(=nurbs_feet::n0)'` or the other exact test name above.
- At `282761c2`, 11-27 chunk 90 still misses the same grid minimum in
  `nurbs_heights::h1`.
- Evidence: 11-03 `random_pairs::s3`: the sample's local minimum at [4.9131, 189.479] (39.2667) is not in `SurfaceExtrema`; 10-31 `random_pairs::s2`: [2.0153, -196.0547] (13.0301); 10-25: `isolated: []` for a minimum at 14.818. None panics; none shrunk. (The line this replaces recorded 10-16 and 10-20.)
- Dec 6: `nurbs_feet::n0`, `::n1` and `::n2` miss grid minima in
  chunks 143, 72 and 40. Replay each exact test with the Dec 6 seed and
  5000 cases.
- Dec 7 `junit-boolean-crossing+workspace-rest` misses grid minima in
  `nurbs_feet` shards `n0`, `n1` and `n2` (chunks 45, 17 and 39)
  and `nurbs_heights::h2` chunk 8, the latter at
  `[0.6178385416666661, 0.789713541666655]`. The artifact retains the
  shrunk inputs. Use the Dec 7 seed and 5000 cases.
- State: measured.
- The fix is: shrink one NURBS case to a `regression/` fixture; the grid seeds miss a minimum on a long NURBS domain.

## nurbs-trace-and-section-properties

- What: three signatures in `workspace-rest`: `refused: the section of the torus surface and the cone surface is degenerate: turning points of the section that cannot be told apart` (`trace_torus` `random_torus_and_cone_pairs_trace` and `random_horn_and_spindle_sections_keep_their_band`, five nights 10-29 to 11-03; `trace_nurbs` `random_nurbs_and_torus_pairs_trace`, `random_nurbs_and_cone_pairs_trace`, six nights 10-23 to 11-01; `trace::random_cone_pairs_trace`, `random_cylinder_and_cone_pairs_trace` on 10-23); a traced point `0.0063` off the other surface (`trace_nurbs.rs:1208`, 10-31); and `fit: the fit still deviates` past 3704 to 4028 spans (`intersect_surfaces::every_other_pair_is_unsupported`, 10-22, 10-24, 10-27, which runs 10,907 s to 19,236 s).
- Where: `crates/arris-geom/tests/{trace_torus,trace_nurbs,trace,intersect_surfaces}.rs`.
- Seen: 12 of the 14 nightlies (`trace::` every night to 11-03); 11-02 `bb2adb029f2f2ba0f9f8f5bb45346089ce64fde4c649e8b2309a7b96ed72c9cc` (`random_horn_and_spindle_sections_keep_their_band`, 40 s), 10-31 `95d17cab42b9c0ff1c9a10c44cef534e01e57635ffe1d795124538a8ba8575d5` (`random_nurbs_and_cone_pairs_trace`), 5000 cases.; 11-07 (run 42356866658, seed `5f5f0065…29df`, `trace_torus::random_horn_and_spindle_sections_keep_their_band`, 181 s) Reconciled at C12 close: the torus-and-cone refusal again on 11-11 and 11-19 (`random_torus_and_cone_pairs_trace`, chunks 532 and 359), the NURBS-and-cone one on 11-16 (chunk 455); `every_other_pair_is_unsupported` timed out on 11-11, 11-14, 11-17 and 11-19; and on 11-12 (run 43194870920, seed `c0fbeb5078d4b7e20262d61a0442100c3c13b6405d3436bb319a3cc96a2baa52`, chunk 283) `trace::random_cylinder_and_cone_pairs_trace`: a traced point 3.54e-6 off a surface, `trace.rs:580`.
- C13 selection: Known signatures in 11-23 `junit-boolean-crossing+workspace-rest` ×1; 11-24 `junit-boolean-crossing+workspace-rest` ×2; 11-25 `junit-boolean-crossing+workspace-rest` ×1. `trace::random_cylinder_and_cone_pairs_trace` points were 1.60e-5 and 9.58e-7 off a surface on 11-22 (chunk 496) and 11-24 (chunk 480). Run `cargo nextest run -p arris-geom --test trace -E 'test(/random_cylinder_and_cone_pairs_trace/)'`. `trace_torus::random_horn_and_spindle_sections_keep_their_band` returned a torus–torus degeneracy on 11-22 (chunk 86): three or more turning points within tolerance. On 11-27, `junit-boolean-crossing+workspace-rest` reported one known `trace_torus::random_horn_and_spindle_sections_keep_their_band` signature in chunk 532.
- C14 selection: 11-28 `junit-boolean-crossing+workspace-rest` reported
  the known torus–cone refusal in `random_torus_and_cone_pairs_trace`
  chunk 424. The red signature was a recurrence of 11-22's torus–torus
  refusal in `random_horn_and_spindle_sections_keep_their_band`:
  three or more turning points within tolerance. Replay with the
  11-28 seed and case count above, `ARRIS_PROPTEST_CHUNK=97`, and
  `cargo nextest run -p arris-geom --test trace_torus -E 'test(random_horn_and_spindle_sections_keep_their_band)'`.
- Bucket selection: 11-29 `junit-boolean-crossing+workspace-rest`
  repeated the known NURBS and cone turning-point refusal in
  `random_nurbs_and_cone_pairs_trace`, chunk 472.
- C14 checkpoint: 11-30 `junit-boolean-crossing+workspace-rest`
  repeated the torus–torus turning-point refusal in
  `random_horn_and_spindle_sections_keep_their_band`, chunk 21. The
  focused replay reproduces the same refusal on `6bd8932d`.
- Dec 4 `junit-boolean-crossing+workspace-rest`: the same torus–torus
  refusal recurs in `random_horn_and_spindle_sections_keep_their_band`,
  chunk 139. Replay with the Dec 4 seed and the exact filter below.
- Dec 5 `junit-boolean-crossing+workspace-rest`: the same torus–torus
  refusal recurs in chunk 40 of that test. Replay with the Dec 5 seed.
- Reproduce: `ARRIS_PROPTEST_SEED=bb2adb029f2f2ba0f9f8f5bb45346089ce64fde4c649e8b2309a7b96ed72c9cc ARRIS_PROPTEST_CASES=5000 cargo nextest run -p arris-geom --test trace_torus --test trace_nurbs`.
  For chunk 21 use the 11-30 seed and
  `--test trace_torus -E 'test(=random_horn_and_spindle_sections_keep_their_band)'`.
- Evidence: the backlog's lines on the tracer's turning points (ADR-0061 amendments), on the crease and `MAX_FIT_SPANS` (`every_other_pair_is_unsupported` exempts a creased operand) name the same refusals; here the property draws them anyway. Not shrunk.
- Dec 6: `random_torus_and_cone_pairs_trace` repeats the turning-point
  refusal in chunk 569. Replay the exact `trace_torus` test with the
  Dec 6 seed and 5000 cases.
- Dec 7 `junit-boolean-crossing+workspace-rest` repeats the fit limit in
  `every_other_pair_is_unsupported` (chunk 20, deviation
  `0.0006714880074490638` with 3992 spans) and the torus–torus turning-point
  refusal in `random_horn_and_spindle_sections_keep_their_band` (chunk 231).
  The artifact retains both shrunk inputs for the Dec 7 seed at 5000 cases.
- State: measured.
- The fix is: shrink each signature; the properties reject the named refusal, or the tracer decides the pair.

## nurbs-twin-and-spline-equalities-fail

- What: three properties fail on `assertion failed: (left == right)`: `the_twins_of_two_analytic_surfaces_meet_where_the_pair_does` (the section count: `3` against `2`, a NURBS curve of degree 5 in the report; 10-22 (shard 4), 10-23 (4, 5), 10-25 (7), 10-28 (0), 11-01 (0)), `two_nurbs_curves_are_the_same_spline_apart_or_over_other_knots` (`Ok(false)` against `Ok(true)`, `intersect_spline_curves.rs:458`; 10-22 and 10-26), and `a_random_nurbs_is_met_where_its_grid_is_pierced` (the point the line was drawn through is not among the hits, 10-23, 10-26, 10-27, 11-02).
- Where: `crates/arris-geom/tests/{nurbs_nurbs_prop,intersect_spline_curves,line_nurbs}.rs`.
- Seen: 10-22 to 11-02 (runs 39741382716, 39918290175, 40173291134, 40287906018, 40469593843, 40657209795, 41292271476, 41421013263); 11-01 seed `fc72dc4e5cf7e6f0cd4773a1e32cf26574d0a31f2ff33a98d7de0b643169db98` (the twins of a cone and a torus, `corpus` job), 10-26 `bf044a2c29d5517b948859ab76ed6188b3229b18cca50d6f512f47e34cefa2bc` (spline), 5000 cases.; 11-07 (run 42356866658, seed `5f5f0065…29df`, corpus job: `the_twins_of_two_analytic_surfaces_meet_where_the_pair_does::shard_6`, `assertion failed: left == right`) Reconciled at C12 close: and 11-12 (run 43194870920, seed `c0fbeb5078d4b7e20262d61a0442100c3c13b6405d3436bb319a3cc96a2baa52`, chunk 46) `line_nurbs::a_twin_is_grazed_where_its_surface_is`: a hit of the surface, `tangent: false`, is in no reported range of the twin (the same `line_nurbs.rs` family, not in the known list).
- C13 selection: Known signatures in 11-23 `junit-blend-named+corpus` ×2, `junit-boolean-crossing+workspace-rest` ×1; 11-25 `junit-blend-named+corpus` ×1. On 11-27, `junit-blend-named+corpus` reported the known analytic twin equality in chunk 5. In `junit-boolean-crossing+workspace-rest`, `line_nurbs::a_twin_is_grazed_where_its_surface_is` had a new signature in chunk 74. The twin's hit at t=4.999988400442244 has no matching surface hit. Replay with `cargo nextest run -p arris-geom --test line_nurbs -E 'test(/a_twin_is_grazed_where_its_surface_is/)'`.
- C14 selection: 11-28 `junit-blend-named+corpus` repeated the analytic
  twin equality (3 sections against 2) in shard 1, chunk 2.
- C14 checkpoint: 11-30 `junit-boolean-crossing+workspace-rest` repeated
  the known `line_nurbs::a_random_nurbs_is_met_where_its_grid_is_pierced`
  signature in shard 0 chunk 96 (nearest reported hit at
  `t=100.00019363885137`, marked tangent) and shard 3 chunk 142
  (nearest reported hit at `t=100.00000000031088`, marked transverse).
  Both chunks replay with the same hits on `263156f1`.
- Dec 1 scale selection: shard 5, chunk 33 of the analytic twin
  property reaches a cone–cylinder section fit limit at 3729 spans and
  residual `1.8868967426893694e-8`. The JUnit holds the shrunk pair and
  the local replay returns the same residual. Use the Dec 1 seed and
  chunk with `cargo nextest run -p arris-geom --test nurbs_nurbs_prop
  -E 'test(=the_twins_of_two_analytic_surfaces_meet_where_the_pair_does::shard_5)'`.
- Reproduce: `ARRIS_PROPTEST_SEED=fc72dc4e5cf7e6f0cd4773a1e32cf26574d0a31f2ff33a98d7de0b643169db98 ARRIS_PROPTEST_CASES=5000 cargo nextest run -p arris-geom --test nurbs_nurbs_prop`.
  For the 11-30 draws use that run's seed and the named chunk with
  `--test line_nurbs -E 'test(=a_random_nurbs_is_met_where_its_grid_is_pierced::shard_0)'`
  or `::shard_3`.
- The 11-27 chunk 74 replay on `282761c2` and `263156f1` gives a
  crossing at `t=4.999988400442244` on the sphere's twin. The analytic
  sphere gives a tangency at `t=5`. Use the 11-27 seed and chunk with
  `--test line_nurbs -E 'test(=a_twin_is_grazed_where_its_surface_is::shard_3)'`.
- Evidence: a backlog line gives the `CrowdedSingularity` family of the twins; the equality failures here are a different count, not a refusal. The shrunk input is printed in each failure. Not shrunk to a fixture.
- Dec 6: `a_random_nurbs_is_met_where_its_grid_is_pierced` reports
  the drawn point missing from the hits in shard 1 chunk 2 and shard 3
  chunk 105. Replay the exact `line_nurbs` shard with the Dec 6 seed
  and 5000 cases.
- Dec 7 `junit-blend-named+corpus` records a cone–cone twin fit limit,
  `the_twins_of_two_analytic_surfaces_meet_where_the_pair_does::shard_6`,
  chunk 70, deviation `2.4927753312863157e-8` with 3919 spans. Replay the
  exact test with the Dec 7 seed and 5000 cases. The shrunk pair is in JUnit.
- State: measured.
- The fix is: shrink each to a `regression/` fixture and fix the count (a missed or a doubled branch).

## sweep-props-leave-faces-crossing-away-from-their-edges

- What: `the_checker_is_green_or_the_sweep_is_a_named_refusal` and `a_swept_body_round_trips_through_step` report `S5 s0: fA and fB intersect away from their shared edges` for a random G1 sweep.
- Where: `crates/arris-ops/tests/sweep_prop.rs`, shards 0, 1, 2, 3 of 4.
- Seen: runs 39741382716 (10-22: shards 1 and 3), 39918290175 (10-23: shard 2), 41292271476 (11-01: shard 0, cancelled at the job limit after 14,775 s and 16,005 s); seeds `06e45b4dfbddf8fce396407ebb876b0307f800f43cb9104ccad6df07b3bcca0c`, `9a5028763b8b5525e18ac9a5a598a4d9994aa77acdcb1e81aac966d11bfa5a5c`, `fc72dc4e5cf7e6f0cd4773a1e32cf26574d0a31f2ff33a98d7de0b643169db98`, 5000 cases. Reconciled at C12 close: again 11-15 (run 43699077305, seed `3b2aee34f2a1e2594a7e34025d968a377cc0bfb3df4738d7ee7c94d9ab4fd28d`, chunk 4, both properties, `S5 s0: f1 and f2`) and 11-19 (run 44504517451, seed `089e3699fe7f6a61be3e4b84016bbd5e19699ac5f2d61dd718ac968d5ca17a31`, chunks 1 and 3, `f0 and f11`, `f2 and f10`).
- C13 selection: Known signatures in 11-23 `junit-blend-standoff+sweep-bodies` ×1; 11-24 `junit-blend-standoff+sweep-bodies` ×2.
- Dec 4 run `47257112183`, `junit-blend-standoff+sweep-bodies`: both
  properties reported `S5 s0: f2 and f6 intersect away from their shared
  edges` in shard 0, chunk 1, with 5,000 cases and seed
  `e90c73e27bd79b14730c1a372126017313caf42e60233c927616dd8474cdb5f8`.
- Reproduce: `ARRIS_PROPTEST_SEED=9a5028763b8b5525e18ac9a5a598a4d9994aa77acdcb1e81aac966d11bfa5a5c ARRIS_PROPTEST_CASES=5000 cargo nextest run -p arris-ops --test sweep_prop` (a shard takes 4 hours).
- Evidence: both properties draw the same case on a shard (the two report the same face pair); the shard runs 8,000 to 16,500 s, which is why `sweep-bodies` is cancelled at 350 minutes on most nights. Not shrunk.
- Dec 9: both properties reproduce two inputs at chunk 4. Shard 2's
  arc/helix/helix disc sweep reports three S5 pairs, starting at f0/f4.
  Shard 0's three-helix rectangular sweep reports six S5 pairs, starting
  at f2/f11, and seventeen undecided pairs. Use the Dec 9 seed, 5,000 cases
  and the exact shard filter from the JUnit.
  [Sweep JUnit](https://github.com/arris-labs/arris/actions/runs/48328746495/artifacts/16316969573)
- State: measured.
- The fix is: shrink the pair, then fix S5's verdict or the sweep; `sweep_prop`'s per-case cost has its own backlog line.

## nightly-tests-time-out-at-four-hours

- What: two `arris-ops::sweep_prop` tests, `a_swept_body_round_trips_through_step` and `the_checker_is_green_or_the_sweep_is_a_named_refusal` (shard 3 of each), run past nextest's per-test cap (2 h in the nightly profile, 4 h under the default) inside their first chunk of 8 cases, which the budget cannot stop, and are reported `TIMEOUT`, so their remaining shards report nothing. `arris-geom::intersect_surfaces::every_other_pair_is_unsupported` times out the same way (11-14, 11-17, 11-19), and a sweep shard ended by the job's own limit reports `process aborted with signal 15 (SIGTERM)` (11-16).
- Where: `crates/arris-ops/tests/sweep_prop.rs`, job `properties (blend-standoff+sweep-bodies)` in `.github/workflows/nightly.yml`.
- Seen: run 42724063416 (11-10, 2 h cap, `TIMEOUT 7200 s`) and run 42522745189 (11-08, one of them at 4 h); 5000 cases. Reconciled at C12 close: the same cancellation by the job limit, `process aborted with signal 15`, reached `boolean_prop::crossing_cylinders_obey_every_identity` on 11-15 (run 43699077305, `boolean-crossing+workspace-rest`, x4) and `blend_prop::run_over_edge::oblique_chains_meet_on_the_rulings_offset` on 11-20 (run 44715397671, `blend-named+corpus`); neither abort signature is in the known list.
- C13 selection: Known signatures in 11-22 `junit-boolean-crossing+workspace-rest` ×1; 11-24 `junit-boolean-crossing+workspace-rest` ×1; 11-25 `junit-blend-standoff+sweep-bodies` ×4, `junit-boolean-crossing+workspace-rest` ×1. On 11-27, `junit-blend-standoff+sweep-bodies` reported two known signatures. The STEP round-trip timed out and the checker-or-refusal test ended on SIGTERM, both in shard 3.
- Dec 4 `junit-boolean-crossing+workspace-rest`: `every_other_pair_is_unsupported`
  times out at 7200 s. Replay with the Dec 4 seed, 5000 cases and
  `cargo nextest run --profile nightly -p arris-geom --test intersect_surfaces
  -E 'test(=every_other_pair_is_unsupported)'`.
- Dec 5 `junit-boolean-crossing+workspace-rest`: the same test times
  out at 7200 s. Replay with the command above and the Dec 5 seed.
- Reproduce: `gh run download 47003281338 -n junit-blend-standoff+sweep-bodies`
  for the Dec 3 STEP round-trip timeout. For a local replay use the Dec 3
  seed, `ARRIS_PROPTEST_CASES=5000` and `cargo nextest run --profile nightly
  -p arris-ops --test sweep_prop -E 'test(=a_swept_body_round_trips_through_step::shard_3)'`.
- Evidence: the `TIMEOUT` lines; both are listed in `tools/nightly-known.txt` under this finding, so the job is green; a chunk of 8 swept bodies costs more than the cap.
- Dec 6: `every_other_pair_is_unsupported` and both sweep shard-0
  tests time out at the 7200 s cap.
- State: measured; open.
- The fix is: find which pass of a random G1 sweep costs minutes a case and lower it (the backlog line on these two tests' cost), or give the two shards a smaller chunk; until then the listing keeps the job green.
