"""Read-only disk inventory of this checkout and its workstation caches.

    python3 scripts/disk_report.py [--top N] [--home] [--docker]

Never reads target/ or out/ (ext4 images on the slow external NTFS disk) and
never follows dist/ links into them: `du` counts a link, not its target. It
changes nothing. Sections: free space, the largest internal project
directories, stage datasets and builds with the rule that keeps each one,
stage cold storage, git storage and, on request, home caches and `docker
system df`.
Reclaiming space is described in docs/development/STORAGE_CHECKLIST.md.
"""

import argparse
import json
from pathlib import Path
import shutil
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))
import stage_validation as stage  # noqa: E402

EXTERNAL = {"target", "out"}
GIB = 2**30


def du(paths, timeout=600):
    """Allocated bytes per path (`du -sxB1`, symlinks not followed)."""
    paths = [str(path) for path in paths]
    if not paths:
        return {}
    proc = subprocess.run(["du", "-sxB1", "--", *paths], capture_output=True, text=True, timeout=timeout)
    sizes = {}
    for line in proc.stdout.splitlines():
        size, path = line.split("\t", 1)
        sizes[path] = int(size)
    return sizes


def human(size):
    return f"{size / GIB:6.2f} GiB" if size >= GIB / 10 else f"{size / 2**20:6.0f} MiB"


def largest(directory, top, skip=()):
    children = [path for path in directory.iterdir()
                if path.name not in skip and not path.is_symlink()]
    sizes = du(children)
    return sorted(((size, Path(path)) for path, size in sizes.items()), reverse=True)[:top]


RETIRE_HINT = "`python3 scripts/stage_validation.py retire --apply` packs it"


def datasets(plan=None):
    """(revision, unit, generation, rule) for each hot stage dataset, with the
    rule from stage_validation.dataset_plan that keeps or retires it."""
    for revision, _, unit, generation, action, why in plan or stage.dataset_plan():
        yield revision, unit, generation, why if action != "retire" else f"{why}: {RETIRE_HINT}"


def builds(plan=None):
    """(unit, rule) for each stage build unit that still holds executables."""
    for unit, _, action, why in stage.build_plan(plan or stage.dataset_plan()):
        yield unit, why if action != "retire" else f"{why}: {RETIRE_HINT}"


def cold_storage():
    local = external = count = 0
    for entry in (ROOT / "stage").glob("*/*/target/cold-storage/*/entry.json"):
        data = json.loads(entry.read_text())
        count += 1
        if data.get("external_payload"):
            external += data.get("archive_bytes", 0)
        else:
            local += data.get("archive_bytes", 0)
    return count, local, external


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--top", type=int, default=12, help="largest entries per list (default 12)")
    parser.add_argument("--home", action="store_true", help="also size ~/.cargo, ~/.rustup and ~/.cache")
    parser.add_argument("--docker", action="store_true", help="also run `docker system df`")
    args = parser.parse_args(argv)

    usage = shutil.disk_usage(ROOT)
    print(f"Internal disk: {human(usage.free)} free of {human(usage.total)}")
    print("\nLargest project directories (target/ and out/ skipped):")
    for size, path in largest(ROOT, args.top, skip=EXTERNAL | {".git"}):
        print(f"  {human(size)}  {path.relative_to(ROOT)}")
    print("\nLargest stage directories:")
    for size, path in largest(ROOT / "stage", args.top):
        print(f"  {human(size)}  {path.relative_to(ROOT)}")
    plan = stage.dataset_plan()
    print("\nStage datasets:")
    for revision, unit, generation, rule in datasets(plan):
        size = du([generation])[str(generation)]
        print(f"  {human(size)}  e{revision[0]}-d{revision[1]} {unit.relative_to(ROOT / 'stage')}: {rule}")
    print("\nStage builds holding executables:")
    for unit, rule in builds(plan):
        size = du([unit / "work"])[str(unit / "work")]
        print(f"  {human(size)}  {unit.relative_to(ROOT / 'stage')}: {rule}")
    count, local, external = cold_storage()
    print(f"\nStage cold storage: {count} archives, {human(local)} local, {human(external)} on an external volume")
    git = du([ROOT / ".git"])[str(ROOT / ".git")]
    print(f"Git storage: {human(git)} (`git count-objects -vH` for loose objects)")
    if args.home:
        home = Path.home()
        paths = [home / ".cargo/registry", *sorted((home / ".rustup/toolchains").glob("*")),
                 *sorted((home / ".cache").glob("*"))]
        sizes = du([path for path in paths if path.exists() and not path.is_symlink()])
        print("\nHome caches (outside the project; the user decides):")
        for path, size in sorted(sizes.items(), key=lambda item: -item[1])[:args.top]:
            print(f"  {human(size)}  {path.replace(str(home), '~', 1)}")
    if args.docker:
        print("\nDocker:")
        proc = subprocess.run(["docker", "system", "df"], capture_output=True, text=True, timeout=120)
        print(proc.stdout.rstrip() or proc.stderr.rstrip())


if __name__ == "__main__":
    main()
