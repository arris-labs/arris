# Dec 11 split-side blend replay

The Dec 11 [Nightly JUnit](https://github.com/arris-labs/arris/actions/runs/48844036096/artifacts/16570617162)
pins the three positive-side draws at `af8a24ec`. The direct tests keep the
printed quaternions, tool construction and order, split chart and first
positive cap coedge. They also keep the preceding cut and fuse, and for
the chamfer the preceding fillet, so the historical entity IDs reproduce.
The independent recipes use the resulting cap chart and a point on the
same rim. No half or contact was simplified.

Both split halves pass Full live and after native read-back on the
historical and current replays. The three property chunks pass at the
start revision `983fbe84`. The exact calls at size `0.05` give the
following outcomes.

| Draw | Archived revision `af8a24ec` | Start revision `983fbe84` | Admitted control |
| --- | --- | --- | --- |
| [Fillet 3/72][fillet] | L5 on wall `f73` and cap `f76`. S5 on bore `f29` and stripe `f78`. | `BlendTooLarge(e46, f27)`. Model bytes unchanged. | Radius `0.025`, Full live and after native read-back. |
| [Chamfer 0/96][chamfer] | E8 on `e114`, L5 on bore wall `f68` and S5 on `f68/f70`. | `BlendTooLarge(e47, f32)`. Model bytes unchanged. | Distance `0.022`, Full live and after native read-back. |
| [Fillet 2/12][seam] | S5? on NURBS stripes `f66/f67`. | Full live and after native read-back. | Radius `0.05` itself passes. |

The historical `f29/f78` pair shares no edge. Its S5 row is distinct from
the wall and cap loop rows. Native read-back refuses the historical 3/72
result with the same three rows renumbered. Open CASCADE builds this
nominal result and fails exact BRepCheck. NX refuses it because the blend
rolls across a sharp edge and cannot be trimmed. The two L5 witnesses
and the S5 location on both trims still need a geometric account.

The historical chamfer retains `e114` on
`[5.639603906040283, 6.8965907385672]` at tolerance `1e-7`. All 22 E8
pairs are strictly inside this range. Evaluating the first reported pair
on the stored 3D curve gives a gap of `3.65936e-8` and a midpoint excursion
of `0.0160232` from the nearer hit. Across the other 21 pairs the largest
gap is `9.74498e-8` and the smallest midpoint excursion is
`1.84914e-7`. Bore `f68` and stripe `f70` share `e114`.
The original bore radius and tilt give an angular reversal at
`R / tan(tilt) = 0.02290631297138`. The retained meridian hits and the
two face rows still need to be accounted for. The [witness replay](witnesses.rs)
evaluates the stored edge at the reported parameters.
[Output](historical-witnesses.txt)

The two fillet stripes in 2/12 share seam `e118`, with opposite coedge
orientations. The old section returns `DegenerateSection` with
`CrowdedSingularity`. Historical native read-back admits the result with
S5? on `f5/f6`. The live and read-back reports on the start revision
have zero violations and zero unchecked rows. The historical and current
models, native body files, dumps and provenance compare byte for byte.
The result-body SHA-256 is
`6040b6d8769959d35b504f507933f2234e281edaf592884369988a3bbabdcea6`.
The section branch and both trims still need the independent seam check.

## Oracle results

The three [regression recipes][fillet] each carry an Open CASCADE
`expected.json` and an `occt.json` with exact BRepCheck, counts, probes,
centroid, in-memory changes and local residuals. The nominal 3/72 and
0/96 measurements describe rejected shapes. The 2/12 direct test passes,
while its corpus recipe first fails the area comparison
(`4.78650e-9` relative against `1e-9`). Open CASCADE and NX each store
one stripe on 2/12 with six faces and 18 edges overall. Arris stores two
stripes with seven faces and 20 edges. All admitted Arris results pass
the provenance audit.

| Draw and size | Arris Δ volume, Δ area | Open CASCADE Δ volume, Δ area | NX Δ volume, Δ area |
| --- | --- | --- | --- |
| 3/72, `0.025` | `−0.003464223302`, `−0.281685558836` | `−0.003812657519`, `−0.282025376796` | `−0.003464225058`, `−0.281685538728` |
| 0/96, `0.022` | `−0.000679888945`, `−0.007652912396` | `−0.000679932581`, `−0.007652855113` | `−0.001095607311`, `−0.010442945117` |
| 2/12, `0.05` | `−0.019738483997`, `−0.783637482138` | `−0.019737595523`, `−0.783635159733` | `−0.019738509173`, `−0.783637518708` |

NX v2506 build 9120 measures its native bodies at accuracy 1 before
export, with the input scaled by 100. Its chamfer uses symmetric offsets.
The NX exports at `0.022` and `0.05` miss the equal chord by up to
`0.019868` and `0.045166`, respectively, in 200 normal sections.
Open CASCADE accepts the control with chord errors up to `5.994e-6`.
Its nominal chamfer fails exact BRepCheck and the wall chord error
reaches `0.018626`.

The native fillet sampler requires one face bordering every stripe. It
finds four such faces for the 3/72 control and three for nominal 2/12.
The measurement-only reruns preserve the in-memory changes. The fitted
NX exports give sampled maximum ball residuals `2.893e-6` and
`6.725e-5`, respectively. The Open CASCADE in-memory fits give
`2.477e-6` and `7.456e-6`. The export samples include fitting error from
STEP transfer. The raw NX records preserve the failed sampling attempts
as well as the completed measurements.

[fillet]: ../../../tests/fixtures/regression/split-side-dec11-fillet-3-72
[chamfer]: ../../../tests/fixtures/regression/split-side-dec11-chamfer-0-96
[seam]: ../../../tests/fixtures/regression/split-side-dec11-fillet-2-12

## Reproduce the exact reports

Run in Bash from the repository root. Check the five pinned inputs
against the [plan hashes](../../plans/split-side-dec11-blends.md#acceptance)
with `sha256sum --check --strict`. Then run `replay_dec11 3 72`,
`replay_dec11 0 96` and `replay_dec11 2 12` using the plan's function.
The three historical tests fail their desired Full assertions. At
`983fbe84` the two nominal refusal tests are ignored pending the
geometric checks. Including them explicitly gives two expected failures
and three passing controls and replays.

```sh
capture="$PWD/target/split-side-dec11-blends-step1"
testfile=crates/arris-ops/tests/split_prop.rs
evidence=docs/evidence/split-side-dec11-blends

ARRIS_SPLIT_DEC11_CAPTURE="$capture/current" \
  cargo nextest run -p arris-ops --test split_prop \
  -E 'test(/split_side_dec11_/)' --run-ignored all --no-fail-fast

git worktree add --detach "$capture/historical-tree" af8a24ec0ad475fdce94872a9ffc5d90c9468fbb
sed -n '/^\/\/\/ Dec 11 Nightly JUnit minimum/,$p' "$testfile" >> "$capture/historical-tree/$testfile"
ARRIS_SPLIT_DEC11_CAPTURE="$capture/historical" \
  tools/replay-in-worktree.sh "$capture/historical-tree" \
  cargo nextest run -p arris-ops --test split_prop \
  -E 'test(/split_side_dec11_/) - test(/_control$/)' --run-ignored all --no-fail-fast

cat "$evidence/witnesses.rs" >> "$capture/historical-tree/$testfile"
ARRIS_SPLIT_DEC11_CAPTURE="$capture" \
  tools/replay-in-worktree.sh "$capture/historical-tree" \
  cargo test -p arris-ops --test split_prop dec11_inspect_witnesses -- --nocapture \
  | awk '/^e114 range /,/^trace /' | diff -u "$evidence/historical-witnesses.txt" -

python3 "$evidence/capture_arris.py" "$capture" tests/fixtures/regression
```

The optional capture retains full-precision arenas as `model.arris`,
single bodies as `positive.arris`, `negative.arris` and `result.arris`
where the operation builds, plus dumps, STEP files, checker reports and
provenance. The original entity IDs are present in `model.arris`.
Load it with `arris_io::native::from_bytes` before probing the historical
bodies that fail the checked native body import.

## Reproduce the oracle records

Run in Bash with the locked oracle Python from the repository root.
Each NX capture includes the scaled operand, original job and record,
and the result STEP where available.

```sh
capture="$PWD/target/split-side-dec11-blends-step1"
evidence=docs/evidence/split-side-dec11-blends
export PYTHONPATH=tools/oracle
oracle=tools/oracle/.venv/bin/python
for fixture in tests/fixtures/regression/split-side-dec11-*; do
  (cd "$fixture" && sha256sum --check --strict nx-inputs.sha256)
  "$oracle" tools/oracle/expected.py "$fixture"
  "$oracle" "$evidence/replay_oracles.py" "$fixture" --nx-directory "$capture/nx" \
    | diff -u "$fixture/occt.json" -
  for record in "$fixture"/nx/*/; do
    "$oracle" "$evidence/replay_oracles.py" "$fixture" --nx-case "$record" \
      | diff -u "$record/summary.json" -
  done
done
```

To acquire a fresh run, send the cases generated in `$capture/nx`
through `../nx-distill/tools/nx_run.sh` at revision `62c6209` with
`NX_HOST` set to the machine's SSH alias. For the two measurement-only
reruns, copy the failed cases into directories suffixed
`-measure` and remove `ball_residual` from their `job.json` before
running the same tool. The STEP header has the export timestamp.
