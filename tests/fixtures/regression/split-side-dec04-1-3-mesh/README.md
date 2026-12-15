# December 4 split rim fillet mesh

The [December 4 shard 1, chunk 3 fixture](../../blend/split-side-dec04-1-3)
supplies the operand, recipe and oracle. The B-Rep passes Full live and
after native read-back and agrees with the Open CASCADE counts and probes
and native NX measures. The standard corpus test goes red at the mesh
stage with an open mesh at chord `0.001`.

Run the desired closed-mesh assertion from the repository root.

```sh
ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus \
  -E 'test(=regression_split_side_dec04_1_3_mesh)' --run-ignored only
```
