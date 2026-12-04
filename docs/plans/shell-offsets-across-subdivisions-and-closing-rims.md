# Plan: shell offsets across subdivisions and closing rims

- Started: 2026-12-04
- Milestone: Shell offsets beside the cycles (docs/ROADMAP.md)
- Idea: docs/ideas/shell-offsets-across-subdivisions-and-closing-rims.md (absorbed)

## Goal

An inward shell on the subdivided top of the fused box produces the same open cup as on an
equivalent single box. When an inward shell on convex planar stock leaves the selected opening
strictly above a surviving cavity, as on the chamfered box, it keeps the original exterior and
returns the cavity as a nested void. Both results carry provenance and pass Full after native read-back.

## Non-goals

- Arc joins, topology changes on outward shells, curved or nonconvex stock with a closing rim,
  and closure involving several distinct opening planes.
- Topology-changing offsets that still reach the selected plane. The existing path continues
  to handle openings it can build, including the 3.9 chamfer at thickness 0.05.
- General face merging, opening selection changes, and topology-changing `offset_faces`.

## Design deltas

- **Kernel contract.** Amend ADR-0049 §§2–4 and 7 for a subdivided opening and a sealed cavity.
  Keep the sharp join and the Full gate. The Rust `ops::shell` signature
  `(&mut Model, Body, &[Face], f64, ShellSide, &Control<'_>) -> Result<(Body, Provenance), OpError>`
  and the Python `Model.shell` and `arris.build.Solid.shell` signatures need no changes.
  Keep the existing reason enums and ADR-0048 §3's topology contract for `offset_faces`.
- **Sealed cavity.** In `arris-ops/src/shell/`, consider the new path after the existing
  rewrite returns `OffsetReason::Vanishes` for an inward shell with one opening. Certify the
  source is a single convex planar shell with straight edges: each oriented face plane
  supports all its vertices within the model and entity tolerances. Intersect the inward-shifted
  wall half-spaces with the fixed opening half-space. Require a bounded, full-dimensional
  cavity whose entire boundary clears the opening on the inside by a certified tolerance margin.
  Establish that margin at the extreme vertices of the convex result. An active or ambiguous
  opening plane, empty or collapsed cavity, or uncertified input preserves the original
  typed refusal. Reuse plane intersection and builder routines for shared edges and pcurves.
- **Coplanar subdivisions.** In `shell/rim.rs` and `shell/assemble.rs`, follow the edge keys
  the offset rewrite actually emits, including retained edges. On shared boundaries of
  adjacent selected coplanar faces, cancel common old and skin stretches using the actual
  intervals and retain the material-side pieces with consistent incidence. Preserve the
  outside wall faces and the surviving subdivisions. A coplanar neighbour that the caller
  leaves fixed still obeys the existing tangent-chain and opening rules.
- **Provenance.** Follow the existing shell conventions in the Data Model §Provenance.
  The sealed case retains the selected face as an exterior face modified into itself.
  Generating faces of the void name their wall origins; surviving copied edges and vertices
  name their parents, and new intersections name the source wall faces that define them.
  The void shell is generated from the source body. The fused case keeps each rim patch
  linked to its selected face and accounts for consumed seam entities and surviving intervals.
  Keep stable ordering and meter the new work under the public call's transaction.
- **Oracle.** The current OCCT driver returns empty on the subdivided fuse and returns
  the original 10-face stock on the 1-unit chamfered case. Use explicit independent reference
  constructions in the fixture oracle: subtract a 16 × 6 cavity extending through the top
  of the 18 × 8 × 6 reference box, and subtract the section-derived cavity polyhedron
  from the chamfered box. Both agree with the pinned Gym measures. Add an optional
  `oracle_reference` recipe to a fixture's shell step. `tools/oracle/oracle/recipe.py` builds
  it with the same parameters and probe tolerance, and the existing raw step hash covers it.
  Keep the Arris recipe and `Step::Shell` runner on the public
  shell call. Use the existing oracle tooling to generate the records and read back both STEPs.

## Steps

Grades select execution tiers per `.agents/tiers.md`. **[1]** routine, the design and tests are mechanical. **[2]** careful, a geometric or
numeric case within a given design. **[3]** unproven, an algorithm or bound to establish here.

- [x] Step 1 **[2]** — Register both ignored regressions and generate their expected records
  with the independent oracle constructions. Prove the comparator checks known volume, area,
  centroid, counts and probes. Run each ignored test explicitly and capture its baseline
  refusal. Check that the input bodies pass Full and that the fused recipe selects all three
  top faces. Add the passing 0.05-thickness chamfer control using the normal thick-solid oracle.
- [x] Step 2 **[3]** — Build the sealed cavity through public `shell` and record the
  decision in an ADR amending ADR-0049. Promote and bless the chamfered regression. Cover
  rigid poses, unequal tolerances around the near-touch case, an extant opening and an
  empty cavity (thickness 3). Audit provenance and test caller interruption and zero budget
  on the new path. Update the shell Rustdoc and add the sealed-cavity changelog bullet.
- [x] Step 3 **[2]** — Repair coplanar rim cancellation and assembly on the three selected
  top faces. Promote and bless the fused-box regression; compare against the single-box
  control. Cover reversed opening order, a fixed coplanar neighbour and the existing
  adjacent noncoplanar rims. Audit provenance and interruption on the repaired rim path.
  Update shell Rustdoc and add the subdivided-shell changelog bullet.
- [x] Step 4 **[1]** — Replay both pinned Gym programs on a candidate wheel and exercise
  both Python entry points with native write/read and provenance in the binding suite.
  Run the shell and offset corpus, properties and script histogram. Record the candidate
  revision and results in the fixture evidence.

Step 1 baseline on `0164f1c5`: both shell inputs pass Full with no unchecked rows,
and the fused opening points name exactly its three top faces. The fused shell
reports `kernel bug: a skin edge appended was not found` and the chamfered
shell reports `OffsetReason::Vanishes` on `+e17`. The 0.05-thickness
`shell/chamfer-rim-open` control passes the corpus through the normal oracle.
Both reference STEPs pass the comparator and Arris read-back in plain and
NURBS forms. Perturbing volume, area, centroid, face count, shell count
or a probe class in a scratch record makes the comparator reject each reference.

## Acceptance

| Fixture | Volume | Area | Centroid | Solids / shells |
|---|---:|---:|---|---:|
| `shell/fused-box` | 384 | 820 | (4, 0, −0.625) | 1 / 1 |
| `shell/vanishing-rim` | 198.39425099390857 | 403.6391022698653 | (0, 0, −1.1328399961517155) | 1 / 2 |

- Run `ARRIS_ORACLE_CACHE=off cargo nextest run -p arris --test corpus --test corpus_lint -E 'binary(corpus_lint) | test(/^shell_/) | test(/^offset_/)'`
  with the two promoted fixtures registered as `shell_fused_box` and `shell_vanishing_rim`.
  Require genus 0, the oracle's inertia and agreement at model/fixture tolerances. Record and
  assert Arris's counts separately if it retains more subdivisions than the reference box.
  Probe the fused mouth as outside and its rim as on; probe the sealed cap as on, material
  above the cavity as inside, and the cavity as outside. The native round trips must have
  zero Full violations or unchecked rows and preserve remapped provenance.
- Run `ARRIS_PROPTEST_CASES=256 cargo nextest run -p arris-ops --test shell --test shell_prop`.
  Keep the thin-plate, collapsed pin and pocket controls, both shell sides and the curved
  seam tests. Interrupt during each new path and check atomic rollback, including a retry
  from the same model with matching ids. Run `tools/script-corpus.sh` and require at least
  the existing 70 of 71 stages, with the same torus `SurfaceCollapses` refusal.
- Run `tools/py-test.sh tests/test_build_operations.py tests/test_operations.py -k shell`.
  In a Gym environment with the candidate wheel, run
  `python -m pytest --runxfail tests/test_regression.py -k 'shell-fused-box or shell-vanishing-rim'`.
  Use the programs and expected records from the pinned Gym revision.
  [Gym fixtures](https://github.com/arris-labs/arris-gym/tree/e9ce4dfe73aad5340cfc3040398122243e4f1750/tests/fixtures/regression)

## Docs to update on completion

- `docs/ARCHITECTURE.md` §Operations and §How a consumer's kernel facade maps on, and
  `docs/DATA-MODEL.md` §Provenance for the retained cap and new inner entities.
- `tests/fixtures/README.md` and `tools/oracle/README.md` for the explicit oracle recipe.
- `docs/ROADMAP.md` §Beside the cycles, and `AGENTS.md` current state with the results.

## Settled

- ADR-0127 requires both a positive interior ball and separation at every extreme vertex.
  Their common clearance is twice the widest source face, edge, vertex or model default
  tolerance, plus arithmetic allowances. Three poses straddle the closure and confirm that
  a gap can pass at default precision and preserve `Vanishes` with unequal tolerances.
- The transition is `t = 0.1 / sqrt(2)`. The opposing chamfers move from
  `±y + z = 3.1` to `±y + z = 3.1 - sqrt(2) * t`, so at thickness 0.1 the
  cavity already clears the opening. The open control is thickness 0.05.
