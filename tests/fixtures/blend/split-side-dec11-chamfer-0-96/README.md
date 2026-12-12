# Dec 11 positive split bore chamfer

The first cap rim on the positive half of the 0/96 draw is elliptical.
Its equal-chord contact on the cylindrical bore starts to reverse at
`0.02290631297138`. At distances `0.05` and `0.0231`, the exact public
call returns `BlendTooLarge(e47, f32)` and preserves the model bytes.
The [historical witness replay](../../../../docs/evidence/split-side-dec11-blends/README.md#chamfer-096-witnesses)
verifies the folded contact, the bore pcurve crossing and the stripe's
interior intersection with the bore. Trimming either returning hit away
clears the fold test on the same fitted contact in the guard's unit test.

The admitted `0.022` and `0.0228` controls pass Full live and after
native read-back, as do both split halves. Rim `e47` generates one
stripe, four edges and four vertices and is deleted. The planar split
cap, the bore and the original end cap each have one modified face.
The budget and poll tests stop midway and at the final checkpoint.
Every stop preserves the model bytes. Retry matches the body's id,
provenance and model bytes from the uninterrupted call. The default
and near-limit controls take 94047 and 94183 steps, respectively,
with and without `parallel`.

Exact Open CASCADE BRepCheck accepts both controls. It reports 7 faces,
15 edges and 10 vertices, the same counts as Arris. The three probes
agree and the centroids differ by less than `2.6e-9` in fixture units.
The maximum Arris STEP chord errors in 200 normal sections are
`7.165e-9` at `0.022` and `7.444e-9` at `0.0228`. Open CASCADE's
errors reach `5.994e-6` and `6.192e-6`. Both in-memory measure changes
agree within `1e-7`. [Arris report](arris-fold.json) · [Open CASCADE report](occt.json)

| Distance | Arris Δ volume, Δ area | Open CASCADE Δ volume, Δ area | NX Δ volume, Δ area |
| --- | --- | --- | --- |
| `0.022` | `−0.000679888945`, `−0.007652912396` | `−0.000679932581`, `−0.007652855113` | `−0.001095607311`, `−0.010442945117` |
| `0.0228` | `−0.000728827449`, `−0.007921743600` | `−0.000728873000`, `−0.007921688408` | `−0.001168109098`, `−0.010788215542` |

NX 2506 build 9120 imports the positive operand at scale 100 and
measures its native result before export. It finds one rim and builds
one stripe with symmetric offsets at both control sizes and at `0.05`.
On read-back of its STEP exports the equal-chord residuals reach
`0.019868`, `0.020591` and `0.045166`, respectively. The saved NX
measures describe that offset geometry. The equal-chord fixture gates
use Open CASCADE and the closed-form return equation. The original
Open CASCADE run at `0.05` built a solid that failed exact BRepCheck.
[Initial Open CASCADE record](occt-initial.json) · [NX records](nx)

The [continuity replay](../../../../docs/evidence/split-side-dec11-blends/README.md#acceptance-replay)
covers the seeded poses, periodic charts, all twelve property chunks
and both consumer baselines.

## Replay

Run in Bash from the Arris checkout root with the locked oracle Python.

```sh
fixture=tests/fixtures/blend/split-side-dec11-chamfer-0-96
evidence=docs/evidence/split-side-dec11-blends
capture="$PWD/target/split-side-dec11-blends-step3"
oracle=tools/oracle/.venv/bin/python
export PYTHONPATH=tools/oracle
(cd "$fixture" && sha256sum --check --strict nx-inputs.sha256)
"$oracle" tools/oracle/expected.py "$fixture"
"$oracle" "$evidence/replay_oracles.py" "$fixture" | diff -u "$fixture/occt.json" -
for record in "$fixture"/nx/*/; do
  "$oracle" "$evidence/replay_oracles.py" "$fixture" --nx-case "$record" \
    | diff -u "$record/summary.json" -
done

ARRIS_SPLIT_DEC11_CAPTURE="$capture/current" \
  cargo nextest run -p arris-ops --lib --test split_prop -E 'test(/split_side_dec11_chamfer_/)'
"$oracle" "$evidence/capture_arris.py" "$capture" tests/fixtures --chamfer-fold
ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus \
  -E 'test(=blend_split_side_dec11_chamfer_0_96)'
cargo nextest run -p arris-ops --test cancel -E 'test(=split_side_dec11_chamfer_interrupts_and_retries)'
cargo test -p arris-ops --features parallel --test cancel \
  split_side_dec11_chamfer_interrupts_and_retries -- --nocapture
```

To regenerate the near-limit NX case, add `--nx-directory "$capture/nx"`
to the oracle replay and pass the absolute `split-side-dec11-chamfer-0-96-near_limit`
case directory to `tools/nx_run.sh` from an NX Distill checkout at
`62c6209`, with `NX_HOST` set to the machine's SSH alias. The shared
operand STEP differs from the rerun only in write time, translator
counter and insignificant whitespace.
