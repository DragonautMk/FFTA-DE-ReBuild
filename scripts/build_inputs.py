"""Fingerprint of the repository files that a Cargo build of `recomp` reads.

    before = build_inputs.snapshot(ROOT)                 # before the build
    ...                                                  # cargo build / test --no-run
    fields, files = build_inputs.fingerprint(before, ROOT, TARGET_DIR, exclude=[WORK])

The inputs are the workspace manifests (Cargo.toml, Cargo.lock,
rust-toolchain.toml and the local, git-excluded .cargo/config.toml), every
file under crates/ that git does not ignore, tracked or not, and any other
repository file named by the build's dep-info, such as assets and scripts that
`include_bytes!` embeds. All of crates/ counts because the recomp build script
declares `rerun-if-changed=../`; an untracked new module therefore changes the
fingerprint. The fingerprint is the SHA-256 of the sorted "sha256  path" lines.
Files that the compiler never reads, such as the task handoff, stay out, so
editing them keeps the fingerprint.

`fingerprint` raises ValueError when an input changed after the snapshot or
the dep-info names a repository file that the snapshot lacks (a git-ignored
file, or one created during the build). The recomp build script also embeds
the git revision and dirty flag: provenance that changes the executable bytes
but is not a compiler input here, so .git stays out.
"""

import hashlib
import os
from pathlib import Path
import re
import subprocess

MANIFESTS = ("Cargo.toml", "Cargo.lock", "rust-toolchain.toml", ".cargo/config.toml")


def sha256(path):
    with Path(path).open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def repository_files(root, *paths):
    """Tracked and untracked files that git does not ignore, plus the local
    Cargo configuration; symbolic links are not followed."""
    listed = subprocess.run(["git", "-C", str(root), "ls-files", "-z", "--cached", "--others",
                             "--exclude-standard", "--", *paths],
                            check=True, capture_output=True).stdout.decode()
    names = {name for name in listed.split("\0") if name}
    if not paths:
        names.add(".cargo/config.toml")
    return sorted(name for name in names if not (root / name).is_symlink() and (root / name).is_file())


def snapshot(root):
    """{path: sha256} of every repository file, taken before a build."""
    root = Path(root).resolve()
    return {name: sha256(root / name) for name in repository_files(root)}


def dep_info_paths(target_dir, base):
    """Normalized absolute paths named by the dep-info files under target_dir.
    Cargo's own files use absolute paths; rustc's (deps/ or build/*/*/out/)
    name workspace sources relative to the workspace root, base."""
    paths = set()
    for info in Path(target_dir).rglob("*.d"):
        for line in info.read_text(encoding="utf-8", errors="replace").splitlines():
            if line.startswith("#"):
                continue
            _, separator, dependencies = line.partition(": ")
            for dependency in re.split(r"(?<!\\) ", dependencies) if separator else ():
                if dependency:
                    path = Path(dependency.replace("\\ ", " "))
                    paths.add(Path(os.path.normpath(path if path.is_absolute() else base / path)))
    return paths


def fingerprint(before, root, target_dir, exclude=()):
    """({inputs_sha256, input_files, extra_inputs}, {path: sha256}) of a
    finished build whose snapshot was `before`."""
    root = Path(root).resolve()
    excluded = [Path(os.path.abspath(path)) for path in exclude]
    crates = {name for name in before if name.startswith("crates/")}
    inputs = crates | set(MANIFESTS).intersection(before)
    # Cargo also lists rerun-if-changed directories (crates/ and languages/).
    # Only their snapshotted descendants belong in the file digest. Check
    # membership again so a newly discovered module or locale cannot slip in.
    covered_dirs = {root / parent for name in crates for parent in Path(name).parents[:-1]}
    extra, unlisted = set(), set()
    unlisted.update(set(repository_files(root, "crates/")) - crates)
    for path in dep_info_paths(target_dir, root):
        if not path.is_relative_to(root) or any(path.is_relative_to(directory) for directory in excluded):
            continue
        name = path.relative_to(root).as_posix()
        if name in inputs or name.startswith(".git/"):
            continue
        if path in covered_dirs and path.is_dir() and not path.is_symlink():
            continue
        (extra if name in before else unlisted).add(name)
    if unlisted:
        raise ValueError("the build read repository files missing from the snapshot (ignored or created "
                         "during the build): " + ", ".join(sorted(unlisted)[:10]))
    inputs |= extra
    changed = sorted(name for name in inputs if (root / name).is_symlink() or not (root / name).is_file()
                     or sha256(root / name) != before[name])
    if changed:
        raise ValueError(f"{len(changed)} build inputs changed during the build: " + ", ".join(changed[:10]))
    files = {name: before[name] for name in sorted(inputs)}
    digest = hashlib.sha256("".join(f"{sha}  {name}\n" for name, sha in files.items()).encode()).hexdigest()
    return dict(inputs_sha256=digest, input_files=len(files), extra_inputs=sorted(extra)), files
