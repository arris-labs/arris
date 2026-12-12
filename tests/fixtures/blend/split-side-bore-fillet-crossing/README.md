# Split bore fillet crossing

The reduced Dec 8 draw fillets the positive split cap's rim on the first
drilled wall. The same loop carries the ends of the contact and the
second bore's trim. The rolling-ball contact reaches that trim at radius
`0.044339419545`. Its signed radial clearance is `+0.000217223667` at
`0.044` and `−0.000422739564` at `0.045`. At radii `0.045` and
`0.05` the public call returns `BlendTooLarge` with the selected rim and
the split cap. The `0.044` result and both split sides pass Full live and
after native read-back in both cap charts.

The fixture's `0.04` control also passes Full in both charts, has one
stripe, and matches Open CASCADE's counts and probes. The volume and
area changes match NX to `1e-6` in fixture units. The NX control meets
the rolling-ball law to `2.84e-15` and the Open CASCADE wall residual is
`5.19e-6`. The control also checks interruption rollback and a
byte-identical retry.

`second_oracle.json` holds the independent NX result and operand
measurements. The Rust corpus reads them for each variant and compares
the live changes at the stated `1e-6` absolute tolerance. The staged
STEP round trip compares the volume and area of the written and read
bodies at the existing read-back tolerances. Both variants describe the
same geometry under a half-turn of the cap chart and use the same NX
run. To regenerate the record from the checkout root, convert the
preserved native measures to the importer's neutral schema and use the
locked oracle Python.

```sh
fixture=tests/fixtures/blend/split-side-bore-fillet-crossing
native=docs/evidence/split-side-blend-residuals/nx/dec08-0p04.json
record=$(mktemp)
jq 'def measures: {volume, area, centroid, inertia};
    {source: (.nx.version + " build " + .nx.build), run: .nx.journal,
     scale: 100, accuracy: .result.accuracy, operand: (.import | measures)}
    + (.result | measures)' "$native" > "$record"
tools/oracle/.venv/bin/python tools/oracle/second_oracle.py "$record" "$fixture"
tools/oracle/.venv/bin/python tools/oracle/second_oracle.py "$record" "$fixture" --variant turned_chart
rm "$record"
```

The pinned Dec 8 shard passed in 22.30 s with the planar contact check.
From the Arris checkout root:

```sh
ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus \
  -E 'test(=blend_split_side_bore_fillet_crossing)'
ARRIS_PROPTEST_SEED=83c79fdf587a2227a38a1156b9493155ace8c65f62d1294ae99dff196b8d8bc6 \
  ARRIS_PROPTEST_CASES=5000 ARRIS_PROPTEST_CHUNK=13 \
  cargo nextest run -p arris-ops --test split_prop \
  -E 'test(=a_side_is_an_operand_of_every_operation::shard_1)'
```

[Contact calculation, independent measurements and replay](../../../../docs/evidence/split-side-blend-residuals/README.md#dec-8-positive-fillet)
