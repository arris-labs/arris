# Idea for small profile dimensions in a full cone revolution

- Status: Open
- Raised: 2026-12-05
- Source: arris-gym, ADR-0045

The arris 0.13.0 wheel refuses three reduced axial profiles before a full
revolution about world +Y can produce a cone. A frustum with base radius 1,
top radius 1e-7 and height 3 fails on its short radial segment. A cone with
base radius 1 and height 1e-7 fails on its short axial segment. A cone
with base radius 1 and height 2e-7 reports no enclosed profile area.
The locked CadQuery 2.3.0 oracle builds all three. At height 1e-7, its
reported volume differs from the closed form by 1.0243e-9 relative.

The reduced native arris programs, analytic measures and locked oracle
reports are in these arris-gym fixtures.

- `tests/fixtures/regression/arris-cone-revolve-short-radius/`
- `tests/fixtures/regression/arris-cone-revolve-short-height/`
- `tests/fixtures/regression/arris-cone-revolve-thin-profile/`

From the arris-gym checkout, run
`uv run --locked pytest --runxfail tests/test_regression.py -k arris-cone-revolve`.
Evaluate whether the profile checks can accept these finite positive
dimensions with agreement against the analytic measures.
