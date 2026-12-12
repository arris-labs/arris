# Split-side Dec 11 blends

- Started 2026-12-12 at `983fbe84983b1d1b94790b1b07d1324e3951cfb4`
- Side milestone [beside C16](../ROADMAP.md#split-side-dec-11-blends)
- Requested as `$plan split-side-dec11-blends` from the
  [split-side finding](../BACKLOG.md#split-side-of-a-body-is-not-an-operand-clean-at-full)
- Step 1 needs [native NX](../../tests/fixtures/blend/split-side-fillet-full/README.md#nx-native-results)
  for walked blends without closed forms (ADR-0073). The maintainer confirmed access.

## Goal

Resolve all three [Dec 11 positive-side draws](../evidence/backlog/nightly-runs.md#december-11)
on the current kernel. At size `0.05` each operation builds a body clean
at Full live and after native read-back or returns a geometrically
justified `BlendTooLarge` naming the rim and obstructing face. Pin a
nearby successful control for every refusal.

## Non-goals

Independent Dec 4/5 seam draws, general section completeness, new blend
topology, B1, boolean contacts, changes to property exemptions or Nightly
keys, consumer rescoring and structural refactors.

## Design deltas

- Keep [Invariants](../DATA-MODEL.md#invariants) E8, L5 and S5 and
  [stripe provenance](../data-model/blend-provenance.md#stripes-chains-and-corners)
  fixed. No public type, signature, crate boundary, term or design open
  item changes. Historical ids below locate the JUnit evidence only.
- Follow [walked stripe construction](../architecture/blends.md#walked-stripe-construction)
  in arris-ops (ADR-0062). Compare retained contacts after end trimming
  with the support loops including holes and periodic translates.
  For a wall fold, verify distinct interior parameters, coincident
  points within edge tolerance and an intervening excursion beyond it.
  For overrun, show a retained interval outside the support beyond
  tolerance. Repair a bad fit or trim when the requested size fits.
  A trace failure or polygon crossing alone cannot justify refusal.
- Use [L5](../architecture/checker.md#l5-loop-crossings) and
  [S5](../architecture/checker.md#s5-face-pairs) in arris-check.
  Check polygon witnesses against stored pcurves and shared vertices.
  For two splines inspect the arris-geom section fault and fallback
  (ADR-0068/0105). ADR-0142 covers a plane against a spline only.
  A local proof must bound every component on both trims with rounding,
  weight and endpoint bounds. Admit shared contacts only within their
  own extents and tolerances. Inconclusive bounds keep the ordinary
  path and any unresolved pair stays unchecked.

## Steps

Grade equals tier. **[1]** routine mechanical checks, **[2]** careful
geometry within a known design, **[3]** unproven algorithm or bound.
Each step is one commit. In steps 2–4 run the affected chunk and direct
test before and after, including the controls below. If already resolved,
pin the exact outcome and its geometric evidence. For each new decision
write an ADR, promote passing regressions to `blend/` with blessed dumps
and include an Unreleased bullet for changed behaviour.

- [x] Step 1 **[3]** — Replay 3/72 first, then 0/96 and 2/12. Rebuild
  each JUnit minimum in `crates/arris-ops/tests/split_prop.rs` with its
  pose, cut, split and first positive cap rim. Name direct public tests
  `split_side_dec11_*`. Save initial reports and oracle records below
  before choosing a law. Shrink only while preserving contacts, knots,
  weights, poles, trims, tolerances and adjacency. Put unresolved cases
  under `tests/fixtures/regression/` with ignored desired assertions.
  [Reports and commands](../evidence/split-side-dec11-blends/README.md).
- [x] Step 2 **[3]** — Resolve fillet 3/72. Locate both L5 crossings
  on f73 and f76 and independently test f29/f78 inside both trims.
  Account for all three witnesses. Correct construction or enforce the
  measured size limit. For a checker artefact prove the legal contact
  and retain a genuine crossing just beyond it.
  [The overrun and controls](../evidence/split-side-dec11-blends/README.md#fillet-372-witnesses)
  establish the existing refusal.
- [x] Step 3 **[3]** — Resolve chamfer 0/96. Check e114 around
  `6.216049984987714` and `6.350320593193365` and the remaining E8
  pairs against the retained range. Explain L5 f68 and S5 f68/f70.
  Test the existing fold guard with both hits retained and one trimmed
  away. Fix only the demonstrated gap.
  [The retained fold, face crossings and controls](../evidence/split-side-dec11-blends/README.md#chamfer-096-witnesses)
  establish the existing refusal.
- [x] Step 4 **[3]** — Decide fillet 2/12 on f66/f67. Distinguish an
  interior intersection from a shared seam or separation. Repair the
  construction for a true crossing or restore the missing section or
  local proof for a valid result. Exercise a trimmed-away branch and
  an interior crossing beside a shared isocurve on the same supports.
  [The seam bounds and controls](../evidence/split-side-dec11-blends/README.md#fillet-212-witnesses)
  confirm the existing section result.
- [x] Step 5 **[2]** — Repeat under seeded rigid poses and equivalent
  periodic charts. Run the full acceptance below and commit a replay
  table with the evidence, oracle residuals and consumer comparisons.
  [Acceptance replay](../evidence/split-side-dec11-blends/README.md#acceptance-replay).

## Acceptance

Use [JUnit](https://github.com/arris-labs/arris/actions/runs/48844036096/artifacts/16570617162)
from `af8a24ec`. Compare exact calls separately because the property
allows internal blend errors. All three chunks must pass.

```sh
replay_dec11() {
  ARRIS_PROPTEST_SEED=8cf7e84e772af381bbdb0fbfa849bc4a11aa576b02ba494abe2a71c4cfafad12 \
  ARRIS_PROPTEST_CASES=5000 ARRIS_PROPTEST_CHUNK="$2" \
  cargo nextest run -p arris-ops --test split_prop \
    -E "test(=a_side_is_an_operand_of_every_operation::shard_$1)"
}
replay_dec11 3 72
replay_dec11 0 96
replay_dec11 2 12
cargo nextest run -p arris-ops --test split_prop -E 'test(/split_side_/)'
cargo nextest run -p arris-check -E 'test(/full::/)'
ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus \
  -E 'test(/blend_split_side_|blend_split_cap_fillet_seam/)'
```

- Repeat [all nine prior chunks](../evidence/split-side-blend-residuals/README.md#replay)
  including Dec 9 2/10. Require zero violations and unchecked rows on
  both halves and every admitted blend live and after native read-back.
  Audit generated stripes, modified supports and removed edges.
- From the first change test loose unequal tolerances, just inside and
  outside the limit, numerical exhaustion and public budget and poll
  stops midway and at the final checkpoint. Stops and refusals preserve
  model bytes. Retry matches uninterrupted output and provenance.
  Compare any pruning with the unpruned predicate on the same inputs.
- Record Open CASCADE validity, topology counts, probes, result centroid
  and in-memory result-minus-operand volume and area at fixture tolerance.
  Import native NX changes for walked cases and compare local ball or
  chord residuals. Record failed oracle attempts and measure admitted
  controls. Prove refusals independently from the stored geometry.
- Run [both Gym recipes](../../tests/fixtures/blend/split-side-chamfer-full/README.md#consumer-replay)
  with one locked wheel. Match the [baseline](../../tests/fixtures/blend/split-side-s5-contacts/README.md#continuity-replay)
  by stem and source hash, all 42 BenchCAD verdicts, native digests,
  Full read-backs and sprocket comparison, all 968 CAD-Recode verdicts
  (940 builds, 28 typed refusals), zero faults or timeouts.

Check extracted inputs with `sha256sum --check --strict`. Use the JUnit
above, the start revision's sprocket slice and the recipes' Gym archives
at `1d577e97` (BenchCAD) and `90051d8c` (CAD-Recode).

```text
1ecd08b9e7134af41ee5ec0e62b4dbfa22c81867f494f372810de3ccdefc6620  benchcad-baseline-fidelity.json.gz
dbe87e0dc897e0d2eaf505a34a26f5503a4f2b1c24a4d5abefff78fc58961a8d  benchcad-oracle.jsonl.gz
05ef942843acdc1a147d6266d0ebaad05089fc4cd94f53da007268bed9745c5c  benchcad-slice.txt
023832778e951a7901c1ba1c75d6f11ad0bf83b94266156bec4cbca6b3989bd3  cadrecode-oracle.jsonl.gz
75af7c72ec2dcaddaee8ba219ac95001e5d6ea6b23c6155ec4ec957569610e67  junit.xml
```

## Docs to update on completion

- Update the affected blends, checker or intersections sections and
  fixture READMEs with limits, decisions and replay evidence.
- Update Roadmap §Active work, Backlog §Findings and AGENTS.md Current state.

## Settled

- 3/72 crosses the first bore's wall and cap trims. 0/96 folds on the
  bore wall and intersects the stripe. The existing size refusals apply.
- 2/12 meets at the shared arc. The existing domain-constrained
  singular descent restores the exact isocurve on the archived supports.
