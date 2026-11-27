# Plan: sketch-assemble-notched-arc

- Started: 2026-11-27
- Milestone: [C13 — the harness's sketch contacts](../ROADMAP.md#c13--the-harnesss-sketch-contacts)
- Idea: [CAD-Recode sketch prism contacts](../ideas/cad-recode-sketch-prism-contacts.md#decision)
  (notched circular segment absorbed, accepted option A)

## Goal

The notched circular segment reduced from CAD-Recode stem `226` passes
`Profile::edges` and extrudes to one valid solid with the oracle's
measures. When a straight segment of a sketch appears to cross a sampled
chord of a circular arc in its own loop, validation clears the candidate
only when the original segments are certified clear away from an ordinary
joint. Other crossings and touches retain the typed refusal with the
written segment indices.
The seven original CAD-Recode rows have recorded prefix and full-program
verdicts.

## Non-goals

- Intersections between different profile loops, hole containment,
  width and orientation rules, arc–arc and ellipse pairs, including
  `regression/cusp-profile-off-half`.
- Changes to Full checker or mesh policy (ADR-0096), the CadQuery
  dialect, or boolean repairs exposed by the replay.

## Design deltas

- Data model §Profiles and architecture §Operations and §Errors.
  Keep the minimum polygon and its segment owners in
  `arris_geom::profile` as the candidate search. Decide a candidate
  between a line and a circular arc from their finite geometry, then
  continue through the ordered polygon candidates to the first retained
  one. The reduction has four arc chords, and segment 3 crosses one near
  (30.9741, 10.3884). Both its ends lie inside the disc, the nearer
  boundary clearance is 0.2382, and the convex disc contains the entire
  segment. This is a sufficient disjointness test even for the full circle.
- Use a conservative bound in the profile plane with the supplied linear
  tolerance and arithmetic roundoff. At a shared joint of consecutive
  segments, allow the pcurves to meet at their common stored vertex to
  rounding. Bound the rest of the finite line by the interior of the
  supporting disc, except for the portion within one linear tolerance of
  that vertex. This excludes every additional circle hit regardless of
  the arc's angular representative. Keep the refusal when the bound is
  inconclusive. The polygon sweep supplies the candidates.
- No Rust or Python public type or signature changes, new crate edges,
  or new glossary terms. `Profile::edges(&self, tol: Tolerance) ->
  Result<Vec<Vec<ProfileEdge>>, ProfileError>` and
  `Profile::area_and_centroid(&self, tol: Tolerance) ->
  Result<(f64, Point2), ProfileError>` share validation. `extrude` and
  `planar_face` still report it as `OpError::Profile` /
  `OpProfileError`. Preserve orientation, segment indices and sweep
  provenance. Record the confirmation rule and its limits in an ADR.

## Steps

**[1]** routine, the design and checks are specified. **[2]** careful,
geometry or numerics within a given design. **[3]** unproven, the
algorithm or its bound must be established. The grade is the tier.

- [x] Step 1 **[2]** — Pin the red Rust extrusion as
  `regression/assemble-notched-arc` with a fresh Open CASCADE record.
  Run the ignored corpus test and require `SelfIntersecting` at loop
  0, segments 0 and 3. Trace the original seven refusals to the first
  failing profile, identifying the pair types and an oracle prefix for
  each. Record program hashes and prefix boundaries in the fixture notes.
- [x] Step 2 **[3]** — Prove and implement the bounded line–arc
  confirmation. In `crates/arris-geom/tests/profile.rs`, exercise
  `Profile::edges` on a chord-only candidate, a genuine crossing, a
  touch away from a joint, reversal and gaps bracketing the proof's
  margin. Give the controls their analytic contact or clearance values.
  Guard the first real crossing after a cleared candidate. Record the
  rule in an ADR, move the fixture to `sweep/`, bless its dump and
  cancellation counts, and add the Unreleased fix bullet.
- [x] Step 3 **[2]** — Exercise the existing Python `Model.extrude` and
  `Model.planar_face` on the reduced and genuinely crossing profiles.
  Check Full, extrusion measures and sketch provenance on success, and
  the existing typed refusal with model rollback on failure. Run the
  profile, extrusion and planar-face Rust coverage below.
- [ ] Step 4 **[2]** — Build a release wheel and run the pinned reduction,
  the seven original programs and the failing prefixes. Record the
  per-row outcome, failing operation if any, wheel SHA-256 and replay
  digests in the roadmap. File distinct open failures with replay
  evidence under Backlog §Findings.

## Acceptance

- `cargo nextest run -p arris -E 'binary(corpus_lint) |
  test(sweep_assemble_notched_arc)'`. The sweep fixture uses the
  arc through (28, 9), (36, 17) and (28, 26), the trapezoid notch,
  and a depth of 5. Volume 339.3646827287006, area 374.65796470781663,
  centroid (32.55601619926087, 17.77625149218885, 2.5), eight faces
  and one solid in the consumer oracle. Use the generated fixture's
  counts and tolerance for the Rust corpus, with one probe inside the
  material, one in the notch and one on the boundary. Require Full and
  analytic STEP round-trip, including
  the oracle's STEP read, and complete provenance.
- `cargo nextest run -p arris-geom --test profile` (including
  `a_sketch_comes_back_oriented_with_its_indices_intact`) and
  `cargo nextest run -p arris-ops --test extrude --test planar_face --test cancel`.
  Hold genuine contacts and the existing ellipse and hole cases to
  their verdicts. Use the extrude budget test for interruption and
  rollback with the accepted profile. Run
  `tools/py-test.sh tests/test_profile.py`.
- Use the [C13 candidate recipe](../../.agents/skills/close-cycle/SKILL.md#cad-recode-on-the-c13-candidate)
  on pinned arris-gym `90051d8c7f3f08ebb36f6a6a1c92ac60a042d84e`.
  Pass `tests/fixtures/regression/cq-sketch-assemble-notched-arc` to
  `replay-reduction.py` and a newline-delimited `--slice` of
  `226, 252, 353, 380, 570, 656, 751` to `tools/cq_corpus.py`.
  Require five passing reduced runs and oracle agreement at the stored
  tolerance. The original stem `226` must get through the reported
  profile and its formerly failing prefix must agree with the oracle.
  Apply that criterion to the other prefixes with the same cause.
  Require zero new checker failures, internal errors or crashes. Compare
  each successful full program to its pinned oracle. A different cause
  or downstream refusal needs its own replay evidence before retirement.

## Docs to update on completion

- Data model §Profiles and the affected Rustdoc for the confirmation
  scope, plus architecture §Operations and §Errors for the entry points.
- C13 roadmap replay and outstanding rows, Backlog §Findings for remaining
  causes, and `AGENTS.md` Current state. Point the idea's absorption link
  to the roadmap replay at retirement. Keep the reduction and oracle
  links in the sweep fixture notes.

## Open questions

- **Settled in Step 1.** All seven first refusing profiles report a line
  against a circular arc. The line endpoints of every pair lie strictly
  inside its supporting disc. The fixture notes record the clearances
  and prefix boundaries. Step 4 checks the corresponding prefix and
  full-program outcomes.
- **Settled in Step 2.** The seven pairs traced in Step 1 have a minimum
  endpoint clearance of `0.187680983`, which exceeds the linear tolerance
  and roundoff margin. ADR-0097 bounds each entire line inside its disc.
- **Settled in the Step 2 rework.** The first wheel replay reached another
  chord candidate in the prefixes `570` and `656` and downstream in
  `353`. The line and arc in each share an ordinary joint, and the only
  other root is beyond the finite line by `1.882834904`, `0.4` and
  `0.441860465`, respectively. Certify the portion of the line past the
  joint neighbourhood against the full supporting circle. This covers
  every arc parameter and avoids root or angle classification at the
  common endpoint. The [fixture notes](../../tests/fixtures/sweep/assemble-notched-arc/README.md#consecutive-line-and-arc-in-the-candidate-replay)
  record the pairs and roots. The controls hold an additional crossing,
  an endpoint contact, and a clearance below the margin to their refusals.
