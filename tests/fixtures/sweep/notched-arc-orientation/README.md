# Notched arc orientation

The semicircle sweeps counter-clockwise from `(0, -5)` to `(0, 5)`.
The return stays inside its supporting disc and subtracts an area of
`37.14` from the half-disc. The written curves therefore enclose a
signed area of `25π/2 − 37.14 ≈ 2.129908169872415`. The four inscribed
arc chords cross the return, leaving a polygon signed area of about
`−1.7846609406726301`. Orienting from that polygon reversed the curves
and the checker reported no outer loop on either cap.

The unit prism has the stated area as its volume, which agrees with
the [Open CASCADE record](expected.json). The smaller mesh chord limits
the volume lost by inscribing chords along the thin strip.
