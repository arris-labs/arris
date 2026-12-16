# STEP hinge plate and tube tangency

These files preserve the decompressed bytes of the
[Gym reductions at f5fb759](https://github.com/arris-labs/arris-gym/tree/f5fb759f4c569a38c156120e40a43469b94bbb77/tests/fixtures/regression/step-hinge-tangency).
Gym removed the other tubes and their root representation references from
the frozen STEP export of BenchCAD code_gen `hinge_000013_s20260506`.
The original solid, placement and surface IDs remain.
[BenchCAD source](https://huggingface.co/datasets/BenchCAD/BenchCAD/tree/5919f578ab09ec283603a082fab07c7639ab56eb/code_gen) ·
[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)

| Case | STEP solids in Gym query order | Gym gzip SHA-256 | STEP SHA-256 |
| --- | --- | --- | --- |
| End | #45, #324 | `fbb03cb30a7caf75442bcbac1463e79fcf3e91592749cfa8186bdd423d3ea79a` | `45b04b77763fa0ce0a8e8adf3bb0d0321b71f587b2d376b2c077e5caf473ce71` |
| Middle | #324, #841 | `c2be52217f671b99b6769685c34f0f8f37b4fb8a611db344b95ecd1093b82cfc` | `d0f7ac538e1c0664d9082539b231987ce6a31e6f7796e9fb615fa503ebbd6b8c` |

The [end pair](../../query/step-hinge-tangency/end.step) and the
[middle pair](../../query/step-hinge-tangency/middle.step) are active query fixtures.

## Final acceptance

Both pairs report curve contact in either operand order. Each witness
lies on both bodies within model tolerance, and Full reports no failures
or unchecked pairs live or after native read-back. With a one-step budget,
the public pair and assembly queries report `Interrupted` at step 1.
Unbudgeted retries recover the same curve and witness. The assembly
screens out a distant third body and reports the contact at indices
`[0, 2]`. Native model bytes match before and after interruption and retry.

Moving the middle plate half a linear tolerance along +Y leaves its
plane tangent. The face centre still classifies on the tube edge but
misses its line by more than rounding. Public common retains the
plane/line `Unsupported` refusal in both orders, as at `c68cac05`.

The query corpus passed 14 tests and the interference, interference
property and cancellation suites passed 51 tests at 16 property cases.
Run both suites from Arris.

```sh
export ARRIS_PROPTEST_CASES=16
cargo nextest run -p arris --test corpus -E 'test(step_hinge_tangency) | test(query_interference_)'
cargo nextest run -p arris-ops --test interference --test interference_prop --test cancel
```

Both strict Gym rows pass with the release wheel from Arris
`83d0fb822b0f786c6c48374b0d33a1dc35d67916`. The workers report a curve
in the original STEP solid order, and Gym excludes both touching pairs
from compound admission. The geometry launcher and workers use the
scratch interpreter and its installed Arris 0.15.0.dev0 extension.
To reproduce, start in Arris, set `GYM` to an absolute path
to the pinned Gym checkout, and sync its locked environment before
installing the candidate wheel.

```sh
fixture=tests/fixtures
gym_fixture="$GYM/$fixture/regression/step-hinge-tangency"
(cd "$gym_fixture" && sha256sum --check --strict <<'HASHES'
fbb03cb30a7caf75442bcbac1463e79fcf3e91592749cfa8186bdd423d3ea79a  end.step.gz
c2be52217f671b99b6769685c34f0f8f37b4fb8a611db344b95ecd1093b82cfc  middle.step.gz
HASHES
)
for row in end middle; do
  gzip -cd "$gym_fixture/$row.step.gz" | cmp - "$fixture/query/step-hinge-tangency/$row.step"
done

(cd "$GYM" && uv sync --locked --python 3.12)
PYTHON="$GYM/.venv/bin/python"
wheel_dir=$(mktemp -d)
(cd crates/arris-py && uvx maturin build --release --locked -i "$PYTHON" -o "$wheel_dir")
uv pip install --python "$PYTHON" --no-deps --force-reinstall "$wheel_dir"/*.whl
(
  cd "$GYM"
  "$PYTHON" -c 'import arris._arris; print(arris.__version__, arris._arris.__file__)'
  "$PYTHON" -m pytest --runxfail -q tests/test_benchcad_compound_geometry.py -k step_hinge_tangency
)
```

## Bounded ruling and oracle

The plate face #326 has one rectangular wire #328 on the plane
`x = 23.235` mm. Its four corners (#332, #334, #367 and #395) give
`y ∈ [−1.45, 1.45]` and `z ∈ [−40.665, 40.665]`. The tube axis has
`x = 28.465` mm and radius `5.23` mm, so its support reaches the plane
at its innermost ruling, nominally `y = 0`. The written placements and
ruling directions differ from that nominal line in `y` by less than
`3 × 10⁻¹⁵` mm across either span.

The outer cylinder trims share the line edge #115 between faces #47 and
#162 in the end export, and edge #911 between faces #843 and #958 in the
middle export. Each face uses that edge once. The endpoint records
`(#117, #88)` and `(#913, #884)` bound the line to
`z ∈ [14.521, 37.761]` and `z ∈ [−11.621, 11.619]` mm respectively.
Both whole intervals lie inside the plate rectangle. The opposing half
spaces in `x` preclude shared volume. The positive length of each
bounded line establishes curve contact.

[Open CASCADE 8.0.1.0](occt-pairs.json) validates all four solids,
measures zero distance and zero volume of the boolean common for both
pairs, and returns a section consisting of one edge of length 23.24 mm
with two endpoints in each case.

Regenerate the record from the Arris checkout with the locked oracle.

```sh
fixture=tests/fixtures/regression/step-hinge-tangency
uv run --locked --project tools/oracle "$fixture/occt_oracle.py" > "$fixture/occt-pairs.json"
```

## Starting Arris trace

At `3305d583efbf9d0b4befcada8b862fe6dd348108`, the desired corpus
assertions reproduce the two failures after both operands pass Full
live and after native read-back. The primitive tube against a box
returns curve in both orders and after native read-back.

- **End.** Distance is zero. `pave::Build::contact_curve` receives the
  tangent line and both paves, spanning 23.24 mm, for `f0/f5` and
  `f1/f5`. The midpoint projects to the interior of plate face `f5` and
  the boundary at `u = π` on each tube face. `interior_or_seam` requires
  two uses of a boundary edge on the same face and rejects both blocks.
  The common is empty with zero sections, contacts, common blocks and
  positive-length edge images. The public query returns point.
- **Middle.** Distance is zero and `contact_curve` drops the same
  bounded interval on the boundary of tube faces `f8` and `f9`. During
  `boolean::result::Build::select`, the plate piece's sample at
  `(23.235, 0, 0)` classifies as `On(+e20)`, the shared tube ruling.
  `tangent_partner` also requires two uses of this edge on one face.
  There is no coincident partner, transverse side or exterior tangent
  rim proof. The selection returns `Unsupported` for `+f0` (plane
  surface) against `+e20` (line curve).
- **Primitive.** Distance is within tolerance. The single outer tube
  face contains the tangent midpoint in its chart interior, as does the
  plate face. The empty common carries one contact block and the public
  query returns curve.

At the initial fixture commit `a9f471ab`, forcing the
two ignored tests reproduces the point verdict and the typed refusal.

```sh
env -u ARRIS_BLESS ARRIS_PROPTEST_CASES=16 cargo nextest run --profile fast \
  -p arris --test corpus -E 'test(regression_step_hinge_tangency)' \
  --run-ignored only --no-fail-fast
```
