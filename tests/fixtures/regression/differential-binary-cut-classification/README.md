# Differential binary-cut classification

The [Dec 10 Nightly differential](https://github.com/arris-labs/arris/actions/runs/48597705697/job/149334935180)
ran 1,000 draws on Arris `af8a24ec0ad475fdce94872a9ffc5d90c9468fbb`
with seed `5aa6a647a19bb7850d14659588adcaed41ccab02772c51d4c6d1936c0117cd52`.
Case 237 disagreed at `m3-centre`. The shrinker kept the same world-space
point, relabelled `m2-centre`, after 64 candidates. The reduction fuses
the posed extrusions `o0` and `o1` into `r1`, then cuts the mirrored,
posed revolve `m2` from `r1` to make `r2`.

`fixture.json` is the decoded JSON object immediately after the
`shrunk in 64 candidates` line in the failing test's `<failure>` text
from `junit-differential/junit.xml`, followed by one LF. Its SHA-256 is
`a4fc1a0055d7770916458113598a7b28d937a931f3020dfa210fa2a85f413cce`.

From the repository root, regenerate the oracle record and run the
ignored corpus test explicitly.

```sh
ARRIS_ORACLE_CACHE=off uv run --project tools/oracle tools/oracle/expected.py tests/fixtures/regression/differential-binary-cut-classification
ARRIS_ORACLE_CACHE=off cargo test -p arris --test corpus regression_differential_binary_cut_classification -- --exact --ignored --nocapture
```

Open CASCADE 8.0.1.0.0 records two solids with 15 faces, 33 edges and 22
vertices. Its GProp volume is `1207.2298377841803` and its area is
`1009.9473192255025`. `BRepClass3d_SolidClassifier` at the recipe's
`1e-7` probe tolerance records `In` for all three probes, including
`m2-centre` at `[-92.06648579316303, 21.16612425056386, 55.83038979527974]`.

Arris `0fb778275234dcbfabf1798a6e3853d73b7bd91a` passes the corpus
checker, counts, measures and mesh stages. The public point query agrees
on the first two probes and returns `Outside` for `m2-centre` on
`r2`, reproducing the saved disagreement at the probes stage.
