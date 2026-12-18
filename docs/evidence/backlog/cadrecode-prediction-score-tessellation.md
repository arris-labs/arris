# Tessellation crossings in three checked CAD-Recode predictions

- Historical report from the published wheel
- Raised by arris-gym on 2026-12-15 against arris 0.14.0

## Evidence

CAD-Recode validation stems `26`, `297` and `954` pass Gym execution and
world-space body checks on arris 0.14.0. Each returns `arris.MeshFaceError`
during scoring. Each aligned prediction reproduces the same message when
scored against itself. Each corresponding STEP reference self-scores at
exact IoU 1. The native x86-64 and aarch64 replays reproduce the three
failures in the canonical rows. [Replay run](https://github.com/arris-labs/arris-gym/actions/runs/49395952494)

| Stem | Face | Crossing in the full replay |
| --- | --- | --- |
| 26 | `f9` | polygon 0 segment 26 crosses polygon 0 segment 23 |
| 297 | `f2` | polygon 0 segment 24 crosses polygon 0 segment 5 |
| 954 | `f6` | polygon 1 segment 2 crosses polygon 0 segment 4 |

The reduced predictions retain the same class of failure after successful
checked construction. They derive from CAD-Recode validation revision
`17d554bbc50a23de6cf6a742a3e0ed867f000153` under CC-BY-NC-4.0, with
attribution recorded with each fixture.

## Reproduction

From the arris-gym checkout containing the `cadrecode-prediction-score`
regression fixtures, expose the strict expected failures with the published
arris 0.14.0 wheel.

```sh
uv run --locked pytest --runxfail tests/test_reward_scoring.py -k checked_cadrecode_prediction_self_scores
```

Each reduced program should self-score successfully through the default
Gym score path. These cases extend the tessellation evidence from the
checked two-arc cut in the Gym 0.14.0 bounds and tessellation finding.

## Current main replay

On 2026-12-18, Arris `fe275067002432bf10b0b62550ed6307009f6db8`
and [Gym f59ba27b](https://github.com/arris-labs/arris-gym/tree/f59ba27b0aebad1b63e02b15705646c2261fa6b6/tests/fixtures/regression/cadrecode-prediction-score)
on x86-64 Linux, Python 3.12, NumPy 2.3.4. The release wheel
`0.15.0.dev0` had SHA-256
`1b17e0f7409fd6139ea5a3fd6251d8d3b963018268d9631c5ef96089d96d0869`.
All three original rows reproduced the table above. Each admitted its
target, executed and aligned, then returned runtime with null IoU and
reward −1. The three-row Gym digest was
`500e571343d5ef59c956defe51892a2ad18a291facd103a75b28c09e1cb8cf1c`.

The self-score control passed. All three reductions failed the strict
test at scoring. For each reduced program run `Sandbox.run` with dialect
`cq`, read `candidate.body.data` with a fresh `Model.read_body`, and
check at `full`. All had zero violations and zero unchecked rows.
Call `Model.tessellate` at the diagonal from Gym's `reward._iou._corners`
times `1/200`, half that chord and the field metric's absolute `0.05`.
Segment pairs below use polygon/segment. Each failed face is planar.

| Stem | Scoring chord | First crossing | Half chord | 0.05 |
| --- | ---: | --- | --- | --- |
| 26 | 0.8591170916744097 | f9 0/36 × 0/2 | f9 0/2 × 0/0 | Pass |
| 297 | 1.9765614103223066 | f1 0/19 × 0/4 | Pass | Pass |
| 954 | 1.5762831089756557 | f7 1/1 × 0/2 | f7 1/2 × 0/3 | Pass |

A single global halving misses two. These checks do not prove a common
cause or establish the number of refinements required.

## First crossing witnesses

The pinned original three-row slice still has the recorded digest and
all three direct scoring refusals above. A diagnostic build of Arris
`fe275067` logged each retained ring vertex from `loop_ring` during the
nine native read-back calls. The stored edge parameter at a coedge
junction is the outgoing edge's endpoint, even when the next coedge
supplied the polygon vertex. Identical read-back IDs are used below.

| Stem and chord | Face | Polygon/segment | Edge, pcurve and walking parameter interval | Other face |
| --- | --- | --- | --- | --- |
| 26, scoring | f9 | 0/36 | e0 line, 37.013511046643494 → 0 | f2 |
| | | 0/2 | e23 circle, 3.799859467359136 → 4.1546203016192 | f11 |
| 26, half | f9 | 0/2 | e23 circle, 3.799859467359136 → 4.04819205134118 | f11 |
| | | 0/0 | e13 circle, 1.6685133199770987 → 1.5596777584540877 | f2 |
| 297, scoring | f1 | 0/19 | e17 circle, 5.0877540326635735 → 5.6482068740708975 | f6 |
| | | 0/4 | e14 line, −0.17996401079640126 → 21.824435549291575 | f7 |
| 954, scoring | f7 | 1/1 | e3 circle, 0.7853981633974483 → 1.5707963267948966 | f0 |
| | | 0/2 | e5 circle, 0.7743079809459937 → 0 | f1 |
| 954, half | f7 | 1/2 | e3 circle, 1.5707963267948966 → 2.356194490192345 | f0 |
| | | 0/3 | e5 circle, 0.5807309857094953 → 0 | f1 |

Each reported chord pair has strict opposite orientation signs in both
directions. The smallest absolute endpoint determinant among the five
pairs is about 0.80 in the unscaled planar charts. In each pair the
analytic support intersections are outside at least one of the sampled
parameter intervals.

- For 26 at scoring chord, the circle of radius 50 about the chart origin
  meets the line at line parameters −0.512526 and 62.435860. Both are
  outside e0's stored range `[0, 37.013511046643494]`.
- For 26 at half chord, e23 and e13 share v14. The circle intersections
  give parameters `(3.799859, 1.450842)` and
  `(2.197740, −0.206581)`, respectively. The second intersection is
  outside e23's stored range `[3.799859467359136, 2π]` and e13's
  `[1.4508421969310767, 1.6685133199770987]`. The first is v14, beyond
  the implicated e13 chord. These are intersecting supports with a
  transverse shared endpoint, outside the tangent-circle case.
- For 297, e17's circular support meets the line at line parameters
  −3.280929 and 41.301671. Neither is in e14's stored range. The
  implicated e17 chord ends at the curve's upper bound. Its stored
  lower bound is 0.04367845999765396.
- For both 954 chords, the unit hole circle e3 has range `[0, 2π]`. It
  lies strictly inside the support of e5, with radial clearance
  `14.517740626537185 − hypot(9.384615384615385, 9.038461538461538) − 1`
  or about 0.488359. The stored e5 range is `[0, 2.3229239428379813]`.

The circle/line cases require moving the curved constraint. The cases
with two curved constraints require the refinement rule to distinguish
which chord leaves room for the neighboring boundary. A change to a
sample also reaches the other face listed above.

Three independent analytic solids reproduce these loop configurations.
On the pinned baseline, their ignored corpus tests reached the mesh
check and failed with the following crossings. Each fixture carries Open CASCADE 8.0.1.0.0
measurements, counts and probes. The volume tolerance allows for circular
segment loss at the fixture chord. The straight boundaries add no chord
error. The outer and bore errors have opposite signs in the signed area
of the cross-section, so the larger full-circle loss bounds their
combined error.

| Regression fixture | Reduction witness | Chord | First crossing |
| --- | --- | ---: | --- |
| `coarse-mesh-deep-slot` | 26 scoring and 297 scoring, circle against straight trim in one loop | 0.2 | f9, 0/12 × 0/2 |
| `coarse-mesh-open-ring` | 26 half, two curved intervals in one loop | 0.8 | f22, 0/15 × 0/5 |
| `coarse-mesh-offset-hole` | 954 scoring and half, outer/hole | 0.6 | f6, 1/1 × 0/8 |

```sh
ARRIS_PROPTEST_CASES=16 cargo nextest run --locked --profile fast -p arris --test corpus \
  -E 'test(/^regression_coarse_mesh_/)' --run-ignored ignored-only
```

This command uses the baseline fixture commit `111d37b7`. The promoted
fixtures in `tests/fixtures/boolean/` include Full dumps and pass the
same oracle and mesh assertions:

```sh
ARRIS_ORACLE_CACHE=off ARRIS_PROPTEST_CASES=16 cargo nextest run --locked \
  --profile fast -p arris --test corpus -E 'test(/^boolean_coarse_mesh_/)'
```

## Candidate replay

Run from the Arris root with `gym` pointing to the local Gym reference
tree. Use a fresh scratch directory each time. The locked environment
installs the published dependency first. Run the tests directly with
the replacement interpreter environment to retain the candidate.

```sh
set -e
d=$(mktemp -d)
git clone -q --no-hardlinks "$gym" "$d/gym"
git -C "$d/gym" checkout -q --detach f59ba27b0aebad1b63e02b15705646c2261fa6b6
(cd "$d/gym" && uv sync --offline --locked --extra corpus --python 3.12)
(cd crates/arris-py && uvx --offline maturin build --release --locked \
  -i "$d/gym/.venv/bin/python" -o "$d")
cd "$d/gym"
uv pip install --python .venv/bin/python --no-deps --reinstall "$d"/*.whl
timeout 90 .venv/bin/python -I -m pytest --runxfail -q tests/test_reward_scoring.py \
  -k 'checked_cadrecode_prediction_self_scores or a_body_against_itself_scores_exactly_one'
```

Run the original prediction slice separately in that Gym checkout even
if the baseline self-scores failed. Inspect all three `gym.score` records
in `rows.jsonl`. Replay completion alone permits runtime errors.

```sh
out="$d/slice"
timeout 180 .venv/bin/python tools/cadrecode_model.py replay \
  --bundle tests/fixtures/cadrecode-references --c2 tests/fixtures/c2/cadrecode \
  --frozen tests/fixtures/cadrecode-model --out "$out" --workers 1 \
  --target-timeout 10 --program-timeout 5 --alignment-timeout 5 \
  --score-timeout 30 --stem 26 --stem 297 --stem 954
```


### Shared refinement candidate, 2026-12-18

The Gym reduction archive matched the plan's SHA-256. Wheel SHA-256
`800c24bbd0c68dcf03fe983caf3ecbd9dfc788d4d6c491ec23d2b554053d88c7`
passed all four strict cases with `--runxfail`. The three original rows
all passed execution, alignment and scoring; their replay digest was
`1be2bf01418110ba91e9cafed8bf1d118d52ba29bd549cb07b36ffeadc4431aa`.

| Stem | Route | IoU | Reward |
| --- | --- | ---: | ---: |
| 26 | exact | 0.33102896392858944 | 0.4688929012328462 |
| 297 | sampled | 0.0764872521246459 | 0.21185387624982638 |
| 954 | exact | 0.040779589345133226 | 0.19932047936577374 |

All three baseline native byte captures passed Full again without
violations or unchecked rows. All nine meshes were closed with positive
signed volume. Two calls at each chord produced byte-identical positions,
triangles and edge indices. Meshing the even and odd face partitions
preserved all edge polylines bit for bit. The four meshes that baseline
already produced (all three at 0.05, 297 at the half chord) retained
their complete mesh buffers. Counts for scoring, half and 0.05 chords:

| Stem | Scoring positions / triangles | Half positions / triangles | 0.05 positions / triangles |
| --- | ---: | ---: | ---: |
| 26 | 115 / 226 | 148 / 292 | 393 / 782 |
| 297 | 50 / 100 | 58 / 116 | 178 / 356 |
| 954 | 86 / 172 | 114 / 228 | 370 / 740 |

### Shared-edge controls

The offset-hole control uses the oracle fixture's geometry with narrower
cap tolerances than wall tolerances and passes Full with no unchecked rows.
Each cap and cylinder wall independently produces the whole body's edge
polylines, including reversed coedge uses. Welding those one-face meshes in
reverse order preserves the face triangles, normals and UVs. The periodic
wall charts keep distinct UVs for the same seam positions.

The tight-slot control exercises the six-round successful refinement at
chord 0.005 with render corners. It used 9,693 ticks in both builds. A
budget of 9,693 gives the entire mesh and a budget of 9,692 interrupts
at that step. The complete debug representations of both controls
matched byte for byte with and without the `parallel` feature, and the
offset-hole test also compares one and four Rayon workers.

Both locked mesh suites passed all 76 tests with the refreshed budget
record, including the named CDT crossing. The four analytic, STEP,
subset-weld and seam-cusp tangent controls passed in the fast profile.

### Retirement replay

Reviewed Arris revision `59853310efc73162cf26a2ab1d5fec952a610210`
reproduces the three scores and digest above on the pinned Gym checkout.
The reduction archive matches SHA-256
`87676594500b4e03abb0ae7c732bf34a0b374a5c8e3ee99c83cac94baea93f0d`.
The fresh wheel SHA-256 is
`b315acb7df69411e206dd74bbbe4a7de004ef2274e3c082b2e28290d7fb922fc`.
All four strict tests pass, including the unchanged self-score control.
The nine native read-backs reproduce the counts, closed outward meshes,
repeatability and partition polylines above. The four baseline-pass
buffers remain byte-identical.
Both mesh suites pass all 76 tests. All three promoted corpus checks
pass with the oracle cache disabled. The workspace full gate passes.
