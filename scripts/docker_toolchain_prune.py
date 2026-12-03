"""List or remove superseded ffta-toolchain-* Docker images.

The Buildx launchers tag each toolchain as
`ffta-toolchain-<platform>:<first 20 hex of sha256(recipe prefix)>`, where the
prefix is every line before `# End of cached toolchain`. They compute this in
scripts/linux/docker_toolchain.sh, scripts/windows/docker_toolchain.ps1 and
AndroidPort/scripts/build_android_docker.py. A tag that matches no current
recipe is superseded. Dry run by default; `--apply` untags them.

Untagging frees only layers that nothing else references. Layers kept by the
Buildx cache stay until the builder cache is pruned, which affects every
project on this Docker host and is not done here.
"""

import argparse
import hashlib
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[1]
RECIPES = {
    "windows": ROOT / "Dockerfile.windows",
    "linux": ROOT / "Dockerfile.linux",
    "android": ROOT / "AndroidPort/Dockerfile.android",
}
MARKER = "# End of cached toolchain"


def current_tag(recipe):
    lines = []
    for line in recipe.read_text(encoding="utf-8").splitlines():
        if line.rstrip("\r") == MARKER:
            return hashlib.sha256("".join(lines).encode()).hexdigest()[:20]
        lines.append(line.rstrip("\r") + "\n")
    raise ValueError(f"Missing toolchain boundary in {recipe}")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--apply", action="store_true", help="untag superseded images")
    args = parser.parse_args()
    keep = {f"ffta-toolchain-{name}:{current_tag(path)}" for name, path in RECIPES.items() if path.exists()}
    listing = subprocess.check_output(
        ["docker", "image", "ls", "--format", "{{.Repository}}:{{.Tag}}\t{{.Size}}"], text=True)
    stale = []
    for row in listing.splitlines():
        image, size = row.split("\t")
        if image.startswith("ffta-toolchain-"):
            current = image in keep
            print(f"{'keep ' if current else 'stale'} {image} {size}")
            if not current:
                stale.append(image)
    if args.apply and stale:
        subprocess.run(["docker", "image", "rm", *stale], check=True)
    elif stale:
        print("Dry run: pass --apply to untag the stale images.")


if __name__ == "__main__":
    main()
