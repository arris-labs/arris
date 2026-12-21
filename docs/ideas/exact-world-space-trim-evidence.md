# Idea: shared exact world-space trim evidence

- Status: Accepted (A). Cardinal cylinder and bored-plate evidence is implemented.
- Raised: 2026-12-20
- Prompt (verbatim from the human): "exact-periodic-cylinder-trim-images and exact-planar-bore-trim-images: shared exact world-space trim evidence"

## Problem

Gym needs to compare reconstructed boundaries after native read-back.
A [cylinder](../evidence/backlog/cylinder-trim-images.md) and a
[plate with bores](exact-planar-bore-trim-images.md) both need a plane
and a wall to agree on a directed circular rim, with opposite uses.
Reversing the wall and making the rim a hole changes the material side.
Splitting a wall adds joins. Neither operation should change what
constitutes evidence for a shared curve.

## Evidence

One consumer workflow, two deferred families. [Gym ADR-0061](../../../arris-gym/docs/adr/0061-grade-proven-reconstruction-boundary-agreement.md)
and [Gym ADR-0062](../../../arris-gym/docs/adr/0062-defer-cylinder-grading-with-rounded-angular-trims.md)
record four undecided comparisons and one syntax failure in five frozen
attempts. The latter is out of reach. No score gain is established.

Replayed the linked programs from Gym `2f0626a5` with the Python
binding built from main `cf45d0c9`. All four passed Full live and after
`write_body` → `read_body` in a fresh model, zero unchecked rows.
Inspected `write_body_json` on those imports.

| Witness | What survives read-back |
| --- | --- |
| Primitive | One seam edge used at zero and binary64 τ |
| Two semicircles | Two walls use one generator at binary64 π and −π |
| Coaxial fuse | Opposed uses of one rim at z = 1 separate [0, 1] and [1, 3] mm |
| Single bore | Both lifted cap centers exceed their rim centers by one binary64 step |

**Discriminating control.** Repeat the cut at `nextafter(4.001, +∞)`.
Fresh Full still passes with no unchecked rows. The two cuts store the
same local cap x (`0x1.c0083126e978ep+3`) on both caps, yet their 3D
rim x values end in `1bp+2` and `1cp+2` respectively. Even exact
arithmetic on the cap coordinates alone loses this distinction.
Confidence is high in the gap and conditional in a proof from existing
bytes. The angular examples also need a definition of a turn.

## Constraints it runs into

[SEED §9](../../SEED.md#9-decisions-taken-in-this-seed) keeps binary64,
entity tolerances and explicit pcurves (ADR-0002). An
[exact pcurve](../data-model/pcurves.md#exact-pcurves) can be analytic
and still have rounded coefficients. [E4, E7, L2 and S2](../DATA-MODEL.md)
check sampled agreement, periodic joins and incidence. See
`crates/arris-check/src/check/edge.rs` and `crates/arris-geom/src/pcurve.rs`.
Neither periodic membership (ADR-0100), sharing a ruling to rounding
(ADR-0136) nor same-domain unification (ADR-0141) establishes equality.
`crates/arris-geom/src/surface.rs` evaluates radians with `real::sin_cos`.
Reading π bits as a symbolic half-turn would silently change semantics.

**World-space trim image.** The part of a
spatial curve covered by one coedge on its face, with its traversal
direction and winding. Opposed uses can cover the same set in reverse.
The glossary's [Image](../../GLOSSARY.md) already names a boolean split.

## Options

### A — Certify a limited analytic boundary on demand

Propose an ADR defining which exact regions Arris guarantees for
eligible bodies. Use exact values of stored spatial supports and
oriented world rays to define the boundary. Require exact agreement
of the circle with both plane and cylinder, and of each bounded
generator with its cylinder. Derive a sweep from ordered rays, sense
and explicit winding. Coincident ends alone cannot witness a turn.

Require every use to match a documented forward encoding of that
region into its own chart, including the 3D curve range, frame changes
and seam offsets. For example, projecting the authoritative rim center
must reproduce the stored cap center. Require a unique supported
interpretation consistent with the whole loop. The ADR must make this
region authoritative for the face. Reproducing rounded values alone
cannot prove the original construction or equality of raw evaluations.

Return evidence by face, loop and coedge occurrence, keeping seam uses
distinct. Include loop role, material side, effective direction, exact
support, directed interval, turns, height bounds and incident matches.
Recompute after import. Any ambiguity, missing use or unsupported frame
leaves the affected region uncertified with an entity and reason.
Full stays unchanged. Gym checks that all required regions are present
and tile the target exactly once in angle and height, including across
subdivisions. It owns shell comparison and grading.

Estimate 7–10 plan steps for cardinal frames, circular rims and rectangular
wall patches, including inward walls, Rust query, thin Python exposure
(ADR-0013, ADR-0034) and adversarial controls. No wire change. The risk
is that existing bytes cannot justify the proposed authority.

### B — Carry exact construction data

Record symbolic turns, world supports and directed spans when built.
Validate them through splits, transforms and import. This can preserve
intent lost in projection. Older bytes without proof remain uncertified.
Budget 5–7 steps for representation and migration (ADR-0029), then 7–10
for producer propagation and checked queries. More durable for wider
coverage, with a continuing cost for every producer.

### C — Do nothing

Zero steps. Keep both families undecided. Safe if exact grading is
deferred. More samples or a tighter tolerance cannot recover lost bits.

## Original recommendation

Choose A for a bounded feasibility check. Keep the
[confirmed intersection error](../ROADMAP.md#first-curve-points-after-swapping-operands)
ahead of this side work under ADR-0143. No cycle or slot commitment.

The cheapest remaining test is to try the proposed interpretation on
the four imports and adjacent bore above, then challenge it with a
complementary arc on the same endpoints, an altered seam, and a gap
and overlap across patches. Require distinct bore centers, invariant
coverage under a changed cardinal frame, and no false equality. Stop
if two different regions satisfy the same evidence or a required use
needs a tolerance guess. Reconsider B if the missing distinction must
survive construction, otherwise retain C. A passing probe still leaves
Gym's full family admission controls outstanding.

## Coordination on 2026-12-21

The [cylinder query](../architecture/queries.md#exact-world-space-trim-images)
defines the shared proof machinery and occurrence records for cylinders
and plates. The plate extension certifies inward walls and perforated
planes from their spatial rims. Construction data remains deferred for
geometry outside the current proof.

## Decision

On 2026-12-20 the maintainer answered “yes” to both questions.

- **Q1 — A.** Explore an on-demand certificate for both families with
  the bounded feasibility probe above. An ADR is required before Arris
  promises exact semantics.
- **Q2 — a.** Arris certifies oriented regions. Gym proves whole-body
  coverage, including shell tiling, and decides the grade.
