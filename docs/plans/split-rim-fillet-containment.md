# Split rim fillet containment

- Started 2026-12-17 at `1edf219111dbe0d98337ea24d8a4114621993b65`.
- Size Large under ADR-0143. A geometric bound needs proof and independent review.
- [Side milestone beside C16](../ROADMAP.md#active-work).
  Requested after the [split operand probe](../BACKLOG.md#findings).
- Step 1 needs [native NX](../../tests/fixtures/blend/split-side-fillet-full/README.md#nx-native-results)
  for walked results without closed forms (ADR-0073). The maintainer confirmed access.

## Goal

Eliminate four invalid successes in the [five exact draws](../evidence/split-rim-fillet/README.md).
At radius 0.05 return a valid result where supported or a proven geometric
refusal. Keep the four 0.025 successes and both Dec 14 refusals. The
replay already establishes the failure, including rejection on native read.

## Non-goals

New run-over topology, general checker changes, unrelated unchecked seams,
the Dec 16 chamfer, consumer rescoring and changes to property exemptions.

## Design deltas

- In arris-ops keep `fillet(&mut Model, Body, &[Edge], f64, &Control<'_>)
  -> Result<(Body, Provenance), OpError>` and all crate boundaries fixed.
  Preserve [stripe provenance](../data-model/blend-provenance.md#stripes-chains-and-corners)
  and [L5 and S5](../DATA-MODEL.md#invariants). No new term or API.
- Trace [closed-form stripes](../architecture/blends.md#closed-form-fillet-stripes-and-rim-contacts)
  from the blended rim to the retained contacts and end trims (ADR-0007).
  In `blend/stripe.rs`, `crosses_a_loop` skips loops holding an end when
  `on_side_of_face` supplies no meter. Test whether that hides a second
  crossing. Compare [walked contacts](../architecture/blends.md#walked-stripe-construction)
  and [Dec 11](../evidence/split-side-dec11-blends/README.md#fillet-372-witnesses).
- Resolve [L5](../architecture/checker.md#l5-loop-crossings) on stored
  pcurves and [S5](../architecture/checker.md#analytic-pairs) on both
  trimmed cylinders. Locate the first excursion on the retained range,
  accounting for holes, periodic translates, shared vertices, fit error,
  rounding and each boundary's 3D tolerance. Polygon hits only locate candidates.
- Preserve cap transfer and supported [run-overs](../architecture/blends.md#chamfer-stripes-and-single-stripe-ends)
  (ADR-0071). Repair wrong trims when the radius fits. Only a proved
  obstruction outside supported construction warrants `Degenerate` with
  `BlendReason::TooLarge`, the affected edge and obstructing face or edge.
  Inconclusive evidence cannot justify a refusal or a checker exemption.

## Steps

Grade equals tier. **[1]** routine, **[2]** careful geometry within a
known design, **[3]** unproven algorithm or bound. One commit per step.

- [x] Step 1 **[3]** — Pin the five exact calls in `split_prop.rs` as
  `split_side_dec12_14_*`. Preserve the printed poses, directions, split
  charts, operation order and first cap coedge from the replay. Start
  with the drilled box 13 2/35. Trace each offending face to its origin
  and measure both witnesses for all four failures against the controls.
  Stop after five draws at two sizes. Record the oracles below before
  choosing a rule. Keep failing desired assertions ignored with fixtures
  in `tests/fixtures/regression/`. If the witnesses differ, partition by
  cause and revise step 2 before coding. Keep all four obligations.
- [x] Step 2 **[3]** — Contain the demonstrated failure in stripe
  construction before publishing topology. Record any new geometric
  decision in an ADR. Test both sides of each measured limit, a crossing
  trimmed away and a legal endpoint touch. Exercise unequal tolerances,
  equivalent charts and a near-tangent interval at numerical resolution.
  Meter new work. Run the exact calls and affected chunks, promote passing
  fixtures to `blend/split-side-*` with oracle records and blessed dumps,
  and add the Unreleased bullet in this commit.
- [x] Step 3 **[2]** — In `cancel.rs` test public fillet interruption
  midway and at the final available poll on success and refusal. Require
  unchanged model bytes after interruption or refusal and deterministic
  retries including provenance or error entities. Repeat the direct
  controls under rigid poses. Run acceptance and record outcomes by draw.

## Acceptance

Download `junit-boolean-quadric+split` from the three Nightlies at
`af8a24ec0ad475fdce94872a9ffc5d90c9468fbb` into a fresh directory.
Run from the checkout root with Bash. Preserve the minima in step 1.

```sh
set -eu
inputs=$(mktemp -d)
for pair in 12:49000255494 13:49130939347 14:49347062677; do
  gh run download "${pair#*:}" -n junit-boolean-quadric+split -D "$inputs/${pair%:*}"
done
(cd "$inputs" && sha256sum --check --strict <<'HASHES'
53d67f5384d4072f23fc0713b743ab23c54b602ff53f12539a7c48bbc6239aa0  12/junit.xml
0de9e4910baac5651c332216ba6cc6d6b2af8d443e2f53491e5a2b6b9c2fdc11  13/junit.xml
e0e47049c03cc97c7fd6219409f1f83750c17b36d54d5b00fb53652b171283e4  14/junit.xml
HASHES
)
replay_split_rim() {
  ARRIS_PROPTEST_SEED="$1" ARRIS_PROPTEST_CASES=5000 ARRIS_PROPTEST_CHUNK="$3" \
    ARRIS_SPLIT_NATIVE_REPLAY=1 cargo nextest run -p arris-ops --test split_prop \
    -E "test(=a_side_is_an_operand_of_every_operation::shard_$2)"
}
dec12=1fa2d30b1dd63a63093727a8d4f09d784e74fc1e15f91ced26ba47af438f20d8
dec13=6912fdaf4e7e40d60ceb6126de21fafd436f3ad126ffdf75038b68ef33684346
dec14=490ac63d84eae16b467da3029172cc89f834c46a2c7b387f8f6889d7f1705c26
replay_split_rim "$dec12" 1 17
replay_split_rim "$dec13" 2 35
replay_split_rim "$dec13" 0 91
replay_split_rim "$dec13" 1 110
replay_split_rim "$dec14" 1 52
cargo nextest run -p arris-ops --test split_prop --test cancel -E 'test(/split_side_/)'
ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus \
  -E 'test(/blend_split_side_|blend_split_cap_fillet_seam|blend_lip_fillet_runs_into_a_hole|blend_standoff_root_fillet_runs_off_the_plate|blend_benchcad_wing_fillet_contact/)'
```

All five chunks must pass. Independently assert each exact verdict
because the property permits internal blend errors. No ignored target
remains. Require both halves and every success clean at Full live and
after native read-back with zero unchecked rows and audited provenance.
Dec 14 must preserve `TooLarge` on +e45 and +f32 at both radii.

Record Open CASCADE validity, counts, point classifications, centroid
and in-memory result minus operand volume and area at fixture tolerance.
For walked results import native NX changes and compare rolling-ball
residuals on both supports under ADR-0073. Record failed attempts and
prove refusals from geometry. Preserve the lip and standoff run-overs
and both BenchCAD wing contact fixtures. Full retirement under ADR-0138.

## Docs to update on completion

Update Blends, fixture READMEs and replay evidence with measured limits,
Roadmap active work, Backlog findings and AGENTS.md Current state.

## Open questions

- Settled in step 1. The [measured intervals](../evidence/split-rim-fillet/README.md#retained-contact-and-stripe)
  all cross elliptical bore rims on the endpoint loop of a plane.
  No concave cap transfer or line/circle run-over applies. On 13 0/91
  the offending stripe comes from e100 after the selected e99.
- Settled in step 2. [ADR-0149](../adr/0149-check-planar-fillet-contacts-at-elliptical-trims.md)
  requires an exterior midpoint clear of all trim error bands between two
  retained transverse hits. All four tangencies are tested at ±0.0001.
