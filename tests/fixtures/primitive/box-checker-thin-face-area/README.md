# Box at Gym's minimum width

The origin-anchored box has dimensions `h = nextafter(1e-7, +inf)`, 3
and 4. The thin dimension is `0x1.ad7f29abcaf49p-24` in binary64.
The closed forms are volume `12*h`, area `24 + 14*h`, centroid
`(h/2, 1.5, 2)` and face areas `12`, `4*h` and `3*h` in pairs
normal to X, Y and Z. The body spans `(0, 0, 0)` to `(h, 3, 4)`.
It has one solid, one shell, six faces and loops, twelve edges, eight
vertices and zero Euler residual.

The [pinned Gym fixture](https://github.com/arris-labs/arris-gym/tree/5fb13d145d4638c548a1451ba285faf1da2336a9/tests/fixtures/regression/arris-box-oracle-minimum)
constructs the same box through `Solid.box` and the oracle's
`cadquery.Solid.makeBox`. The unmodified [Gym oracle](gym-oracle.json)
records CadQuery 2.3.0 and Open CASCADE 7.9.3.0. Its BRepGProp measures
agree with the closed forms. The separate [corpus oracle](expected.json)
records Open CASCADE 8.0.1.0.0, including the topology and an outside
probe. Regenerate it from the Arris root.

```sh
tools/oracle/.venv/bin/python tools/oracle/expected.py \
  tests/fixtures/primitive/box-checker-thin-face-area
```

## Baseline

The release-candidate wheel is Arris 0.14.0 at
`94a2ab454a72627209e8a18b36d4aaa95d39cf3a` with SHA-256
`47969cc5adaf71fe14866dea71a93acd77d497e79876b3890ab2f512b43ac31e`.
Run the fixture with that wheel in an isolated checkout of the pinned
Gym revision.

```sh
uv sync --locked
uv pip install --reinstall /path/to/arris-0.14.0-cp310-abi3-manylinux_2_34_x86_64.whl
uv run --no-sync pytest --runxfail tests/test_regression.py -k arris-box-oracle-minimum
```

Pytest fails at the comparison for attempt 0 after the five executions.
A direct replay of all five programs through the same sandbox records
`checker_fail` on every attempt with the native body reader's four L4
rows. The live Full checker reports the same rows, with zero unchecked
rows. The body reader raises `BodyRejectedError` on that report.

| Width | Live Full violations | Native read-back |
| --- | --- | --- |
| `0x1.ad7f29abcaf47p-24` | L4 on `f0/f1/f2/f4`, S5 on `s0` for `f3/f5` | `BodyRejectedError` |
| `0x1.ad7f29abcaf48p-24` | L4 on `f0/f1/f2/f4`, S5 on `s0` for `f3/f5` | `BodyRejectedError` |
| `0x1.ad7f29abcaf49p-24` | L4 on `f0/f1/f2/f4` | `BodyRejectedError` |
| `2e-7` | Zero violations and zero unchecked rows | Full passes with zero unchecked rows |

At the pinned width the live volume is `1.2000000000000002e-6` and
the area is `24.00000140000001`. The centroid is
`(5.0000000000000004e-8, 1.5, 2)`. The rejected planar faces have
short sides of `1.0000000000000001e-7` and long sides of 3 on `f0/f1`
and 4 on `f2/f4`. Their measured areas are
`3.000000000000002e-7` and `4.0000000000000025e-7`, respectively.
L4 reports “loop 0 has zero signed area” on those four faces because its
width test uses `h*l/(h+l)` for a rectangle with sides `h` and `l`.
Both effective widths fall below the `1e-7` chart clearance. The broad
`f3/f5` faces are separated by `h`.

The ignored Rust corpus test at `8a1aa897` states the required outcome
for the same geometry. Expose the failure on that revision from the
Arris root.

```sh
ARRIS_ORACLE_CACHE=off cargo test -p arris --test corpus \
  box_checker_thin_face_area -- --ignored
```

In the debug test build, the constructor's output check raises the
kernel-bug assertion on the same four L4 rows.

## Candidate

The [box corpus test](../../../../crates/arris/tests/corpus/box_checker_thin_face_area.rs)
checks Full, the tight bounds and areas of all six faces, the body
measures and its box-role provenance live and after native read-back.
The [dump](dump.txt) records the six axis-aligned rectangular charts and
zero Euler residual. The exact boundary and the adjacent smaller float
still report the four L4 violations and the S5 violation between the
broad faces. At the pinned width and at `2e-7`, Full reports zero
violations and zero unchecked rows live and after native read-back.

The unmodified Gym runner reaches `Status.OK` with the candidate wheel
then raises `KeyError: 'shells'` while comparing the fixture. The pinned
`expected.json` predates the required `shells` and `genus` fields. The
[replay patch](gym-expected-measures.patch) supplements this box's
in-memory expected measures with one shell and genus zero so Gym can
check them along with the pinned values. All extracted inputs retain
their SHA-256 digests. The patch's SHA-256 is
`365a69e3cd90744930ec091328ec26f011744aa166cc54b7e37b118d289dd280`.

In the isolated Gym checkout at `5fb13d145d4638c548a1451ba285faf1da2336a9`,
use its locked environment on Python 3.12.13.

```sh
uv sync --locked
uv pip install --reinstall /path/to/arris-0.15.0.dev0-cp310-abi3-manylinux_2_34_x86_64.whl
patch -p1 < /path/to/arris/tests/fixtures/primitive/box-checker-thin-face-area/gym-expected-measures.patch
uv run --no-sync pytest --runxfail tests/test_regression.py -k arris-box-oracle-minimum
```

The candidate was built with `maturin build --release --locked` and has
SHA-256 `adee66fce4a12c845d7a9131d634bced4cbb48122065c48911171bbe22751739`.
The patched test passed across all five attempts.
