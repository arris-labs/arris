---
name: close-cycle
description: Close a finished cycle or run its shared checkpoint. Verify, reconcile findings, review design and glossary drift, and compress its roadmap section.
disable-model-invocation: true
argument-hint: <cycle or milestone, e.g. v0.2 — and optionally the next cycle's theme>
---

# /close-cycle — one roadmap, one section per cycle

`docs/ROADMAP.md` is a living design doc. Read the affected cycle or shared
checkpoint section and its linked evidence. A finished cycle keeps a
compact section, and the next section is appended when opened. Keep the
roadmap in one file.

## Who does what

The session runs on tier 3 (`.agents/tiers.md`) and keeps what is
judgement: the finished check (1), `ROADMAP.md` (its drift and 5–7, the
next cycle's pick), `AGENTS.md`, the commit and the hand-over. The reading
goes to fresh subagents started with the full gate, in the background, each
editing only its own files and never committing:

| Subagent | Tier | Files it edits |
|---|---|---|
| findings (2) | 2 | `docs/BACKLOG.md` |
| architecture drift (3) | 2 | `docs/ARCHITECTURE.md` and every page under `docs/architecture/` |
| data-model drift (3) | 2 | `docs/DATA-MODEL.md`, every page under `docs/data-model/` and `GLOSSARY.md` |
| public docs (4), outside the continuous flow pilot | 2 | `README.md`, `docs/COMPARISON.md` |

Each hands back its fixes with the code that proves each one, and anything
it could not settle. The session reads each `git diff` against those
hand-backs before step 9 and settles the open items itself; a fix it
doubts is reverted, not argued.

## Do

The continuous flow pilot uses C16 as its shared checkpoint
(ADR-0094, ADR-0121). Use the pilot instructions below for that close.

1. **Check it is finished.** Every line of the section done or moved to
   `docs/BACKLOG.md`; `docs/plans/` holds only `TEMPLATE.md`; the full gate
   (`.agents/rules/git.md`) green on this code: run `tools/gate-reuse.sh`
   first. It prints the sha of the nearest full gate already green on code
   this one has not changed (ADR-0085 §3): name that sha in the reply and
   reuse it. It prints none: run the full gate now, in the background, never
   waiting on CI. And
   last *finished* CI run on `main` green in every job (`gh run list
   --branch main`, `gh run view <id>`), since `oracle`, `wasm`, `parallel`
   and `python` run only there. A run still going is never watched: it is
   read again at the end of the close, and a red one stops it then.
   Stop and report any open acceptance requirement.
   At the shared checkpoint, run all acceptance in its roadmap section.
   Replay the three tangent-contact draws and their oracle-backed
   reductions, the ten earlier tangent-boss replays, all 42 pinned
   BenchCAD rows and the 968-program CAD-Recode corpus. Apply the
   roadmap's Full, oracle and continuity criteria.
   Run `tools/real-parts.sh` and `tools/script-corpus.sh`. Compare their
   results to the C15 baselines and account for any differences.
   Record the candidate and corpus identities with the results.
2. **Reconcile the findings** (`docs/BACKLOG.md` §Findings). At the shared
   checkpoint, start after the last contiguous reviewed run and advance
   the marker per the findings rules. For other cycles, start at the cycle
   opening.
   Account for every failing job in that range
   (`gh run list --workflow=nightly.yml`) with a finding, a regression
   fixture or a named exclusion. A failure the triage lists as known
   (`tools/nightly-known.txt`) is accounted for by its finding's block.
   Record each new signature with replay evidence. Walk every block:
   `State` current (`raw` with numbers → `measured`; shrunk → names
   its `regression/<slug>`), `Reproduce` still replays, fixed blocks
   deleted with their fixture lifted, stale ones rewritten or deleted.
   At the shared checkpoint, an accounted-for finding can stay open
   subject to the cycle's acceptance criteria.
3. **Whole-project drift review** (`docs/README.md`). Read
   the architecture and data-model indexes and every page in their topic
   trees, plus `ROADMAP.md` and `GLOSSARY.md`, against the code. Fix drift
   where the text lives and add a glossary entry for any missing term.
   Run `/map` for unresolved code paths across both trees. List the fixes
   in the reply, or say why nothing drifted.
4. **Public docs.** At the shared checkpoint skip this step. During the
   pilot, `/release` reviews public docs against its candidate.
   For other cycles, use the Public docs review in the `release` skill.
   List the fixes in the reply, or say why nothing drifted.
5. **Compress the finished section** to: goal, one `**Status: done <date>,
   tag `vN`.**` line naming the risk retired and the ADRs taken, then the
   short in / out / accept summary. Preserve incoming anchors and link
   detailed measurements, pins and replay commands to fixtures, reports
   or the previous roadmap at a pinned commit. Search `docs/`, `crates/`
   and `README.md` for rationale that belongs with a design or code decision.
   At the shared checkpoint, use `**Status: done <date>.**` and record
   corpus results, which evidence changed plan selection, recurring
   deferrals, Nightly coverage and verification-to-publication intervals
   where applicable. Record the first candidate's pinned source and
   preparation start, its eligibility time or the gate outstanding at
   the checkpoint, and the maintainer's decision and reason when given.
   Continue pending preparation and date follow-up evidence after close.
   Keep the maintainer's decision on whether to continue the pilot open
   until made.
6. **Open the next section and number it** (ADR-0020). At the shared
   checkpoint, leave the next section and its number for a separate
   decision and skip step 7.
   Otherwise open `## Cn — <name>`
   with goal, in, out, accept, from the roadmap's outline and the backlog.
   Choose the name by ADR-0020's rule — the refusal histogram over the
   real-part corpus and the first consumer's regressions, the consumer's
   ranking first while one waits on a swap — and record the numbers it was
   chosen on in the goal. Theme and in/out split are the **human's call**:
   propose; if the rule and backlog don't make it obvious, ask.
7. **`Spine:`** gains the new cycle by number; its name leaves "Named
   cycles, unordered"; the standing sections keep their numbers.
8. **`AGENTS.md` "Current state"**: one sentence for the closed cycle, keep
   `**Next:**` pointing to `/next`, still under ~15 lines. At the shared checkpoint, record the
   pilot decision if made or call out that it is pending.
9. Commit `docs: close <cycle>`, the body listing the docs updated and the
   drift fixed.
10. **Report the close.** Print `tools/step-rework.sh --since <the cycle's
    opening date>`, the per-tier rework table the grades are re-weighted on
    (`.agents/tiers.md`). At the shared checkpoint report whether `Unreleased`
    gives a release candidate and its default bump under `.agents/rules/git.md`
    §The version. The maintainer chooses whether and when to run `/release`.
    For other cycles, hand over to `/release` for the cycle-close minor
    bump when `Unreleased` has bullets. Tags and pushes stay the human's.
    Once a new cycle opens, suggest `/refactor` unless a
    `docs/ideas/refactor-*.md` is still open: its milestone plans run in the
    new cycle's side slot.

## CAD-Recode on the C13 candidate

This records the C13 replay and its original acceptance assertions.
Use the current cycle's roadmap criteria for its candidate.

Build the wheel with `maturin build --release` from `crates/arris-py` at
the pinned Arris checkpoint commit. Record that SHA and the wheel's
SHA-256. In a disposable shell, set `candidate_wheel` to the absolute path
of that wheel and `arris_gym_reference` to the path of the local arris-gym
reference checkout. Start the following block from the Arris checkout.
It runs the replay from a fresh checkout of the arris-gym baseline commit
so its lockfiles and corpus inputs come from the same revision.

```sh
set -eu
arris_checkout=$(git rev-parse --show-toplevel)
sha256sum "$candidate_wheel"
checkpoint_dir=$(mktemp -d)
git clone --no-checkout --no-hardlinks "$arris_gym_reference" "$checkpoint_dir/gym"
cd "$checkpoint_dir/gym"
git checkout --detach 90051d8c7f3f08ebb36f6a6a1c92ac60a042d84e
uv sync --locked --extra corpus
uv sync --locked --project tools/oracle --python /usr/bin/python3.12
uv pip install --python .venv/bin/python --no-deps --reinstall "$candidate_wheel"
candidate_version=$(.venv/bin/python -I - "$candidate_wheel" <<'PY'
import sys
from pathlib import Path

import arris
from packaging.utils import parse_wheel_filename

version = str(parse_wheel_filename(Path(sys.argv[1]).name)[1])
assert arris.__version__ == version, arris.__version__
assert Path(arris.__file__).resolve().is_relative_to(sys.prefix), arris.__file__
print(f"Imported arris {version} from {arris.__file__}", file=sys.stderr)
print(version)
PY
)

.venv/bin/python -E -s "$arris_checkout/.agents/skills/close-cycle/replay-reduction.py" \
  tests/fixtures/regression/cq-sketch-fuse-at-profile-vertex

.venv/bin/python -E -s tools/cq_corpus.py --corpus cadrecode \
  --oracle-rows tests/fixtures/c2/cadrecode/oracle.jsonl.gz \
  --out-dir "$checkpoint_dir/out" --work-dir "$checkpoint_dir/chunks"
```

Use the same helper with any measured reduction expected to succeed and
carrying an `oracle.json` in the pinned checkout. It verifies that the
oracle belongs to the program and compares volume, area, centroid and
bounds from five checker-clean sandbox runs at the fixture's comparison
tolerance. It also handles regression expectations that list only some of
the geometric measures. When a plan names a reduction, run this command
once with a locally available wheel as a preflight. A baseline geometry
refusal can be recorded as evidence.

Use the system Python 3.12 for the separate oracle environment. The pinned
oracle sandbox can read Open CASCADE's system libraries under that
interpreter's prefix. The corpus runner probes the oracle before reusing
the committed rows. Invoke the candidate interpreter directly because
`uv run --locked` syncs the lockfile's baseline Arris back into it. The
arris-gym fixture README's regeneration command uses frozen `--verdicts`
for baseline disagreements. Omit those verdicts for the candidate run
because a fixed row can make a frozen verdict abort the comparison. Use
fresh output and chunk directories for each candidate.

Check the raw Arris statuses and version in the finished table, and record
the status counts and digests with the checkpoint evidence.

```sh
.venv/bin/python -I - "$checkpoint_dir/out/fidelity.json.gz" "$candidate_version" <<'PY'
import gzip
import json
import sys

with gzip.open(sys.argv[1], "rt", encoding="utf-8") as file:
    table = json.load(file)
versions = {entry["row"]["versions"]["arris"] for entry in table["entries"]}
statuses = table["statuses"]
programs = table["programs"]
failures = programs - statuses["ok"]
print(f"Arris {', '.join(sorted(versions))}, {failures} failures in {programs} programs")
print(statuses)
assert versions == {sys.argv[2]}, versions
assert programs == 968, programs
assert table["oracle_statuses"]["ok"] == programs, table["oracle_statuses"]
assert failures < 76, failures
assert statuses["checker_fail"] == 0, statuses
PY
```

## Keep to

- The finished section shrinks to its five parts, however useful the rest
  reads; its facts move to the doc that owns them.
- The next cycle's scope is the human's: propose it, and leave its plans to
  `/idea` and `/plan`.
- The version moves only through `/release`.

`$ARGUMENTS`
