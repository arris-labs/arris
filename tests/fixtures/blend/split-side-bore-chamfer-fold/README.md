# Split bore chamfer fold

The Dec 1 shrunk draw selects an oblique elliptical rim on a drilled
wall. This box reduction keeps the same ellipse and the first E8
parameter pair. The exact wall chord begins to fold at distance
`0.034502000358`. At `0.035` the contact returns to its meridian at
rim parameters `3.125456677390` and `3.157728629789`, with a
`3.594047e-6` excursion between them. The public call returns
`BlendTooLarge` with the selected rim and wall at both `0.035` and
`0.05`, and preserves the model bytes. Both split halves and the
admitted `0.034` and `0.025` chamfers pass Full live and after native
read-back in both cap charts.

Exact Open CASCADE BRepCheck accepts the `0.034` and `0.025` controls
and rejects the results at `0.035` and `0.05`. The fixture's expected
record is for `0.025`. In 200 normal sections along the middle 95% of
the rim, the maximum cap and wall chord errors are `4.10e-9` and
`4.11e-9` for Arris's STEP and `4.94e-6` and `5.53e-6` for in-memory
Open CASCADE. Under ADR-0062 the STEP comparison permits `2e-9` relative
volume error and `1e-8` relative inertia error, covering measured
differences of `1.19e-9` and `9.83e-9`. The in-memory changes in volume
and area agree to `1e-6` in fixture units. The fixture also checks
provenance, interruption rollback and a byte-identical retry.

Run from the Arris checkout root with the locked oracle Python:

```sh
fixture=tests/fixtures/blend/split-side-bore-chamfer-fold
tools/oracle/.venv/bin/python tools/oracle/expected.py "$fixture"
ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus \
  -E 'test(=blend_split_side_bore_chamfer_fold)'
ARRIS_PROPTEST_SEED=50282632e318d12a748762e16b408ef6de64b4e3c2f987ac1e247a27c9314de7 \
  ARRIS_PROPTEST_CASES=5000 ARRIS_PROPTEST_CHUNK=102 \
  cargo nextest run -p arris-ops --test split_prop \
  -E 'test(=a_side_is_an_operand_of_every_operation::shard_0)'
```

[Contact calculation, independent measurements and replay](../../../../docs/evidence/split-side-blend-residuals/README.md#dec-1-positive-chamfer)
