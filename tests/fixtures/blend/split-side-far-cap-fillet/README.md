# Negative split rim fillet at the far cap

The reduced Dec 9 draw selects the shorter of two tangent arcs where the
negative split cap meets the original cylindrical wall. At radius `0.05`
the wall contact on the tangent mate overruns the far cap by
`0.012237688705`. The cylindrical contact check returns `BlendTooLarge`
with mate `e40` and wall `f22` in both cap charts. The radius limit is
`0.000698054553`. At `0.00069` the contact clears the far cap by
`0.00000199929`.

Both split sides and the control pass Full live and after native read-back.
The control creates one stripe per tangent arc. Open CASCADE builds three
faces along the same contour and gives the same genus and probe
classifications. The control checks the in-memory volume and area changes
against NX within `1e-6` in fixture units. The NX control meets the
rolling-ball law to `2.19e-15` and the Open CASCADE residual is `1.79e-7`.
The test checks unchanged model bytes after refusal, interruption rollback
and a byte-identical retry.

Run from the Arris checkout root with the locked oracle Python available.

```sh
ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus \
  -E 'test(=blend_split_side_far_cap_fillet)'
ARRIS_PROPTEST_SEED=772ec56887c924a0c593d07bcd7c9d20fc8a2278eb8ee3aa860c285145720df5 \
  ARRIS_PROPTEST_CASES=5000 ARRIS_PROPTEST_CHUNK=59 \
  cargo nextest run -p arris-ops --test split_prop \
  -E 'test(=a_side_is_an_operand_of_every_operation::shard_3)'
```

[Contact calculation, independent measurements and replay](../../../../docs/evidence/split-side-blend-residuals/README.md#dec-9-negative-fillet)
