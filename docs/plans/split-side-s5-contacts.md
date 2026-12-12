# Split-side S5 contacts

- Started 2026-12-12 at `50635a4feea093caa45dd33434a630221d7556ee`
- Side milestone [beside C16](../ROADMAP.md#split-side-s5-contacts)
- Requested as `$plan split-side-s5-contacts` from the
  [split-side finding](../BACKLOG.md#split-side-of-a-body-is-not-an-operand-clean-at-full)
- The maintainer confirmed NX availability for step 1. For a walked blend without a
  closed form (ADR-0073), use the [native capture procedure](../../tests/fixtures/blend/split-side-fillet-full/README.md#nx-native-results).

## Goal

Decide the Dec 9 positive-side fillet at radius `0.05`. Establish where
plane `f82` meets NURBS `f85` relative to both trims in shell `s12`.
Preserve a valid build with a decided Full report live and after native
read-back. If the returned body really intersects itself, correct the
construction or prove a size limit and refuse it by name, with a nearby
admitted control.

## Non-goals

General mixed-section completeness, independent seam draws, changes to
B1, boolean contacts, the property exemptions or Nightly triage keys,
new blend topology and consumer rescoring.

## Design deltas

- [Data Model §Invariants](../DATA-MODEL.md#invariants) S5 and B1 stay
  fixed. S5 includes isolated touches. Only shared topology within its
  own tolerance excuses an interior witness. An unresolved pair stays
  `Unchecked::FacePair`. No public type, signature, crate boundary,
  glossary term or design open item changes.
- Follow [S5 face pairs](../architecture/checker.md#s5-face-pairs),
  [traced sections](../architecture/intersections.md#analytic-surface-pairs-and-traced-sections),
  ADR-0061 and ADR-0105. Trace `arris-check/src/full.rs` from
  `faces_meet` through `nurbs_pair_meets` and the separation fallback.
  Record the underlying section fault before it becomes surface kinds.
  For a valid result, repair the demonstrated loss of section information
  in arris-geom or prove the residual contact safe locally at S5 in
  arris-check. Keep the mixed pair outside the two-spline cover.
- Bound the plane equation on the stored rational spans with rounding
  and weight bounds. Account for all candidate components, both trimmed
  domains including holes, shared edge extents and endpoint tolerances.
  Use traced points or enclosures. A fitted curve, sparse samples or
  one common edge alone cannot exclude another crossing. Preserve
  uncertainty on unsupported inputs or exhausted numerical limits.
- For a real violation, keep S5 reporting `FacesIntersect` on the saved
  geometry. Follow [stripe construction](../architecture/blends.md#walked-stripe-construction)
  in arris-ops. Repair a bad trim or fit when the requested size fits.
  Allow `BlendTooLarge` only with a measured geometric obstruction and
  named edge and face. An undecided trace alone cannot justify refusal.

## Steps

The grade is the execution tier under `.agents/tiers.md`. **[1]** routine
with mechanical checks, **[2]** careful geometry within a known design,
**[3]** unproven algorithm or bound. Each step is one commit.

- [x] Step 1 **[3]** — Run the target below on the start revision.
  Rebuild the JUnit rounded target, pose and split, selecting the first
  positive cap rim as in `split_prop`. Save an ignored desired regression
  under `tests/fixtures/regression/split-side-s5-contacts/` and a direct
  public replay named `split_side_s5_contacts_dec09`. Show the reduction preserves the fault, knots, weights,
  poles, trims, tolerances and adjacency or keep the exact case. Record
  the oracle values below before choosing a law. Locate an interior
  witness or bound every possible contact. Leave the decision open if
  the evidence cannot distinguish them.
- [x] Step 2 **[3]** — Record the chosen proof and limits in an ADR
  and implement the applicable path above. Run the target and controls
  below before and after. Require the exact public outcome independently
  of the shard, which tolerates internal blend errors. Add a crossing
  beside a legal contact and a valid trimmed-away branch on the same
  supports. Promote the passing fixture to `blend/` with its blessed
  dump and add the Unreleased bullet in this commit.
- [x] Step 3 **[2]** — Extend the direct replay across equivalent chart
  placements and seeded rigid poses. Exercise loose unequal tolerances,
  contacts just inside and outside shared tolerance and numerical stops.
  Check public interruption and retry below. Commit the oracle,
  property and consumer replay results with the fixture.

## Acceptance

Run the exact [Dec 9 draw](https://github.com/arris-labs/arris/actions/runs/48328746495/artifacts/16315910983)
from `af8a24ec`. Expect S5? on the archived pair initially and a green
chunk after step 2. Run the new direct test from step 2 onward.

```sh
ARRIS_PROPTEST_SEED=772ec56887c924a0c593d07bcd7c9d20fc8a2278eb8ee3aa860c285145720df5 \
ARRIS_PROPTEST_CASES=5000 ARRIS_PROPTEST_CHUNK=10 \
cargo nextest run -p arris-ops --test split_prop \
  -E 'test(=a_side_is_an_operand_of_every_operation::shard_2)'
cargo nextest run -p arris-ops --test split_prop -E 'test(=split_side_s5_contacts_dec09)'
cargo nextest run -p arris-check -E 'test(/full::s5::/)'
cargo nextest run -p arris-ops --test blend_prop \
  -E 'test(/oblique_chains_meet_on_the_rulings_offset|an_oblique_fillet_/)'
ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus \
  -E 'test(/blend_split_side_|blend_split_cap_fillet_seam/)'
```

- Run the [eight other chunks and direct controls](../evidence/split-side-blend-residuals/README.md#replay)
  including Dec 9 shard 1/chunk 58. Keep the shared-isocurve interior
  crossing detected. Use the Dec 9 seed for both oblique-chain runs.
  Compare actual reports beyond the
  property's allowance. A changed verdict needs the same proof or
  narrower dispatch. Compare any pruning with the unpruned predicate
  wherever it decides, including unequal tolerances.
- Require zero violations and unchecked rows on both halves and each
  admitted blend live and after native read-back. Audit generated
  stripes, removed rim edges and modified supports. From step 2 test
  budget and poll stops midway and at the final checkpoint of the public
  fillet. Stops and size refusals preserve model bytes. Retry matches
  uninterrupted provenance, body and bytes.
- Compare Open CASCADE BRepCheck, counts, point classifications and
  in-memory result-minus-operand volume and area plus centroid against
  the fixture tolerances. Record native NX changes and contact residuals
  for a walked stripe via ADR-0073. Independently check the stored pair
  in both charts with signed plane distances, trim membership and
  distances to shared entities. Record extrema and error bounds.
- Run [both pinned Gym recipes](../../tests/fixtures/blend/split-side-chamfer-full/README.md#consumer-replay)
  with one locked wheel. Match the [reviewed baseline](../evidence/split-side-blend-residuals/README.md#retirement-acceptance)
  by stem and source hash. Preserve 42 BenchCAD verdicts, native digests,
  Full read-backs and the independent sprocket comparison. Preserve 940
  CAD-Recode builds and 28 typed refusals with zero faults or timeouts.

Check extracted inputs with `sha256sum --check --strict`. Use the JUnit
above, the start revision's sprocket slice, Gym `1d577e97` BenchCAD
archives and Gym `90051d8c` CAD-Recode oracle from the recipes.

```text
93a8b274ea5cf6985f08d032b28861ebf7279cabae0bc69b721baa6d0a6fa90e  junit.xml
05ef942843acdc1a147d6266d0ebaad05089fc4cd94f53da007268bed9745c5c  benchcad-slice.txt
dbe87e0dc897e0d2eaf505a34a26f5503a4f2b1c24a4d5abefff78fc58961a8d  benchcad-oracle.jsonl.gz
1ecd08b9e7134af41ee5ec0e62b4dbfa22c81867f494f372810de3ccdefc6620  benchcad-baseline-fidelity.json.gz
023832778e951a7901c1ba1c75d6f11ad0bf83b94266156bec4cbca6b3989bd3  cadrecode-oracle.jsonl.gz
```

## Docs to update on completion

- Update the owning checker, section or blends page and fixture README
  with the decision, bounds and replay evidence.
- Update Roadmap §Active work, Backlog §Findings and AGENTS.md Current state.

## Open questions

- Settled in step 1. The [exact replay and rational enclosure](../../tests/fixtures/blend/split-side-s5-contacts/README.md#contact-bounds)
  exclude an unshared interior contact. The residual section is outside
  the plane trim or within the sole shared vertex tolerance. A local S5
  proof can decide the failed trace and preserve the fillet. Native NX
  supports the in-memory change oracle under ADR-0073.
- Settled in step 2. [ADR-0142](../adr/0142-enclose-a-refused-plane-section-at-a-shared-vertex.md)
  bounds the refused section when a four-line planar trim and an open,
  clamped NURBS face share one vertex. An unresolved cell leaves the
  trace refusal to the checker's ordinary fallback.
