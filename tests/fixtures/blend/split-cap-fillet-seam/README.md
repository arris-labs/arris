# Posed split cap fillet at the seam

The [Dec 7 split replay](../split-side-chamfer-full/README.md#replay)
continues after the corrected chamfer and reaches a positive-side fillet
with `S5? s12` on NURBS faces `f52/f53`. The cylinder, positive split
and fillet alone reproduce it at `d1b9cec0`. The reduced report names
`s2g1` and `f9g1/f10g1`. Rebuilding the split frame from rounded chart
vectors can decide the pair, so the default recipe retains the chart
vectors of the saved case. The turned chart uses the opposite in-plane
axes for the same split.

Both stripe boundary isocurves lie on the trimmed ball arc where the
cylinder contact crosses its seam. The NURBS marcher finds both
boundaries and records one common isocurve. The trimmed edge runs from
`0` to `0.8736631089286576` radians. Across 101 points on that arc,
the largest projection distance to either stripe is `1.08e-9` in
both chart placements, within the `1e-7` edge tolerance. The old
singular descent extrapolated beyond the stripes' parameter domains.
It attempted to isolate departures from a false tangent point and
refused the pair as `CrowdedSingularity`. With each open parameter
constrained to its interval, the traced section consists of the common
arc. The checker
accepts the arc at the shared edge and still detects an interior
crossing beside a shared isocurve in the separate S5 patch test.
[ADR-0068](../../../../docs/adr/0068-the-section-of-two-nurbs-surfaces-is-marched-between-certified-seeds.md#amendment-2026-12-11)

## Oracles and validation

Open CASCADE takes the selected ellipse at its saved midpoint and
includes both seam arcs on contour 1. Its exact BRepCheck accepts the
result, with 7 vertices, 11 edges and 6 faces. NX follows the same two
arcs and builds a single blend face, for 5 faces and 9 edges total. Both
oracles measure their own in-memory operands and results. The table
uses fixture units.

| Change | Open CASCADE | NX 2506 | Arris |
| --- | ---: | ---: | ---: |
| Volume | −0.011295237671 | −0.011282519646 | −0.011282584462 |
| Area | −0.452343541018 | −0.452325204855 | −0.452325176053 |

NX's ball-to-support residual peaks at `1.14e-14` on the sampled stripe.
Open CASCADE's peaks at `1.95e-5`. The fixture holds the operation's
change in volume and area to the native NX deltas as well as the
existing Open CASCADE body tolerances, counts and probes. The absolute
differences fit the existing tolerances and fall below the second-oracle
record threshold. The native oracle evidence pins the local blend
independently of the whole body's measures.
[Open CASCADE record](../split-side-fillet-full/occt-diagnostics.json) ·
[NX record](../split-side-fillet-full/nx-diagnostics.json) · [Expected record](expected.json)

Both chart variants check the split sides and the fillet at Full. The
fillet also passes Full after native read-back. The corpus test audits
both generated stripes, the modified supports and the removed rim arcs.
The default chart exercises budget and cancellation rollback and
requires a byte-identical repeat from the same input.

```sh
ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus \
  -E 'test(=blend_split_cap_fillet_seam)'
cargo nextest run -P fast -p arris-check --lib \
  -E 'test(=full::s5::tests::s5_reports_an_interior_crossing_beside_a_shared_nurbs_isocurve)'
```

## Pinned draws

The Dec 7 shard 3 chunk 33, Dec 10 shard 0 chunk 91 and Dec 10 shard 1
chunk 117 pass with the domain constraint. Directly replaying the two
Dec 10 shrunk fillets gives a shared seam isocurve in each, with zero
Full violations and zero unchecked rows live and after native read-back.
The control on Dec 10 shard 3 chunk 5 still passes.

```sh
dec07=b90a0e1b6b84f3d973436d87e3c61bf96bc1e26f0580b07a028a91a1a1325a3d
dec10=5aa6a647a19bb7850d14659588adcaed41ccab02772c51d4c6d1936c0117cd52
replay_split() {
  ARRIS_PROPTEST_SEED="$1" ARRIS_PROPTEST_CASES=5000 ARRIS_PROPTEST_CHUNK="$3" \
    cargo nextest run -p arris-ops --test split_prop \
    -E "test(=a_side_is_an_operand_of_every_operation::shard_$2)"
}
replay_split "$dec07" 3 33
replay_split "$dec10" 0 91
replay_split "$dec10" 1 117
replay_split "$dec10" 3 5
```

The extracted `junit.xml` SHA-256 values are
`15c6dc2f6c63594102f5e24e2df3f93e8669a3ff4620490e4aac6d8651b47e34`
for Dec 7 and
`dbd68aeab6b7d78df1a2a59eb8a8290e6a71d6efbe13b659351b5e47f6665bae`
for Dec 10. [Dec 7 artifact](https://github.com/arris-labs/arris/actions/runs/47810941546/artifacts/16072575622) ·
[Dec 10 artifact](https://github.com/arris-labs/arris/actions/runs/48597705697/artifacts/16454895587)
