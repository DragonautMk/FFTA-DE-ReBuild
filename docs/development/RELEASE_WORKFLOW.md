# Release workflow

Build a release from a Git worktree of the exact release commit, not from a
separate clone or an untracked checkout inside the repository.
Check the candidate's CI results before treating the draft as ready. The
project-tooling tests run from `scripts/tests`; modules importing `scripts`
must make the checkout root available to Python from that directory.

1. Create the worktree outside the source tree:
   `git worktree add ../ffta-release-X.Y.Z <commit>`.
   Commit every release fix in the main repository first; never leave release
   changes only in the worktree.
2. Build and validate with `scripts/validation_unit.py` from the main
   repository, so receipts and retained evidence land in the main `target/`
   under the usual retention and cold-storage rules.
3. Write `docs/releases/vX.Y.Z.md`, tag the commit, then set
   `docs/releases/latest.json` to the new version and date and run
   `python3 scripts/project_memory.py render`: `CHANGELOG.md` then starts over
   with changes after this release.
4. After publishing, remove the worktree with `git worktree remove` and check
   `git worktree list`.

The distribution version comes from the release tag and release metadata.
Cargo currently reports the toolkit version. For example, the published
1.5.0 Linux package prints `recomp 0.2.0`, and the toolkit launcher compares
its own Cargo version against that CLI value. Check distribution labels and
toolkit compatibility independently when choosing a new version.

Check the final payloads against the checksum file and verify that the
included release evidence identifies the tagged commit or explicitly
identifies each carried-forward component. The retained 1.5.0 Linux hashes
match the published checksum file. Its `RELEASE-VALIDATION.json` still
names `82d7b281`, while the release tag and final-assets receipt name
`d2329b38`. The shipped hashes identify the shipped bytes, and those records
leave the final executable's source revision unresolved.

The 1.2.1 release predates this workflow. Its sources were built in an ignored
`.release12-work/` clone; that clone was removed after its changes were
verified identical to tag `v1.2.1`, and only its `target/` evidence remains
(see `.release12-work/README.md`).
