# Boolean replays

The [backlog findings](../../BACKLOG.md#findings) give current state.
Use the [Nightly records](nightly-runs.md) for shared run IDs, seeds and case counts.

## coplanar-solids-property-finds-four-faults

- What: four kernel faults the coplanar-solids property found in unposed boxes and cylinders standing on z = 0: two boxes with coplanar bottoms refused as plane against line `Unsupported` for some numbers (and a chain of three boxes and a cylinder refused at its last step where the n-ary call builds); `fuse_many` of two coaxial cylinders of one radius and a box stopping at the step 5 guard (`Fault::Invariant`, one curve entered twice) where the chain builds; and `interference` of a box against itself split by a plane and fused back failing in the common's builder (`EdgeUses`, an edge of no coedge) for every box.
- Where: `the_chained_fuse_on_a_shared_plane_is_fuse_many` and `a_box_split_and_fused_back_overlaps_the_box_in_its_volume`, `crates/arris-ops/tests/coplanar_prop.rs`; the first `#[ignore]`d until its fixtures pass, the second passing since the fourth's fix.
- Seen: plans/flat-edge-read-as-tangent-contact step 6, default seed, 1000 cases (the chain property passes at 16), the tip after step 5.
- Reproduce: `ARRIS_PROPTEST_CASES=1000 cargo nextest run -p arris-ops --test coplanar_prop --run-ignored all`.
- Evidence: the four shrunk draws are the fixtures `regression/two-boxes-on-one-plane-fuse-unsupported`, `regression/chained-fuse-three-boxes-and-cylinder-unsupported`, `boolean/fuse-many-coaxial-cylinders-and-box` (fixed) and `query/interference-box-against-its-split-and-fused-sides` (fixed). The strategy (`prop::body::standing`) draws the tangent walls too since the retired tangency-faults plan, and the chain can now build touching lumps under ADR-0088, so the property no longer excuses a chain-only `TangentContact` for an external curve touch. The n-ary call still refuses a cylinder tangent inside a slab's side, along a line in a third solid's interior, `Unsupported` (cylinder against plane), where every pair and the chain build. The property reproduces `regression/fuse-many-tangent-cylinder-plane-unsupported` at 16 cases. Posing the draws (a flush plane to the pose's rounding) hits the tolerance band's `Unsupported` for generic numbers (two boxes, tilted) and, for a cylinder tangent to a face, a builder fault where the unposed refusal is by name; the strategy is unposed.
- At 1000 cases the chain property stops at
  `regression/fuse-many-three-boxes-plane-against-plane-unsupported`.
  Three boxes lie on z = 0, two share the top plane z = 1, and the tall
  one's wall crosses both. Every pair and the chain fuse. The n-ary call
  refuses the low top against the tall wall as plane–plane
  `Unsupported`.
- State: fixture `regression/two-boxes-on-one-plane-fuse-unsupported`,
  `regression/chained-fuse-three-boxes-and-cylinder-unsupported`,
  `regression/fuse-many-tangent-cylinder-plane-unsupported` and
  `regression/fuse-many-three-boxes-plane-against-plane-unsupported`.
- The fix is: for the first two, find what makes `Build::coincident` or the pave step ask a plane for its section with a line that lies in it for these numbers. Then the chain property becomes `prop_shards!`.

## cut-many-differs-from-the-chain-of-cuts

- What: `cut_many` and the chain of single cuts disagree on counts or
  volume. Counts are ordered as `[shells, faces, edges, vertices]`, for
  example `[3, 26, 63, 42]` against `[3, 26, 65, 44]`. The relative
  volume differences range from `1e-8` to `1e-7`. The tool-order property
  also reports a volume disagreement.
- Where: `cut_many_is_the_chain_of_cuts` shards 0 to 7 of 8 and
  `the_geometry_is_independent_of_the_order_of_the_tools` in
  `crates/arris-ops/tests/multi_tool_prop.rs`.
- Seen: eight nightlies for the chain (10-24, 10-26, 10-27, 10-29, 10-31, 11-01, 11-02, 11-03; runs 40073513937, 40287906018, 40469593843, 40842304608, 41184510611, 41292271476, 41421013263, 41611704820) and three for the order property (10-27, 10-29, 10-31), commits `83b4152d` to `bbcea937`; latest seed `5078719ef4595b8e11268bd4e2f6ee8e06947062f001f3e0e3c472c2a34fff81` (11-03, shards 2 and 5), 10-31 `95d17cab42b9c0ff1c9a10c44cef534e01e57635ffe1d795124538a8ba8575d5` (shards 1 and 2: `[1, 8, 30, 20]` against `[1, 8, 32, 22]`, 419.10710508 against 419.10710742). Reconciled at C12 close: also 11-12 (run 43194870920, `multi-tool-rest+twin-rest`: `cut_many` volume 155.24602540978952 against 155.24602342227095, and `fuse_many_is_the_chain_of_fuses` volume 248.8597334831754 against 248.85973166727598, seed `c0fbeb50…`, chunk 24), 11-15 (43699077305, counts `[1, 12, 42, 28]` against `[1, 12, 44, 30]`, seed `3b2aee34…`, chunk 36), 11-16 (43841975501, volume 1585.9331777435157 against 1585.9331705739762, chunk 59) and 11-19 (44504517451, volume 274.96126944140656 against 274.961267715902, chunk 48); `multi_tool_prop.rs:110` and `:130`. The `fuse_many` chain is the same family.
- C13 selection: Known signatures in 11-22 `junit-multi-tool-rest+twin-rest` ×2; 11-24 `junit-multi-tool-rest+twin-rest` ×1; 11-25 `junit-multi-tool-rest+twin-rest` ×2.
- C14 selection: On 11-28, shard 5 chunk 28 gave counts
  `[1, 14, 57, 38]` versus `[1, 14, 59, 40]` for the chain.
- C16 checkpoint: Dec 3 shard 6, chunk 57 reproduces on `bc07c586`
  with counts `[1, 7, 33, 22]` against `[1, 7, 35, 24]` for the chain.
  The 11-20 seed `87069b0c5b390896ef8fa40ad644380a3e4210a0f0bc17df665b64431599ed14`
  in shard 3, chunk 8 reports `[1, 11, 39, 26]` against
  `[1, 11, 41, 28]` on the same candidate.
- Reproduce: `ARRIS_PROPTEST_SEED=95d17cab42b9c0ff1c9a10c44cef534e01e57635ffe1d795124538a8ba8575d5 ARRIS_PROPTEST_CASES=5000 cargo nextest run -p arris-ops --test multi_tool_prop -E 'test(/cut_many_is_the_chain_of_cuts/)'` (about ten minutes a shard).
  For the 11-28 draw use that run's seed, chunk 28 and
  `-E 'test(=cut_many_is_the_chain_of_cuts::shard_5)'`. For the checkpoint
  draws choose `::shard_6` or `::shard_3` and set the corresponding seed
  and `ARRIS_PROPTEST_CHUNK` above.
- Evidence: the chain has two more edges and two more vertices in
  the reported counts failures. The differential also records counts
  disagreements with Open CASCADE. [Differential findings](../../BACKLOG.md#differential-multi-tool-disagreements)
- State: measured.
- The fix is: pin a counts case and a volume case in `regression/`
  fixtures. Trace the section split responsible for the extra edges.

## face-arrangement-is-not-a-subdivision-in-split-and-multi-tool-properties

- What: `Internal` "kernel bug: the face arrangement is not a subdivision" returned by a split, a section or a reversed `fuse_many` (a typed error, not a panic): `a cycle of f21's arrangement does not turn once` (split and section, 10-24, shard 6 of 8), `a cycle of f10's arrangement does not turn once` (`fuse_many` reversed, 10-27), `a cycle of f16's` (10-31), `a section edge of f27 ends at a node nothing else reaches` (cut of the positive side, 10-31).
- Where: `the_geometry_is_independent_of_the_order_of_the_tools::shard_3` (`multi_tool_prop.rs`), `a_section_is_the_splits_cap`, `the_sides_add_up_to_the_body`, `each_side_is_the_common_with_its_half_space::shard_6`, `a_side_is_an_operand_of_every_operation::shard_2` (`split_prop.rs`).
- Seen: runs 40073513937 (10-24, `83b4152d`, seed `fe6225c1ad164429bd7e859f969988ee04d71f0f58f18274bb4ce4fb20077e53`), 40469593843 (10-27, seed `7491dd33aafb5e7c3e75d9fbd1a0f704030f9370d9ab33dbf4ff3dccf59101af`), 41184510611 (10-31, seed `95d17cab42b9c0ff1c9a10c44cef534e01e57635ffe1d795124538a8ba8575d5`), 5000 cases. Reconciled at C12 close: again on 11-20 (run 44715397671, seed `87069b0c5b390896ef8fa40ad644380a3e4210a0f0bc17df665b64431599ed14`): `cut_many_is_the_chain_of_cuts` chunk 8, `a cycle of f4's arrangement does not turn once`, and `tangency_prop::a_bar_with_bosses_tangent_to_its_ends_matches_its_closed_forms` chunk 311, `fuse(bar, boss)`: `a section edge of f16 ends at a node nothing else reaches`; and 11-21 (run 44891309220, seed `82f092903953279ea0c40b5afd8d0b2a07b20e89fb811fc07bdd1596b1ce6ccd`) the same tangency property, chunk 421, `a section edge of f9 ends at a node nothing else reaches`, replayed by `ARRIS_PROPTEST_SEED=82f092903953279ea0c40b5afd8d0b2a07b20e89fb811fc07bdd1596b1ce6ccd ARRIS_PROPTEST_CHUNK=421 ARRIS_PROPTEST_CASES=5000 cargo nextest run -p arris-ops --test tangency_prop`. The tangency property is a second reporter of this block (the `blend-seam-high+ops-rest` job).
- C13 selection: The same `tangency_prop` assertion returned a dangling edge on 11-22 (chunk 123, f9), 11-23 (chunk 223, f9) and 11-24 (chunk 107, f16). On 11-25, `boolean_prop::a_plane_through_an_apex_or_a_pole_cuts_additively` (chunk 41) returned an arrangement cycle that does not turn once in `common(a, b)`, f1. Replay with `cargo nextest run -p arris-ops --test boolean_prop -E 'test(/a_plane_through_an_apex_or_a_pole_cuts_additively/)'`. On 11-26 `junit-blend-seam-high+ops-rest` repeated the tangent-boss dangling section on f16 in chunk 592, under the same test and replay command as above. On 11-27, `junit-blend-seam-high+ops-rest` reported a new signature in the same tangent-boss property. Chunk 233 returned a cycle of f6 that does not turn once in `fuse(fuse(bar, first), second)`. The artifact preserves the shrunk input and the tangent-boss command below replays it.
- Dec 1 scale selection: `a_column_tangent_to_a_bore_matches_its_closed_forms`
  in `junit-blend-seam-high+ops-rest`, chunk 300, returns a dangling
  section on `f26` in `cut(bored, column)`. The artifact and local
  replay give the same shrunk bore radius 0.4 and turn
  1.57065983722179 rad. Use the Dec 1 seed and chunk with
  `cargo nextest run -p arris-ops --test tangency_prop -E 'test(=a_column_tangent_to_a_bore_matches_its_closed_forms)'`.
- Dec 3 [property job](https://github.com/arris-labs/arris/actions/runs/47003281338/job/143901500749)
  and local replays on `f13c1f85`: the same bore property, chunk 444,
  returns a dangling section on `f28` in `cut(bored, column)`. The
  radius is 0.4 and the turn is `4.712688975812453` rad. The Dec 1
  draw still fails with its earlier face and turn on this revision.
  `a_bar_with_bosses_tangent_to_its_ends_matches_its_closed_forms`,
  chunk 280, fails in `fuse(fuse(bar, first), second)` with a dangling
  section on `f22`. Both Dec 3 replays use the run table's seed, the
  named chunk and 5000 cases with `cargo nextest run -p arris-ops
  --test tangency_prop -E 'test(=<property>)'`. The artifact preserves
  each shrunk input.
- C16 bore acceptance on `1393a181`: both saved bore chunks pass, and the
  two signed fixture cuts build and agree with the accepted measures.
  In boss chunk 280, `fuse(fuse(bar, first), second)` still returns
  `Internal` because a section edge of `f22` ends at a node nothing
  else reaches. It shrinks to the same posed bar and two bosses as
  the Dec 3 artifact. The second boss has radius 1, an across offset
  of `-1.7581576648753987` on a bar of half-width `1.758861808003254`,
  and spans `z = 0` to `3.8544014739698933` in bar coordinates.
  The cause of the dangling section remains open.
  [Bore fixture evidence](../../adr/0122-keep-a-tangent-bore-seam-out-of-the-column-wall.md#evidence)
- Reproduce: the 11-25 seed, `ARRIS_PROPTEST_CASES=5000` and
  `ARRIS_PROPTEST_CHUNK=41` with `cargo nextest run -p arris-ops
  --test boolean_prop -E 'test(=a_plane_through_an_apex_or_a_pole_cuts_additively::shard_0)'`
  still report the cycle-turn fault on `f1` in `common(a, b)` on
  `bc07c586`. The 10-24 split draws use the earlier seed above and
  shard 6 of the 8-way `split_prop` properties.
- Evidence: four draws on three nights, each naming a different face.
  The backlog's coincident-quadric finding records the same error
  under different surface frames.
- C16 checkpoint: the 11-20 seed in shard 3, chunk 8 of
  `cut_many_is_the_chain_of_cuts` now reports a counts mismatch on
  `bc07c586`. The historical cycle-turn fault did not recur in this
  chunk replay. [Counts finding](../../BACKLOG.md#cut-many-differs-from-the-chain-of-cuts)
- C13 tangent-boss replay. Run `cargo nextest run -p arris-ops --test tangency_prop -E 'test(a_bar_with_bosses_tangent_to_its_ends_matches_its_closed_forms)'` with `ARRIS_PROPTEST_CASES=5000` and the run's seed and chunk above. The baseline `2c626718` and the candidate `431761bb` report the same shrunk inputs and dangling-edge refusals for all three draws. The traces show two causes outside [ADR-0095](../../adr/0095-planar-edge-images-read-the-two-trims.md).
  - Chunks 123 and 223 dangle on the bar end `f9`. The plane–plane sections of the end and the two boss caps run from the side–end edge to the tangent ruling. `pave/sections.rs` `along_block` reads those short blocks as pieces of the curved boss rims. The rim images `e27#2` and `e29#2` extend to the tangent seam at nodes with no other incident edge on `f9`. [One unposed boss](../../../tests/fixtures/boolean/fuse-tangent-boss-near-bar-edge/fixture.json) reproduces the fault on `f3` before ADR-0115. Its rim arc spans about `1e-4` rad. Open CASCADE gives one 10-face solid with volume `16.7852981625` and area `43.7118889804`.
  - Chunk 107 dangles on the cylinder wall `f16`. The pave has zero images. The bar cap's circular section is paved at the side crossings and the cylinder seam, but discards the short arc from the near crossing to the seam. In the [unposed reduction](../../../tests/fixtures/boolean/fuse-tangent-boss-past-bar-cap/fixture.json) the arc spans about `5e-4` rad. Its midpoint is classified on the cap boundary and both ends are claimed by cap edges, so `inside_block` discards the arc and the side's vertical section ends alone on the cylinder `f7`. Open CASCADE gives one 10-face solid with volume `19.1405926536` and area `47.4217782109`.
  - Chunk 233 returns `SplitFault::Turn` on the planar cap `f6`. Its
    coplanar pair places images `e33#0` and `e33#2` on `f6`. The near
    crossing merges into the bar's corner, about `1.2e-8` away, while the
    circle touches the bar end about `1.6e-4` from the corner. A
    [single boss on an unposed bar](../../../tests/fixtures/boolean/fuse-tangent-boss-coplanar-cap-corner/fixture.json)
    reproduces the fault. Open CASCADE gives one genus-0 shell of volume
    `19.14099265` and area `45.42357798`.
- C14 selection: 11-28 chunk 359 fails with the same dangling section
  on the bar end `f9` in `fuse(bar, boss)` on `4408202a` and
  `f5f0432a`. The shrunk pose and input are in
  `junit-blend-seam-high+ops-rest`. A radius-1 boss centre is
  `1.00330300572e-4` from the bar's side in its unposed coordinates.
  Replay with the 11-28 seed and cases above, `ARRIS_PROPTEST_CHUNK=359`,
  and the `tangency_prop` command. The signature matches chunks 123
  and 223. Trace its incidence before treating it as the same cause.
- Bucket selection: 11-29 `junit-blend-seam-high+ops-rest` reports a
  cycle of `f6` that fails to turn once in `fuse(fuse(bar, first), second)`.
  The same signature as 11-27 chunk 233 reproduces on `0ce5007e`. Use
  the 11-29 seed and cases above, `ARRIS_PROPTEST_CHUNK=617` and the
  `tangency_prop` command. The second boss is `5.66600784e-4` from the
  bar's side by its unposed coordinates. Compare its incidence with
  the coplanar cap corner reduction.
- Bucket acceptance on `c4ace373`: the three ignored fixtures still
  return `SplitFault`. The near-bar-edge and past-bar-cap fixtures
  report a dangling section edge on `f3` and `f7`, respectively.
  The coplanar-cap-corner fixture reports a cycle that does not turn
  once on `f0`. The 11-28 replay at chunk 359 and its recorded seed
  fails in `fuse(bar, boss)` with a dangling section edge on `f9`.
  The 11-29 replay at chunk 617 and its recorded seed fails in
  `fuse(fuse(bar, first), second)` with a cycle that does not turn
  once on `f6`. Each chunk was replayed with `ARRIS_PROPTEST_CASES=5000`.
- The I-beam acceptance run on `8562d1db` reproduces the same
  `SplitFault` signatures and faces for the three ignored fixtures.
  Both Nightly chunks preserve their shrunk inputs and faults.
  [Focused replay](../../../tests/fixtures/regression/benchcad-i-beams.md#kernel-checks-and-tangent-boss-controls).
- Tangent-boss inspection on `02e6dd04` reproduced all five failures.
  Every operand passed Full with zero unchecked rows, including chunk
  617's first union before and after native read-back. Its second union
  reproduced the same failure after that read-back.
  - **Coplanar cap corner.** On pair `f0/f6`, the transverse hit
    `h0` and crossing `x0` put the rim `e12` on the side edge `e0`
    at `1.125e-8` from the bar corner. Hit `h3` on the corner ruling
    `e4` and crossing `x2` on end edge `e3` join the same component.
    Canonical `v0` takes the operand corner and its tolerance grows from
    `1e-7` to `1.1125e-7`. The corner is already the end of both bar
    edges and the rim keeps its own pave at `t=3.1417426535903554`.
    Both in-cap rim images `e12#0` and `e12#2` are present and there
    are zero common blocks. In the written `f0` chart, `e12#0` ends at
    `(1.125e-8, 0)` and shares the node at `(0, 0)`. The arc stays on
    the inner side of the end trim `u=0` and touches it at `t=π`.
    Reading the raw rim derivative at its pave gives angle
    `4.712238980384127`, outside the node's interior wedge. The actual
    order is rim ray, end-edge ray at `4.712388980384690`, then the side
    stub at `0`. The rim's incoming twin chooses that stub clockwise
    and returns `Turn` before a cycle is measured.
  - **Chunk 617.** The same incidence appears in pair `f6/f21` of
    the second fuse. `h1/x1` put `e33` on side edge `e14` at
    `5.36415e-8` from the corner. `x2` on end edge `e15` joins
    the component at operand `v11`. Canonical section vertex `v1`
    has tolerance `1.53642e-7`. `e33#2` (its pave is at
    `t=3.14140330862205`) and `e33#0` are both imaged on `f6`,
    with zero common blocks. The long arc starts near
    `(5.36415e-8, -3.62313684282399)` and shares the corner node at
    `(0, -3.62313684282399)`. The order is side ray at `0`, end
    stub at `1.570796326794897`, then the departing rim ray at
    `1.570985671762640`. Again its clockwise successor is the stub.
    In both draws a diagnostic change to use the end-trim tangent for
    this rim departure and keep the rim's signed curvature restored
    both cap walks and yielded Full-clean unions with zero unchecked
    rows. The probe kept the canonical vertices, paves and images.
  - **Near bar edge and chunk 359.** `along_block` accepts short
    plane–plane sections as circular rim blocks because the canonical
    endpoints match and the sampled gap is within `1e-7`. In the
    unposed reduction it substitutes `e12#2/e14#2` on `f3`, with
    rim span `1.00000000167e-4` rad. In chunk 359 it substitutes
    `e27#0/e29#0` on `f9`, with span `1.00330301138e-4` rad.
    In both written end charts the imaged arcs each have a degree-one
    node at the contact ruling. The public pave model records that
    ruling as a contact. Bypassing this substitution in a diagnostic
    run left the straight blocks to the existing boundary verdict in
    `inside_block`, which declined them. Both unions passed Full with
    zero unchecked rows.
  - **Past bar cap.** `p0 f1/f7` paves the short circular block
    from side crossing `v0` at `6.2826853071587525` to seam vertex
    `v4` at `2π`. Its midpoint at `(3.99999996875, 0.000249999992)`
    in the planar cap chart winds inside. `inside_block` reads it
    in the boundary band and the ends are claimed by `e8` and `e9`,
    so it drops the block. In the written cylinder chart the near
    crossing at `(6.2826853071587525, 1)` has one incident block, the
    vertical section `s2`. The seam has a separate node at `(2π, 1)`.
    The circular section that would join them is absent.
    Retaining just this missing block in a diagnostic run closed both
    walks. The assembled cap piece `f10` from `f1`, bounded by
    `e8#0`, `e9#1` and the short arc, then failed L4. Its area is
    about `2.08e-11` over a perimeter of `1.000125e-3`. The oracle's
    ten-face STEP shares the bar's corner ruling and short end-trim
    line with the cylinder at a measured gap of about `1.25e-7`.
    Its top cap uses the long arc from the seam to the far crossing.
    Arris reads this STEP as a genus-zero solid with 14 vertices,
    22 edges and 10 faces, clean at Full with zero unchecked rows.
- ADR-0114 repairs the corner walk. The original 11-face reduction and
  the merged, exact and separate-corner controls agree with Open
  CASCADE. The two posed fuses from chunk 617 build through native
  read-back and agree with the closed forms. The 5000-case replays of
  chunks 617 and 233 pass.
- ADR-0115 repairs the bar-end incidence. The original near-edge fuse
  agrees with the Open CASCADE measures and probes. Arris builds one
  nine-face genus-zero shell and Open CASCADE adds a coplanar imprint
  to the end. The saved noncoplanar draws from 359, 421, 123 and 223
  succeed through public `fuse` and agree with the closed forms
  after native read-back. All four 5000-case chunk replays pass.
  [Incidence and imprint](../../adr/0115-a-tangent-rim-meets-a-planar-section-at-one-point.md)
- ADR-0116 keeps the exact short circle in the pave. At default chart
  clearance the fuse shares the short end trim with the cylinder and
  keeps the crossing ruling up to the cap corner. The committed
  volume, area, centroid and probes agree. The exact circular-segment
  inertia resolves two discrepancies in the direct Open CASCADE
  measurement. The saved posed fuses from chunks 107, 311 and 592 pass
  Full after native read-back and agree with their closed forms.
  [Cap crossing and L4](../../adr/0116-preserve-the-cap-crossing-beside-a-tangent-end.md)
- On the reviewed tangent-boss candidate `585ff65d`, the recorded draws
  from chunks 107, 123, 223, 233, 311, 359, 421, 592 and 617 pass their
  Nightly replays with `ARRIS_PROPTEST_CASES=5000` and the recorded
  seeds. Each saved failing fuse also succeeds in its recorded pose and
  agrees with its closed-form volume. For both chained draws, the second
  fuse also builds after native read-back of the first.
  [Replay and fixture evidence](../../../tests/fixtures/regression/tangent-boss-arrangements.md)
- The 11-30 Nightly on `d2a8cda2` repeats the bar-end dangling section
  on f9 in `fuse(bar, boss)`, chunk 277 from
  `junit-blend-seam-high+ops-rest`. The radius-1 boss centre is
  `1.262198656166e-4` inboard of the bar's side. The same seed, chunk
  and 5000-case count pass the focused `tangency_prop` replay on
  `6bd8932d` and `263156f1`.
- [ADR-0123](../../adr/0123-preserve-a-cap-crossing-at-an-interior-tangency.md)
  restores the cap crossing when the tangent pave lies inside the
  cylinder's written chart. The saved posed chain builds both fuses
  through native read-back. Both results pass Full with zero unchecked
  rows, agree with their reference measures and pass the provenance
  audit. The bare-bar reduction shows the same incidence. The imprinted
  cap control exercises the repair with a circular trim left by the
  first boss.
- On the C16 candidate `73b53a94603adf89b30ce2b1085306949dc48339`,
  boss chunks 280, 311, 421, 123, 223, 107, 592, 233, 359, 617 and 277
  and bore chunks 300 and 444 pass with their original Nightly seeds
  and `ARRIS_PROPTEST_CASES=5000`. The focused corpus passes with the
  oracle cache disabled. The live and read-back second fuse write
  identical native bytes. Budget and caller-poll interruption each
  restore the input bytes. The operation-wide cancellation check
  passes with the recorded step counts.
  [Fixture and replay evidence](../../../tests/fixtures/regression/tangent-boss-arrangements.md#c16-candidate-replay)
- Dec 4 `junit-blend-seam-high+ops-rest`: chunk 201 fails in
  `fuse(bar, boss)` with a dangling section on `f16`. The one posed boss
  has radius `2.241910904048649` and sits `0.0010083533107403` inboard
  of the bar side. The same shrunk case and fault reproduce on
  `79b3db61`. Chunk 423 fails on `f28` in `cut(bored, column)` in the
  artifact, with bore radius 0.4 and turn `4.7123621497121935`, and
  passes on `79b3db61`. Replay both with the Dec 4 seed, 5000 cases and
  the exact `tangency_prop` filters above.
- Dec 5 `junit-blend-seam-high+ops-rest`: bore chunk 206 fails
  `cut(bored, column)` with a dangling section on `f29` at radius 0.4
  and turn `3.141323315462728`. The exact
  `a_column_tangent_to_a_bore_matches_its_closed_forms` replay with
  the Dec 5 seed and 5000 cases passes on `5eaa8c17`.
  [Property job](https://github.com/arris-labs/arris/actions/runs/47510597776/job/145644747033)
- Dec 6 `junit-blend-seam-high+ops-rest`: on `e46b0d79`, bore chunk
  458 passes and boss chunk 387 reproduces the first-fuse dangling
  section on `f16`. The latter shrinks to a posed first boss of radius
  1 at across `-3.2313688445335114` on a bar of half-width
  `3.232120732684979`. Replay with the Dec 6 seed, 5000 cases and
  the exact `tangency_prop` test filters above.
  [Property job](https://github.com/arris-labs/arris/actions/runs/47637956723/job/146045440716)
- Dec 7 `junit-blend-seam-high+ops-rest` retains two shrunk draws:
  `a_column_tangent_to_a_bore_matches_its_closed_forms` chunk 22
  refuses the cut on dangling section `f27` (bore radius 0.4, turn
  `6.28297426751867`), and
  `a_bar_with_bosses_tangent_to_its_ends_matches_its_closed_forms`
  chunk 253 refuses the second fuse on `f22` (bar half-width
  `1.5619323485112933`, second boss across `-1.5604802217762583`).
  Use the Dec 7 seed and 5000 cases with those exact `tangency_prop` tests.
- State: measured for the split, section and multi-tool reports, which
  still need independent reductions. Passing tangent-boss and
  tangent-bore fixtures from C16 are in `boolean/`. The Dec 4
  first-boss draw remains open and needs a reduction.

## split-sides-differ-from-the-body-by-1e-8

- What: the two sides of a split do not add up to the body (or fused, return it) within the property's bound: volume `137.24890858034738` against `137.24890677390906` (1.3e-8 relative), `92.18650840929413` against `92.18650763835187` (8e-9), and an area `44.072387211050064` against `44.07238750630362` (7e-9).
- Where: `the_sides_add_up_to_the_body::shard_1`, `the_sides_fused_are_the_body::shard_1`, `a_reversed_plane_turns_the_sheet::shard_1` (`crates/arris-ops/tests/split_prop.rs:236`).
- Seen: runs 40469593843 (10-27, area), 40842304608 (10-29, fused volume), 41611704820 (11-03, both volumes), commits `83b4152d` and `bbcea937`; 11-03 seed `5078719ef4595b8e11268bd4e2f6ee8e06947062f001f3e0e3c472c2a34fff81`, 5000 cases; and 11-10 (run 42771888324, commit `148e0bfa`, seed `146a623ac4a8012181e40b52ebd863a16cb1f15e5f3c8cbb3699e78c13516055`, job 129681410953): `the_sides_fused_are_the_body`, fused volume `777.4528383997541` against `777.4528420883281` (4e-6 absolute, 5e-9 relative) at `split_prop.rs:236`. Reconciled at C12 close: `a_reversed_plane_turns_the_sheet` area 38.17746939497706 against 38.17746957138968 (11-11, run 42994822093, chunk 92) and 15.860802020619927 against 15.860802161608358 (11-18, run 44282488347, chunk 96), `split_prop.rs:236`, 4.6e-9 and 8.9e-9 relative.
- C14 checkpoint: 11-30 `junit-boolean-quadric+split` reported two
  known signatures in shard 0. Chunk 140 of
  `a_reversed_plane_turns_the_sheet` reports area `36.213635965306366`
  against `36.213635684556436` (relative gap `7.75e-9`). Chunk 110 of
  `the_sides_fused_are_the_body` reports volume `591.1488295300647`
  against `591.1488245454838` (relative gap `8.43e-9`). Both chunks
  reproduce with identical measurements on `6bd8932d`.
- Dovetail selection: Dec 1 `junit-boolean-quadric+split` repeats the
  known reversed-plane area signature in shard 1, chunk 102.
  The areas are `87.42638128922853` and `87.4263816573626`.
  Replay with the Dec 1 seed, `ARRIS_PROPTEST_CASES=5000`,
  `ARRIS_PROPTEST_CHUNK=102` and
  `cargo nextest run -p arris-ops --test split_prop -E 'test(=a_reversed_plane_turns_the_sheet::shard_1)'`.
- Reproduce: use the 11-30 seed, case count and either chunk with
  `cargo nextest run -p arris-ops --test split_prop -E 'test(/^(a_reversed_plane_turns_the_sheet|the_sides_fused_are_the_body)::shard_0$/)'`.
  The 11-10 fused-volume draw uses its seed above, chunk 122 and
  `test(/the_sides_fused_are_the_body/)`.
- Evidence: the three differences are of one size, 7e-9 to 1.3e-8, near the walked blends' measure error (`mass-properties-of-a-thick-torus-inertia` and the fit tolerance), not a missing face.
- State: measured.
- The fix is: shrink to a fixture and decide whether the bound or the measure of a NURBS face (the surface grid) is at fault.

## differential-multi-tool-disagreements

- What: the multi-tool differential finds one disagreement with Open CASCADE almost every night: counts (Arris two vertices and two edges more: case 594 of 10-28, `38/57/23` against `36/55/23`; case 576 of 10-30, `42/63/25` against `40/61/25`; case 598 of 11-03, `118/177/65` against `117/176/65`), a volume (case 90 of 10-24: 1.0e-4 relative, `393.95399` against `393.91428`; case 872 of 10-26: 1.0e-5 relative), or Open CASCADE records no solid and Arris builds one (case 230 of 10-22, case 560 of 10-29).
- Where: `arris_and_the_oracle_agree_on_multi_tool_booleans` (and `arris_and_the_oracle_agree_on_drawn_recipes` on 10-26), `crates/arris/tests/differential.rs:82`/`:19`.
- Seen: seven nightlies, runs 39741382716, 40073513937, 40287906018, 40657209795, 40842304608, 41027790791, 41611704820 (10-22, 10-24, 10-26, 10-28, 10-29, 10-30, 11-03); 1000 cases; seeds `06e45b4d…` (10-22), `fe6225c1ad164429bd7e859f969988ee04d71f0f58f18274bb4ce4fb20077e53` (10-24), `bf044a2c29d5517b948859ab76ed6188b3229b18cca50d6f512f47e34cefa2bc` (10-26), `58beca76ab87ec9701346cceaabd6bd8c4a439e3743d30395910ba1de3631845` (10-28), `5ef2d8c8a905e88171c9291a4a8a70c6024e770c24466438bc20edeff4becc96` (10-29), `c9c37f3f041ea4694d0764b4b1dbf3d53551e7be57c4a4823ed2b6981db13c90` (10-30), `5078719ef4595b8e11268bd4e2f6ee8e06947062f001f3e0e3c472c2a34fff81` (11-03). Reconciled at C12 close: also 11-12 (run 43194870920, seed `c0fbeb5078d4b7e20262d61a0442100c3c13b6405d3436bb319a3cc96a2baa52`: `arris_and_the_oracle_agree_on_drawn_recipes` `Disagree(counts)` and the multi-tool `Disagree(measure)`) and 11-21 (run 44891309220, seed `82f092903953279ea0c40b5afd8d0b2a07b20e89fb811fc07bdd1596b1ce6ccd`: `arris_and_the_oracle_agree_on_drawn_recipes` `Disagree(counts)`, one of 1000). The drawn-recipes signature is not in `tools/nightly-known.txt`, so the job is red.
- C13 selection: Known signatures in 11-24 `junit-boolean-crossing+workspace-rest` ×1, `junit-differential` ×1. The 11-24 differential artifact records `Disagree(counts)` on multi-tool case 26 (29 vertices/44 edges versus 21/35) and drawn recipe 860 (12/18 versus 11/17).
- C16 checkpoint: Dec 3 case 324 reports 51 vertices and 79 edges
  against 45 and 73. The shrunk recipe in `junit-differential` reports
  49 vertices and 76 edges against 43 and 70, with 34 faces and 35
  loops on both sides. Extract that recipe and run `corpus::build` and
  a Full check. `bc07c586` reproduces the shrunk Arris counts with zero
  unchecked rows.
- Dec 6 `junit-differential` reports multi-tool case 44 and drawn
  recipe 429. Extract each printed shrunk recipe and replay with
  `differential::judge` and cache-off pinned Open CASCADE expectations.
  On `e46b0d79`, both repeat `Disagree(counts)`: case 44 has 56 vertices
  and 85 edges versus 50 and 79, and case 429 has 17 and 29 versus
  16 and 28. Face and loop counts agree in each pair.
  [Differential job](https://github.com/arris-labs/arris/actions/runs/47637956723/job/146045440511)
- Reproduce: `ARRIS_PROPTEST_SEED=c9c37f3f041ea4694d0764b4b1dbf3d53551e7be57c4a4823ed2b6981db13c90 ARRIS_DIFF_CASES=1000 cargo nextest run -p arris --test differential --no-capture` (an hour; the failure prints the shrunk recipe, case 576 shrinks to 14/21/9 against 12/19/9).
- Evidence: three of the five counts failures are +2 vertices and +2 edges at equal faces and loops; `regression/revolve-cut-many-box-extrusion-counts-differ` is the +1 vertex form. Not committed as fixtures.
- Dec 7 `junit-differential` case 793 reports `Disagree(counts)`.
  The retained shrunk recipe gives 38 vertices, 57 edges, 24 faces and
  25 loops against 30, 50, 24 and 24. Replay the artifact recipe with
  `differential::judge` and cache-off pinned Open CASCADE expectations.
- State: measured.
- The fix is: commit the shrunk case 576 and case 598 as `regression/` fixtures; the extra vertices look like a point of the section Open CASCADE merges.
