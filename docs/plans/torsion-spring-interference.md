# Plan: torsion-spring-interference

- Started 2026-12-13 at `d819f7e263a7be188fd7c0be904bb0a78e0dc221`
- Large under ADR-0143. Shared numerical solver and a new memory bound.
- [Side milestone](../ROADMAP.md#torsion-spring-interference)
- [Compound failures](../ideas/benchcad-compound-target-kernel-failures.md), torsion springs absorbed

## Goal

Return a verified interference result or a specific typed refusal for the
three frozen spring pairs within Gym's 512 MiB address space and 600 s
per target. Preserve existing verdicts, including contact and interruption.
Separate crashes contained from compounds admitted. Gym requires apart.

## Probe and baseline

Gym `c9476b1394fdcba2196576f1a3aa933db5daa5d3` recorded 51 spring
crashes on Arris 0.14.0. Both CI architectures reproduced allocation
failures on 011508, 000709 and 015606. For 011508 the same 56,544-byte
request preceded SIGSEGV on x86-64 and SIGTRAP on aarch64.
On current main only `011508` was replayed.
The command below restricted to that stem verified STEP file SHA-256
`d67b0b0d789b731f52754406b4fe2f441c96d5403b26a8dc528ce5c75d50c06d`
and crashed on x86-64 at 45.55 s with SIGSEGV after a failed 56,544-byte
allocation. Both component checks and measures returned. A separate
512 MiB trace of Gym's `_step.classify` reached 524,148 KiB virtual size
in `Model.interference → common_probe → decompose → intersect_curve_surface
→ spline_nurbs → common_zeros::<3>`.

Scratch counts at depth 40 found 790 current and 864 pending cells,
degree [11, 18, 30], one gate, 198,024 coefficient bytes per cell.
Together they retained 327,531,696 bytes before the failure. Neither
generation had reached the 1,024-cell limit. Gridfinity is the passing
control from Gym's pinned replay. The remaining 50 crashes on main are
unconfirmed.

Step 1 reproduced both other starting crashes on x86-64 with all four
export hashes verified. 000709 failed a 75,392-byte allocation in
15.35 s and 015606 a 59,584-byte allocation in 13.21 s. Gridfinity
returned ok in 0.169 s with body hash
`926a76c7cb747ac208b1fef3f16f1e35630b6cc31f49c54033ff4b467fbe9b98`.
The [011508 fixture](../../tests/fixtures/regression/torsion-spring-interference/README.md)
pins the original solver outcome and the Open CASCADE curve contact oracle.

## Non-goals

No new separation predicate, tolerance change, higher worker limit,
global allocator guarantee, worm screw fix or compound measure change.

## Design deltas

- Follow [NURBS curves against NURBS surfaces](../architecture/intersections.md#nurbs-curves-against-nurbs-surfaces),
  [tolerances](../DATA-MODEL.md#tolerances), ADR-0030 and ADR-0055.
  Keep Rust and Python signatures, crate boundaries and model data intact.
- In `arris-geom` consume processed cells in order and release their
  coefficient vectors before visiting the next cell. Bound simultaneous
  storage including split temporaries and gates. Preserve breadth-first
  order, rounding, meter ticks, first error, and all certified and open
  boxes. When the next generation must overflow MAX_FRONT, retain the
  ordered box descriptions needed by Continuum without keeping redundant
  coefficients. Never infer a continuum, miss or separation from low memory.
- Use checked size arithmetic. If retention alone cannot fit, document
  a deterministic bound and fail closed before allocation. Record the
  decision in an ADR before changing refusal policy. Stop for review if
  a public contract or an existing accepted verdict must change.

## Steps

Grade sets delegated tier. **[1]** mechanical, **[2]** careful within a
known design, **[3]** unproven algorithm or bound.

- [x] Step 1 **[2]** — Pin the failing span and patch from 011508 with
  their original weights, domains, gate and tolerance. Confirm the same
  degree and generation counts before reducing. Compare ordered roots,
  unresolved boxes, depth and meter stops to the original solver on
  a host with headroom. Record a geometric oracle using Open CASCADE
  distance and common volume on the frozen pair, with contact dimension
  if applicable. Retain attribution. Stop if the path differs or the
  oracle is inconclusive. Keep the constrained crash outside in-process tests.
- [x] Step 2 **[3]** — Bound retention as above. Test peak live coefficient
  storage on the pinned input and equality against step 1, including
  MAX_FRONT boundary cases, mixed degrees, gates and cancellation.
  Replay 011508 under the original limits in this step. Require a verdict
  as below and add the consumer changelog bullet. Diagnose and fix the
  downstream face-arrangement failure exposed by the retention change.
  Pin its geometry and oracle before fixing it.
- [x] Step 3 **[2]** — Pin public interference and interruption regressions.
  Run all four targets below and compare current and starting results,
  using the existing crash record for 011508. Record each worker message,
  peak address space, elapsed time, verdict and any remaining refusal.
  Investigate any different crash mechanism separately before claiming coverage.
  Pin and resolve the 000709 section pcurve divergence and the 015606
  invalid overlap under the existing acceptance criteria.

## Acceptance

Run on the starting and final trees with blessing disabled.

```sh
unset ARRIS_BLESS
cargo test -p arris-geom --lib bernstein_n
cargo test -p arris-geom --test intersect_spline_surface --test cancel
cargo test -p arris-ops --test interference --test interference_prop --test cancel
cargo test -p arris --test corpus
```

Preserve contact dimension, distance witnesses, containment, overlap volume,
refusal order and cancellation counts. Compare successful geometry to the
fixture oracle at model tolerances. No changed blessed records.

Use a scratch environment with the pinned Gym dependencies and the
current release build of Arris installed in place of its wheel. Verify
the extension path and version in the worker environment. Run from the
pinned Gym checkout with a fresh output directory. Verify the frozen
gzip archives against the pinned checkout before replay.

```sh
bundle=tests/fixtures/benchcad-compound-targets
(cd "$bundle/exports" && sha256sum --check --strict <<'HASHES'
d1834f1926cbdf092640ce403f6c66419a710c36def826c714b7b8dea9abda46  torsion_spring_011508_s20260505.step.gz
c06a050a8853f44b78534ab0cff341459bc8ea17761c31602c85dc4a2fdf2947  torsion_spring_000709_s20260505.step.gz
f56c039e7035dd0b3871fd545c6677a4961b2bf12b73604ceae303348a4012dd  torsion_spring_015606_s20260505.step.gz
d92edb7b60b97e92e40fcd426889408de346896e9359613a9dfc113642016c20  gridfinity_bin_003403_s20260505.step.gz
HASHES
) || exit 1
python tools/benchcad/compound_targets.py replay --bundle "$bundle" \
  --out "$(mktemp -d)/replay" --target-timeout 600 \
  --stem torsion_spring_011508_s20260505 --stem torsion_spring_000709_s20260505 \
  --stem torsion_spring_015606_s20260505 --stem gridfinity_bin_003403_s20260505
```

Inspect replay.json and diagnostics.json even on exit zero. Require four
verified exports. Gridfinity stays ok with matching body hash and measures.
For each spring inspect the direct pair call before Gym policy. Accept a
proven contact rejected by Gym, a verified apart result with successful
compound checks and native read-back, or an explained typed refusal naming
the affected entities. A generic runtime error, internal error, interruption
on an unlimited call, timeout or crash fails. Preserve any starting success.

## Docs to update on completion

Update intersection architecture, fixture evidence, roadmap, AGENTS.md
and remaining idea links. Revisit deferred assembly under ADR-0143.

## Open questions

Settled in step 2: releasing visited cells alone leaves a peak of
227,133,528 coefficient bytes on the pinned solver input. Deferring
sibling splits until visit reduces that peak to 113,665,776 bytes while
preserving the ordered frontier and work counts.

Settled in step 2: 011508 reached a downstream face-arrangement failure
once retention was bounded. The section between two existing paves
crosses the receiving trim between them. The clipped chart fixture and
Open CASCADE witnesses verify the order reversals. The walk returns a
specific `Unsupported` for witnessed crossings that the arrangement
lacks paves to represent. The original 512 MiB Gym worker returns
`OpUnsupportedError` naming `f0` and `e5` in 61.12 s.

Step 3 replayed all four verified exports with Gym `c9476b1` and Arris
`36dceaf9` under the original limits. Gridfinity's complete target record
matches baseline. 011508 returned the named refusal in 57.447 s. A
16-tick budget interrupts that call at the same tick on both builds and
leaves the native body hashes unchanged.

Settled in step 3: 000709's pcurve fit is for NURBS edge `e5` imaged
onto cylindrical face `f6`. The OCCT radial witness exceeds the
existing fit margin, so the operation returns `Unsupported` naming
both entities. On 015606, the reported 0.10917208730352168 mm³ common
fails Full checks and lies outside one operand according to OCCT.
The chart fixture establishes an unpaved crossing inside a closed
two-edge cycle. The arrangement refuses face `f3` and trim `e7`
before the cycle can be selected. The
[final replay](../../tests/fixtures/regression/torsion-spring-interference/README.md#constrained-replay)
verifies all four exports on one release build and records the worker
verdicts, timings and sampled peaks. Gridfinity's target record and the
public 011508 interruption at 16 ticks match the starting results.
