# Idea for fusing a cylinder across a tangent pair

- Status: Open
- Raised: 2026-12-05
- Source: arris-gym, ADR-0045

Three parallel cylinders have radius 0.25, height 0.74 and base centers at
(0.25, 0, 0), (−0.25, 0, 0) and (0, 0.25, 0). The first two touch along
a generator and fuse to a compound. The third overlaps both with positive
volume. On arris 0.13.0 the second binary fuse raises `OpInternalError`
with the message “kernel bug: one curve entered twice on a face was not
found”. The locked CadQuery 2.3.0 oracle returns one solid and volume
0.3830973204570558, agreeing with the lens-area calculation.
The reduced program and oracle report are in
`tests/fixtures/regression/cq-fuse-cylinder-bridge/` in arris-gym.

From the arris-gym checkout, run
`uv run --locked pytest --runxfail tests/test_regression.py -k cq-fuse-cylinder-bridge`.
The expected one-solid volume is 0.74 × 0.25² × (2π + 2).
