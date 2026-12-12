# Dec 11 positive split rim fillet

Two walked stripes round the positive split cap's first rim on the
stock cylinder. The first bore bounds both the stock wall and split
cap, on the loop that carries the two stripe ends. At radius `0.05`,
the wall and cap contacts cross this bore's trim twice each. The
historical stripe also crosses the bore's interior. The current call
returns `BlendTooLarge(e46, f27)` on the exact posed input and preserves
the model bytes.

The first bore touches the cap contact at radius `0.040956484414` and
the wall contact at `0.042129796174`. At radius `0.041`, the cap contact
is inside the bore by `7.3006122e-5` and the wall contact still clears it.
The exact public call returns `BlendTooLarge(e46, f32)`. At `0.0409` both
contacts clear the bore. That control and the original `0.025` control
pass Full live and after native read-back, as do the split halves. The
[stored witness replay](../../../../docs/evidence/split-side-dec11-blends/README.md#fillet-372-witnesses)
shows the trim crossings and the first bore's reach.

Open CASCADE builds nine faces and 20 edges at both control sizes and
passes exact BRepCheck. NX builds eight faces and 18 edges with one
stripe along both rim edges. Arris keeps one stripe per rim edge.
All three agree on the probes. The native NX samples meet the ball law
to `1.5e-15` across 256 trimmed samples in each control. Open CASCADE's
in-memory maximum residuals are `2.477e-6` and `5.481e-6`, respectively.
The NX exports include STEP fitting error. The native measurements
record the result and operand before export.

On the exact Arris replays, `e45` and `e46` generate `f77` and `f78`
and are deleted. The stock wall, both end faces on the second bore and
the split cap each have one modified face. Both controls check public
budget and poll stops midway and at the final checkpoint. Retrying
gives the same model bytes and provenance as the uninterrupted call.
The exact replays match NX's in-memory volume and area changes and the
result centroids within `1e-7` in fixture units.

| Radius | Arris Δ volume, Δ area | Open CASCADE Δ volume, Δ area | NX Δ volume, Δ area |
| --- | --- | --- | --- |
| `0.025` | `−0.003464223302`, `−0.281685558836` | `−0.003812657519`, `−0.282025376796` | `−0.003464225058`, `−0.281685538728` |
| `0.0409` | `−0.009242351260`, `−0.464087714705` | `−0.009241857206`, `−0.464082264637` | `−0.009242412031`, `−0.464087757814` |

The [control definitions](fixture.json), [Open CASCADE record](occt.json)
and [NX import](second_oracle.json) keep the counts, probes, centroids,
measurements and local residuals. The [initial record](occt-initial.json)
also keeps Open CASCADE's invalid result at `0.05`. NX's nominal record
reports that the blend rolls across a sharp edge and cannot be trimmed.

The [continuity replay](../../../../docs/evidence/split-side-dec11-blends/README.md#acceptance-replay)
covers the seeded poses, periodic charts, all twelve property chunks
and both consumer baselines.

## Replay

Run in Bash from the Arris checkout root with the locked oracle Python.
The NX records use the same scaled STEP operand geometry. Timestamp,
translator counter and insignificant whitespace vary in the exports.

```sh
fixture=tests/fixtures/blend/split-side-dec11-fillet-3-72
evidence=docs/evidence/split-side-dec11-blends
oracle=tools/oracle/.venv/bin/python
(cd "$fixture" && sha256sum --check --strict nx-inputs.sha256)
export PYTHONPATH=tools/oracle
"$oracle" tools/oracle/expected.py "$fixture"
"$oracle" "$evidence/replay_oracles.py" "$fixture" | diff -u "$fixture/occt.json" -
for record in "$fixture"/nx/*/; do
  "$oracle" "$evidence/replay_oracles.py" "$fixture" --nx-case "$record" \
    | diff -u "$record/summary.json" -
done

record=$(mktemp)
for variant in default near_limit; do
  case "$variant" in
    default) native="$fixture/nx/control-residuals/nx.json" ;;
    near_limit) native="$fixture/nx/near-limit-residuals/nx.json" ;;
  esac
  jq 'def measures: {volume, area, centroid, inertia};
    {source: (.nx.version + " build " + .nx.build), run: .nx.journal,
     scale: 100, accuracy: .result.accuracy, operand: (.import | measures)}
    + (.result | measures)' "$native" > "$record"
  "$oracle" tools/oracle/second_oracle.py "$record" "$fixture" --variant "$variant"
done
rm "$record"

ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus \
  -E 'test(=blend_split_side_dec11_fillet_3_72)'
cargo nextest run -p arris-ops --test split_prop -E 'test(/split_side_dec11_fillet_3_72/)'
cargo test -p arris-ops --test cancel split_side_dec11_fillet_interrupts_and_retries -- --nocapture
```

For fresh native measures, generate both NX cases by adding
`--nx-directory "$PWD/target/split-side-dec11-blends-step2/nx"` to
the oracle replay. Remove `ball_residual` from their `job.json` and run
the NX launcher at `62c6209` with `NX_HOST` set and absolute paths to
the cases. The generic sampler found four faces adjoining the feature
and returned an ambiguous-support error. After the measure-only run, use
`docs/evidence/split-side-blend-residuals/replay-nx-contacts.sh` through
Bash with the NX checkout, the completed case, this fixture directory,
a fresh output directory and `target` as the wall step. It picks the
original stock cylinder by radius and the split plane by normal,
checking that repeated faces share those supports.
