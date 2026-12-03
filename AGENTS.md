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
`SEED.md` for the charter and kickoff decisions, and `.agents/rules/*.md`
for git, docs lifecycle and kernel rules. Claude Code loads the rules
through `.claude/rules`. Use the plan's design references and document
headings to select relevant sections of `docs/ARCHITECTURE.md`,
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

**C1–C12 done and released (2026-09-12 to 11-22).** C12 adds exact
batched point classification, flat-edge and tangency fixes, touching
lumps, torus-pole revolves, tight bounds and per-face surface properties.
The cycle status lines are in `docs/ROADMAP.md`.
**C13 done and released (2026-11-28).** The CAD-Recode checkpoint builds
938 of 968 programs with 30 typed degeneracy refusals and zero checker failures or
internal errors. All 24 BenchCAD retainer programs agree with Open CASCADE.
ADR-0094 through ADR-0104 record the pilot and its geometry decisions.
The three BenchCAD gear loft prefixes meet the 30 s arris-gym body
worker deadline with Full validation and measurement (ADR-0105).
**C14 done and tagged (2026-12-01).** The shared checkpoint retired 15 pinned
BenchCAD arrangement faults and three tangent-boss regressions and
preserved all 24 retainer controls and 938 C13 CAD-Recode builds.
**C15 done and published (2026-12-03).** The shared checkpoint retired the
dovetail and sprocket faults and preserved the 40 BenchCAD controls and
938 CAD-Recode builds. Uniform solid scale landed in Rust and Python.
**C16 open (2026-12-03).** The pilot continues through its tangent-contact
checkpoint. The first plan repairs the two tangent-bore draws.
**Next:** `/work tangent-bore-arrangement`.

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
