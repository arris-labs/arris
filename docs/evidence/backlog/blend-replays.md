# Blend replays

The [backlog findings](../../BACKLOG.md#findings) give current state.
Use the [Nightly records](nightly-runs.md) for shared run IDs, seeds and case counts.

## split-side-of-a-body-is-not-an-operand-clean-at-full

- What: a fillet or chamfer of a split's side leaves a body the checker does not clean at `Full`: a fillet gives `L5 loop 0 intersects itself` (16 shards over the nights) or `S5 … intersect away from their shared edges` (11) or an NURBS pair `S5?` undecided (9); a chamfer gives `E8` (the output edge self-intersects at t near 2.9 to 3.4 or 6.0 to 6.6, 13 times).
- Where: `a_side_is_an_operand_of_every_operation`, `crates/arris-ops/tests/split_prop.rs`, shards 0 to 3 of 4 (at the harness's `prop.rs:271`; no panic in the kernel).
- Seen: 12 of the 14 nightlies from 10-22 to 11-04 (runs 39741382716, 40073513937, 40173291134, 40287906018, 40469593843, 40842304608, 41027790791, 41184510611, 41292271476, 41421013263, 41611704820, 41805224954), commits `52b039f5`, `83b4152d`, `0514ac15`, `bbcea937`, `d398a43b`; the latest seed `5078719ef4595b8e11268bd4e2f6ee8e06947062f001f3e0e3c472c2a34fff81` (11-03, 5000 cases, shards 1, 2, 3); a night's seed is the sha256 of its UTC date.; and 11-07 (run 42356866658, seed `5f5f0065…29df`, `split` job: `a_side_is_an_operand_of_every_operation` shards 0, 1 and 3 report fillet or chamfer `not clean at Full`) Reconciled at C12 close (2026-11-22): red again on 11-11, 11-13, 11-14, 11-15, 11-16, 11-18, 11-19 and 11-20 (runs 42994822093, 43401805679, 43578225814, 43699077305, 43841975501, 44282488347, 44504517451, 44715397671; seeds `4e9c38ed…`, `6f779483…`, `57cac9f8…`, `3b2aee34…`, `af40659f…`, `43db3cb9…`, `089e3699…`, `87069b0c…`), `boolean-quadric+split` job: a chamfer gives `E` or `L` on either side, a fillet `L` on either side, and on 11-20 a chamfer of the positive side `S`.
- C13 selection: Known signatures in 11-22 `junit-boolean-quadric+split` ×2; 11-23 `junit-boolean-quadric+split` ×2; 11-24 `junit-boolean-quadric+split` ×2; 11-25 `junit-boolean-quadric+split` ×2. On 11-25, `split_prop` chunk 58 reported S5? for a chamfer of the negative side: NURBS f93 against NURBS f94 was undecided. On 11-26 `junit-boolean-quadric+split` had one known failure (S5? s14, NURBS f57/f58) and one new triage signature for this finding. In chunk 0, `a_side_is_an_operand_of_every_operation` reported S5 s12 after chamfering the positive side, f3 and f45 intersecting away from their shared edges. On 11-27, `junit-boolean-quadric+split` had two known signatures. The negative-side fillet in chunk 11 produced L5 on f89 and an S5 intersection of f3 and f93. The positive-side fillet in chunk 14 left NURBS f79 and f80 undecided at S5.
- C14 selection: 11-28 repeated three known signatures. Negative-side
  chamfer (shard 3, chunk 7) gave L5 on f95 and f98 and S5 on f51/f99.
  Positive-side chamfer (shard 0, chunk 78) gave E8 on e154 and L5 on
  f82. Positive-side fillet (shard 2, chunk 95) gave L5 on f79 and S5
  on f33/f80. Chunk 7 reproduced the same three violations on
  `f5f0432a` in 52 s. It returned a body before Full rejected it.
  Replay that draw with the 11-28 seed and case count above,
  `ARRIS_PROPTEST_CHUNK=7`, and
  `cargo nextest run -p arris-ops --test split_prop -E 'test(=a_side_is_an_operand_of_every_operation::shard_3)'`.
- Bucket selection: 11-29 `junit-boolean-quadric+split` had one known
  signature. The positive-side fillet in shard 3, chunk 31 leaves
  cylinder `f67` against NURBS `f68` undecided at S5 in `s13`. The
  same verdict reproduces on `0ce5007e` with the 11-29 seed, chunk 31
  and the shard-3 command above.
- C14 checkpoint: 11-30 `junit-boolean-quadric+split` had three known
  signatures. Negative-side chamfer (shard 1, chunk 22) gives L5 on f39
  and S5 on f40/f43. Positive-side chamfer (shard 3, chunk 5) gives L5
  on f55 and S5 on f5/f58. Positive-side fillet (shard 2, chunk 20)
  gives L5 on f91 and S5 on f35/f100. The same three signatures
  reproduced on `263156f1` in 185 s, 321 s and 391 s, respectively.
  The Nightly JUnit retains all three shrunk inputs and checker reports.
- Dovetail selection: Dec 1 `junit-boolean-quadric+split` records four
  known signatures. Positive-side chamfer (shard 0, chunk 102) gives
  E8 on e159. Negative-side fillet (shard 1, chunk 11) leaves NURBS
  f98/f99 undecided at S5. Negative-side fillet (shard 2, chunk 12)
  gives L5 on f123 and S5 on f35/f128. Positive-side fillet (shard 3,
  chunk 89) leaves cylinder f79 and NURBS f80 undecided at S5. Use the
  Dec 1 seed and each chunk and shard to replay. The JUnit holds the
  shrunk inputs and reports.
- Reproduce: `ARRIS_PROPTEST_SEED=5078719ef4595b8e11268bd4e2f6ee8e06947062f001f3e0e3c472c2a34fff81 ARRIS_PROPTEST_CASES=5000 cargo nextest run -p arris-ops --test split_prop -E 'test(/a_side_is_an_operand_of_every_operation/)'` (a shard takes 3 to 130 minutes).
  To replay the newer draws, use the seed for the run, its chunk and
  the exact `a_side_is_an_operand_of_every_operation::shard_N` above.
- Dec 4 `junit-boolean-quadric+split`: all three reports concern the
  negative side. Fillet leaves NURBS pairs undecided at S5 in shard 1,
  chunk 3 (`s16`, `f118/f119`) and shard 3, chunk 100 (`s15`, `f83/f84`).
  Chamfer reports L5 on `f103` in shard 2, chunk 84. Replay with the
  Dec 4 seed, 5000 cases and the same exact-test filters.
- Dec 5 `junit-boolean-quadric+split`: the positive-side chamfer in
  shard 1, chunk 2 reports L5 on `f81` and S5 on `f32/f84`. Fillets
  leave `f69/f70` undecided in positive-side shard 0, chunk 135 and
  negative-side shard 2, chunk 131. Replay using the Dec 5 seed and
  the exact shard filters above at 5000 cases.
- Evidence: 10-31 shard 2 fillets the negative side of a drilled rounded box (extent 9.98 x 6.45 x 19.90, corner 1.84) and leaves `f117` (plane) against `f135` (NURBS) undecided, shard 3 chamfers the positive side with E8 `e129` self-intersecting at t = 2.66 and 3.62; 11-04 shards 0, 2, 3 (cylinder of radius 7.87, height 13.2 with a multi-cut): `L5 f48`, `S5 s12: f3 and f52`. No shrunk case.
- Dec 7 `junit-boolean-quadric+split` repeats the Full refusal on the
  positive side's chamfer in `a_side_is_an_operand_of_every_operation::shard_3`,
  chunk 33. The returned body has L5 on `f55` and an S5 intersection
  between `f5/f57`. Use the Dec 7 seed and 5000 cases with that exact test.
  The JUnit's shrunk input is a plain cylinder of radius
  `7.942762901327879` and height `10.262734661187167`, cut by a posed plane.
  The property chamfers the first rim edge of the positive split cap at
  `0.05`. The artifact retains the cylinder pose and the split origin
  fractions and rotation needed to reproduce the cap chart and selection.
  [Split JUnit artifact](https://github.com/arris-labs/arris/actions/runs/47810941546/artifacts/16072575622)
- Dec 8 and Dec 9: the fillet path repeats L5 and S5 after successful
  construction on drilled cylinders. Dec 8 shard 1 chunk 13 reports
  L5 f87 and S5 f44/f88 on the positive side. Dec 9 shard 3 chunk 59
  reports L5 f86 and S5 f3/f89 on the negative side. The Dec 9 archived
  undecided pairs are NURBS `f119/f120` in shard 1/chunk 58 and plane
  `f82` against NURBS `f85` in shard 2/chunk 10. Use the
  respective run seeds and exact `a_side_is_an_operand_of_every_operation`
  shards with 5,000 cases.
  [Dec 8 split JUnit](https://github.com/arris-labs/arris/actions/runs/48067503678/artifacts/16195104167) ·
  [Dec 9 split JUnit](https://github.com/arris-labs/arris/actions/runs/48328746495/artifacts/16315910983)
- State: the Dec 7 positive-side chamfer returns `BlendTooLarge` at
  the out-of-range distance. The Dec 5 and Nov 30 same-cause replays pass.
  The admitted control passes Full live and after native read-back.
  [Chamfer evidence](../../../tests/fixtures/blend/split-side-chamfer-full/README.md)
- Keep the matching triage keys in `tools/nightly-known.txt` while they
  cover independent draws.
- The Dec 7 chunk continues past the chamfer and reports the positive-side
  fillet's undecided NURBS pair `f52/f53` in `s12`. The
  [posed cylinder reduction](../../../tests/fixtures/blend/split-cap-fillet-seam/README.md)
  reproduces on `c09e6c8b` and `d1b9cec0`. It now passes Full live and
  after native read-back with the singular descent limited to the
  surfaces' open parameter domains.
- Split-side fillet selection (2026-12-11): the Dec 10 split JUnit
  retains three shrunk inputs. Positive-side shard 3, chunk 5 gives
  L5 on `f49` and S5 on `f5/f52` from a plain cylinder of radius
  `7.058587205821759` and height `18.537847701573632`. Negative-side
  shard 0, chunk 91 leaves `f89/f90` undecided from a drilled cylinder.
  Positive-side shard 1, chunk 117 leaves `f52/f53` undecided from a
  plain cylinder. The Dec 7 posed-cylinder fixture still reports
  `S5? s2g1` on `f9g1/f10g1` at `b4502c69`. Dec 10 is still the
  latest Nightly on main and the contiguous marker remains there.
  [Dec 10 split JUnit](https://github.com/arris-labs/arris/actions/runs/48597705697/artifacts/16454895587)
- Split-side fillet acceptance covers the Dec 10 far-cap overrun and
  the Dec 7 and Dec 10 seam pairs. The Dec 1 chamfer and the Dec 8 and
  Dec 9 crossings return named size refusals. The archived Dec 9
  shard 1/chunk 58 builds with Full after native read-back. The
  [positive fillet in shard 2/chunk 10](../../../tests/fixtures/blend/split-side-s5-contacts/README.md)
  also passes Full. The Dec 4 and Dec 5 undecided seam draws still
  require independent replays.
  [Fillet acceptance](../../../tests/fixtures/blend/split-side-fillet-full/README.md#candidate-acceptance) ·
  [Reviewed contact replay](../split-side-blend-residuals/README.md#retirement-acceptance)

## blend-properties-leave-s5-undecided

- What: `nothing unchecked` fails on a blend: `S5?` plane against NURBS (`run_over_edge::oblique_chains_meet_on_the_rulings_offset`, `blend_prop/support.rs`), torus against torus and cylinder against torus (`four_edge_vertex::fillets_through_a_vertex_of_four_edges_match_their_closed_forms`, `blend_prop/four_edge_vertex.rs`).
- Where: `crates/arris-ops/tests/blend_prop/`, shards 0 to 3 of 4.
- Seen: runs 39741382716 (10-22), 40073513937 (10-24), 40842304608 (10-29), 41292271476 (11-01), 41421013263 (11-02), 41611704820 (11-03: plane against NURBS twice, torus against torus once), commits `52b039f5` to `bbcea937`; 11-03 seed `5078719ef4595b8e11268bd4e2f6ee8e06947062f001f3e0e3c472c2a34fff81`, 5000 cases. Reconciled at C12 close: `four_edge_vertex::fillets_through_a_vertex_of_four_edges_match_their_closed_forms` `nothing unchecked` again on 11-11, 11-13 and 11-20 (runs 42994822093, 43401805679, 44715397671, `blend-rest`), and `oblique_chains_meet_on_the_rulings_offset` ended by the job limit, `process aborted with signal 15`, on 11-20 (`blend-named+corpus`).
- C13 selection: Known signatures in 11-22 `junit-blend-named+corpus` ×2; 11-23 `junit-blend-named+corpus` ×1; 11-25 `junit-blend-named+corpus` ×2. The four-edge fillet property also reported the same undecided torus pair f35/f36 on 11-22 (chunk 64), 11-23 (chunk 23) and 11-25 (chunk 9) in `junit-blend-rest`. On 11-26 `junit-blend-named+corpus` reported three known signatures.
- Bucket selection: 11-29 `junit-blend-named+corpus` repeated three
  known signatures for `oblique_chains_meet_on_the_rulings_offset` in
  shards 0, 1 and 3 (chunks 5, 18 and 24).
- C14 checkpoint: 11-30 `junit-blend-named+corpus` reported
  `oblique_chains_meet_on_the_rulings_offset` in shard 2 chunk 28
  (plane/NURBS f64/f72 and f68/f78 undecided) and shard 3 chunk 38
  (f43/f53 and f47/f55). Both chunks reproduce the same pairs on
  `263156f1`.
- Reproduce: `ARRIS_PROPTEST_SEED=5078719ef4595b8e11268bd4e2f6ee8e06947062f001f3e0e3c472c2a34fff81 ARRIS_PROPTEST_CASES=5000 cargo nextest run -p arris-ops --test blend_prop -E 'test(/^(run_over_edge::oblique_chains_meet_on_the_rulings_offset|four_edge_vertex::fillets_through_a_vertex_of_four_edges)/)'`.
  To replay the 11-30 oblique-chain draws, use that run's seed, the
  respective chunk and the exact `run_over_edge::oblique_chains_meet_on_the_rulings_offset::shard_N`.
- Dec 4 `junit-blend-named+corpus`: shard 1, chunk 46 leaves the same
  plane/NURBS pairs `f43/f53` and `f47/f55` undecided at S5. Replay with
  the Dec 4 seed and the shard-1 filter above.
- Dec 5 `junit-blend-named+corpus`: the oblique chains leave
  plane/NURBS pairs `f43/f53` undecided in shards 0 and 2, chunks 40
  and 72, and `f64/f72` in shard 1, chunk 23. `junit-blend-rest`
  leaves cylinder `f26` against torus `f36` undecided in `s3` on
  `four_edge_vertex::fillets_through_a_vertex_of_four_edges_match_their_closed_forms::shard_2`,
  chunk 31. The latter reproduces on `5eaa8c17` with that exact
  test name, the Dec 5 seed and 5000 cases.
  [Four-edge fillet job](https://github.com/arris-labs/arris/actions/runs/47510597776/job/145644747068)
- At `282761c2`, 11-23 chunk 23 still leaves the torus pair undecided in
  `four_edge_vertex::fillets_through_a_vertex_of_four_edges_match_their_closed_forms::shard_0`.
- Evidence: the same S5 gaps the backlog lines on two faces of one torus and on a plane against a torus in a far pose describe; the oblique chains' shards ran 473 s to 15,793 s and were cancelled by the job limit on 11-01 to 11-03.
- Dec 6: shard 0 chunk 36 leaves plane/NURBS `f43/f53` undecided.
  Shard 2 chunk 74 also leaves `f47/f55` undecided. Replay the exact
  oblique-chain shard with the Dec 6 seed and 5000 cases.
- Dec 7 `junit-blend-named+corpus` repeats the oblique-chain S5 failure,
  shard 0 chunk 8 and shard 1 chunk 109. The shrunk inputs and exact test
  names are in the artifact. Replay with the Dec 7 seed and 5000 cases.
- State: measured.
- The fix is: S5 decides a NURBS blend face against its plane/torus neighbours (one of the backlog lines above); the properties then drop their exclusion.

## cusp-corner-complement-fillets-no-closed-form-torus-pair

- What: a fillet of a cusp corner whose two faces are tori is refused `no closed form` for torus against torus, and the property reports that refusal as a failure: `Fillet of both edges of the cusp: no closed form for +e15 (torus surface) against +e22 (torus surface)`. The same refusal reaches `turned::ends_fillet_as_their_sections` on 11-05 as `no closed form for +e42 (torus surface) against +f26 (cylinder surface)`.
- Where: `cusp_corner::cusp_corner_complement_fillets_are_the_mutual_trim` (`crates/arris-ops/tests/blend_prop/`, shards 0 and 2) and `cusp_corner::cusp_corner_complement_fillet_cancel_and_refusal_roll_back` (shard 0); `turned::ends_fillet_as_their_sections` shard 3.
- Seen: runs 42002718510 (11-05, seed `cd3af2c65bc838d00637730aa75aa2389d0873d6dc560ca2017ccd9da51f1bc4`), 42194578709 (11-06, seed `7c4060bc63013af77e926b9724be6b65abd9c3d3d9b8f627fe93ecabbc6d81d7`) and 42356866658 (11-07, seed `5f5f00655a43300dd98229aff1e3274c8a8bf1f185b5647b95a5c01de04e29df`), commit `1a7bc1e6`, 5000 cases; three nights running, and new to this list; and 11-10 (run 42771888324, commit `148e0bfa`, seed `146a623ac4a8012181e40b52ebd863a16cb1f15e5f3c8cbb3699e78c13516055`, job 129681411029): `turned::ends_fillet_as_their_sections`, `Fillet of the posed scene: no closed form for +e` (torus `+e42` against cylinder `+f26`), chunk 93, replayed alone by `ARRIS_PROPTEST_SEED=146a623ac4a8012181e40b52ebd863a16cb1f15e5f3c8cbb3699e78c13516055 ARRIS_PROPTEST_CHUNK=93 ARRIS_PROPTEST_CASES=5000 cargo nextest run -p arris-ops --test blend_prop -E 'test(/turned::ends_fillet_as_their_sections/)'`.
- C13 selection: Known signatures in 11-24 `junit-blend-rest` ×1; 11-25 `junit-blend-rest` ×2. On 11-26 `junit-blend-rest` reported one known signature. On 11-27, `junit-blend-rest` reported two known cusp refusals. The cancellation and rollback test failed in chunk 137 and the mutual trim test in chunk 49.
- C14 selection: 11-28 `junit-blend-rest` repeated the torus–torus
  refusal in the cancel-and-refusal test (shard 0 chunk 155 and
  shard 1 chunk 26).
- C14 checkpoint: 11-30 `junit-blend-rest` repeated the torus–torus
  refusal on +e15/+e22 in the cancel-and-refusal property (shard 0,
  chunk 45 and shard 1, chunk 69) and the mutual trim property
  (shard 0, chunk 45). Both chunk 45 reports give the same crescent with
  radii `1.5` and `0.5539126696223748` and height `1.4893333664444617`.
- Reproduce: set the 11-30 seed, case count and chunk above. Run
  `cargo nextest run -p arris-ops --test blend_prop
  -E 'test(=cusp_corner::cusp_corner_complement_fillet_cancel_and_refusal_roll_back::shard_0)'`
  for the chunk 45 rollback draw. Select `::shard_1` for chunk 69 or
  `cusp_corner::cusp_corner_complement_fillets_are_the_mutual_trim::shard_0`
  for the chunk 45 mutual-trim draw.
- Evidence: the artifact retains both failing crescent geometries.
  All three 11-30 chunks replay with the same refusal on `263156f1`.
- State: measured.
- The fix is: either a closed form for torus against torus at a cusp, or the property rejects that refusal by name, as the end-family properties do (blend-residue step 8); the shrunk case becomes a `regression/` fixture first.
