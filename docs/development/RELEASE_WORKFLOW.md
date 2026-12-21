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

The 1.2.1 release predates this workflow. Its sources were built in an ignored
`.release12-work/` clone; that clone was removed after its changes were
verified identical to tag `v1.2.1`, and only its `target/` evidence remains
(see `.release12-work/README.md`).
