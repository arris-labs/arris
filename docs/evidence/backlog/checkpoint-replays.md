# Finding replays at C13–C16

On `6bd8932d`, the ignored collar seam, I-beam STEP
transfer, two tangent-boss cap slivers, two-cylinder rim pave, two CAD-Recode
near-contact reductions, posed through-bore, near-pole cut, four coplanar
fuses, six retainer controls and turned-dome STEP import reproduce the
failures below. The C14 checkpoint candidate `263156f1` changes only
interruption assertions in the tangent-boss corpus tests.

On the C15 checkpoint code `a968dece`, the ignored collar seam,
I-beam STEP transfer, two tangent-boss cap slivers, two-cylinder rim
pave, two CAD-Recode near-contact reductions, posed through-bore,
near-pole cut, six retainer controls and turned-dome STEP import
still reproduce their recorded failures.

Those 16 cases and the four coplanar-solids fixture cases reproduce
their failures on C16 candidate `bc07c586` with the oracle cache off.
The swept-thread regression still takes minutes and reaches the
existing centroid disagreement recorded below.
