# Python bindings and modelling layer

[Architecture](../ARCHITECTURE.md#formats-and-tools)

## Python wheel

- **The Python wheel** (`crates/arris-py`, PyPI `arris`, ADR-0034): the
  binding is built by `maturin` into one `abi3` wheel (Python 3.10 and up)
  per platform and an sdist, with the version read from the workspace.
  It ships hand-written stubs (`_arris.pyi`, `__init__.pyi`,
  `_numpy.pyi`, `py.typed`) and every public class, function and `Model`
  method carries a runnable example in its doc comment. CI's `python` job
  builds it with `maturin develop`, runs the pytest — the oracle's numbers
  for corpus fixtures scripted in Python, every docstring example, and
  `mypy.stubtest` against the stubs, so a stub that drifts fails — at the
  oldest supported Python. `wheels.yml` runs pytest on Python 3.13 against
  each installed wheel and merges the wheels and the sdist into the
  artifact `twine check` accepts. The hook only compiles the crate; the Python suite
  never runs there. The wheel carries no rasteriser and no numpy
  dependency: a `Mesh` crosses as little-endian `f64` and `u32` bytes, with
  `to_numpy()` importing numpy only when called. `release.yml` publishes it
  from the same `v*` tag, behind its own `pypi` environment. Prebuilt wheels
  cover Linux x86_64 and aarch64 (manylinux2014), macOS arm64 and x86_64
  (11.0 and up), and Windows x86_64. `.github/workflows/wheels.yml` builds
  each one and installs it from its file into a clean environment on its
  own platform, where it passes the pytest. The same workflow runs the
  determinism corpus natively on macOS, Windows and Linux aarch64, against
  the same digests as Linux x86_64. A pyo3 upgrade re-runs ADR-0034's
  `forbid(unsafe_code)` check, and the commit names its result (ADR-0034,
  Consequences).

## Modelling layer

- **The modelling layer** (`crates/arris-py/python/arris/build`, ADR-0067):
  pure Python over `arris._arris`, shipped in the same wheel and typed
  inline (`mypy --strict` and the docstring examples run in CI's `python`
  job). A `Solid` is a frozen value holding its model, body, provenance
  chain, per-operation records and tags; every operation returns a new one,
  and a kernel refusal reaches the caller as the binding's typed exception.
  Without `model=` a constructor uses `default_model()`, which grows with
  the script and ends with the process. A `Selection` is a frozen set in
  ascending handle-index order, so it is deterministic by the kernel's
  ids; it is picked by provenance, role and tag first, then by geometry
  from the binding's `point`, `curve`, `surface` and `bounds` queries, with
  tolerances read from `Model.tolerance` and `Model.angular_tolerance`;
  there is no index, and `one()` raises `SelectionError`. A tag follows
  each operation's `modified`, then `generated`, records. A through tool
  spans the solid's bounds along the plane's normal plus a named margin.
