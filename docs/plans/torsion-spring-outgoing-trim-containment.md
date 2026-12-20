# Plan: torsion-spring-outgoing-trim-containment

- Started: 2026-12-21
- Size: Medium (ADR-0143). Two steps reuse an existing crossing test and refusal.
- Milestone: [Side plan after C16](../ROADMAP.md#active-work)
- Idea: docs/ideas/benchcad-compound-target-kernel-failures.md (outgoing trims absorbed)

## Goal

Replace eight internal cycle errors in one Gym interference workflow with
`Unsupported` naming the original NURBS face and trim when an independently
witnessed crossing blocks the clockwise walk. Require the same refusal
from `common`. The [Dec 21 replay](../evidence/backlog/consumer-replays.md#spring-cycle-errors-on-december-21)
on Arris `f7db8cdc0d267f8231cb7c423c6e0df3e8d9b510` observed the eight
`interference` errors and diagnostic crossings. Check `common` separately.

## Non-goals

No reconstruction, new paves, interference classification or Gym admission.
Leave the four incoming cases, two three-turn cylinders, two dangling
sections and unrelated sketch walks open. Preserve successful walks.

## Design deltas

- In `crates/arris-ops/src/boolean/pieces.rs`, extend only `Arrangement::next`
  when the clockwise predecessor is a stub. Keep the incoming test first.
  If inconclusive at a degree-three node with a section twin, a stub and
  one other outgoing entry, test that outgoing half-edge alone through
  `unpaved_trim_crossing`. Identify it by exclusion of the twin, independent
  of list rotation. Never follow it as a replacement continuation.
- Retain the NURBS support, one-sided subedge, two distinct shared ends
  and bounded graph conditions. Use the existing face and named trim
  with their original identities. Propagate lookup errors. Without proof
  keep `SplitFault::Turn`. At most one extra bounded search per failed
  walk, constant storage. Preserve the two-use and split-cycle paths.
- [Face arrangements and half-edge order](../architecture/booleans.md#face-arrangements-and-half-edge-order)
  already specifies this refusal (ADR-0004, [ADR-0150](../adr/0150-check-a-section-against-a-split-trim.md),
  ADR-0055). Document the candidate selection. No new numerical rule,
  ADR, public type, signature, crate dependency or checker change.
  [L4, L5 and S5](../DATA-MODEL.md) retain their scope.

## Steps

**[1]** routine, mechanical tests. **[2]** careful geometry within an
existing design. **[3]** unproven algorithm or bound.

- [x] Step 1 **[2]** — Freeze the eight reductions under
  `tests/fixtures/regression/torsion-spring-outgoing-trim-containment/`.
  Start with 001140 alone under the replay limits. Confirm half 8 (6 → 5),
  twin 7, stub 4 and outgoing e5 (5 → 6). Check both baseline calls.
  Stop before changing routing if the path differs or OCCT cannot
  independently confirm the crossing. Apply the same gate to all eight.
  Commit attributed inputs, oracle records, a passing witness test and
  ignored desired refusal assertions with the replay driver.
- [ ] Step 2 **[2]** — Add the fallback and branch tests below, move the
  reductions to `boolean/` and enable the assertions. Run the entire
  acceptance block against the release build. Update the architecture
  page and `CHANGELOG.md` under Unreleased in this commit.

## Acceptance

Use [014759's oracle procedure](../../tests/fixtures/boolean/torsion-spring-common-containment/README.md#trace)
on the stored surface, both bounded pcurves, node order, source uses
and tolerances from each failed walk. Check polynomial monotonicity on
a shared axis. Independently evaluate two interior section samples and
bracket matching trim coordinates with OCCT. Record opposite transverse
signs beyond the local bands plus slope times axial residual, axial
residual within band and both surface separations above max(face, edge)
tolerance. For 001140 expect roughly −2.51e−8 and +2.58e−8 in chart
coordinates and 1.40e−7 and 1.44e−7 mm against 1e−7 mm. Assert margins
using stored precision. No result body exists to measure or dump.

Exercise rotated orders, incoming precedence, mismatched ends, a twin
in place of a boundary, higher degree, endpoint-only contact and a
looser edge or face swallowing a sign. Require the original continuation
or fault without proof. Retain the periodic chart and capped lattice tests.

Use Gym `2f0626a56a733decac4deaec9da37a16ab02f434` at `$GYM` and
`$PYTHON` loading the local release extension. Verify these archive
digests in the exports directory and decoded bytes against the pinned
manifest's `export.file_sha256` before import.

```text
775a0a3441f4ab0d79e79850158a77d87a14b9587ba7ad60d4d26e0f11b6b235  torsion_spring_001140_s20260505.step.gz
09dba7c6cc721c1bba2be204d8642c5f82a0f2ba5618f3480a204077cc2d5717  torsion_spring_004115_s20260505.step.gz
2044bb80e600589d7a8c7d94b3051c68060a6515b786b2abede0a182e2868aa3  torsion_spring_004860_s20260505.step.gz
f95bebb100d5dc85800b0c1bfd1fbd13ec9343fa9daf0a2715a7fca5397d8628  torsion_spring_006394_s20260505.step.gz
4ff9e019cf86260c4b895601d8d16f717388307aeebd3894db670b3c42fffac7  torsion_spring_006412_s20260505.step.gz
e9b44f1ddbe8855ea00dd4aea4fadafd923a126dd3de354a568dc50fd2a6ba51  torsion_spring_011495_s20260505.step.gz
175dd49f1f66a787126eaee3cddb0197d22e3741970a307f939477366cd05f53  torsion_spring_013325_s20260505.step.gz
970dd7c543a697ec563a20a34e5b8dee02f4c6b307bdf9791e459bfe86c3a1ce  torsion_spring_014759_s20260505.step.gz
8bcfd9c12314c1ea66864cf15115181e61cbb48fb42e1668fc00d45c8087b28a  torsion_spring_015741_s20260505.step.gz
d6ca7669028d85d2e46e281862bfbbf7c2103f229cc0837b50ad558d88e826b4  torsion_spring_018707_s20260505.step.gz
```

From Arris, use the new fixture scripts and existing control suite.

```bash
set -euo pipefail
export EXPORTS="$GYM/tests/fixtures/benchcad-compound-targets/exports"
plan=docs/plans/torsion-spring-outgoing-trim-containment.md
sed -n '/^```text$/,/^```$/p' "$plan" | sed '1d;$d' | (
  cd "$EXPORTS" && sha256sum --check --strict
)
d=tests/fixtures/boolean/torsion-spring-outgoing-trim-containment
c=tests/fixtures/boolean/torsion-spring-common-containment
"$PYTHON" -c 'import arris; print(arris._arris.__file__, arris.__version__)'
tools/oracle/.venv/bin/python -B "$d/crossing.py" | diff "$d/witnesses.json" -
cargo nextest run -p arris-ops -E 'test(torsion_spring)'
for id in 001140 004115 006394 006412 011495 013325 015741 018707; do
  for op in interference common; do
    timeout 600 prlimit --as=536870912 "$PYTHON" "$d/public_calls.py" "$id" "$op"
  done
done
for case in control_common control_interference refuse_common refuse_interference; do
  timeout 180 prlimit --as=536870912 "$PYTHON" "$c/public_calls.py" "Spring.test_$case"
done
```

In fresh models use STEP solid order. Require `OpUnsupportedError`
with NURBS surface and curve and exact input handles for both calls.

| Face/edge | IDs |
| --- | --- |
| f0/e5 | 001140, 006412 |
| f1/e7 | 004115, 006394 |
| f4/e11 | 011495 |
| f2/e5 | 013325, 015741, 018707 |

On 001140 interrupt each operation twice at budget 16 before retrying,
checking the budget reason and step count. Compare both serialized inputs
before and after interruptions and refusals. Preserve 014759 f0/e5 and
004860 overlap and common volume 0.07169612753649379 mm³, Full OK with
one unchecked S5 live and after native read-back.

## Docs to update on completion

Record actual verdicts in the fixture README, consumer replays, backlog,
roadmap and AGENTS.md current state. Remove the active plan links from
the roadmap and residual idea. Retain the unresolved groups separately.

## Open questions

None pending. A missing independent witness stops step 1 for reassessment.
