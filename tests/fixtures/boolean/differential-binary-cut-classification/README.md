# Differential binary-cut classification

The [Dec 10 Nightly differential](https://github.com/arris-labs/arris/actions/runs/48597705697/job/149334935180)
ran 1,000 draws on Arris `af8a24ec0ad475fdce94872a9ffc5d90c9468fbb`
with seed `5aa6a647a19bb7850d14659588adcaed41ccab02772c51d4c6d1936c0117cd52`.
Case 237 disagreed at `m3-centre`. The shrinker kept the same world-space
point, relabelled `m2-centre`, after 64 candidates. The reduction fuses
the posed extrusions `o0` and `o1` into `r1`, then cuts the mirrored,
posed revolve `m2` from `r1` to make `r2`.

The original reduction is the decoded JSON object immediately after the
`shrunk in 64 candidates` line in the failing test's `<failure>` text
from `junit-differential/junit.xml`, followed by one LF. Its SHA-256 is
`a4fc1a0055d7770916458113598a7b28d937a931f3020dfa210fa2a85f413cce`.
The original bytes are also recorded in Arris `a1b4781e` at
`tests/fixtures/regression/differential-binary-cut-classification/fixture.json`.
This fixture adds the two cap controls to the saved recipe. Its oracle
recipe hash is
`61512b28e240220de4080b95e64a8c5effc30c0b3d7b6eb9dde88b712500823e`,
and the reduction's oracle recipe hash before adding the controls is
`7c8b0190fc6fe94dbec07d505e039e5a77d52b21a1276950303d0b20e7eae50a`.

From the repository root, regenerate the oracle record in the pinned
Python environment and run the corpus test.

```sh
ARRIS_ORACLE_CACHE=off uv run --project tools/oracle tools/oracle/expected.py tests/fixtures/boolean/differential-binary-cut-classification
ARRIS_ORACLE_CACHE=off cargo test -p arris --test corpus boolean_differential_binary_cut_classification -- --exact --nocapture
```

Open CASCADE 8.0.1.0.0 records two solids with 15 faces, 33 edges and 22
vertices. Its GProp volume is `1207.2298377841803` and its area is
`1009.9473192255025`. `BRepClass3d_SolidClassifier` at the recipe's
`1e-7` probe tolerance records `In` for all three original probes, including
`m2-centre` at `[-92.06648579316303, 21.16612425056386, 55.83038979527974]`.

Arris `0fb778275234dcbfabf1798a6e3853d73b7bd91a` passes the corpus
checker, counts, measures and mesh stages. The public point query agrees
on the first two probes and returns `Outside` for `m2-centre` on
`r2`, reproducing the saved disagreement at the probes stage.

## Operand and prefix diagnosis

Arris `a1b4781e` and Open CASCADE 8.0.1.0.0 give the following answers
at the saved world-space point. Clearance is the minimum distance to
a trimmed face, including its edges and vertices. Arris measures it
with `query::distance(Point, Face)` over the faces of the body. Open
CASCADE measures it with `BRepExtrema_DistShapeShape` from a probe vertex
to each face. Both kernels find the same nearest point on every body.

| Body | Arris | Open CASCADE | Boundary distance | Nearest support in Arris |
|---|---|---|---:|---|
| `o0` | Outside | Out | 169.015093753218 | vertex `v33` |
| `o1` | Outside | In | 185.856944473252 | edge `e64` |
| `m2` | Inside | In | 8.089531640264 | face `f52` |
| `r1` | Outside | In | 169.015093753218 | vertex `v33` |
| `r2` | Outside | In | 169.015093753218 | vertex `v33` |

All Arris face, edge and vertex tolerances on these bodies are
`1e-7`. All Open CASCADE face tolerances are `1e-7`. Its largest
edge and vertex tolerance is about `1.000000036e-7`, and the classifier
uses the recorded `1e-7` probe tolerance. The smallest measured
distance is 8.0895, clear of both kernels' boundary bands. All five
Arris bodies pass Full with no unchecked rows.

The first disagreement is on the ellipse prism. Inverting the
specified rigid pose puts the saved point at
`[-163.0549010931266, 97.41559348517058, 11.307757465637806]`
in the unposed `b1` frame. The recipe extrudes its XY ellipse along
+Z with length 1, so membership requires `0 <= z <= 1`. Arris
classifies the inverse-posed point `Outside` on `b1`, while
`BRepClass3d_SolidClassifier` reports `In` even on the unposed
solid. Open CASCADE's validity check passes on `b1` and `o1`,
and its classifier reports `Out` for the infinite point on both.
The inverse-posed point for `o0` has local `z = 118.51768828384338`
against its cap interval `[0, 3.9101234872384643]`. Thus the saved
point is outside both arguments of the fuse. The cut is a subset
of the fuse, so the point is also outside the result.

Arris's public point query and the checker's linear ray cast agree
on all five bodies. Arris `ray_fire` and Open CASCADE's
`IntCurvesFace_ShapeIntersector` find zero trimmed hits on `o0`,
`o1`, `r1` and `r2` in each of the checker's eight directions.
Both find one exit from `m2` in each direction. On the first ray
(+X), the `o1` cap planes `f27` and `f28` give carrier hits
at `t = 44.091172168481` and `40.191975329278`. Their trim UVs
are `(-141.742600, 60.510961)` and `(-143.627350, 63.774617)`.
Both have zero loop winding and classify `Outside` in
`FaceDomain::side` at a band of `1e-7`. The `m2` +X exit is
interior to `f52`'s trim at `t = 9.939233495277` in both kernels.

Arris's `interferences(r1, m2)` returns zero pairs, hits,
section edges and contacts. The geometry dumps of `r1` and
`r2` differ only in body and shell IDs. Open CASCADE retains the
same two operand solid identities in both prefixes and propagates
the `o1` classification to each compound. At this point Arris
satisfies both the union and difference membership identities.
The Open CASCADE classes predict `Out` for the difference
(`r1` and `m2` both report `In`), while direct classification
of `r2` reports `In`.

## Original draw

Drawing case 237 again with the pinned seed gives recipe hash
`a42788be1f2976968ad4a369c751b9bce68a6a3812675987f7fc1dfd6daf61ad`
as recorded by `expected.py --own`. The draw fuses `m2`, a third
posed and mirrored extrusion, into the target before cutting the
revolved `m3`. In the three original extrusion frames, the same
saved point's local `z` falls outside each cap interval.

| Original operand | Local `z` of `m3-centre` | Cap interval |
|---|---:|---|
| `o0` | 118.51768828384338 | `[0, 3.9101234872384643]` |
| `o1` | 12.415726472942197 | `[0, 3.2159380146087004]` |
| `m2` | -123.57658820902067 | `[0, 4.5984600035507714]` |

The original target therefore excludes the saved point before the
cut. The differential judge reproduces the disagreement at
`m3-centre` on `r3`. Open CASCADE reports `In` first on `o1`
and then on each prefix. Its minimum trimmed distances to `o1`
and `r3` are 185.798789158167 and 169.015093753218, respectively.

## Cap controls

The upper cap of `o1` survives in both prefixes as Arris face
`f28`. Pose the local points `(0.4, 0.2, 0.95)` and
`(0.4, 0.2, 1.05)` with the recipe's `o1` rigid motion.
Their nearest boundary point is the common cap foot at
`[70.95624848826365, 88.87362915585881, -15.681204082321395]`.
Both tools measure a clearance of 0.05 on `o1`, `r1` and
`r2`, with the same `1e-7` face tolerance.

| Control | World-space point | Arris on `o1`, `r1`, `r2` | Open CASCADE on `o1`, `r1`, `r2` |
|---|---|---|---|
| `o1-cap-inside` | `[70.96907164186732, 88.82951689872641, -15.70094428248102]` | Inside | In |
| `o1-cap-outside` | `[70.94342533465999, 88.9177414129912, -15.661463882161767]` | Outside | Out |

The fixture's oracle record holds both controls. The corpus test uses
Arris's public point query to assert both classes and the saved point's
`Outside` on the live body and after native write/read. Both bodies
pass Full with no unchecked rows, and the native body retains provenance.

## Accepted classification

The maintainer approved `Outside` as the Arris expectation for the
saved point on 2026-12-11. Open CASCADE's original `In` remains in
the oracle record. Under
[ADR-0015](../../../../docs/adr/0015-a-fixture-may-declare-the-oracle-wrong.md),
the inverse-pose and extrusion-cap proof supports a known disagreement
for this exact probe. The differential reports it under
`KnownOracleDisagreement` after the other probes and checks pass.
Open CASCADE also classifies the saved point as `In` when reading
Arris's STEP, so the existing STEP comparison uses all recorded classes.

## Differential replay

The corpus fixture, corpus lint and eight touching-lump tests pass at
Arris `71c545d384e8002bd73deddf5d68de02f220f5c4`. The pinned Python
3.12.3 oracle environment regenerates the committed expected record
byte for byte. Run the acceptance from the repository root.

```sh
ARRIS_ORACLE_CACHE=off cargo test -p arris --test corpus boolean_differential_binary_cut_classification
cargo test -p arris --test corpus_lint
cargo test -p arris --test touching_lumps
ARRIS_DIFF_CASES=1000 ARRIS_ORACLE_CACHE=off \
  ARRIS_PROPTEST_SEED=5aa6a647a19bb7850d14659588adcaed41ccab02772c51d4c6d1936c0117cd52 \
  cargo test -p arris --test differential arris_and_the_oracle_agree_on_drawn_recipes -- --exact --nocapture
env -u ARRIS_PROPTEST_SEED ARRIS_DIFF_CASES=1000 ARRIS_ORACLE_CACHE=off \
  cargo test -p arris --test differential arris_and_the_oracle_agree_on_drawn_recipes -- --exact --nocapture
```

The fixed seed is
`61727269732d70726f70657274792d74657374732d736565642d763100000000`.
Each run draws 1,000 recipes.

| Outcome | Dec 10 Nightly | Dec 10 replay | Fixed-seed replay |
| --- | ---: | ---: | ---: |
| `Agree` | 745 | 745 | 722 |
| `ArrisRefuses` | 50 | 50 | 46 |
| `ArrisRefuses/Degenerate(Empty)` | 50 | 50 | 46 |
| `BothRefuse` | 195 | 195 | 229 |
| `Disagree` | 1 | 0 | 0 |
| `Disagree/probes` | 1 | 0 | 0 |
| `Excluded` | 3 | 3 | 0 |
| `Excluded/extra-faces` | 1 | 1 | 0 |
| `Excluded/mesh-not-closed` | 2 | 2 | 0 |
| `KnownOracleDisagreement` | 0 | 1 | 0 |
| `OracleRefuses` | 6 | 6 | 3 |

Case 237 reports `KnownOracleDisagreement` for `m3-centre`, with Arris
`Outside` and Open CASCADE `In`. Its fresh oracle answer matches the
original draw's captured answer byte for byte. The Dec 10 replay
compares 746 recipes and retains the original Nightly's three
exclusions, one `extra-faces` and two `mesh-not-closed`. Both replays
have zero failures. The exclusion registry is identical at the two
revisions.

## Consumer replay

Both [pinned consumer recipes](../../blend/split-side-chamfer-full/README.md#consumer-replay)
ran on a single `maturin build --release --locked` wheel from Arris
`71c545d384e8002bd73deddf5d68de02f220f5c4` with Python 3.12.3.
The wheel SHA-256 is
`464a3e01c1c156160e6471b43eec273bda345072329be371e4dbf531489ef334`.
BenchCAD used Gym `fe5a8446823e3e9d144b012dd5b1fc7a4d59708e`
and BenchCAD `5919f578ab09ec283603a082fab07c7639ab56eb`. CAD-Recode
used Gym `90051d8c7f3f08ebb36f6a6a1c92ac60a042d84e` and the cached
validation snapshot `17d554bbc50a23de6cf6a742a3e0ed867f000153`.
The slice and three frozen CadQuery 2.3.0 and Open CASCADE 7.9.3.0
archives pass their pinned SHA-256 checks. The cached CAD-Recode
programs match the frozen oracle rows by stem and source SHA-256.

All 42 BenchCAD verdicts and native body digests match the
[same-domain retirement baseline](../gym-split-cylinder/README.md#consumer-continuity)
by stem and source SHA-256. All 42 pass Full after native read-back
with zero violations and zero unchecked rows. There are 33 agreements
and nine unclassified builds. The independent sprocket calculation passes.

All 968 CAD-Recode verdicts match by stem and source SHA-256. There are
940 builds, with 918 agreements and 22 unclassified outcomes, and 28
`OpDegenerateError` refusals. There are zero checker failures, internal
errors or timeouts. Stem 317 returns the typed same-lump refusal on
`+v44` and `+v45`. All 968 frozen oracle rows built. Stems 99 and 146
share a source hash and identical reports, so the runner counts 967
cached reports. Both oracle and fidelity archives and the BenchCAD Full
report match the same-domain retirement capture byte for byte.
