# Arris

A B-Rep geometric kernel in pure Rust: analytic and NURBS geometry,
tolerance-carrying topology in an arena, booleans with provenance,
tessellation, STEP. A library: any CAD, CAM or simulation tool can build on it; the first
consumer swaps it in behind a kernel facade once it passes that
application's probe corpus.

## Contributing from a fork

If you cloned a fork to submit a pull request, use this workflow.

1. Follow [Setup](#setup-once-per-clone), read the project and kernel rules
   below, and start a topic branch from the canonical repository's current
   `main`. Keep that branch rebased on upstream `main`. The plan and
   release pipeline below is for maintainer work.
2. Use an author email with a dotted domain. Write commit subjects in the
   form `type(scope): lower-case summary` without a trailing period. Keep
   merge commits and `Co-Authored-By`, `Claude-Session`, and
   `Generated with` trailers out of the branch.
3. Include a regression fixture and its oracle value for a geometry fix.
   Put new STEP data under `tests/fixtures/`. Propose changelog wording
   and describe any decision that needs an ADR in the pull request.
   The maintainer edits `CHANGELOG.md` and `docs/adr/` at landing.
4. Run [`tools/pr-check.sh`](tools/pr-check.sh) from the committed branch
   tip and fix any findings. It fetches canonical `main` and checks your
   commits, file placement, formatting, clippy, and the tests the change
   reaches. A passing check verifies the tip for the push hook. Push the
   branch to your fork and open a pull request against upstream `main`
   using the [template](.github/pull_request_template.md).

At startup, a top-level agent (including a plan conductor) reads
`SEED.md` §§1 and 9 for the charter and kickoff decisions. Open the rule
files relevant to the task. Use `.agents/rules/git.md` for commits and
verification, `.agents/rules/docs-lifecycle.md` for project docs and plans,
and `.agents/rules/kernel.md` for geometry, fixtures and the API. Claude
Code loads these through `.claude/rules`. Use the plan's design references
and document headings to select relevant sections of `docs/ARCHITECTURE.md`,
`docs/DATA-MODEL.md`, `docs/ROADMAP.md`, and the ADRs in `docs/adr/`.
Use the terms in `GLOSSARY.md`. Delegated plan steps use the conductor's
reading list and follow references as needed.
Skills live in
`.agents/skills/` (same symlink arrangement): the idea → plan → work →
retire → close-cycle → release pipeline, `contribute` for preparing a fork
PR, `review-pr` for maintainer review and landing, `refactor-review`
(structural debt, measured and read, as one idea), `inspect` for seeing geometry,
`map` for seeing the architecture (charts and checks derived from the code),
and for the human `/next`, `/handoff`, `/retro` and `/wait-what`.

## Setup (once per clone)

```sh
git config core.hooksPath .githooks   # fmt, clippy -D warnings before every commit; the path-scoped fast tests after it (verified before a push, ADR-0078)
cargo install cargo-nextest --locked  # the verification runs the fast profile under nextest
cargo install cargo-sweep --locked    # /retire-plan sweeps stale build output
# Optional, only for the fuzz targets in fuzz/ (outside the workspace):
rustup toolchain install nightly --profile minimal
cargo install cargo-fuzz --locked
```

## Current state

**C1–C16 done.** Releases through C15 are published. The C16 release is prepared for tagging. C16 preserves all 42 BenchCAD verdicts and 938 CAD-Recode builds.
**Shell offsets done.** The subdivided cup and sealed cavity match their pinned Gym records and pass Full after native read-back.
**Smooth loft parameters and bounds done.** Two Gym reductions match pinned measures. Three Gym lofts and all 15 gear workers match the padded extents and pass Full after native read-back.
**Box-and-upright fuse done.** Both pinned phone-stand prefixes pass Full after native read-back, with C16 continuity.
**BenchCAD wing fillets done.** All 114 targets and 44 agreement controls pass with Full native read-back and C16 continuity.
**Cylinder bridge fuse done.** The three-lobe reduction and Gym prefix pass Full after native read-back with C16 continuity.
**Through-bore coverage done.** The filleted I-beam Gym reduction and both pinned programs pass Full after native read-back. The transverse-bore reduction and all 56 pinned pistons also meet the padded bounds limit.
**BenchCAD rim chamfer and sprocket replays verified.** All ten chamfers reproduce the pinned refusal. All 120 sprockets complete with at least 2.275 s of deadline margin.
**Rounded-rim bounds done.** Two Gym reductions and both pinned BenchCAD programs meet the padded bounds limit and pass Full after native read-back.
**BenchCAD tangent keyways done.** The chamfer-rim and cylindrical bore-wall cuts and their controls match the oracle and pass Full after native read-back, with all 42 C16 BenchCAD verdicts and 938 CAD-Recode builds preserved.
**CAD-Recode sketch contacts done.** Cuts 366 and 394 agree with Open CASCADE and pass Full. The exact cut 71 and union 317 preserve typed same-lump refusals. CAD-Recode holds at 940 builds and all 42 C16 BenchCAD verdicts hold.
**BenchCAD cross-hole bounds rescore done.** All 198 pinned bodies pass Full after native read-back and both boxes meet the six-side limit. Residual measure differences leave 198 Gym outcomes unclassified. All 42 C16 verdicts and native digests hold.
**BenchCAD helical gear prefixes done.** Both pass the adaptive geometry gate and Full after native read-back. All 93 guarded three-section programs time out.
**Split-side chamfer Full validation done.** The overreaching chamfer gives a typed refusal and the nearby control passes Full after native read-back. Both consumer replays hold.
**Thin-box checker done.** Gym's minimum-width box passes Full live and after native read-back, with all 42 BenchCAD verdicts and 940 CAD-Recode builds preserved.
**Same-domain body unification done.** Gym's split cylinder cleans to four faces. Both downstream chamfers pass Full after native read-back, and all 42 BenchCAD native digests and 940 CAD-Recode builds hold.
**Next:** Reconcile Nightly and assess the [differential binary-cut classification finding](docs/BACKLOG.md#differential-binary-cut-probe-classifies-out-instead-of-in) for the next plan.

## Rules that are not derivable from the code

- Lower crates never name upper crates' types: `math` ← `geom` ← `topo` ←
  `check` ← `ops`/`mesh` ← `io` ← `debug` ← `arris` (ADR-0013).
- No panics on geometry; typed errors naming entities. The checker runs
  after every operation in debug builds. Every operation returns
  provenance. Deterministic ids and iteration. Details:
  `.agents/rules/kernel.md`.
- Every failure becomes a fixture with an oracle value; acceptance is a
  corpus run, never a picture. The agent looks at geometry itself with
  the `inspect` skill; the human has no better view of a shape.
- Decisions go in `docs/adr/`; `⚠ OPEN:` in a doc marks a deferred one.
  Kickoff decisions are in `SEED.md` §9 and are not re-litigated.
- Closure before breadth: a cycle keeps its own output operable before the
  kernel takes new input. An unopened cycle carries a name, never a
  number. It takes its number when opened. The cycle after the reader's
  is picked from its refusal histogram and the first consumer's
  regressions, not from a list (ADR-0020).
- During the continuous flow pilot, extended through the C16 checkpoint
  and its release decision (ADR-0094, ADR-0121), select each plan from
  current evidence under the two-plan cap. Reconcile Nightly in
  `docs/BACKLOG.md` §Findings at selection and record the reason and
  measured consumer deferrals in `docs/ROADMAP.md`. `/close-cycle` checks
  C16's shared acceptance and reviews the pilot. Start release preparation
  at the first retirement with consumer-visible bullets and bring the
  eligible batch to the maintainer. Opening the next cycle takes a
  separate decision.
- Update this file's "Current state" when a milestone lands; keep it under
  ~15 lines — the roadmap holds the detail.
- Backlog line → `/idea` (brainstorm, `docs/ideas/`) → `/plan` (todo,
  `docs/plans/`) → `/work` (one step, one commit) → `/retire-plan` (the
  diff reviewed against the plan, docs updated, plan deleted);
  `/close-cycle` at a roadmap boundary. Follow the version rule in
  `.agents/rules/git.md` for `/release`. Not every idea becomes a plan. Details:
  `.agents/rules/docs-lifecycle.md`.
- `/work <slug>` with no step **conducts** the plan: each step a fresh
  subagent on its tier (`.agents/tiers.md` maps tiers to models), then a
  fresh coordinator follows `retire-plan`'s SKILL.md. Use the harness
  completion waits in `.agents/rules/git.md`.
- Trunk-based git, `main` always green (a pushed tip is a verified commit,
  ADR-0078), commit per plan step, never push or publish unasked: `.agents/rules/git.md`. `main` carries the next
  version with `-dev`; a `v*` tag the human pushes is what publishes the
  workspace to crates.io. A change a consumer would notice writes its
  `CHANGELOG.md` bullet under `Unreleased` in the same commit, a break
  under `Breaking` — CI's semver gate holds it to that (ADR-0027).
- Reference trees (truck, monstertruck, Fornjot, Open CASCADE, FreeCAD,
  Rerun, and the application-side projects the requirements come from) are
  read-only and never copied, never `path =` deps. Where they live on this
  machine and what each is good for: `docs/notes/reference-trees.md` —
  gitignored and machine-local, so a fresh clone has to ask the human for
  it. Tracked docs say "the reference trees", never a path.
