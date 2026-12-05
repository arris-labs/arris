# BenchCAD wing fillet at the base of a tapered hub

The source is BenchCAD `code_gen` at revision
`5919f578ab09ec283603a082fab07c7639ab56eb` (CC-BY-4.0).
The fixture rebuilds the one-wing reduction from the
[Gym revision](https://github.com/arris-labs/arris-gym/tree/589b500894f398a6bff98b58f9506e1aa216772c/tests/fixtures/regression/cq-wing-nut-bore-fillet-corner).
The Rust corpus calls the public fillet on the bored solid.
The probes distinguish material removed at the root, the surviving wing
and the open bore.

## Baseline

Arris `5cbf3491451ac10c62c2190d2ee5227aa0893017` built all four
pre-fillet solids. Each passed Full with zero violations and zero unchecked
rows before and after native STEP read-back. The full programs' hashes match
the pinned Gym oracle rows. The reductions' hashes match their own pinned
`oracle.json` records.

| Pinned program | Radius | Arris first fillet refusal | Pinned Open CASCADE |
| --- | ---: | --- | --- |
| `cq-wing-nut-bore-fillet-corner` | 0.443 | `BlendVertexBlend` at `+e32, +e33, +v20` | Valid, one solid |
| `wing_nut_000008_s20260505` | 0.443 | `BlendVertexBlend` at `+e29, +e30, +v18` | Valid, one solid |
| `cq-wing-fillet-missing-trim-edge` | 0.61 | `OpInternalError`, the corner edge through the trim point was not found | `Geom_TrimmedCurve::parameters out of range` |
| `wing_nut_016440_s20260505` | 0.61 | Same missing trim edge | Invalid solid |

The Rust recipe independently reproduces `BlendVertexBlend` at
`+e29, +e30, +v18`. To inspect its one-wing Gym counterpart, run the
reduction up through `hub.union(wing).cut(bore)` and export that solid
in both kernels. Use
`cargo run -p arris-debug --example inspect_step -- operand.step wing-operand`
on each export and on the oracle's filleted solid. Gym's `edges("|Y")`
selects the same lines as the five point selections in the Rust recipe.

The valid reduction has a horizontal base and top, a coaxial conical
hub and a cylindrical bore. The wing has side planes at `y = ±0.583`,
inclined lower and upper planes and a cylindrical outer tip. The cap
tangency at `(7, 0, 0)` divides the lower selected line into two ranges
`y ∈ [0, 0.583]` and `y ∈ [−0.583, 0]`. Both have the inclined lower
face as one support. Each has a different triangular base sliver as its
other support, with both slivers in `z = 0`. The two non-selected arcs
at that vertex each separate one sliver from the same hub base face.
The arcs have radius 7 and span mirrored angles from zero to
0.08338230144837 radians. Their outer endpoints at
`(6.975679966856, ±0.583, 0)` lie on the cone. The other three selected
lines span `[−0.583, 0.583]` at `(x, z) = (5.5, 8), (17.5, 10.5),
(12.25, 16)`, respectively. The full valid program has the reflected
wing and a second instance of the same lower root.

At the four-edge vertex, `vertex_joins` sees one shared face, so the
four-edge rule of `tangent_vertex` in ADR-0039 does not apply.
`make_stripes` builds two plane–plane round stripes. `join_blends`
dispatches to `miter`, and `read_miter` refuses because there are two
non-selected edges at the vertex. The original source windows end at
`y = 0` on both stripes. The radius and the cross-section, an arc of
one cylinder in each case, agree.

The missing-trim reduction has wing sides at `y = ±0.744` and an upper
transverse line at `(x,z) = (−6.25,10)`. The upper line is split at
`y = ±0.5248656971073` by the top cone rim. The central line piece
separates the top face from the inclined wing plane. The two outer
pieces have the inclined plane and separate coplanar slivers. The other
selected lines cross the wing at `(−13.75,20), (−19.5,11.5), (−8,0)` in
`(x,z)`, with the last also split at `y = 0`. At the first failure
`ends::cut_corner` tries `(−5.945, 0.5248656971073, 10)` on the top
rim. Its projection is in the candidate circular edge's range
`[3.0226902331044, 3.0578107272993]` at `3.0535340602968` radians,
with a gap of `0.3038755877579` against edge tolerance `1e−7`. The full
`016440` program reaches the same trim point and projection.

## Upper wing trim refusal

The two selected line pieces meet at the three-edge vertex where the
cap rim crosses the transverse line. The tangent junction brings both
cylindrical stripes to a common section there. Its cap contact is on
the line `x = −6.25 + 0.61/2 = −5.945` at `z = 10`. The half-angle
tangent is 1/2 from the 3–4–5 section of the inclined support against
the cap. The junction meets this line at the split ordinate
`y = sqrt(6.272² − 6.25²) = 0.5248656971073`.

The circular rim has radius 6.272, with the candidate arc bounded by
the split and the wing wall at `y = 0.744`. The contact line meets the
supporting circle only at `|y| = sqrt(6.272² − 5.945²) = 1.9987393526921`.
Even at the wall the contact line is 0.2806261174919 units radially
inside the circle. The projection in the baseline has a positive
retained angular interval toward the wing wall of 0.0308438271924,
but its residual exceeds the edge tolerance. Sliding the junction
along the stripe within the wing cannot make this trim.

The [Rust recipe](../benchcad-wing-fillet-missing-trim/fixture.json)
calls the public fillet and expects `BlendTooLarge`. Its focused test
checks the projected range, the clearance, the identities of the two
named edges and the unchanged operand after the refusal. Open CASCADE
8.0.1's recipe replay with same-domain cleanup returns a shape that
fails `BRepCheck_Analyzer`. The recipe without cleanup returns a shape
passing that checker, so the diagnostic applies to the bounded junction
trim and leaves other constructions open.

With the candidate wheel installed in the locked Gym environment,
run `.venv/bin/python -m pytest --runxfail tests/test_loft_replay_regressions.py
-k wing_corner_fillet`. The strict regression passes. Replay the missing
trim reduction's `oracle.py` and the full `wing_nut_016440_s20260505`
program through Gym's `run_many` in the `cq` dialect, checking their
SHA-256 values against the pinned records. Both return
`OpDegenerateError` on `+e38, +e26` in the candidate replay. The first
entity is the central upper selected line and the second is the top
rim arc on the positive-`Y` side.

## Construction at the lower root

The two lower stripes lie on one cylinder. Continue that cylinder into
the hub cap beyond the wing sides and trim it against the cone there.
The oracle has one cylindrical face through the middle of the wing,
two cylinder–cone branches and two wing side arcs. The cone section is
transverse, because the cone normal has a nonzero component along the
cylinder axis on both branches. The construction consumes the cap slivers
and their arcs. It trims the cap, including the partition edges where they
cross the longer contact line, and retains the cone away from the new
boundary. The far contact stays on the lower inclined wing plane.

In coordinates of the valid reduction, let `R = 7` be the hub base radius,
`k = 0.091` its taper, `w = 0.583` the wing half-width, `r = 0.443`
the fillet radius and `β = π/4` the angle between the plane contacts.
The cylinder axis is a line parallel to `Y` at
`x_c = R − r tan(β/2), z_c = r`. In its section from the cap
(`u = 0`) to the inclined plane (`u = β`),

```text
x(u) = x_c + r sin u
z(u) = r (1 − cos u)
D(u) = (R − k z(u))² − x(u)²
y(u) = ±sqrt(D(u))
```

The measured domain has `x_c > 0`, `k ≥ 0`,
`0 < β < π/2` and `R − k z(u) > 0` on the band.
Thus `D` decreases across the band. With
`D(0) > w² > D(β)` there is one wing-wall root `u_w ∈ (0, β)`
on each side and `D ≥ w² > 0` over the cone trims `[0, u_w]`.
The remaining side arcs occupy `[u_w, β]`. Use the formulas only
where both cone trims and their endpoints stay on the retained cone,
cap and wing walls, clear of the bore and the other trims. The operand
ranges and tolerances determine those clearances.

At the pinned radius, `x_c = 6.81650339186872` and the cap contact
runs from `y = −1.59225673452564` to `+1.59225673452564` at
`z = 0`. The inclined plane contact is 1.166 units long.
`u_w = 0.36122646772336` places the triple points at
`(6.97306925603974, ±0.583, 0.02858941835858)`.
The wing side arcs each retain 0.18790806118362 units, the cone
sections each run for about 1.02271945 units, and the cone's base
rim retains its long arc of 40.76966252623454 units.

On 257 samples per branch of the pinned Open CASCADE 7.9.3
in-memory result, the 3D boundaries lie within `3.94e−8` of the
closed-form branch at the same cylinder angle. Surface residuals are
at most `1.61e−8` on the cylinder and `1.87e−9` on the cone.
The fitted curves' pcurves agree with the 3D edges within `1.97e−8`
on the cylinder and `1.99e−9` on the cone. Both fits are within
the edge tolerance of `1e−7`. The cylinder is the exact analytic
rolling-ball surface, so it and these section curves do not need a
second-oracle measure record under ADR-0073.

## Trim reach and representation controls

The cap contact first reaches the wings at
`r = (R − sqrt(R² − w²)) / tan(β/2) = 0.05871375385294`
before the tolerance allowance. The radii 0.3 and 0.6 have cap contact
half-lengths of 1.31310905990103 and 1.84868269014523. Both clear the
wing side at 0.583 and retain a wing wall arc. The
[drilled variants](../benchcad-wing-fillet-corner-drill/expected.json)
exercise a follow-on through cut in the wing. Each matches its own Open
CASCADE measures and probes and has genus two. Both filleted operands and
both drilled results pass Full, and the drilled results pass again after
native read-back with their provenance preserved.

The radius 0.04 has a cap contact half-length of 0.48133676187107.
This radius gives no interior wall crossing because the cap
contact already falls short of both walls.
[Open CASCADE builds this case](../benchcad-wing-fillet-corner-short-reach/expected.json).
Arris returns `BlendReason::TooLarge` with a selected half-edge, the split
vertex and the cone face, and the operand model bytes are unchanged.

The original oracle record also checks the result of a rotated and
translated operand with the selection order reversed, after undoing the
pose. A separate input shifts the cone and cylindrical supports' pcurves
by their periods and doubles one sliver's tolerance with the associated
edge and vertex tolerances. The input and result pass Full, and the
result agrees with the same oracle. The wall-crossing test exercises
both convergence at the model angular tolerance and the solver's
53-refinement limit when the demanded bracket is smaller than the
floating-point spacing of adjacent angles.

## Oracle record and cohort

The pinned Gym reduction has volume 961.2192354949308, area
928.1899523460119, centroid `(1.3048845457926748, 0, 4.418092714013653)`
and bounds from `(−7.0000001, −7.0000001, −1e−7)` to
`(17.505685298777024, 7.0000001, 15.99575132110361)`. Its result has
22 vertices, 33 edges and 13 faces. The corpus oracle runs Open CASCADE
8.0.1 and reproduces the same bounds, with absolute differences
`3.40e−8` in volume, `1.44e−8` in area and `2.02e−10` in centroid
distance. Its upper cap retains the two old wing-root points at
`(5.5, ±0.583, 8)`, splitting the two straight boundary edges there.
This gives 24 vertices, 35 edges and the same 13 faces. Same-domain
cleanup before the oracle fillet reproduces CadQuery's treatment of
the operand and lets both lower edge probes name the one whole edge.
The corpus recipe keeps the split plane faces on the Arris operand.

Arris keeps the two coplanar pieces of each cap. The four partition
edges add four splits of the bore rim and two splits of the lower
fillet's cap contact. Both kernels keep the two upper wing-root
vertices in the corpus recipe. These conventions give Arris 30
vertices, 45 edges, 15 faces and 15 loops for the same genus-one solid.
The fitted branches and their two pcurves are each checked against the
closed-form geometry and its supports across 257 points. The shortened
cone rim keeps the measured 40.76966252623454 units.

From the Arris root, regenerate the expected data and run the corpus
fixture and the provenance and native read-back check.

```sh
fixture=tests/fixtures/blend/benchcad-wing-fillet-corner
uv run --project tools/oracle tools/oracle/expected.py "$fixture"
ARRIS_ORACLE_CACHE=off cargo nextest run --profile fast -p arris --test corpus \
  -E 'test(/benchcad_wing_fillet_corner|wing_fillet_corner_provenance/)'
```

The pinned valid programs replayed in the locked Gym sources on the
candidate wheel. Each gives one solid and agrees under Gym ADR-0005.
Full reports zero violations and zero unchecked rows both on the
original model before export and on a fresh model after native read-back.

| Program | Arris volume | Arris area | Relative volume delta | Relative area delta | Maximum bounds delta |
| --- | ---: | ---: | ---: | ---: | ---: |
| `cq-wing-nut-bore-fillet-corner` | 961.2192357641401 | 928.1899524593451 | 2.80e−10 | 1.22e−10 | 2.00e−7 |
| `wing_nut_000008_s20260505` | 1071.9298872301017 | 1147.4082105251418 | 1.89e−10 | 8.56e−11 | 2.00e−7 |

Replay the unmodified programs with Gym's `run_many` in the `cq` dialect.
Compare each result with the pinned reduction's `oracle.json` or the
stem's report in the pinned BenchCAD archive using `fidelity.compare`.
Read back `result.body.data` with `Model.read_body` and check at Full.
The reduction's pinned `expected.json` only supplies a solid count for
the strict regression. The pinned pytest helper accesses the volume
after the kernel succeeds and raises `KeyError`. Supplying the four
pinned measures from the reduction's oracle record, with its one shell
and genus one from the axial bore, lets the same pytest assertion pass
on all five runs.

[cohort.tsv](cohort.tsv) records the historical role and pinned program hash
for every one of the 171 wing-nut programs. It has 114 target refusals,
44 agreements, 12 invalid-oracle controls with the same refusal and the
separate missing-trim case. Regenerate it with the pinned Gym oracle archive
and the full [historical replay table](https://github.com/arris-labs/arris-gym/blob/589b500894f398a6bff98b58f9506e1aa216772c/tests/fixtures/c2/benchcad/loft-replay/diagnosis.md)
whose canonical digest is
`e0ffad652b48c94541d96ef30e1606b15851991c4886598710561e087ccb0feb`.
For the 13 invalid oracle rows, the pinned replay verdicts identify their
respective reductions. From the Arris root, with `gym` pointing to the
locked Gym checkout and `historical` to its replay's `fidelity.json.gz`,

```sh
python3 "$fixture/cohort.py" "$gym/tests/fixtures/c2/benchcad/oracle.jsonl.gz" \
  "$historical" | diff - "$fixture/cohort.tsv"
awk -F '\t' 'NR > 1 {print $1}' "$fixture/cohort.tsv" > wing-nut.stems
awk -F '\t' '$3 == "target" {print $1}' "$fixture/cohort.tsv" > wing-nut-target.stems
sha256sum wing-nut.stems wing-nut-target.stems
```

The LF-delimited lists hash to
`49ed6a28dd373fdac29c5f9d4291e80e5a9ef11760662e0e2c038cc3024fb6ba`
and `586b62706d797fed1e7dc8940323ab796d2d03358a1a89caf09744c24e79a769`,
respectively.

## Upper contacts crossing the cap partition

[The single-arc reduction](../benchcad-wing-fillet-contact-single-rim/fixture.json)
comes from `wing_nut_000218_s20260505`. The rim has radius 2.88, the
half-width is 0.528 and the selected fillet radius is 0.253. The translated
upper contact crosses one smooth rim arc at ordinates ±0.34071244.
[The seam-split reduction](../benchcad-wing-fillet-contact-split-rim/fixture.json)
comes from `wing_nut_008338_s20260505`. The corresponding radii and half-width
are 3.87, 0.282 and 0.428, and the crossings are at ordinates ±0.38739495.
Each reduction keeps one wing and selects only its upper edge. The original
line sits outside the cap circle, and both crossings lie strictly inside
the wall ordinates. Each retained cap piece closes along a wall, a short
rim arc and the portion of the contact beside the wall. The neighboring
cap takes the middle contact. The two focused corpus tests hold the
volumes, areas, centroids and classification probes to Open CASCADE. The
provenance test holds both cap pieces and the retained rim arcs to their
source entities and checks the native read-back at Full.

The single-arc oracle's plain STEP gives a named `gap past the cap`
refusal on read-back. The live oracle, the Arris native result and Open
CASCADE's reading of the Arris STEP provide the measure and probe checks
for that fixture.
