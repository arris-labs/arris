# Notched arc hole containment

At `y = 1.65`, the material begins to the right of the vertical return
at `x = 4.6` and extends to the semicircle at `x = √(25 − 1.65²)`.
The radius `0.04` hole centred at `(4.66, 1.65)` clears both boundaries.
The minimum polygon misses this material, so it used to refuse that
hole. [Open CASCADE records a prism with one hole](expected.json).

The companion Rust test replaces the hole with a circle of the same
radius at `(4.4, 1.65)`. Its entire disc is to the left of the vertical
return and outside the material, as the centre and rightmost oracle
probes show. This circle lay in a lobe of the crossed minimum polygon.
Both `planar_face` and `extrude` now report `HoleOutside` for loop 1.
