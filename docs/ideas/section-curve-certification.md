# Idea: section-curve-certification

- Status: Parked
- Raised: 2026-11-29
- Prompt (verbatim from the human): “Can (or even should we) adopt any ideas from gensolid to arris?”

## Problem

Arris already isolates certified seeds and traces sections patch by patch. A section also has an output representation: a spatial curve and pcurves on the two carriers. A certified seed answers a question about the source surfaces. It leaves a separate question about the fitted curves, especially through a knot line or seam. Gensolid's `gensolid-modeling/src/cut/multispan.rs` checks its final stored XYZ/UV curves span by span against the original rational extrusion. Its tests deliberately corrupt the stored curves and a seam. The method is specific to transverse cuts of ruled surfaces by a plane. No current Arris finding establishes that this family needs another solver.

## Constraints it runs into

- ADR-0061 and ADR-0068 already define Arris's section algorithms. The existing `split/nurbs-cylinder-oblique` fixture covers an oblique cut of a rational cylinder. A new comparison needs a distinct failure or a stronger assertion about the output.
- ADR-0013 keeps numerical work in `arris-geom` and topology checks above it. Any bound has to respect the incident tolerances and the cancellation contract in ADR-0030. The independent oracle and Full checker remain acceptance evidence. ADR-0073 allows measurements from a second black-box oracle when justified.
- `SEED.md` §4 keeps new interchange formats out of scope, and the kernel rules require independent implementations when using reference trees. ADR-0020 and ADR-0094 tie selection to measured failures or consumer needs. C13 has closed.

## Options

### A — Use the final-curve check when a case warrants it

When a measured spline-section failure or a demonstrated acceptance gap points to the fitted output, bound the agreement of the stored 3D section and both lifted pcurves over their whole supported intervals. Check continuity across the span joins. Use an independent fixture and deliberately perturb a pcurve or join that point samples could miss. Keep branch completeness as a separate obligation of the intersector. A certifiable family is roughly two to four plan steps once evidence exists. The hard part is tight bounds that remain useful near seams and under uneven weights.

### B — Introduce a geometry provider

An optional provider could supply candidate curves for differential experiments or help a measured hard case. Publishing their topology would still need both branch completeness and geometric error checks, plus deterministic ordering, budget and Wasm evidence. A black-box comparison is roughly one to two steps once a case exists. A production provider is a separate multi-plan effort. No current evidence warrants the production dependency or public trait.

### C — Keep the current design

Continue with the existing intersectors, checker and corpus. Cost is zero steps. The stored-curve check remains available as a technique for the next relevant failure. Gensolid's explicit region topology and XT, PK-style API and held-out scoring infrastructure serve different goals. Its frozen benchmark inputs and explicit denominators are worth using when a future shared benchmark is chosen. Arris already records corpus inputs, refusals and oracle coverage.

## Recommendation

Choose A as a technique to keep in reserve. Apply it to one measured case and reuse the existing interval and Bernstein machinery. If the existing path already supplies the needed bound, keep C. Revisit B only when an external provider demonstrably solves a case Arris needs. Use the existing terms *section*, *pcurve*, and *certified seed*. A whole-span error bound describes the additional claim without a new glossary entry.

## Decision for the human

**Q1 — Keep the idea in reserve?** Yes selects A with the evidence trigger above. C closes the idea and keeps the current approach. Neither choice requires an ADR today. Revisit the need for an ADR if an accepted plan changes the section's success or refusal contract.

## Decision

2026-11-29, Q1: “yes”. Keep option A in reserve. Revisit it when an Arris fixture demonstrates a spline-section failure or shows that a fitted section curve or pcurve can exceed tolerance between samples while passing the current checks. No implementation is scheduled.
