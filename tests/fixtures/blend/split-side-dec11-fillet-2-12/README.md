# Dec 11 positive split bore rim fillet

Two walked stripes round the positive split cap's first rim at radius
`0.05`. The two stripes join along the circular arc at the cylindrical
bore seam. The [exact posed call](../../../../docs/evidence/split-side-dec11-blends/README.md#fillet-212-witnesses)
covers the historical and current checker results, a bound on the
section and a genuine crossing beside a shared isocurve. The exact
split halves and result pass Full live and after native read-back.
Both original rim edges are deleted, each generating a stripe. The
provenance also records one modification for each of the two retained
bore faces and the split cap.

The corpus recipe builds the cylinders in their local charts and then
poses them. This preserves the bore seam where the fillet crosses it.
Arris and Open CASCADE both build seven faces and 20 edges on that
recipe. NX stores one stripe with six faces and 18 edges. Open CASCADE
passes exact BRepCheck, as does the read-back of NX's export. All three
agree on the probes. The original
world-axis recipe gave Open CASCADE and NX one stripe. Its
[Open CASCADE record](occt-initial.json), initial NX exports and
[exact Arris measures](arris.json) remain reproducible.

NX samples the native ball centres on the plane and bore offsets at
256 points and gives maximum residuals `1.009e-14` and `1.422e-14`
in fixture units for the posed recipe. Open CASCADE's respective
maxima are `1.262e-5` and `8.806e-6` across its two stripes. The
imported [second oracle](second_oracle.json) provides in-memory
result-minus-operand measures. On the initial world-axis recipe NX gives
ball residuals below `1.535e-14`. Its volume and area changes agree
with the exact Arris call within `1e-7` in fixture units, and its result
centroid agrees within `7.094e-9`.

| Replay | Volume change | Area change |
| --- | --- | --- |
| Exact Arris draw | `−0.019738483997` | `−0.783637482138` |
| NX on the initial world-axis recipe | `−0.019738509173` | `−0.783637518708` |
| Open CASCADE on the posed recipe | `−0.019738583659` | `−0.783641522996` |
| NX on the posed recipe | `−0.019738830352` | `−0.783637814151` |

The first NX sampling attempt found three adjoining faces and could
not choose the supports. The stock-wall sampling attempt also
disagrees with the rolling-ball law. The selected rim is on `bore1`.
Choosing its radius and the split plane's normal resolves the
ambiguity without changing the construction. The raw records retain
both attempts. The NX STEP exports include transfer fitting error.

The [continuity replay](../../../../docs/evidence/split-side-dec11-blends/README.md#acceptance-replay)
covers the seeded poses, periodic charts, all twelve property chunks
and both consumer baselines.

## Replay

Run in Bash from the repository root using the locked oracle Python.

```sh
fixture=tests/fixtures/blend/split-side-dec11-fillet-2-12
evidence=docs/evidence/split-side-dec11-blends
capture="$PWD/target/split-side-dec11-blends-step4"
oracle=tools/oracle/.venv/bin/python
export PYTHONPATH=tools/oracle
mkdir -p "$capture/initial-recipe"
(cd "$fixture" && sha256sum --check --strict nx-inputs.sha256)
"$oracle" tools/oracle/expected.py "$fixture"
"$oracle" "$evidence/replay_oracles.py" "$fixture" | diff -u "$fixture/occt.json" -

git show 651e22d5:tests/fixtures/regression/split-side-dec11-fillet-2-12/fixture.json \
  > "$capture/initial-recipe/fixture.json"
"$oracle" "$evidence/replay_oracles.py" "$capture/initial-recipe" \
  | diff -u "$fixture/occt-initial.json" -
for slug in default default-measure initial-bore-residuals stock-wall-residual-attempt; do
  "$oracle" "$evidence/replay_oracles.py" "$capture/initial-recipe" --nx-case "$fixture/nx/$slug" \
    | diff -u "$fixture/nx/$slug/summary.json" -
done
for slug in posed posed-bore-residuals; do
  "$oracle" "$evidence/replay_oracles.py" "$fixture" --nx-case "$fixture/nx/$slug" \
    | diff -u "$fixture/nx/$slug/summary.json" -
done
jq 'def measures: {volume, area, centroid, inertia};
  {source: (.nx.version + " build " + .nx.build), run: .nx.journal,
   scale: 100, accuracy: .result.accuracy, operand: (.import | measures)}
   + (.result | measures)' "$fixture/nx/posed-bore-residuals/nx.json" > "$capture/nx-import-posed.json"
"$oracle" tools/oracle/second_oracle.py "$capture/nx-import-posed.json" "$fixture"

ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus \
  -E 'test(=blend_split_side_dec11_fillet_2_12)'
cargo test -p arris-ops --test cancel split_side_dec11_seam_fillet_interrupts_and_retries \
  -- --nocapture
```

For fresh native measures, pass `--nx-directory` with a new capture
directory to the oracle replay. Remove `ball_residual` from the generated
job and run `../nx-distill/tools/nx_run.sh` at `62c6209` with `NX_HOST`
set and the absolute path of the new case. Run
`docs/evidence/split-side-blend-residuals/replay-nx-contacts.sh` through
Bash with the NX checkout, the completed case, this fixture directory,
a fresh output directory and `bore_local` as the wall step. Use `bore1`
as the wall step with the initial recipe.
