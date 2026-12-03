---
name: release
description: Prepare a release of the crates and the Python package: version from the changelog, notes, bump, packaging proof, and the tag command for the human.
disable-model-invocation: true
argument-hint: <nothing, or a version to force, e.g. 0.2.0>
---

# /release — the tag is the release

Nothing is published from a laptop. The human pushes a `v*` tag;
`.github/workflows/release.yml` publishes the crates behind the `crates-io`
reviewer, the wheel and sdist behind the `pypi` reviewer, and opens a
GitHub Release from the version's `CHANGELOG.md` section. This skill
prepares the commit the tag points at. The scheme is
`.agents/rules/git.md` §Tags — read it first.

## Do

Read `## Unreleased` first. If it has no bullets, stop before
preparing a candidate. During the pilot, start at the first retirement
that yields a consumer-visible batch. Pin that retirement commit, record
the preparation start in the roadmap, and run steps 1–5 on the pinned
source. If a gate is pending at the checkpoint, record that gate and
continue preparation. For other batches, pin the clean tip of `main`.

1. **Check the source.** Verify that the pinned source is on `main`
   and create a clean temporary detached worktree at that commit for
   steps 1–5. Run `tools/gate-reuse.sh` there first
   (`.agents/rules/git.md`). If it prints a SHA, name and reuse that
   full gate (ADR-0085 §3). Otherwise run the full gate on the pinned
   tree in the background. Require the last finished CI on `main`
   green in every job, `python` included, and record its SHA and result
   with the pinned checks. Record any outstanding release gate while
   preparation continues. Name any open plan in the reply.
2. **Pick the version from `## Unreleased`.** Apply
   `.agents/rules/git.md` §The version to the last release. During the
   continuous flow pilot, through the C16 checkpoint and its release
   decision, a `### Breaking` bullet gives a minor bump and other
   consumer-visible bullets give a patch (ADR-0094, ADR-0121). Cross-check:
   - the commit bodies in `git log $(git describe --tags --match 'v*'
     --abbrev=0)..HEAD` — every public type or signature change they name
     has its `Breaking` bullet;
   - `tools/semver-gate.sh` passes.

   A body names a break the section lacks → add the bullet and say so. Any
   other disagreement → stop and ask. Give the decision as a derivation
   (bullets, commit hashes). For a candidate with release bullets, an
   argument overrides the number. State the default alongside it.
3. **Turn `Unreleased` into the version**: heading `## X.Y.Z — YYYY-MM-DD`,
   a fresh empty `## Unreleased` above. Tighten it for a reader of only
   `README.md` (`.agents/rules/git.md` §The changelog) — it is the release
   notes. `docs_refs` holds the heading format. During the pilot, run
   the public docs review below against this candidate before packaging.
4. **Bump** `[workspace.package].version` (drop `-dev`) and the seven
   `=X.Y.Z-dev` pins in `[workspace.dependencies]` — eight places, one
   edit. Run `cargo check` to catch a missed pin and refresh `Cargo.lock`.
   `arris-debug` has no version.
5. **Prove it publishes.** Stage the candidate release edits in the
   temporary worktree and save the staged diff against the pinned source
   as a patch. Run `cargo package --workspace --exclude arris-py --allow-dirty`
   — every crate packages and verifies (a failure in the workflow comes
   after some crates are already up, and a version can't be replaced).
   Then the wheel: `tools/py-test.sh`, then in its environment
   (`target/py-venv`, `twine` added) `maturin build --release`, `maturin
   sdist`, `twine check --strict` on both; the wheel's version is `X.Y.Z`,
   no `.dev0`. Confirm that the checked tree still matches the saved
   patch. If a check updated a release input, include the update and
   repeat the package checks on the final candidate.
6. **Record the first pilot publication decision.** When steps 1–5
   make the pilot's first batch eligible,
   use the maintainer's decision for this candidate if already given.
   Otherwise bring the maintainer the candidate source commit, version
   derivation and check results for a decision. Capture the eligibility
   time, candidate source commit, decision and reason in the cycle's
   roadmap (ADR-0121).
   If the maintainer defers, record that decision in the roadmap, remove
   the temporary worktree and stop here. The batch remains in
   `## Unreleased` on `main` for the next `/release`.
7. **Commit the release candidate.** Check that `main` is clean.
   Compare the tip to the pinned source. A roadmap-only update recording
   preparation or the publication decision can stay on the tip. If the
   tip has other changes, rerun preparation from that tip. Apply the
   saved patch and commit the bump, changelog and public docs edits as
   `chore(arris): release X.Y.Z`. The body gives step 2's derivation and
   the breaking list. `AGENTS.md`'s *Current state* records the release in
   the same commit. Include any eligibility and approval record from
   step 6 in the roadmap here. When a release follows `/close-cycle`, its
   `docs: close <cycle>` commit comes first. During the pilot the
   maintainer can also release before the checkpoint.
   Remove the temporary worktree once its checked edits are committed.
8. **Open the next `-dev`** in its own commit: `chore(arris): open
   X.(Y+1).0-dev`, same eight places. (Tagging this one by mistake is safe:
   `release.yml` refuses a pre-release.)
9. **Hand over the tag.** Include the source commit used for the checks.

   ```sh
   git tag vX.Y.Z <sha of step 7>
   git push origin main
   git push origin vX.Y.Z
   ```

   Remind them to approve `crates-io` and `pypi` with the tag's CI run in
   front of them (short when it rests on a green base; its summary says which) — each is the last checkpoint before a version exists
   forever. The first PyPI upload also needs the pending publisher
   registered (`release.yml`'s header).
10. **After they push, read the runs.** If the diff stays within the
   `tools/ci-reuse.sh` allow-list (ADR-0069), the release commit, the tag
   and the `-dev` commit rest on the nearest green commit of `main`.
   Their runs are minutes, and the `reused` job's summary names the base.
   If `reuse` prints `false`, say which paths left the allow-list and
   expect the full run. During the pilot, add the tag time and each
   registry's publication status to the cycle's roadmap. For each
   successful job, record its completion time and the interval from the
   earliest local verification of any included pilot fix (ADR-0106,
   ADR-0121). Date any follow-up added after the checkpoint.

## Public docs review

Read `README.md` and `docs/COMPARISON.md` against the candidate code and
`CHANGELOG.md`. Fix discrepancies before the package checks and report
the edits in the reply.

- In `README.md`, match the Features list to the capabilities in the code
  and changelog, match the "Not yet" list to the refusals the code returns,
  and check that every link resolves.
- In `docs/COMPARISON.md`, check each Arris cell against the candidate,
  match the Open CASCADE column to the `cadquery-ocp` pin in
  `tools/oracle/pyproject.toml`, check that each fixture path exists, and
  remeasure numbers or verify their fixture citations. Check that the
  limits in "What is not claimed" still hold.
- Keep cycle and plan references in the roadmap.

## When a publish fails partway

An upload can succeed even when Cargo times out waiting for the crates.io
index. The crates.io job checks the public index before each of up to three
Cargo publish attempts and excludes versions already indexed. It waits two
minutes between attempts and checks the index again after a final Cargo
failure. Once every version is present, the job can create or update the
GitHub Release with the tagged changelog section.

If the job fails, wait for the index to catch up and use
`gh run rerun <id> --failed` at the original tag. For a `429`, wait for
the registry's rate-limit window as well. A rerun asks the reviewer again.
The workflow comes from the tagged commit. Fix a broken workflow on
`main` and release it with a new version.

## Keep to

- Tagging, pushing, `cargo publish` and `twine upload` are the human's;
  this skill ends at the command it hands over.
- The version is stated only in `Cargo.toml` and the changelog.
- `Unreleased` is the source of the notes; the log only cross-checks it.
- The default minor bump follows step 2. Pre-1.0 it is the consumer's
  only breakage signal.
- A red suite, a dirty tree or an unreviewed fixture expectation stops the
  release.

`$ARGUMENTS`
