# Consumer replays

The [backlog findings](../../BACKLOG.md#findings) give current state.
Use the [Nightly records](nightly-runs.md) for shared run IDs, seeds and case counts.

## cad-recode-sketch-contacts-after-the-bottom-edge-cut-audit

- Seen: the [C13 bottom-edge slice](../../../tests/fixtures/boolean/tangent-sketch-cut-from-bottom/README.md#bottom-edge-cut-replay). The
  [prefix audit](../../../tests/fixtures/boolean/tangent-sketch-cut-from-bottom/README.md#cad-recode-prefix-audit)
  gives the first refusing calls, original program hashes and oracle
  prefix records on the pinned wheel.
- Reproduce: replay the exact refusals for stems `71` and `317` using the
  candidate-wheel recipe and prefix procedure in the audit.
- The C13 wheel at `282761c2` and the C14 checkpoint wheel at
  `263156f1` build and agree with the pinned oracle on `47`, `322` and
  `791`. The other four rows still refuse with `OpDegenerateError`.
- In the prefix audit, `71` and `366` refuse during an interference
  query for a subtractive sketch region. The oracle's `71` shell has a
  four-use edge with nonparallel incident normals. The `366` oracle
  shell has two uses per edge throughout.
- The `394` prefix originally refused on an interference query. Its
  oracle has two shells sharing a ruling with two uses in each shell.
- `317` refuses at the second union with `NonManifold` naming `+v44`
  and `+v45`. Both operands build in isolation. The oracle's larger
  result shell has three three-use edges and one four-use edge around
  the cylinder in the square hole. The three odd counts include
  internal cylinder trim uses, each of which resolves into two
  oriented boundary uses.
- In the C16 checkpoint table on `bc07c586`, all four returned
  `OpDegenerateError`.
- At the Dec 6 selection, the `a2a9a327` wheel
  (`81dcf0b2681c54f6ccde9990f940149f1717d14a297df128260c0fd4c8350800`)
  repeats `TangentContact` in stem `366`: `+f2`, `+e2`, `+f6` in the
  isolated prefix and `+f5`, `+e5`, `+f9` in the complete program.
  The prefix program hash is
  `ca00ac4cd24282e2a13537df66839d743fea91e9b4df7253337a7d264c34654d`.
  The pinned Gym oracle reproduces both STEP hashes and measures. It
  also measures a shared volume of `149.08888333824103` when intersecting
  the isolated disc prism with the extended polygon prism used by the
  sketch query. The common's STEP hash is
  `608767ca6bf0741f20b886158e61a37984b00f7a0e89208279f9576196d289e0`.
- State: stem `366` is an agreement. A shared common block represents
  the cylinder seam and planar corner once. The common, cut and final
  union agree with Open CASCADE and pass Full after native read-back.
  [Fixture and replay evidence](../../../tests/fixtures/boolean/cad-recode-sketch-contact-366/README.md#acceptance-replay)
- At 394 selection the 366 retirement wheel at `0aff9ab9` repeats
  `TangentContact` in the full replay (`+f11`, `+e19`, `+f17`) and in
  the isolated right-hand extrusion (`+f2`, `+e4`, `+f8`).
  Isolate the call at `3:127–261` as `r` with the first two lines
  and a trailing newline. Its program SHA-256 is
  `a99f343cde6b0e61c76464dbbf3c487eac1942f2fe36e1f1156e93c7d10671a3`.
  The pinned Gym oracle reproduces the audited prefix STEP hash and
  measures volume `6291.0755638739565`, area `3238.5455969526984`,
  centroid `(23.735502632151924, 6.510261862518677, 4.000000000000001)`
  and bounds `[(14.187871218802542, -3.612128781197426, -9),
  (34.81212878119738, 18.207106781186546, 17)]`. The pinned full
  oracle row has four solids, 19 faces, volume `15755.942581490403`,
  and STEP SHA-256
  `6b784521efa6a0f484b00dd5b8ad0394da0a61a5b13a0d9201035e47eb8aff21`.
  [Prefix audit](../../../tests/fixtures/boolean/tangent-sketch-cut-from-bottom/README.md#cad-recode-prefix-audit) ·
  [Wheel and baseline](../../../tests/fixtures/boolean/cad-recode-sketch-contact-366/README.md#acceptance-replay)
- State: stem `394` is an agreement. A scoped common block lets the
  interference query measure the shared volume and the cut keep two
  touching lumps. The common, cut prefix and full stem pass Full after
  native read-back.
  [Fixture and replay evidence](../../../tests/fixtures/boolean/cad-recode-sketch-contact-394/README.md#acceptance-replay)
- At stem 71 selection, the 394 retirement wheel on `78159b3e`
  repeats `TangentContact (+f12, +e49, +f23)` in both the full
  program and the isolated prefix through the second sketch region.
  The prefix program SHA-256 is
  `4750723adfcf7fb43d9fd44836d55e63571114c44508a3fb4d37cf35107e8c31`.
  The pinned Gym oracle reproduces the audited prefix STEP hash.
  The prefix measures volume `169356.34139579334`, area
  `35766.00553001142`, centroid `(-6.80382195698734, -15.054990318030251, -0.5)`
  and bounds `[(-44, -50, -29), (44, 28, 28)]`.
  The full oracle has two solids and 38 faces, volume `178400.76176622068`,
  area `39602.78996646768`, centroid
  `(-6.154703943248971, -11.996231805967518, -0.5)` and bounds
  `[(-44, -50, -29), (44, 50, 28)]`. Its STEP SHA-256 is
  `cb05228937e2fc040645ebb21159668371e84096e1d7c38ccb21239a718f54d2`.
- Stem `71` now passes interference and common. The common matches
  Open CASCADE and passes Full live and after native read-back. The exact
  cut returns `NonManifold (+e49)` under S2 because its two material
  sectors reconnect through each cap in one lump. Supporting the exact
  cut requires a separate Solid contract decision.
  [Captured pair and independent oracle](../../../tests/fixtures/regression/cad-recode-sketch-contact-71/README.md)
- At 317 selection, the reviewed 71 wheel's fidelity row still names
  `+v44` and `+v45` in the same `OpDegenerateError`. The pinned full
  oracle has two solids and 49 faces, volume `69415.29031094382`,
  area `17525.970642851917` and normalized STEP data SHA-256
  `6820d690f7944d55736e5a34dffc89b9a65314e1a809c20a01f7c7de7e8e4a17`.
  [71 replay baseline](../../../tests/fixtures/regression/cad-recode-sketch-contact-71/README.md#acceptance-replay)
- State: the exact stem `317` union preserves its typed refusal in
  `inherited_contact`. The bridge puts the plate rim and pin seam in one
  lump. Ordinary edges keep the boundary connected with the four
  contact rulings removed from face adjacency. The reconstructed
  boundary violates S2 at each ruling, and the links at opposite ends
  require different pairings. Both signed radius offsets build and
  pass Full. Supporting the exact union requires a Solid contract
  decision.
  [Fixture and replay evidence](../../../tests/fixtures/regression/cad-recode-sketch-contact-317/README.md#acceptance-replay)
- Clarify Python `Model.fuse`'s docstring to cover source edges and
  vertices named by same-lump contact refusals.

## cad-recode-380-oracle-mass-properties-at-the-second-union

- What: The pinned Open CASCADE measurement differs from Arris after
  the second union. Both results build with 32 faces and two pieces.
- Where: CAD-Recode validation stem `380`, program SHA-256
  `ab67e1a7621aa0ed7dd60e4a40d27629d67f90989dd614f6e1a84242a6c407d1`.
- Seen: the [notched arc replay](../../../tests/fixtures/sweep/assemble-notched-arc/README.md#notched-arc-release-wheel-replay) at Arris
  `a48dea105995808ff34d93588776ecfc894b8dbc` and confirmed at
  `af306aec7d43acdc9b7dc276b6598f4149152996` with arris-gym
  `90051d8c7f3f08ebb36f6a6a1c92ac60a042d84e`.
- Reproduce: Run the [C13 candidate-wheel recipe](../../../.agents/skills/close-cycle/SKILL.md#cad-recode-on-the-c13-candidate)
  with a slice containing `380`. Read the program with
  `arris_gym.census.cadrecode.read()`. Replay the first union (omit the
  last `.union(...)`) and the last union's cylinder argument separately
  with the sandbox and `tools/oracle_run.py`'s `run_many`. Both operands
  agree. The mismatch survives removing the intermediate union with the
  disjoint rectangular prism and the `.push([(-1,13)]).circle(1,mode='s')`
  bore from the prism sketch. That two-operand program (using `r = ` and
  a final LF) has SHA-256
  `976d63da1e196bb69a6865010dc38019fb2d471e679931321b7c6302a1ffc085`.
- Evidence: The full result measures volume `76583.00599186412` and area
  `19670.05692438963` in Arris and `76583.02304399748` and
  `19670.0594658019` in the pinned oracle. In the oracle environment,
  measure the CadQuery result shape with the adaptive overloads of
  `BRepGProp.VolumeProperties_s` and `SurfaceProperties_s`, passing
  `1e-10` as the third argument. They return volume
  `76583.00599080056` and area `19670.05692407572`. The relative
  differences from Arris are `1.39e-11` (volume), `1.60e-11` (area)
  and `1.77e-12` (centroid normalized by the bounds diagonal), within the
  existing `1e-9` limits. The adaptive results agree across requested
  precisions `1e-8`, `1e-10` and `1e-12`. Reading the oracle's fresh
  STEP back into Open CASCADE and repeating those measurements also agrees.
- State: measured. The C14 wheel at `6bd8932d` and the C16 checkpoint
  wheel at `bc07c586` build the program. Both comparisons with the
  frozen oracle remain `unclassified`.
- The fix is: validate adaptive integration on the consumer oracle and
  regenerate the affected reference measures.

## benchcad-cross-hole-bounds-on-the-pinned-baseline

- What: the same Arris 0.12.0 baseline records 198 `arris_bug` bounds
  verdicts backed by `cq-cross-hole-bounds`. Both sides build all 198
  programs. The recorded bounds deltas range from `1.3963e-4` to
  `4.7018e-3`, against a `1e-6` comparison limit.
- Seen: 126 clevis pins and 72 shaft collars. The pinned fidelity
  and oracle rows agree on every program hash. For example,
  `clevis_pin_000209_s20260507` has hash
  `bdcb1f751246b206dbc1a46ddd68bfacb084b6fb655032711a9acda7f8dfad34`
  and `shaft_collar_000067_s20260507` has hash
  `ed1e4b4337aa6b15d14813a3ec99f25dc4fa3e306346a952a50fcbebcc4e0023`.
  [Pinned fidelity table][benchcad-c14-pinned-fidelity]
- Reproduce: select fidelity rows whose verdict evidence path is
  `tests/fixtures/regression/cq-cross-hole-bounds` and use their stems
  in `--slice` with the pinned oracle. The consumer reduction gives
  exact bounds `[-2, -2, 0]` to `[2, 2, 2]` for a cross-drilled
  cylinder. [Pinned replay][benchcad-c14-pinned-replay] ·
  [Consumer reduction](https://github.com/arris-labs/arris-gym/tree/1d577e97620336a122099bce4d01f66d7b4abe82/tests/fixtures/regression/cq-cross-hole-bounds)
- C15 opening replay (2026-12-02): Arris `263156f1` and locked
  arris-gym `fe5a8446`. All 198 programs build with hashes matching the
  baseline and oracle. Read each native body back and compare
  `Model.tight_bounds` against the pinned oracle. All 126 clevis pins
  and 72 collars meet the `1e-6` absolute limit, with a maximum delta
  of `1.24e-7`. The historical verdicts used ordinary bounds.
- State: reconciled. The current wheel builds all 198 programs, and
  every body passes Full after native read-back with zero violations
  and zero unchecked rows. Both queries meet the `1e-6` bounds limit.
  The largest tight delta is `+1.236316977681895e-7` on `max_z` of
  `clevis_pin_015960_s20260505`.
  [Replay report](../../../tests/fixtures/query/tight-bounds-cross-hole/report.json)
- Follow-up: measure the 198 residual Gym outcomes with independent
  references matched by stem and source hash. Volume and normalized
  centroid exceed Gym's limits for all 198 programs, and area exceeds
  its limit for 197. Both scoring passes classify all 198 as
  `unclassified`. Four additional collars listed in Gym 0.13.0 are
  outside the historical slice.

[benchcad-c14-pinned-report]: https://github.com/arris-labs/arris-gym/blob/1d577e97620336a122099bce4d01f66d7b4abe82/tests/fixtures/c2/benchcad/arris-report.md
[benchcad-c14-pinned-replay]: https://github.com/arris-labs/arris-gym/tree/1d577e97620336a122099bce4d01f66d7b4abe82/tests/fixtures/c2/benchcad
[benchcad-c14-pinned-fidelity]: https://github.com/arris-labs/arris-gym/blob/1d577e97620336a122099bce4d01f66d7b4abe82/tests/fixtures/c2/benchcad/fidelity.json.gz

## ctc-02-ap242-e2-survey-timeout-and-drill-counts

- What: CTC-02 AP242 e2 sometimes exceeds the survey timeout. When it
  finishes, its first-axis drill returns 643 faces and 1446 edges where
  Open CASCADE returns 649 faces and 1452 edges.
- Where: `nist_ctc_02_asme1_ap242-e2`, solid `#14911[0]`, in the Nightly
  `real-parts` job.
- Seen: Every night from 10-22 to 11-27. C12 confirmed counts failures on
  11-06, 11-07, 11-12, 11-16, 11-17 and 11-20, and no survey report on
  11-03, 11-05, 11-08 to 11-11, 11-13 to 11-15, 11-18, 11-19 and 11-21.
  For C13, the run table above pins the reports. The 11-22, 11-26 and
  11-27 artifacts report the counts disagreement. The 11-23 to 11-25
  artifacts report the survey timeout. Seven other parts are covered by
  existing waits in each of the five reviewed runs. The 11-28 artifact
  repeats the drill counts and the seven waits. Its survey covers
  27 parts and 149 battery stages (142 agree and 7 both refuse).
  The 11-29 artifact reports the survey timeout and the seven waits.
  Its 26 parts have zero kernel-row blockers, with 139 of 146 battery
  stages agreeing and seven where both refuse. The 11-30 artifact
  gives the same timeout, seven waits, part count and battery verdicts.
  The local C14 checkpoint at `263156f1` completed all 27 surveys
  and reproduced the drill counts. Across 153 battery stages,
  146 agree and seven both refuse. The Dec 1 artifact at the same
  commit repeats the drill-count disagreement and those totals
  across 27 parts.
  [Dec 1 Nightly](https://github.com/arris-labs/arris/actions/runs/46724009680)
- Dec 3 [real-parts report](https://github.com/arris-labs/arris/actions/runs/47003281338/job/143901461613)
  records the survey timeout and the seven existing waits. The 26
  finished surveys have zero kernel-row blockers, with 139 agreements
  and seven mutual refusals across 146 stages.
- Dec 4 [real-parts report](https://github.com/arris-labs/arris/actions/runs/47257112183/job/144787076407)
  repeats the drill-count disagreement and the seven waits. Its 27
  surveys give 146 agreements and seven mutual refusals across 153 stages.
- Dec 5 [real-parts report](https://github.com/arris-labs/arris/actions/runs/47510597776/job/145644725924)
  repeats the drill counts and seven waits. Its 27 surveys give 146
  agreements and seven mutual refusals across 153 stages.
- Dec 6 on `f13c1f85` repeats the 1200 s survey timeout and seven waits.
  The 26 completed surveys give 139 agreements and seven mutual
  refusals across 146 stages, with zero kernel-row blockers.
  [Real-parts report](https://github.com/arris-labs/arris/actions/runs/47637956723/job/146045416473)
- The C16 checkpoint candidate `bc07c586` finished all 27 surveys.
  `drill_x` again yields 643 faces and 1446 edges against Open CASCADE's
  649 faces and 1452 edges. The seven named waits remain.
- Reproduce: `ARRIS_ORACLE_CACHE=off tools/real-parts.sh --jobs 4`.
  Read the `real-parts` artifact's `failures.md` and `histogram.md`, or the
  current files of the same name under `target/real-parts/`.
- Evidence: The histogram shows zero parts blocked by a kernel row
  among 27 surveyed on 11-22, 11-26 and 11-27, and among 26 surveyed on
  11-23 to 11-25. The CTC-02 row remains a red job with no
  `tools/real-parts.waits` entry. The backlog's first-axis drill entry
  records the independent classifier samples that place the oracle's
  removed volume at issue.
- Dec 7 finishes all 27 surveys, with 146 agreements and seven mutual
  refusals across 153 battery stages. The unexcluded CTC-02 drill again
  reports 643 faces and 1446 edges against 649 and 1452. Seven named
  waits remain, including the AP203 read at 397.7 s.
- Dec 10 repeats the drill count disagreement and all seven waits.
  Across 27 surveys and 153 battery stages, 146 agree and seven are
  mutual refusals, with zero kernel-row blockers.
  [Dec 10 real-part report](https://github.com/arris-labs/arris/actions/runs/48597705697/job/149334874133)
- State: measured, open. The maintainer closed C11 with this finding
  open on 2026-11-04. The [ignored cylinder-drill reduction](../../../tests/fixtures/regression/nist-ctc-02-ap242-drill-x-nurbs-cylinder/fixture.json)
  gives the candidate for a named exclusion or an exact oracle.

## Torsion spring variants

On 2026-12-17, Arris `c210cded27d8af64b9cb8a42fee3fccd70fe6c49`
(release build, x86-64 Linux) ran the remaining 48 frozen allocation
crashes with [Gym at c9476b1](https://github.com/arris-labs/arris-gym/tree/c9476b1394fdcba2196576f1a3aa933db5daa5d3/tests/fixtures/benchcad-compound-targets).
The [three previously checked springs](../../../tests/fixtures/regression/torsion-spring-interference/README.md#constrained-replay)
are excluded. The question was whether each worker could return a verdict
in 600 s under 512 MiB of address space. All 48 did, in 22.59–64.74 s
with up to 16 concurrent isolated workers. No crashes, timeouts or
compound admissions. These results do not establish the 5 s deadline.

| Gym outcome | Count | Evidence |
| --- | ---: | --- |
| `arris_refusal`, `OpUnsupportedError` | 9 | Five NURBS face/curve pairs and four NURBS curve/cylinder pairs |
| `arris_refusal`, `OpInternalError` | 16 | Fourteen arrangement cycles fail to turn once. Two sections end at a dangling node on f6 |
| `runtime` | 23 | `interference` returns overlap. Gym requires the components to be apart |

The Gridfinity 003403 control returns OK with the frozen native body
hash, bounds and counts. Against the 0.14.0 record, volume changes by
+6.55e−11 mm³, area by +1.82e−12 mm² and each centroid coordinate by
at most 2.44e−13 mm.

### Exact results by export

Use `torsion_spring_<id>_s20260505` except 000581, dated `s20260507`.
The entity pairs below come from the exception messages. Gym's separate
entity lists are empty for these errors.

| Result | IDs |
| --- | --- |
| Unsupported e5/f6 | 000194, 003647, 005163 |
| Unsupported e7/f6 | 013532 |
| Unsupported f0/e5 | 000203, 018592 |
| Unsupported f1/e7, f6/e11, f2/e5 respectively | 000581, 009464, 010743 |
| Cycle on f0 | 001140, 004028, 006241, 006412, 015433 |
| Cycle on f1 | 004115, 006394 |
| Cycle on f2 | 004073, 013325, 015741, 017147, 018707 |
| Cycle on f4 | 006056, 011495 |
| Dangling section on f6 | 004946, 018565 |
| Overlap, common fails Full | 014759 |
| Overlap, common has one unchecked row | 000679, 001572, 003680, 004860, 005938, 006442, 006737, 007242, 008231, 009022, 009601, 009836, 011420, 013294, 013870, 014861, 016108, 016374, 017372, 017852, 017930, 019222 |

### Check the returned geometry

On the 23 overlap rows only, run `Model.common` on the two STEP solids
in file order with a fresh model per export (512 MiB, 180 s per process).
The input checks report no violations, but leave S5 unchecked on at
least one operand per pair. Gym checks `report.ok` here. Of the 23
returned bodies, 22 have zero violations and one unchecked row each.
Their validity remains undecided.

For 014759 the decompressed STEP SHA-256 is
`0619fdf160e14ff34cfb7c6730e3b8157b01822f3a9485bafb587226381b1ba4`.
The first input has one unchecked S5 row and the second is clean.
`common` returns 2.534297467303131 mm³ despite L4 and L5 on f11 and
three unchecked S5 pairs. On fresh inputs `interference` reports overlap
with exactly that volume. Native read-back rejects the result with
`BodyRejectedError` on renumbered f1. There is no outer loop and loop
0 intersects itself. Contain this invalid success first. A valid common
or a named geometric refusal is required. Keep 004860 as a positive
overlap control. Its public interference and common volumes both read
0.07169612753649379 mm³. Neither is an independent volume oracle.

Open CASCADE 8.0.1.0 accepts both input solids in each of the 23 pairs
but returns an empty common in every case. Maximum distance is
8.03e−14 mm or less and each section contains positive-length edges.
This alone would suggest curve contact. To check for shared interior,
write each Arris common to STEP. Use the Open CASCADE volume centroid
of that export only to choose a point. Run `BRepClass3d_SolidClassifier`
at 1e−7 mm on **each original solid** and measure the distance from the
point to each original face with `BRepExtrema_DistShapeShape`. All 46
classifications are In, with minimum face distance above 0.03778 mm.
For 014759 the point is (13.493103395977492, 0.05827095316319044,
130.96998686318716) mm, over 0.05741 mm from both boundaries. This
supports overlap even on 014759. It cannot certify the returned volume
or repair the invalid loop. Keep the empty oracle results as conflicting
evidence. The [015606 reduction](../../../tests/fixtures/regression/torsion-spring-interference/overlap/README.md)
is a comparison for trim crossings. A shared cause is unproven.

### Replay the frozen selection

Use Gym at the pin above with the tested Arris release extension in
`PYTHON`. Check the 0.14.0 `replay.json` SHA-256 and both the decompressed
file hash and the STEP data hash per input. The probe ran one
`Sandbox.read_target` per selected ID. This equivalent serial replay
uses the same 512 MiB default and includes the control.

```bash
bundle=tests/fixtures/benchcad-compound-targets
echo "fc9d9811d32c545068fed9e1477d65295f328968835b1767e6ecd3ff8577c3a5  $bundle/replay.json" | sha256sum --check --strict || exit 1
mapfile -t ids < <(jq -r '.rows[] | select(.target.status == "crash")
  | .reference.record_id | select(test("^torsion_spring_(000709|011508|015606)_") | not)' "$bundle/replay.json")
[[ ${#ids[@]} == 48 ]] || exit 1
args=(--stem gridfinity_bin_003403_s20260505)
for id in "${ids[@]}"; do args+=(--stem "$id"); done
"$PYTHON" tools/benchcad/compound_targets.py replay --bundle "$bundle" \
  --out "$(mktemp -d)/replay" --target-timeout 600 "${args[@]}"
```

For each overlap call `m.read_step(text)` on a fresh `arris.Model()`,
take the two `.solids` entries' bodies as `a, b` and run the checks below.
Use a fresh import for `m.interference(a, b)`. From Arris run the
[OCCT pair script](../../../tests/fixtures/regression/torsion-spring-interference/occt_oracle.py)
with the gzip path and `--step-sha256` set to the **file** hash of the
decompressed STEP, under 45 s and 2 GiB per pair.

```python
body, provenance = m.common(a, b)
report = m.check(body, "full")
print([(v.code, v.entity.index) for v in report.violations], len(report.unchecked))
print(m.mass_properties(body).volume)
arris.Model().read_body(m.write_body(body, provenance))
```

### Split trim containment

On `b689d153`, 014759 returns `OpUnsupportedError` on NURBS face f0
and edge e5 through both public calls. The direct calls and Gym use
the same frozen inputs under 512 MiB. Gym preserves the 004860 overlap
rejection and the public calls preserve its exact volume. Its common
passes the provenance audit and has no Full violations, with one
unchecked S5 live and after native read-back.
[Reproduction, OCCT evidence and replay digests](../../../tests/fixtures/boolean/torsion-spring-common-containment/README.md)

## Spring 001140 and Cadrille 779

On Dec 20, release Arris `f7db8cdc0d267f8231cb7c423c6e0df3e8d9b510`
and Gym `2f0626a56a733decac4deaec9da37a16ab02f434` on x86-64 Linux
reproduced the same f0 cycle error at **different invariants**. Stop
the shared investigation here. Neither call returned a body.

- Spring 001140 returned `OpInternalError` in 28.16 s. The expected
  outcome is a justified interference verdict or a named geometric
  refusal. The actual relation remains unknown. Control 004860 retained
  Gym's overlap rejection in 20.24 s. Both ran within 512 MiB and
  600 s each. Both decompressed STEP hashes match the manifest.
- Cadrille SFT 779 failed the first strict comparison. The fixture
  expects one solid of volume 15,949.745473277442 mm³. Its original
  profile crosses itself. In sketch coordinates the circle through
  (10, −92), (65, −75), (30, −27) has center (40297, −81429)/1294.
  At y = −27 the other root is x = 20887/647 ≈ 32.28284, inside the
  following segment from 30 to 56. Its polar angle 1.53904 lies between
  the via point at −0.34249 and the end at 1.60256 radians. Establish
  how the reference sketch resolves this crossing before requiring
  equivalent construction. The returned internal error remains open.

With the release Python extension built from the pin, run in Gym
using an empty output directory. The strict test runs five variants
with a 60 s deadline each. The scratch environment loaded the local
0.15.0.dev0 extension while Gym recorded installed distribution metadata
0.14.0. Verify the module path separately.

```sh
python -s -P -c 'import arris; print(arris._arris.__file__, arris.__version__)'
python -m pytest --runxfail tests/test_regression.py -k cadrille-sft-779
python tools/benchcad/compound_targets.py replay \
  --bundle tests/fixtures/benchcad-compound-targets --out "$(mktemp -d)/replay" \
  --target-timeout 600 --stem torsion_spring_001140_s20260505 \
  --stem torsion_spring_004860_s20260505
```

For attribution, in a scratch copy log the line, face and surface kind
at each of the six `SplitFault::Turn` constructors in
[pieces.rs](../../../crates/arris-ops/src/boolean/pieces.rs). Log the
incoming half-edge, selected stub and node degree in `next`, and the
cycle and total rotation in `turns`. Rebuild the release extension.

- Import 001140 with `Model.read_step` and call `interference` on the
  two solid bodies in file order under the same limits. On NURBS f0,
  `next(8)` selects `Stub(4)` at degree-three node 5. The trim check
  supplies no specific refusal (line 1379). Trace this node before
  grouping the other thirteen spring cycle errors.
- Run the reduced `program.py` via `Sandbox.run` with dialect `cq`,
  30 s and worker stderr captured. On planar f0, cycle [0,1,2,3,4]
  has five one-sided boundary pieces. Rotation totals 12.566370614358652
  radians, rounding to two turns (line 1440).

## Spring cycle errors on December 21

On Arris `f7db8cdc0d267f8231cb7c423c6e0df3e8d9b510` and Gym
`2f0626a56a733decac4deaec9da37a16ab02f434`, all 14
[cycle variants](#exact-results-by-export) reproduced the recorded
`OpInternalError` on the same face. Direct release calls took 25.22–64.42 s
including STEP import. The [004860 control](../../../tests/fixtures/boolean/torsion-spring-common-containment/README.md)
reported overlap at exactly 0.07169612753649379 mm³. No timeouts or
crashes. These are variants of one interference workflow.

| First failure | Export IDs |
| --- | --- |
| NURBS, outgoing trim shares both section endpoints, degree 3 | 001140, 004115, 006394, 006412, 011495, 013325, 015741, 018707 |
| NURBS, incoming trim shares both endpoints, degree 3 | 004073, 006056, 017147 |
| NURBS, incoming trim shares both endpoints, degree 4 | 015433 |
| Cylinder f0, 16 half-edges with three turns | 004028, 006241 |

In all twelve NURBS cases the clockwise walk selects an incoming
boundary stub. [Arrangement::next](../../../crates/arris-ops/src/boolean/pieces.rs#L1361)
tests that incoming trim for an unpaved crossing. In eight cases
the trim with matching endpoints leaves the node, so the test exits
at the endpoint check. In the other four it already tests the matching
trim without certifying a crossing. The cylinder walks close and fail
the later rotation check. Keep those six separate.

On 001140, section half-edge 8 runs 6 → 5. At node 5 its reverse ray
7 is at 3.2621468383 radians and outgoing e5 at 3.2621483351.
The clockwise predecessor is stub 4, arriving from node 4. The outgoing
trim runs 5 → 6. Evaluating the existing crossing predicate on e5 gives
opposite transverse differences of −2.50635e−8 and +2.58146e−8 at
section parameters 0.02867867146 and 0.08603601439. Both exceed their
local bands in magnitude. The corresponding 3D separations are
1.40178e−7 and 1.44392e−7 mm against 1e−7 mm tolerance.

The same diagnostic returned `Unsupported` for all eight outgoing trims,
naming f0/e5 (001140, 006412), f1/e7 (004115, 006394), f4/e11 (011495)
or f2/e5 (013325, 015741, 018707). Each pair had opposite signs outside
the local bands and both spatial distances exceeded tolerance. The diagnostic
discarded that result. The public calls still returned internal errors.

**Reproduction.** From Gym use the release extension above and verify
each decompressed file against `export.file_sha256` in the bundle manifest.
Run the following as a separate script per table ID and 004860 with
`timeout 600 prlimit --as=536870912 python spring.py ID` (up to 15
concurrent processes, file order, no other targets).

```python
import arris, gzip, sys
path = f"tests/fixtures/benchcad-compound-targets/exports/torsion_spring_{sys.argv[1]}_s20260505.step.gz"
m = arris.Model()
with gzip.open(path, "rt") as source:
    a, b = [s.body for s in m.read_step(source.read()).solids]
result = m.interference(a, b)
print(result.kind, result.volume)
```

Repeat in the scratch build with the Dec 20 logging. In the stub
fallback log the ordered entries, directions, twins and half-edge
endpoints. For the eight matching outgoing uses, log
`self.unpaved_trim_crossing(half, std::iter::once(x))` with `x` the
one-sided outgoing half-edge. In `fitted_trim_crossing` record the
first accepted sample of each sign. Stop at attribution.

**Decision.** Prioritize the eight for containment within this family.
Freeze independent crossing witnesses first and preserve 004860.
The expected gain is an entity-specific refusal. The actual interference
relations and any new Gym admissions remain unproven.

### Outgoing trim containment

The eight outgoing cases now return `OpUnsupportedError` on the original
NURBS face and edge in both public calls under the 512 MiB replay limit.
On 001140 both calls honour two budget-16 interruptions and preserve both
native input serializations through the retries. The 014759 refusal and
004860 overlap remain. The 004860 common volume is
0.07169612753649379 mm³ live and after native read-back, with one unchecked
S5 and no Full violations in either model.
[Ordered reductions, independent witnesses and replay](../../../tests/fixtures/boolean/torsion-spring-outgoing-trim-containment/README.md)
