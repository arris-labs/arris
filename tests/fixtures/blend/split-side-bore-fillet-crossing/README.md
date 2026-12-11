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
