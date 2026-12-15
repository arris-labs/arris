# December 4–5 split rim fillets

The four historical chunks replay at `f13c1f8513e0f177adc7463d321636e7fc304951`
with the same S5 rows and shrunk inputs as the [December 4 JUnit][dec4]
and [December 5 JUnit][dec5]. The exact tests preserve the printed
quaternions and tool directions, the posed split chart and the first cap
coedge. They replay the cut and fuse on the selected side. A negative
draw also replays the preceding positive side's cut, fuse, fillet,
chamfer, offset and shell. The public radius `0.05` fillet builds for all
four minima and each provenance audit accounts for both deleted rim
arcs, both generated stripes and the modified supports.

Both halves pass Full live and after native read-back on the historical
revision, at the plan's start `1d63e910` and at `13e17fee`. For each draw,
the three revisions produce byte-identical complete models, native
bodies and provenance. The two Dec 4 checker verdicts change after the
historical revision. Each pair's section then returns one exact
isocurve, with zero other branches and zero isolated points. The coedges
of that shared arc have opposite orientations and a spatial tolerance
of `1e-7` on all four draws.

| Draw | Rim | Shared arc and range | Historical live / native S5? | At plan start | After step 3 |
| --- | --- | --- | --- | --- | --- |
| [Dec 4 1/3][case1] | Negative `+e79` | `e244`, `[0, 1.5195277908240643]` | `s16 f118/f119` / `s0 f8/f9` | Clean | Clean |
| [Dec 4 3/100][case2] | Negative `+e38` | `e150`, `[0, 1.3894111583086481]` | `s15 f83/f84` / `s0 f4/f5` | Clean | Clean |
| [Dec 5 0/135][case3] | Positive `+e82` | `e120`, `[0, 1.4869767770319835]` | `s13 f69/f70` / `s0 f10/f11` | Unchecked | Clean |
| [Dec 5 2/131][case4] | Negative `+e46` | `e98`, `[0, 1.0542472151797535]` | `s17 f69/f70` / `s0 f4/f5` | Unchecked | Clean |

Clean means zero violations and zero unchecked rows live and after
native read-back. An unchecked result has the one listed S5 row in
each check and zero violations.

The old Dec 4 NURBS pair sections returned `CrowdedSingularity`. Dec 5
0/135 returns `TubeCircle` on a radius-`0.05` table cylinder against a
walked stripe. The retained shared edge is a circular isocurve of the
stripe at `v = 4.628159403783746`. The squared cylinder residual lies
in `[-3.586e-6, 1.297e-9]` over eight rational Bézier patches, including
the slight extension to cover the spline trim. The cylinder trim lies
on the opposite axial side of the arc, up to rounding. The axial
interval left by both trims is `[-5.26e-12, 3.904e-16]` relative to the arc.
Including the arc fit keeps contact within the `1e-7` edge tolerance.
Full passes live and after native read-back on the same captured bytes
and provenance. The synthetic crossing control puts the extra section
inside the cylinder trim and leaves the pair unchecked. The prior
NURBS crossing control still reports the branch when both trims include
it. [ADR-0145](../../adr/0145-enclose-a-refused-cylinder-section-at-a-shared-arc.md)
states the bound.

## NURBS seam sections

The [Dec 11 control](../split-side-dec11-blends/README.md#fillet-212-witnesses)
finds `e118` by keeping singular descent inside both open charts. Both Dec 4
draws also reach the constrained marcher on the complete supports. The
three retained Dec 4 and 5 sections each have one isocurve, zero other
branches and zero singular points. The maximum measured 3D gaps from
64 samples in each direction use the finite shared arcs.

| Draw | Section chart | Edge | Trace to edge | Edge to trace |
| --- | --- | --- | --- | --- |
| Dec 4 1/3 | Complete | `e244` | `1.3681e-9` | `1.3663e-9` |
| Dec 4 3/100 | Complete | `e150` | `2.2945e-9` | `2.2945e-9` |
| Dec 5 2/131 | Retained | `e98` | `8.2309e-10` | `8.3550e-10` |

Dec 5 2/131 first returns `Unsupported` at the sampled patch-flush
guard. The first patch of `f69`, with `u` in `[0, 0.5]` and `v` in
`[-0.053675174662, -0.036643540319]`, projects all 81 grid samples
onto `f70` at `v` in `[6.229510131648, 6.246541766912]`.
The maximum distance is `5.5860e-9`. The first trim starts at
`v = 0.034879601738` and the other ends at most at
`v = 6.104184186579`. The sampled overlap lies outside both trims,
across a turn of the stock wall. Using the complete charts with the
guard disabled still returns `UnresolvedTurning`.

[ADR-0146](../../adr/0146-retrace-open-nurbs-supports-over-their-trims.md)
confines the second trace to rectangles enclosing both trims. The
patch-flush guard and the rest of the marcher run on those supports.
The Full checker clears the original result live and after native
read-back on byte-identical bodies and provenance. The synthetic
checker control retains its second branch when both trims include it.
Clipping either trim clears the crossing, and retaining the flush
region leaves the pair unchecked. The independent recipe renumbers
the 0/135 pair to `s2g1 f25g1/f40` and the 2/131 pair to `s5g1 f18g1/f19g1`.

## Independent oracle records

Open CASCADE `8.0.1.0.0` and NX v2506 build 9120 each build all four
fillets. Exact Open CASCADE BRepCheck accepts the split sides, the four
in-memory fillets and the unscaled read-back of each NX STEP export.
The three kernels agree on the probes. The negative and positive
centroid probes stay in their respective halves. The selected rim
point is outside each fillet. The recorded centroid comparisons use
the native NX body before export. NX merges one seam on each of the
three circular stock-wall contours, giving one fewer face and two
fewer edges than Arris and Open CASCADE. Both stripes remain on 0/135.

| Draw | Faces / edges, Arris and OCCT | Faces / edges, NX | Arris–NX native centroid gap | Maximum rolling-ball residual, OCCT / NX |
| --- | --- | --- | --- | --- |
| Dec 4 1/3 | 10 / 26 | 9 / 24 | `1.56e-8` | `2.74e-5` / `3.97e-12` |
| Dec 4 3/100 | 6 / 11 | 5 / 9 | `1.84e-8` | `7.27e-6` / `7.35e-12` |
| Dec 5 0/135 | 12 / 29 | 12 / 29 | `5.18e-10` | `3.53e-10` / `1.53e-13` |
| Dec 5 2/131 | 6 / 14 | 5 / 12 | `5.44e-8` | `1.09e-3` / `9.99e-13` |

| Draw | Arris Δ volume / Δ area | Open CASCADE Δ volume / Δ area | NX Δ volume / Δ area |
| --- | --- | --- | --- |
| Dec 4 1/3 | `−0.009830646645 / −0.396694772993` | `−0.009828089072 / −0.396700925451` | `−0.009830401448 / −0.396694409605` |
| Dec 4 3/100 | `−0.017696350994 / −0.706297975994` | `−0.017699839260 / −0.706299746653` | `−0.017694735871 / −0.706296247352` |
| Dec 5 0/135 | `−0.008226542921 / −0.329910008528` | `−0.008226543898 / −0.329910009148` | `−0.008226707206 / −0.329910024120` |
| Dec 5 2/131 | `−0.018231946247 / −0.769358655859` | `−0.018268454582 / −0.770371759612` | `−0.018231442826 / −0.769357327280` |

Each kernel measures its own operand and result before export. The
original NX sampler could not identify a unique common support for the
three cylinder contours. It measured both stripes on 0/135. The
support-configured reruns keep the original contour and radius. They
evaluate the candidate ball centres over a trimmed 16 × 16 grid of
each native stripe against the two original supports of each contour
edge, obtained from the independent Open CASCADE recipe. The record
retains the maximum for each candidate pair and normal sign and the
two residuals for the selected pair. The scale-100 job, all four initial
records and the support-configured native records are retained. The
two Dec 4 and the Dec 5 2/131 fixtures use the NX changes through
[ADR-0073](../../adr/0073-a-fixtures-measure-differs-may-rest-on-a-second-oracles-record.md).
The mixed 0/135 case continues to use the Open CASCADE expectations.

| Draw | Held to | Faces / edges / vertices | Δ volume gap | Δ area gap | Centroid gap |
| --- | --- | --- | --- | --- | --- |
| Dec 4 1/3 | Native NX | 10 / 26 / 17 | `2.452e-7` | `3.634e-7` | `1.561e-8` |
| Dec 4 3/100 | Native NX | 6 / 11 / 7 | `1.615e-6` | `1.729e-6` | `1.836e-8` |
| Dec 5 0/135 | Open CASCADE | 12 / 29 / 19 | `9.763e-10` | `6.194e-10` | `3.527e-12` |
| Dec 5 2/131 | Native NX | 6 / 14 / 9 | `5.034e-7` | `1.329e-6` | `5.438e-8` |

The gaps use the exact-call Arris capture. The counts are the common
Arris and Open CASCADE topology. The measure columns compare the
absolute differences of the two kernels' in-memory changes.

The separate [Dec 4 1/3 mesh regression][mesh] reaches the mesh stage
and produces an open mesh at chord `0.001`. Its independent B-Rep
comparison runs through the native corpus path, with the strict Full,
native read-back, counts, measures, probes, provenance and dump
assertions. Dec 4 3/100 also passes the standard corpus path.

## Consumer continuity replay

The Gym replay ran both pinned corpora from one locked wheel built at
`d58a6ff9c2362182f32a2be9a801d6a061b8c98b`. The wheel's SHA-256 was
`8e5a440c7f11f41eee7eaafbb078dfd529562bd7218970b8498c573bc8b18575`.
A control replay at `13e17feebaf2b94377dba957613d51afbdb1e583` before
the seam changes used the same inputs and produced byte-identical
copies of all five consumer output files. The reviewed replay at
`3a98eb3a916757ae78346193a5d4e34ecde33188` uses one locked wheel with
SHA-256 `c9ea39b0e716d0e34df7bed3d89c4c0bccfb95fdde22d3a07455c25747285bde`
and matches all five approved pre-seam checksums.
[Dec 11 Gym replay](../split-side-dec11-blends/replay-gym.sh)

| Comparison | BenchCAD | CAD-Recode |
| --- | --- | --- |
| Stems, source hashes and verdicts against Dec 11 | 42 match, with 33 agreements and 9 unclassified | 968 match, with 940 builds and 28 typed refusals |
| Faults and timeouts | 0 / 0 | 0 / 0 |
| Native SHA-256 and Full reports against Dec 11 | 42 match, with zero violations and zero unchecked rows | |
| Independent sprocket comparison | Pass | |
| Legacy oracle archive SHA-256 | Match | Match |
| Legacy fidelity archive SHA-256 | Differs in numeric deltas across 42 rows | Differs in numeric deltas across 852 rows |
| Legacy native report SHA-256 | Differs in numeric measures and deltas | |

Compared with Dec 11, the largest change in the reported relative
deltas is `9.74e-16` for BenchCAD and `4.10e-13` for CAD-Recode.
The [Dec 11 checksums](../split-side-dec11-blends/outputs.sha256)
report the same three differences on both revisions. The maintainer
approved the [pre-seam checksums](outputs.sha256) for this replay.
The compound measure correction landed before the seam changes.
[Compound measure retirement evidence](../benchcad-compound-measures/README.md#retirement-verification)

From the Arris root, set `inputs` to the absolute frozen input
directory and `gym_source` to the Gym checkout. The replay uses Python
3.12.3, the cached corpus sources and maturin. Set
`ARRIS_REPLAY_MATURIN` to its absolute path if maturin is outside
`PATH`.

```sh
prior="$PWD/docs/evidence/split-side-dec11-blends"
evidence="$PWD/docs/evidence/split-side-dec4-5-seams"
out=$(mktemp -d)
bash "$prior/replay-gym.sh" "$inputs" "$gym_source" "$out/gym" "$evidence/outputs.sha256"
```

## Retirement verification

The reviewed tip `3a98eb3a916757ae78346193a5d4e34ecde33188` passes the fast
profile with 2,978 tests and 319 doctests. On December 15 the full
workspace gate runs from 20:25 to 21:07 UTC. Nextest passes all 3,511
tests with 148 skips. The layer, format, Clippy, doctest and rustdoc
stages pass. The `arris-ops` suite with `parallel` runs from 21:07 to
21:30 UTC and passes all 1,142 tests with 22 skips.

## Direct and oracle replay

On reviewed commit `3a98eb3a916757ae78346193a5d4e34ecde33188`, all 16
seeded property chunks passed with Full and native read-back on both
halves and every admitted blend. The property permits internal
blend errors. The direct calls enforce their expected builds or
typed refusals.

| Nightly seed | Shard/chunk | Passes |
| --- | --- | --- |
| Dec 1 | 0/102 | 1 |
| Dec 4 | 1/3, 3/100 | 2 |
| Dec 5 | 0/135, 2/131 | 2 |
| Dec 7 | 3/33 | 1 |
| Dec 8 | 1/13 | 1 |
| Dec 9 | 3/59, 1/58, 2/10 | 3 |
| Dec 10 | 0/91, 1/117, 3/5 | 3 |
| Dec 11 | 3/72, 0/96, 2/12 | 3 |

The split-side filter passed 20 direct tests and five rollback tests.
The four exact Dec 4–5 calls require the nominal radius to build and
audit both generated stripes, the modified supports and both deleted
rim arcs. The Dec 11 controls cover lifted periodic charts and the
named size refusals. Budget and poll stops preserve the model bytes,
and retry reproduces the uninterrupted body and provenance.

All 17 Full checker tests passed, including the unequal tolerance
and exhaustion controls. The interior-crossing control reports the
crossing when both trims include it and clears it when either trim
clips it. The mixed shared-edge tolerance control keeps the geometry
and unequal face tolerances fixed. Full clears the cylinder–NURBS pair
above the shared-edge enclosure cutoff and reports its S5 unchecked
row below it.

All 14 uncached corpus checks passed, including the four nominal
fillets. The separate Dec 4 1/3 reduction reproduced the open mesh
at chord `0.001`.

The archived JUnit inputs match their pinned hashes. The four Arris
reports regenerated from the fresh direct captures match the tracked
reports byte for byte. The locked oracle replay reproduces the
Open CASCADE exact BRepCheck results, topology, probes, centroids,
change measures and local residuals. The scale-100 NX archives match
their pinned hashes, and the unscaled STEP checks and imported
in-memory changes reproduce the saved summaries.

Run the continuity checks from the Arris checkout root with Bash,
Cargo and nextest. Set `inputs` to the absolute directory containing
the two numbered JUnit files, the Dec 11 JUnit and the frozen consumer
inputs.

```sh
set -eu
evidence="$PWD/docs/evidence/split-side-dec4-5-seams"
prior="$PWD/docs/evidence/split-side-dec11-blends"
out=$(mktemp -d)
(cd "$inputs" && sha256sum --check --strict "$prior/inputs.sha256")
(cd "$inputs" && sha256sum --check --strict "$evidence/junit.sha256")

replay_split_side() {
  ARRIS_SPLIT_NATIVE_REPLAY=1 ARRIS_PROPTEST_SEED="$1" \
    ARRIS_PROPTEST_CASES=5000 ARRIS_PROPTEST_CHUNK="$3" \
    cargo nextest run -p arris-ops --test split_prop \
    -E "test(=a_side_is_an_operand_of_every_operation::shard_$2)"
}
dec4=e90c73e27bd79b14730c1a372126017313caf42e60233c927616dd8474cdb5f8
dec5=5f535dda81b1c5d00e384fc73c76a75f4ceab01ca4fe99733eeab8ff91e41496
replay_split_side "$dec4" 1 3
replay_split_side "$dec4" 3 100
replay_split_side "$dec5" 0 135
replay_split_side "$dec5" 2 131
bash "$prior/replay-chunks.sh" "$out/chunks"
ARRIS_SPLIT_DEC4_5_CAPTURE="$out/resolved" \
  cargo nextest run -p arris-ops --test split_prop --test cancel -E 'test(/split_side_/)'
cargo nextest run -p arris-check -E 'test(/full::/)'
ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus \
  -E 'test(/blend_split_side_|blend_split_cap_fillet_seam/)'
```

[dec4]: https://github.com/arris-labs/arris/actions/runs/47257112183/artifacts/15817143710
[dec5]: https://github.com/arris-labs/arris/actions/runs/47510597776/artifacts/15936145594
[case1]: ../../../tests/fixtures/blend/split-side-dec04-1-3
[case2]: ../../../tests/fixtures/blend/split-side-dec04-3-100
[case3]: ../../../tests/fixtures/blend/split-side-dec05-0-135
[case4]: ../../../tests/fixtures/blend/split-side-dec05-2-131
[mesh]: ../../../tests/fixtures/regression/split-side-dec04-1-3-mesh/README.md

## Reproduce the exact reports

Run Bash in the Arris checkout root with Cargo, nextest and Python 3.10
or later. Extract both archives' `junit.xml` as shown in the pinned
hash file. Set `inputs` to that absolute input directory. The historical
chunk runs report failures and the exact tests return nextest exit 100,
with four historical failures and two on each of the start and
`13e17fee` trees. The capture validator checks the exact rows and
shrunk inputs.

```sh
evidence="$PWD/docs/evidence/split-side-dec4-5-seams"
capture="$PWD/target/split-side-dec4-5-replay"
(cd "$inputs" && sha256sum --check --strict "$evidence/junit.sha256")
mkdir -p "$capture"
tools/build-headroom.sh "$capture" "$inputs"
step=4029c8cd5ba599edf3661cb64b71c77cc24ad5db
source=crates/arris-ops/tests/split_prop/dec4_5.rs
for entry in historical:f13c1f85 start:1d63e910 current:13e17fee; do
  label=${entry%:*}
  tree="$capture/$label-tree"
  git worktree add --detach "$tree" "${entry#*:}"
  mkdir -p "$(dirname "$tree/$source")"
  git show "$step:$source" > "$tree/$source"
  printf '\n#[path = "split_prop/dec4_5.rs"]\nmod dec4_5;\n' \
    >> "$tree/crates/arris-ops/tests/split_prop.rs"
  status=0
  ARRIS_SPLIT_DEC4_5_CAPTURE="$capture/$label" \
    tools/replay-in-worktree.sh "$tree" cargo nextest run -p arris-ops --test split_prop \
    -E 'test(/split_side_dec0[45]_fillet_/)' --run-ignored all --no-fail-fast || status=$?
  test "$status" = 100 || exit 1
done
bash "$evidence/replay-historical.sh" "$capture/historical-tree" "$capture/historical-chunks"
ARRIS_SPLIT_DEC4_5_CAPTURE="$capture/resolved" ARRIS_PROPTEST_CASES=16 \
  cargo nextest run --profile fast -p arris-ops --test split_prop \
  -E 'test(/split_side_dec0[45]_fillet_/)'
python3 "$evidence/capture_arris.py" "$inputs" "$capture" tests/fixtures \
  --resolved "$capture/resolved"
```

The snapshots retain `model.arris` with original arena IDs, both
single-body native halves and the fillet, per-body dumps, checker
reports and STEP, and the full operation provenance. The archived
`arris.json` records the hashes of the native files and provenance,
both trimmed charts' coedge ranges and pcurve endpoints, and the
typed section outcomes. On the original capture tree use
`target/split-side-dec4-5-seams-step1/report-sources` in place of
`target/split-side-dec4-5-replay`.

## Reproduce the oracle records

Use the locked oracle Python from the Arris root. Each fixture has an
`expected.json` and `occt.json` under its case link above, a raw initial
NX attempt under `nx/initial`, and the native supported rerun under
`nx/contacts`. For the three second-oracle fixtures, convert the native
report with the importer described below.

```sh
oracle=tools/oracle/.venv/bin/python
export PYTHONPATH="$PWD/tools/oracle"
evidence="$PWD/docs/evidence/split-side-dec4-5-seams"
sha256sum --check --strict "$evidence/nx-inputs.sha256"
for fixture in tests/fixtures/{blend,regression}/split-side-dec0*-*-*; do
  test -f "$fixture/fixture.json" || continue
  "$oracle" tools/oracle/expected.py "$fixture"
  "$oracle" "$evidence/replay_oracles.py" "$fixture" | diff -u "$fixture/occt.json" -
  "$oracle" "$evidence/replay_oracles.py" "$fixture" --nx-case "$fixture/nx/contacts" \
    | diff -u "$fixture/nx/contacts/summary.json" -
  if test -f "$fixture/second_oracle.json"; then
    neutral=$(mktemp)
    jq 'def measures: {volume, area, centroid, inertia};
      {source: (.nx.version + " build " + .nx.build), run: .nx.journal,
       scale: 100, accuracy: .result.accuracy, operand: (.import | measures)}
       + (.result | measures)' "$fixture/nx/contacts/nx.json" > "$neutral"
    "$oracle" tools/oracle/second_oracle.py "$neutral" "$fixture"
  fi
done
```

For a fresh run, use Bash, the `nx-distill` checkout at `62c6209`, and
its local NX SSH alias. The script runs the archived scale-100 operands
and support configurations in a fresh output directory. NX's native
measures can drift by a few last-place bits.

```sh
bash "$evidence/replay-nx.sh" ../nx-distill "$PWD/target/split-side-dec4-5-nx" \
  tests/fixtures/blend/split-side-dec04-{1-3,3-100} \
  tests/fixtures/blend/split-side-dec05-{0-135,2-131}
```
