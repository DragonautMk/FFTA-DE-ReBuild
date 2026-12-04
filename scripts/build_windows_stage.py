"""Build recomp.exe and the rom-data-read-audit test exe for a stage unit.

    python3 scripts/build_windows_stage.py stage/eNNN-validation [--keep-cache]

Runs the pinned `ffta-toolchain-windows:<recipe digest>` image offline, with
the host Cargo registry mounted read-only. Outputs go to the unit's own
`cargo-target`. The two executables are copied to `<stage>/bin/` and
`<stage>/bin/build.json` records their sha256, the git HEAD (provenance), the
toolchain tag and the fingerprint of the files the build read
(scripts/build_inputs.py: manifests, every non-ignored file under crates/,
tracked or not, and the repository files the dep-info names);
`<stage>/bin/inputs.json` lists them. Editing documentation keeps the
fingerprint. If an input changes during the build, the receipt says so and
the command fails. Then the Cargo cache is deleted (unless `--keep-cache`):
only the validated executables stay on the internal disk. Takes about 2
minutes for the CLI and 4 for the test exe on the internal disk.
"""

import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))
import build_inputs  # noqa: E402
from docker_toolchain_prune import RECIPES, current_tag  # noqa: E402

TARGET = "x86_64-pc-windows-gnu"
MINGW = "/usr/bin/x86_64-w64-mingw32-"


def checksum(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def cargo(stage, image, args, log):
    home = stage / "cargo-home"
    (home / "registry").mkdir(parents=True, exist_ok=True)
    cache = stage / "cargo-target"
    command = [
        "docker", "run", "--rm", "--network", "none", "--user", f"{os.getuid()}:{os.getgid()}",
        "--mount", f"type=bind,src={ROOT},dst={ROOT}",
        "--mount", f"type=bind,src={Path.home() / '.cargo/registry'},dst={home / 'registry'},readonly",
        "--workdir", str(ROOT), "--env", f"CARGO_HOME={home}",
        "--env", f"CARGO_TARGET_DIR={cache}", "--env", f"CARGO_BUILD_BUILD_DIR={cache}",
        "--env", f"CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER={MINGW}gcc",
        "--env", f"CC_x86_64_pc_windows_gnu={MINGW}gcc", "--env", f"AR_x86_64_pc_windows_gnu={MINGW}ar",
        image, "cargo", *args, "--offline", "--locked", "--release", "--target", TARGET,
        "-p", "recomp", "--bin", "recomp", "--message-format=json-render-diagnostics",
    ]
    with (stage / f"{log}.log").open("wb") as stderr:
        proc = subprocess.run(command, stdout=subprocess.PIPE, stderr=stderr, timeout=3600)
    if proc.returncode:
        raise SystemExit(f"{log}: cargo exit {proc.returncode}; see {stage / (log + '.log')}")
    messages = [json.loads(line) for line in proc.stdout.decode().splitlines() if line.startswith("{")]
    exe, = [m["executable"] for m in messages if m.get("reason") == "compiler-artifact"
            and m["target"]["name"] == "recomp" and m["target"]["kind"] == ["bin"] and m.get("executable")]
    exe = Path(exe)
    if not (exe.is_relative_to(cache) and exe.read_bytes()[:2] == b"MZ"):
        raise SystemExit(f"{log}: unexpected Cargo output {exe}")
    return exe


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("stage", type=Path)
    parser.add_argument("--keep-cache", action="store_true", help="keep <stage>/cargo-target")
    args = parser.parse_args()
    stage = args.stage.resolve()
    if not stage.is_relative_to(ROOT / "stage") or stage == ROOT / "stage":
        parser.error("use a stage/<task> directory")
    if stage == ROOT / "stage/e614-validation":
        parser.error("e614 holds the shared canonical executables")
    image = f"ffta-toolchain-windows:{current_tag(RECIPES['windows'])}"
    subprocess.run(["docker", "image", "inspect", image], stdout=subprocess.DEVNULL, check=True)
    head = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip()
    before = build_inputs.snapshot(ROOT)
    bin_dir = stage / "bin"
    bin_dir.mkdir(exist_ok=True)
    outputs = {}
    for name, cargo_args, log in (("recomp.exe", ["build"], "build"),
                                  ("recomp-tests.exe", ["test", "--features", "rom-data-read-audit", "--no-run"],
                                   "build-tests")):
        exe = cargo(stage, image, cargo_args, log)
        shutil.copyfile(exe, bin_dir / name)
        (bin_dir / name).chmod(0o755)
        outputs[name] = checksum(bin_dir / name)
        print(f"{name} {outputs[name]}")
    # An input edit during the build makes the inputs ambiguous: record it.
    try:
        inputs, files = build_inputs.fingerprint(before, ROOT, stage / "cargo-target",
                                                 exclude=[stage / "cargo-target", stage / "cargo-home"])
        problem = None
    except ValueError as error:
        inputs, files, problem = {}, {}, str(error)
    receipt = dict(status="AMBIGUOUS_SOURCES" if problem else "PASS", toolchain=image, git_head=head, **inputs,
                   sources_changed_during_build=bool(problem), inputs_problem=problem, target=TARGET, sha256=outputs)
    (bin_dir / "inputs.json").write_text(json.dumps(files, indent=2) + "\n")
    (bin_dir / "build.json").write_text(json.dumps(receipt, indent=2) + "\n")
    if not args.keep_cache:
        shutil.rmtree(stage / "cargo-target")
        shutil.rmtree(stage / "cargo-home")
    if problem:
        raise SystemExit(f"Build inputs are ambiguous ({problem}); rebuild before validating")


if __name__ == "__main__":
    main()
