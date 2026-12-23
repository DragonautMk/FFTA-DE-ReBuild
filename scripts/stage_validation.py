"""Shared driver for "publish one EUR packed source and test it under Wine".

A publish unit is a `Spec` in a tracked file under scripts/stage_specs/ that
calls `main(SPEC, __file__)`; its outputs go to stage/<task>-validation/. The
spec either appends a new resource (`sources`) or extends an existing one
with the `new_ranges` of a pinned proof unit (`mode="extend"`). Commands:

    SPEC build [--test-only]      Windows CLI and audit-test executables in a
                                  build unit under stage/<task>/build (offline
                                  Docker toolchain, sources protected; the
                                  receipt fingerprints the build's inputs)
    SPEC build --linux            the same executables for native Linux
    SPEC BUILD_UNIT               drive: stage unit that keeps the new dataset,
    SPEC CLI_EXE TEST_EXE         from a build unit or two executables
    SPEC sources DATASET          cheap re-check of a published dataset
    SPEC retry WINE_UNIT BUILD_UNIT
                                  repeat only the reader test on the dataset
                                  that a failed Wine unit created and verified
    SPEC linux LINUX_BUILD_UNIT   native Linux unit under stage/<task>/linux:
                                  the CLI lifecycle, a dataset byte-identical
                                  to the Windows-published one, the reader test
    SPEC retire [--apply] [--keep-predecessor]
                                  list (or pack) superseded stage outputs
    python3 scripts/stage_validation.py retire [--apply]
                                  the same for any stage driver, without a spec

Nested modes run inside the units: `wine` (the stage unit's leased Wine
unit), `check` (CLI lifecycle and reader test), `compile`, `retry-check` and
`linux-check`.

Retention: only the newest PASS dataset per ROM stays hot, plus datasets named
in stage/retention-keep.json ({"<generation path>": "<consumer and reason>"})
for a pending comparison, datasets that the open-task handoff
(docs/development/TASK_HANDOFF.md) names by stage task, revision, unit or
generation (for example "E659/e381") and datasets that an unfinished unit
under stage/ protects. The newest is the predecessor of the next unit.
validation_unit runs `retire --apply` after every PASS unit that keeps
`resources` under stage/<task>/staging, whatever its driver, so a stage holds
one dataset between units and two while one runs (~0.55 GiB each for EUR).
Retiring packs the dataset into the stage's verified cold storage (zstd,
~27 MiB for EUR) instead of deleting it: `python3 scripts/cold_storage.py
--root stage/eNNN-validation/staging restore
target/validation/units/<unit>/work/resources` brings back the exact bytes.
The executables of stage/<task>/build units follow their stage: once it keeps
no hot dataset, their `work` is packed the same way (retired-build.json).

The check step: CLI `prepare` creates the dataset, `verify` accepts it and a
second `prepare` reuses it without changes. Every earlier resource must match
the predecessor byte for byte, and the new resource must equal the
concatenated ROM spans. The ignored ROM-gated test then runs under Wine, and
its JSON result must contain `expected`.
"""

from argparse import Namespace
from dataclasses import dataclass, field
import hashlib
import json
import os
from pathlib import Path
import datetime
import re
import shutil
import subprocess
import sys
import tomllib

if sys.flags.optimize:
    # Stage drivers, including untracked ones that import this module, use
    # `assert` for acceptance; -O would skip those checks and still record PASS.
    raise SystemExit("Stage validation needs assertions: run Python without -O "
                     "and with PYTHONOPTIMIZE unset.")

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))
from artifact_coordinator import NAME as LEASE  # noqa: E402
import build_inputs  # noqa: E402
import cold_storage  # noqa: E402
from docker_toolchain_prune import RECIPES, current_tag  # noqa: E402
from validation_unit import run_unit  # noqa: E402

EUR_ROM = ROOT / "rom/1194 - Final Fantasy Tactics Advance (E)(Surplus).gba"
EUR_HASH = "8fab1e390cb9d5e695bfdb86e81246892e1aa8c0cb4014db8235ff76538ea632"
WINE_ROOT = ROOT / "stage/e614-validation/wine"
WINESERVER = "/usr/lib/x86_64-linux-gnu/wine/wineserver"
DLL_OVERRIDES = "winemenubuilder.exe=d;winebth.sys=d"
KEEP_FILE = ROOT / "stage/retention-keep.json"
HANDOFF = ROOT / "docs/development/TASK_HANDOFF.md"
SPACE_EXCEPTION = "User requested no disk-space floor for European validation."
WINDOWS_TARGET = "x86_64-pc-windows-gnu"
LINUX_TARGET = "x86_64-unknown-linux-gnu"
# ffta-toolchain-linux:4d03ce78575926c3227a: Rust 1.100.0 on Debian Bookworm
# with the ALSA and udev headers that `recomp` links (local Docker digest).
LINUX_IMAGE = "sha256:0d01808a3be2e4748f3e88d83381621458f52b9f50c7290da5f17264eb54498e"
MINGW = "/usr/bin/x86_64-w64-mingw32-"
# Per target: Cargo environment, executable suffix and magic.
TARGETS = {
    WINDOWS_TARGET: dict(suffix=".exe", magic=b"MZ", env=[
        f"CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER={MINGW}gcc", f"CC_x86_64_pc_windows_gnu={MINGW}gcc",
        f"AR_x86_64_pc_windows_gnu={MINGW}ar"]),
    LINUX_TARGET: dict(suffix="", magic=b"\x7fELF", env=[]),
}
CARGO_REGISTRY = Path.home() / ".cargo/registry"


@dataclass(kw_only=True)
class Spec:
    task: str                       # "e680"; the stage directory is stage/<task>-validation
    revision: tuple[int, int]       # (extractor, decoder) of the new dataset
    previous: Path                  # predecessor generation directory
    previous_manifest_sha: str
    resource: str                   # manifest id of the new (append) or grown (extend) resource
    filename: str
    test: str                       # full libtest path of the ignored ROM-gated test
    mode: str = "append"            # "append": a new last resource from `sources`;
                                    # "extend": `resource` grows by the proof's new_ranges
    format: str = ""                # append: the new resource's format
    sources: list[tuple[int, int, str]] = field(default_factory=list)  # append: (offset, length, role)
    proof: Path | None = None       # proof unit whose evidence/result.json lists new_ranges
    proof_sha: str = ""             # sha256 of that result.json
    sizes: tuple[int, int] | None = None  # extend: resource bytes before and after
    test_env: dict[str, str] = field(default_factory=dict)  # env -> previous|dataset|result|proof
    expected: dict = field(default_factory=dict)  # result keys with exact values
    positive: list[str] = field(default_factory=list)  # result keys that must be > 0
    dependencies: list[str] = field(default_factory=list)
    name: str = ""                  # unit name stem (default: task)
    rom: Path = EUR_ROM
    rom_hash: str = EUR_HASH
    profile: str = "europe"
    timeout: int = 1800

    def __post_init__(self):
        if self.mode not in ("append", "extend"):
            raise ValueError(f"unknown mode {self.mode!r}")
        if self.mode == "extend" and (self.proof is None or not self.proof_sha):
            raise ValueError("extend mode needs proof and proof_sha")
        roles = {"previous", "dataset", "result"} | ({"proof"} if self.proof else set())
        if not set(self.test_env.values()) <= roles:
            raise ValueError(f"test_env roles must be among {sorted(roles)}")

    @property
    def label(self):
        return f"e{self.revision[0]}-d{self.revision[1]}"

    @property
    def previous_revision(self):
        return (self.revision[0] - 1, self.revision[1] - 1)

    @property
    def stem(self):
        return self.name or self.task

    @property
    def stage(self):
        return ROOT / "stage" / f"{self.task}-validation"

    @property
    def proof_file(self):
        return self.proof / "evidence/result.json" if self.proof else None


class CheckFailed(AssertionError):
    """An acceptance check failed. Raised by `require`, never skipped by -O."""


def require(condition, message="acceptance check failed"):
    """Acceptance check that also runs under `python -O` (unlike `assert`)."""
    if not condition:
        raise CheckFailed(message)


def checksum(path):
    with Path(path).open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def save(path, data):
    Path(path).write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")


def passed(path):
    data = json.loads(Path(path).read_text())
    require(data["status"] == "PASS", data)
    return data


def win(path):
    return "Z:" + str(path).replace("/", "\\")


def host_path(path, native=False):
    """A path as the executable sees it: native, or Wine's Z: drive."""
    return str(path) if native else win(path)


def execute(exe, work, log, args, env=None, timeout=1800, native=False):
    """Run exe under Wine (or natively), keep its output in work/log and require exit 0."""
    environment = dict(os.environ, **(env or {}))
    command = [str(exe), *args]
    if not native:
        environment.setdefault("WINEDLLOVERRIDES", DLL_OVERRIDES)
        command.insert(0, "wine")
    proc = subprocess.run(command, capture_output=True, text=True, errors="replace", env=environment,
                          timeout=timeout)
    text = proc.stdout + proc.stderr
    (work / log).write_text(text, encoding="utf-8")
    require(proc.returncode == 0, f"{log}: exit {proc.returncode}")
    return text


def wine(exe, work, log, args, env=None, timeout=1800):
    return execute(exe, work, log, args, env, timeout)


def cli(spec, exe, work, verb, target, expected, native=False):
    text = execute(exe, work, f"{verb}-{expected}.log",
                   ["rom-data", verb, host_path(spec.rom, native), host_path(target, native)], native=native)
    line, = (line for line in text.splitlines() if line.startswith(f"ROM_DATA action={expected} "))
    return line


def inventory(root):
    return {p.relative_to(root).as_posix(): checksum(p) for p in sorted(root.rglob("*")) if p.is_file()}


def wine_unit(name, script, verb, protected, result, evidence, env=(), timeout=1800):
    """Run `script verb` as a validation unit under the shared, leased Wine
    prefix (WINE_ROOT) and require the Wine server to have drained."""
    unit = run_unit(Namespace(
        name=name, protect=list(map(str, protected)), result=list(result), evidence=list(evidence),
        env=list(env), wine=False, wine_host=True, wineserver=WINESERVER, keep_path=[], keep_reason=None,
        keep_work=None, keep_hot=None, timeout=timeout, min_free_gib=0, reserve_gib=0,
        space_exception=SPACE_EXCEPTION,
        command=["/usr/bin/env", f"WINEDLLOVERRIDES={DLL_OVERRIDES}", sys.executable, str(script), verb],
    ), root=WINE_ROOT)
    require(passed(unit / "unit-result.json")["wine_server_drained"], f"{unit}: Wine server not drained")
    return unit


def build_executables(build, target=WINDOWS_TARGET):
    """{"cli": path, "test": path} (or only "test") from a PASS build unit for
    target, each executable checked against the unit's receipt."""
    passed(build / "unit-result.json")
    receipt = passed(build / "evidence/result.json")
    require(receipt["target"] == target, f"{build}: target {receipt['target']}")
    result = {}
    for key, row in receipt["artifacts"].items():
        path = build / "work" / row["executable"]
        require(path.is_file() and checksum(path) == row["sha256"], f"{key} executable changed: {path}")
        result[key] = path
    return result


def build_receipts(build):
    return [build / "unit-result.json", build / "evidence/result.json"]


def proof_result(spec):
    """The proof unit's PASS result, pinned by spec.proof_sha, or None."""
    if spec.proof is None:
        return None
    require(checksum(spec.proof_file) == spec.proof_sha, f"proof result changed: {spec.proof_file}")
    require(passed(spec.proof / "unit-result.json").get("wine_server_drained"), "proof unit did not drain Wine")
    proof = passed(spec.proof_file)
    require(proof.get("source_rom_sha256", spec.rom_hash) == spec.rom_hash, "proof is for another ROM")
    require(proof.get("manifest_sha256", spec.previous_manifest_sha) == spec.previous_manifest_sha,
            "proof is for another predecessor")
    return proof


def pieces(data, spans):
    """{(offset, length): bytes} of a resource stored as its spans in order."""
    cursor, result = 0, {}
    for span in spans:
        key = (span["offset"], span["length"])
        require(key not in result, f"duplicate span {key}")
        result[key] = data[cursor:cursor + span["length"]]
        cursor += span["length"]
    require(cursor == len(data), "spans do not cover the resource exactly")
    return result


def check_extension(spec, dataset, old, new, proof):
    """Extend mode: only spec.resource changes; it keeps every predecessor span
    byte for byte and gains exactly the proof's new_ranges, read from the ROM."""
    require(proof is not None and proof.get("new_ranges"), "extend mode needs a proof with new_ranges")
    require(old["coverage"] == new["coverage"] and len(old["resources"]) == len(new["resources"]))
    before = after = None
    for a, b in zip(old["resources"], new["resources"], strict=True):
        require(a["id"] == b["id"], f"resource order changed at {a['id']}")
        if b["id"] == spec.resource:
            before, after = a, b
            continue
        require(a == b, f"resource changed: {a['id']}")
        require(checksum(spec.previous / a["path"]) == checksum(dataset / b["path"]) == b["sha256"], a["path"])
    require(before is not None and after["path"] == spec.filename, f"{spec.resource} missing or renamed")
    strip = lambda row: {k: v for k, v in row.items() if k not in ("sources", "sha256")}
    require(strip(before) == strip(after), "only the sources and sha256 of the resource may change")
    added = proof["new_ranges"]
    require(after["sources"] == sorted([*before["sources"], *added], key=lambda span: span["offset"]),
            "sources are not the predecessor's plus the proof's")
    old_data, new_data = (spec.previous / spec.filename).read_bytes(), (dataset / spec.filename).read_bytes()
    require(spec.sizes is None or (len(old_data), len(new_data)) == tuple(spec.sizes), "resource sizes differ")
    require(len(new_data) == len(old_data) + sum(span["length"] for span in added))
    require(checksum(spec.previous / spec.filename) == before["sha256"], "predecessor resource differs from its manifest")
    require(checksum(dataset / spec.filename) == after["sha256"], "new resource differs from its manifest")
    delta = pieces(new_data, after["sources"])
    for key, content in pieces(old_data, before["sources"]).items():
        require(delta.pop(key) == content, f"predecessor span changed: {key}")
    rom = spec.rom.read_bytes()
    require(delta == {(s["offset"], s["length"]): rom[s["offset"]:s["offset"] + s["length"]] for s in added},
            "added spans differ from the ROM")
    return after["sha256"], len(old["resources"]) - 1, len(new["resources"]) + 1


def check_sources(spec, dataset, proof=None):
    """Compare the new dataset with its predecessor and the ROM; return
    (resource sha256, unchanged resources, files in the dataset)."""
    old = tomllib.loads((spec.previous / "manifest.toml").read_text())
    new = tomllib.loads((dataset / "manifest.toml").read_text())
    require(old["profile"] == new["profile"] == spec.profile and new["source_rom_sha256"] == spec.rom_hash)
    require((old["extractor_revision"], old["decoder_revision"]) == spec.previous_revision)
    require((new["extractor_revision"], new["decoder_revision"]) == spec.revision)
    if spec.mode == "extend":
        return check_extension(spec, dataset, old, new, proof)
    require(new["resources"][:-1] == old["resources"])
    require(new["coverage"] == [*old["coverage"], spec.resource])
    resource = new["resources"][-1]
    require((resource["id"], resource["path"], resource["format"]) == (spec.resource, spec.filename, spec.format))
    require(resource["dependencies"] == spec.dependencies)
    rom = spec.rom.read_bytes()
    require([(s["offset"], s["length"], s["role"]) for s in resource["sources"]] == spec.sources)
    for span in resource["sources"]:
        piece = rom[span["offset"]:span["offset"] + span["length"]]
        require(span["sha256"] == hashlib.sha256(piece).hexdigest())
    encoded = b"".join(rom[o:o + n] for o, n, _ in spec.sources)
    require((dataset / spec.filename).read_bytes() == encoded)
    for existing in old["resources"]:
        require(checksum(spec.previous / existing["path"]) == existing["sha256"], existing["path"])
        require(checksum(dataset / existing["path"]) == existing["sha256"])
    require(checksum(dataset / spec.filename) == resource["sha256"])
    return resource["sha256"], len(old["resources"]), len(new["resources"]) + 1


def reader_test(spec, test_exe, work, dataset, native=False):
    """Run the ROM-gated reader test under Wine (or natively); return its checked result."""
    test_result = work / "test-result.json"
    paths = dict(previous=spec.previous, dataset=dataset, result=test_result, proof=spec.proof_file)
    env = dict(FFTA_STATE_TEST_ROM=host_path(spec.rom, native),
               **{k: host_path(paths[v], native) for k, v in spec.test_env.items()})
    log = execute(test_exe, work, "linux-test.log" if native else "wine-test.log",
                  [spec.test, "--ignored", "--exact", "--nocapture", "--test-threads=1"], env, spec.timeout, native)
    require("1 passed; 0 failed; 0 ignored" in log, "the reader test did not pass")
    result = passed(test_result)
    require(all(result.get(key) == value for key, value in spec.expected.items()), result)
    require(all(result.get(key, 0) > 0 for key in spec.positive), result)
    return result


PENDING = dict(ordinary="pending", translated="pending", linux="pending", usa="pending", native_windows="pending")


def lifecycle(spec, exe, work, resources, proof, native=False):
    """CLI `prepare` creates the dataset in resources, the sources are checked,
    `verify` accepts it and a second `prepare` reuses it without writes.
    Returns (dataset, CLI receipt, inventory of resources)."""
    require(checksum(spec.rom) == spec.rom_hash)
    require(checksum(spec.previous / "manifest.toml") == spec.previous_manifest_sha)
    resources.mkdir()
    created = cli(spec, exe, work, "prepare", resources, "created", native=native)
    revision = resources / spec.rom_hash / "v1" / spec.label
    generation = (revision / "current").read_text().strip()
    require(re.fullmatch(r"generation-[a-zA-Z0-9_-]+", generation))
    dataset = revision / generation
    require(created.endswith(f" directory={host_path(dataset, native)}"))
    resource_sha, unchanged, files = check_sources(spec, dataset, proof)
    require(sum(path.is_file() for path in dataset.iterdir()) == files)
    before = inventory(resources)
    verified = cli(spec, exe, work, "verify", dataset, "verified", native=native)
    require(f" files={files} runtime=offline" in verified, f"verify did not accept the dataset: {verified}")
    reused = cli(spec, exe, work, "prepare", resources, "reused", native=native)
    require(reused.endswith(f" directory={host_path(dataset, native)}"), f"prepare did not reuse the dataset: {reused}")
    require(inventory(resources) == before)
    receipt = dict(status="PASS", revision=spec.label, dataset=dataset.relative_to(resources.parent).as_posix(),
                   manifest_sha256=checksum(dataset / "manifest.toml"), resource_sha256=resource_sha,
                   predecessor_manifest_sha256=spec.previous_manifest_sha, unchanged_resources=unchanged,
                   verified_files=files, cli_created_verified_reused=True)
    if proof is not None:
        receipt["proof_sha256"] = spec.proof_sha
    return dataset, receipt, before


def check(spec):
    work = Path(os.environ["FFTA_VALIDATION_WORK"])
    stage = Path(os.environ["FFTA_STAGE_WORK"])
    require(stage.parent.parent == spec.stage / "staging/target/validation/units", f"unexpected stage unit {stage}")
    cli_exe, test_exe = Path(os.environ["FFTA_STAGE_CLI"]), Path(os.environ["FFTA_STAGE_TEST"])
    proof = proof_result(spec)
    resources = stage / "resources"
    # The stage unit keeps the dataset manifest as evidence; the receipt keeps its hash.
    dataset, receipt, before = lifecycle(spec, cli_exe, work, resources, proof)
    save(work / "cli-result.json", receipt)
    result = reader_test(spec, test_exe, work, dataset)
    require(inventory(resources) == before)
    result.update(receipt, **PENDING)
    save(work / "result.json", result)


def proof_inputs(spec):
    return [spec.proof_file, spec.proof / "unit-result.json"] if spec.proof else []


def under_wine(spec, script):
    stage = Path(os.environ["FFTA_VALIDATION_WORK"])
    cli_exe, test_exe = os.environ["FFTA_STAGE_CLI"], os.environ["FFTA_STAGE_TEST"]
    build = os.environ.get("FFTA_STAGE_BUILD")
    protected = [script, Path(__file__).resolve(), spec.rom, cli_exe, test_exe, spec.previous,
                 *proof_inputs(spec), *(build_receipts(Path(build)) if build else [])]
    env = [f"FFTA_STAGE_CLI={cli_exe}", f"FFTA_STAGE_TEST={test_exe}", f"FFTA_STAGE_WORK={stage}"]
    unit = wine_unit(f"{spec.stem}-wine", script, "check", protected, ["result.json", "cli-result.json"],
                     ["test-result.json", "wine-test.log", "prepare-created.log", "verify-verified.log",
                      "prepare-reused.log"], env, spec.timeout)
    result = passed(unit / "evidence/result.json")
    dataset = stage / result["dataset"]
    require(checksum(dataset / "manifest.toml") == result["manifest_sha256"])
    require(checksum(dataset / spec.filename) == result["resource_sha256"])
    result.update(wine_unit=unit.relative_to(ROOT).as_posix(), wine_server_drained=True)
    if build:
        result.update(build_unit=Path(build).relative_to(ROOT).as_posix(),
                      build_inputs_sha256=passed(Path(build) / "evidence/result.json").get("inputs_sha256"))
    shutil.copyfile(script, stage / "driver.py")
    save(stage / "result.json", result)


def drive(spec, script, *executables):
    """Stage unit for CLI_EXE TEST_EXE, or for the executables of one Windows
    build unit (`build` below)."""
    build = None
    if len(executables) == 1:
        build = executables[0]
        built = build_executables(build)
        cli_exe, test_exe = built["cli"], built["test"]
    else:
        cli_exe, test_exe = executables
    staging = spec.stage / "staging"
    staging.mkdir(parents=True, exist_ok=True)
    # Keeping `resources` under stage/<task>/staging makes validation_unit run
    # retire(apply=True) once this unit passes.
    protected = [script, Path(__file__).resolve(), cli_exe, test_exe, *proof_inputs(spec),
                 *(build_receipts(build) if build else [])]
    run_unit(Namespace(
        name=f"{spec.task}-{spec.label.split('-')[0]}-stage", protect=list(map(str, protected)),
        result=["result.json"], evidence=["driver.py"],
        env=[f"FFTA_STAGE_CLI={cli_exe}", f"FFTA_STAGE_TEST={test_exe}", *([f"FFTA_STAGE_BUILD={build}"] if build else [])],
        wine=False, wine_host=False, wineserver=None, timeout=spec.timeout + 600, keep_work=None,
        keep_path=["resources"], keep_reason=f"Current {spec.profile} {spec.label} dataset for later validation",
        # Peak growth: one new dataset (~0.55 GiB EUR) plus logs.
        keep_hot=f"Current verified {spec.profile} {spec.label} dataset", min_free_gib=0, reserve_gib=1,
        space_exception=SPACE_EXCEPTION, command=[sys.executable, str(script), "wine"],
    ), root=staging)


def toolchain_image(target):
    """Resolve the current local Windows recipe once for both artifacts."""
    if target == LINUX_TARGET:
        return LINUX_IMAGE
    require(target == WINDOWS_TARGET, f"Unknown toolchain target {target}")
    tag = f"ffta-toolchain-windows:{current_tag(RECIPES['windows'])}"
    image = subprocess.check_output(
        ["docker", "image", "inspect", "--format", "{{.Id}}", tag], text=True,
    ).strip()
    require(re.fullmatch(r"sha256:[0-9a-f]{64}", image), f"Invalid local image ID for {tag}")
    return image


def compile_binary(work, name, audit, target=WINDOWS_TARGET, *, image=None):
    """Build recomp (or its audit test executable) for target offline in the
    pinned toolchain image; return its artifact row."""
    config = TARGETS[target]
    cargo_home, output_dir = work / "cargo-home", work / "cargo-target"
    (cargo_home / "registry").mkdir(parents=True, exist_ok=True)
    command = [
        "docker", "run", "--rm", "--network", "none", "--user", f"{os.getuid()}:{os.getgid()}",
        "--mount", f"type=bind,src={ROOT},dst={ROOT}",
        "--mount", f"type=bind,src={CARGO_REGISTRY},dst={cargo_home}/registry,readonly",
        "--workdir", str(ROOT), "--env", f"CARGO_HOME={cargo_home}",
        "--env", f"CARGO_TARGET_DIR={output_dir}", "--env", f"CARGO_BUILD_BUILD_DIR={output_dir}",
        *(arg for variable in config["env"] for arg in ("--env", variable)),
        image or toolchain_image(target), "cargo", "test" if audit else "build", "--offline", "--locked", "--release",
        "--target", target, "-p", "recomp", "--bin", "recomp", "--message-format=json-render-diagnostics",
    ]
    if audit:
        command += ["--features", "rom-data-read-audit", "--no-run"]
    output = work / f"{name}-cargo.jsonl"
    with (work / f"{name}-build.log").open("wb") as log, output.open("wb") as messages:
        subprocess.run(command, cwd=ROOT, stderr=log, stdout=messages, check=True, timeout=3600)
    messages = [json.loads(line) for line in output.read_text().splitlines()]
    require(messages[-1] == {"reason": "build-finished", "success": True}, f"{name} build failed")
    artifact, = [entry for entry in messages if entry["reason"] == "compiler-artifact"
                 and entry["target"]["name"] == "recomp" and entry["target"]["kind"] == ["bin"]
                 and entry["profile"]["test"] == audit and entry["executable"]]
    executable = Path(artifact["executable"])
    require(executable.is_relative_to(output_dir), f"unexpected Cargo output {executable}")
    binary = work / "bin" / (("recomp-tests" if audit else "recomp") + config["suffix"])
    binary.parent.mkdir(exist_ok=True)
    shutil.copy2(executable, binary)
    require(binary.read_bytes()[:len(config["magic"])] == config["magic"], f"{binary} is not a {target} executable")
    return dict(executable=binary.relative_to(work).as_posix(), sha256=checksum(binary),
                features="rom-data-read-audit" if audit else "default")


def compile_executables(script):
    """Inside a build unit: the CLI (unless test-only) and the audit test for
    FFTA_STAGE_TARGET (Windows by default). The receipt carries the
    fingerprint of the files the build read (build_inputs), and inputs.json
    lists them; an input that changes during the build fails the unit."""
    work = Path(os.environ["FFTA_VALIDATION_WORK"])
    target = os.environ.get("FFTA_STAGE_TARGET", WINDOWS_TARGET)
    shutil.copyfile(script, work / "driver.py")
    before = build_inputs.snapshot(ROOT)
    image = toolchain_image(target)
    artifacts = {}
    if os.environ.get("FFTA_STAGE_TEST_ONLY") != "1":
        artifacts["cli"] = compile_binary(work, "cli", False, target, image=image)
    artifacts["test"] = compile_binary(work, "test", True, target, image=image)
    try:
        inputs, files = build_inputs.fingerprint(before, ROOT, work / "cargo-target", exclude=[work])
    except ValueError as error:
        raise CheckFailed(str(error)) from None
    save(work / "inputs.json", files)
    save(work / "result.json", dict(status="PASS", target=target, toolchain_image=image,
                                    **inputs, artifacts=artifacts))


def build(spec, script, test_only=False, target=WINDOWS_TARGET):
    """Executables for this spec in a validation unit under stage/<task>/build:
    offline, in the pinned toolchain image of target, with the workspace
    sources protected for the whole build."""
    output = spec.stage / "build"
    output.mkdir(parents=True, exist_ok=True)
    protected = [script, Path(__file__).resolve(), ROOT / "scripts/build_inputs.py",
                 ROOT / "Cargo.toml", ROOT / "Cargo.lock", ROOT / "rust-toolchain.toml", ROOT / "crates"]
    linux = target == LINUX_TARGET
    if not linux:
        protected.extend([RECIPES["windows"], ROOT / "scripts/docker_toolchain_prune.py"])
    platform = "Linux" if linux else "Wine"
    what = "test executable" if test_only else "CLI and test executables"
    # e680-conditional-audio-{windows-build,test-rebuild,linux-build,linux-test-rebuild}
    kind = "test-rebuild" if test_only else "build" if linux else "windows-build"
    # Windows E-unit builds keep the recorded no-floor exception; Linux builds
    # use the standard floor plus the release build's scratch (2-4 GiB).
    space = (dict(min_free_gib=5, reserve_gib=4, space_exception=None) if linux else
             dict(min_free_gib=0, reserve_gib=0, space_exception=SPACE_EXCEPTION))
    return run_unit(Namespace(
        name=f"{spec.stem}-{'linux-' if linux else ''}{kind}", protect=list(map(str, protected)),
        result=["result.json"],
        evidence=["driver.py", "inputs.json", "test-build.log", *([] if test_only else ["cli-build.log"])],
        env=[f"FFTA_STAGE_TEST_ONLY={int(test_only)}", f"FFTA_STAGE_TARGET={target}"], wine=False, wine_host=False,
        wineserver=None, timeout=7600, keep_work=None, keep_path=["bin"],
        keep_reason=f"{spec.task} {what} for its {platform} validation",
        keep_hot=f"{spec.task} {what} needed for its {platform} validation", **space,
        command=[sys.executable, str(script), "compile"],
    ), root=output)


def retry_inputs(spec, failed, build):
    """A reader-only retry reuses the dataset that a failed Wine unit created
    and verified. Require that unit's CLI receipt, a drained Wine server and
    released leases, and an unchanged dataset (sources re-checked) before any
    reader runs. Returns (dataset, CLI receipt, test executable)."""
    report = json.loads((failed / "unit-result.json").read_text())
    require(report["status"] == "FAIL" and report.get("wine_server_drained") and not report.get("leases_retained"),
            f"{failed.name}: retry needs a finished FAIL unit with a drained Wine server")
    receipt = passed(failed / "work/cli-result.json")
    require(receipt["revision"] == spec.label and receipt.get("cli_created_verified_reused"), "no CLI phase receipt")
    units = spec.stage / "staging/target/validation/units"
    datasets = [unit / "work" / receipt["dataset"] for unit in sorted(units.glob(f"{spec.task}-*-stage-*"))
                if (unit / "work" / receipt["dataset"] / "manifest.toml").is_file()]
    require(len(datasets) == 1, f"expected one stage dataset for {receipt['dataset']}, found {len(datasets)}")
    dataset, = datasets
    require(checksum(dataset / "manifest.toml") == receipt["manifest_sha256"], "the dataset manifest changed")
    require(checksum(spec.rom) == spec.rom_hash)
    require(checksum(spec.previous / "manifest.toml") == spec.previous_manifest_sha)
    resource_sha, _, _ = check_sources(spec, dataset, proof_result(spec))
    require(resource_sha == receipt["resource_sha256"], "the dataset changed since its CLI verification")
    return dataset, receipt, build_executables(build)["test"]


def retry_check(spec):
    work = Path(os.environ["FFTA_VALIDATION_WORK"])
    failed, build = Path(os.environ["FFTA_STAGE_FAILED"]), Path(os.environ["FFTA_STAGE_BUILD"])
    dataset, receipt, test_exe = retry_inputs(spec, failed, build)
    before = inventory(dataset)
    result = reader_test(spec, test_exe, work, dataset)
    require(inventory(dataset) == before, "the reader changed the dataset")
    result.update(receipt, dataset=dataset.relative_to(ROOT).as_posix(), original_cli_unit=failed.name, **PENDING)
    save(work / "result.json", result)


def retry(spec, script, failed, build):
    """Repeat only the reader test on a fresh Wine lease (see retry_inputs)."""
    dataset, _, test_exe = retry_inputs(spec, failed, build)
    protected = [script, Path(__file__).resolve(), spec.rom, spec.previous, *proof_inputs(spec),
                 failed / "unit-result.json", failed / "work/cli-result.json", dataset, *build_receipts(build), test_exe]
    return wine_unit(f"{spec.stem}-retry-wine", script, "retry-check", protected, ["result.json"],
                     ["test-result.json", "wine-test.log"], [f"FFTA_STAGE_FAILED={failed}", f"FFTA_STAGE_BUILD={build}"],
                     spec.timeout)


def windows_reference(spec):
    """(dataset, result, unit) of the spec's Windows-published dataset: its
    PASS stage unit, or the PASS reader-only retry of a failed one."""
    found = []
    for unit in sorted((spec.stage / "staging/target/validation/units").glob(f"{spec.task}-*-stage-*")):
        result = unit / "evidence/result.json"
        if result.is_file() and (data := json.loads(result.read_text()))["status"] == "PASS":
            found.append((unit / "work" / data["dataset"], data, unit))
    for unit in sorted((WINE_ROOT / "target/validation/units").glob(f"{spec.stem}-retry-wine-*")):
        result = unit / "evidence/result.json"
        if result.is_file() and (data := json.loads(result.read_text()))["status"] == "PASS":
            found.append((ROOT / data["dataset"], data, unit))
    require(len(found) == 1, f"expected one Windows-published {spec.label} dataset, found {len(found)}")
    dataset, data, unit = found[0]
    passed(unit / "unit-result.json")
    require(data["revision"] == spec.label, f"{unit.name}: revision {data['revision']}")
    require(checksum(dataset / "manifest.toml") == data["manifest_sha256"], f"{dataset} changed")
    return dataset, data, unit


def linux_check(spec, script):
    """Inside the Linux unit: the native CLI lifecycle, a dataset identical
    file for file to the Windows-published one, and the reader test run
    natively with the same expected result."""
    work = Path(os.environ["FFTA_VALIDATION_WORK"])
    build = Path(os.environ["FFTA_STAGE_BUILD"])
    built = build_executables(build, LINUX_TARGET)
    reference, published, unit = windows_reference(spec)
    dataset, receipt, before = lifecycle(spec, built["cli"], work, work / "resources", proof_result(spec), native=True)
    require(inventory(dataset) == inventory(reference), "the Linux dataset differs from the Windows-published one")
    require(receipt["manifest_sha256"] == published["manifest_sha256"])
    save(work / "cli-result.json", receipt)
    result = reader_test(spec, built["test"], work, dataset, native=True)
    require(inventory(work / "resources") == before, "the reader changed the dataset")
    result.update(receipt, platform="linux", target=LINUX_TARGET, toolchain_image=LINUX_IMAGE,
                  build_unit=build.relative_to(ROOT).as_posix(),
                  build_inputs_sha256=passed(build / "evidence/result.json").get("inputs_sha256"),
                  executables={key: checksum(path) for key, path in built.items()},
                  windows_reference=dict(unit=unit.relative_to(ROOT).as_posix(),
                                         dataset=reference.relative_to(ROOT).as_posix()),
                  equal_to_windows=True, **dict(PENDING, linux="pass"))
    shutil.copyfile(script, work / "driver.py")
    save(work / "result.json", result)


def linux(spec, script, build):
    """Native Linux unit under stage/<task>/linux (linux_check). Its dataset is
    scratch, removed on PASS: the Windows-published one stays the reference."""
    built = build_executables(build, LINUX_TARGET)
    reference, _, unit = windows_reference(spec)
    output = spec.stage / "linux"
    output.mkdir(parents=True, exist_ok=True)
    protected = [script, Path(__file__).resolve(), spec.rom, spec.previous, *proof_inputs(spec),
                 *build_receipts(build), *built.values(), reference, unit / "unit-result.json",
                 unit / "evidence/result.json"]
    return run_unit(Namespace(
        name=f"{spec.stem}-linux", protect=list(map(str, protected)), result=["result.json", "cli-result.json"],
        evidence=["driver.py", "test-result.json", "linux-test.log", "prepare-created.log", "verify-verified.log",
                  "prepare-reused.log"],
        env=[f"FFTA_STAGE_BUILD={build}"], wine=False, wine_host=False, wineserver=None,
        timeout=spec.timeout + 600, keep_work=None, keep_path=[], keep_reason=None, keep_hot=None,
        # Peak growth: one native dataset (~0.55 GiB for EUR) plus logs.
        min_free_gib=5, reserve_gib=1, space_exception=None,
        command=[sys.executable, str(script), "linux-check"],
    ), root=output)


def stage_datasets(rom_hash=None):
    """Rows of (revision, status, unit, generation) for the stage units under
    stage/*/staging that keep a dataset, for one ROM or all of them."""
    rows = []
    for unit in sorted((ROOT / "stage").glob("*/staging/target/validation/units/*")):
        result = unit / "unit-result.json"
        if not result.is_file():
            continue
        status = json.loads(result.read_text()).get("status")
        for generation in sorted((unit / "work/resources").glob(f"{rom_hash or '*'}/v1/*/generation-*")):
            match = re.fullmatch(r"e(\d+)-d(\d+)", generation.parent.name)
            if match:
                rows.append((tuple(map(int, match.groups())), status, unit, generation))
    return rows


def unfinished_inputs():
    """{protected input: unit} for stage units that have not finished: a
    `running` receipt, or a lease still on the unit (an interrupted or
    timed-out unit keeps its lease as diagnostic protection). Units rooted in
    target/ are not read: stage drivers keep their units under stage/."""
    inputs = {}
    for pattern in ("*/target/validation/units/*/unit-result.json",
                    "*/*/target/validation/units/*/unit-result.json"):
        for receipt in sorted((ROOT / "stage").glob(pattern)):
            data = json.loads(receipt.read_text())
            if data.get("status") in ("PASS", "FAIL") and not (receipt.parent / LEASE).exists():
                continue
            for path in data.get("protected", []):
                inputs[Path(os.path.abspath(path))] = receipt.parent
    return inputs


def user_of(path, inputs):
    """The unfinished unit that protects path, one of its ancestors or descendants."""
    path = Path(os.path.abspath(path))
    for protected, unit in inputs.items():
        if protected == path or protected in path.parents or path in protected.parents:
            return unit
    return None


def handoff_reference(text, unit, generation=None, revision=None):
    """The token by which open work in the handoff names this unit, or None.

    Tokens: the unit and generation names and their random suffixes, the
    revision ("e381") and the stage task ("e659" from stage/e659-validation),
    as whole words in any case. Over-matching only keeps an output longer."""
    tokens, suffixes = [unit.name], [unit.name.rsplit("-", 1)[-1]]
    if generation is not None:
        tokens.append(generation.name)
        suffixes.append(generation.name.removeprefix("generation-"))
    if revision is not None:
        tokens.append(f"e{revision[0]}")
    stage = re.match(r"(e\d+)-", unit.parents[4].name)
    if stage:
        tokens.append(stage[1])
    tokens += [suffix for suffix in suffixes if len(suffix) >= 6]
    for token in tokens:
        if re.search(rf"(?<!\w){re.escape(token)}(?!\w)", text, re.IGNORECASE):
            return token
    return None


def named_keeps():
    named = json.loads(KEEP_FILE.read_text()) if KEEP_FILE.is_file() else {}
    return {(ROOT / path).resolve(): reason for path, reason in named.items()}


def dataset_plan(keep=(), inputs=None):
    """Rows of (revision, status, unit, generation, action, why). action is
    "retire" (a superseded PASS dataset), "keep" or "report" (not PASS: the
    owner decides). Kept: the newest PASS dataset per ROM, the paths in keep,
    datasets named in KEEP_FILE or by the handoff, and datasets that an
    unfinished unit protects."""
    rows = stage_datasets()
    named, keep = named_keeps(), {Path(path).resolve() for path in keep}
    handoff = HANDOFF.read_text() if HANDOFF.is_file() else ""
    inputs = unfinished_inputs() if inputs is None else inputs
    newest = {}
    for revision, status, unit, generation in rows:
        rom = generation.parents[2].name
        if status == "PASS":
            newest[rom] = max(newest.get(rom, revision), revision)
    plan = []
    for revision, status, unit, generation in rows:
        latest = newest.get(generation.parents[2].name)
        if user := user_of(unit / "work/resources", inputs):
            action, why = "keep", f"protected by unfinished unit {user.relative_to(ROOT)}"
        elif status != "PASS":
            action, why = "report", f"{status}: owner decides"
        elif revision == latest:
            action, why = "keep", "newest PASS"
        elif generation.resolve() in keep:
            action, why = "keep", "predecessor of this spec"
        elif generation.resolve() in named:
            action, why = "keep", f"named in {KEEP_FILE.name}: {named[generation.resolve()]}"
        elif token := handoff_reference(handoff, unit, generation, revision):
            action, why = "keep", f"handoff names {token!r}"
        else:
            action, why = "retire", f"superseded by e{latest[0]}-d{latest[1]}"
        plan.append((revision, status, unit, generation, action, why))
    return plan


def build_plan(datasets, inputs=None, hot=()):
    """Rows of (unit, status, action, why) for the stage build units that still
    hold executables in work/. A build retires with its stage: once that stage
    keeps no hot dataset (datasets from dataset_plan, hot = stage directories
    whose packing failed) and has retired at least one. The shared e614 stage
    and builds named in KEEP_FILE or by the handoff stay."""
    inputs = unfinished_inputs() if inputs is None else inputs
    handoff = HANDOFF.read_text() if HANDOFF.is_file() else ""
    named = named_keeps()
    hot = {unit.parents[4] for _, _, unit, _, action, _ in datasets if action != "retire"} | set(hot)
    retired = {unit.parents[4] for _, _, unit, _, action, _ in datasets if action == "retire"}
    retired |= {receipt.parents[5] for receipt in
                (ROOT / "stage").glob("*/staging/target/validation/units/*/retired-dataset.json")}
    plan = []
    for unit in sorted((ROOT / "stage").glob("*/build/target/validation/units/*")):
        if not any(path.is_file() for path in (unit / "work").rglob("*")):
            continue  # Executables already retired, or an empty failed scratch.
        result = unit / "unit-result.json"
        status = json.loads(result.read_text()).get("status") if result.is_file() else "no receipt"
        stage = unit.parents[4]
        if user := user_of(unit / "work", inputs):
            action, why = "keep", f"protected by unfinished unit {user.relative_to(ROOT)}"
        elif status != "PASS":
            action, why = "report", f"{status}: owner decides"
        elif stage.name == WINE_ROOT.parent.name:
            action, why = "keep", "shared canonical stage"
        elif stage in hot:
            action, why = "keep", "its stage keeps a hot dataset"
        elif stage not in retired:
            action, why = "keep", "its stage has retired no dataset"
        elif unit.resolve() in named or (unit / "work").resolve() in named:
            action, why = "keep", f"named in {KEEP_FILE.name}"
        elif token := handoff_reference(handoff, unit):
            action, why = "keep", f"handoff names {token!r}"
        else:
            action, why = "retire", f"every dataset of {stage.name} is retired"
        plan.append((unit, status, action, why))
    return plan


def pack_path(unit, rel, reason):
    """Archive unit/rel in the cold storage of the unit's root and remove the
    original once the archive is verified (cold_storage.py)."""
    root = unit.parents[3]  # <root>/target/validation/units/<unit>
    with cold_storage.Store(root) as store:
        review = cold_storage.prepare_review(store, unit / rel, [unit / "unit-result.json"], unit)
        return cold_storage.apply_review(store, review, reason)


def pack(unit, rel, receipt, name, label, apply):
    """Report one retirement and, with apply, pack it and save its receipt.
    False when packing failed: cold_storage then keeps the original."""
    root = unit.parents[3]
    files = [path for path in (unit / rel).rglob("*") if path.is_file()]
    receipt.update(retired=datetime.date.today().isoformat(), files=len(files),
                   bytes=sum(path.stat().st_size for path in files),
                   restore=f"python3 scripts/cold_storage.py --root {root.relative_to(ROOT).as_posix()} "
                           f"restore {(unit / rel).relative_to(root).as_posix()}")
    print(f"retire {label} {receipt['bytes'] // 2**20} MiB -> cold storage ({receipt['reason']})")
    if not apply:
        return True
    try:
        archived = pack_path(unit, rel, receipt["reason"] + "; retained for restoration")
    except (OSError, ValueError, subprocess.SubprocessError) as error:
        print(f"kept   {label}: packing failed, unchanged ({error})")
        return False
    receipt.update(archive_sha256=archived["archive_sha256"], archive_bytes=archived["archive_bytes"])
    save(unit / name, receipt)
    return True


def retire(apply=False, keep=()):
    """Print the retention decision for every hot stage dataset and build; with
    apply, pack the superseded ones into the verified cold storage of their
    root. A receipt next to each (retired-dataset.json, retired-build.json)
    gives the exact restore command. validation_unit calls this after every
    PASS unit that keeps `resources` under stage/<task>/staging."""
    inputs = unfinished_inputs()
    datasets = dataset_plan(keep, inputs)
    failed = set()
    for revision, status, unit, generation, action, why in datasets:
        label = f"{unit.relative_to(ROOT)} e{revision[0]}-d{revision[1]}"
        if action != "retire":
            print(f"{action:<6} {label}: {why}")
            continue
        receipt = dict(reason=f"Retired stage dataset, {why}", dataset=generation.relative_to(unit).as_posix(),
                       manifest_sha256=checksum(generation / "manifest.toml"))
        if not pack(unit, "work/resources", receipt, "retired-dataset.json", label, apply):
            failed.add(unit.parents[4])
    for unit, status, action, why in build_plan(datasets, inputs, failed):
        label = f"{unit.relative_to(ROOT)} build"
        if action != "retire":
            print(f"{action:<6} {label}: {why}")
            continue
        pack(unit, "work", dict(reason=f"Retired stage build: {why}"), "retired-build.json", label, apply)
    if not apply:
        print("Dry run: pass --apply to pack the outputs marked retire.")


def retire_superseded(spec, apply=False, keep_predecessor=False):
    """A spec driver's `retire` verb: retire(), keeping the spec's predecessor on request."""
    retire(apply, keep=[spec.previous] if keep_predecessor else ())


def main(spec, script, argv=None):
    script = Path(script).resolve()
    argv = sys.argv[1:] if argv is None else argv
    if argv == ["check"]:
        check(spec)
    elif argv == ["wine"]:
        under_wine(spec, script)
    elif argv == ["compile"]:
        compile_executables(script)
    elif argv == ["retry-check"]:
        retry_check(spec)
    elif argv == ["linux-check"]:
        linux_check(spec, script)
    elif argv[:1] == ["build"] and sorted(argv[1:]) in ([], ["--test-only"], ["--linux"], ["--linux", "--test-only"]):
        build(spec, script, test_only="--test-only" in argv, target=LINUX_TARGET if "--linux" in argv else WINDOWS_TARGET)
    elif argv[:1] == ["retire"] and set(argv[1:]) <= {"--apply", "--keep-predecessor"}:
        retire_superseded(spec, apply="--apply" in argv, keep_predecessor="--keep-predecessor" in argv)
    elif len(argv) == 2 and argv[0] == "sources":
        print(json.dumps(dict(zip(("resource_sha256", "unchanged", "files"),
                                  check_sources(spec, Path(argv[1]).resolve(), proof_result(spec))))))
    elif len(argv) == 3 and argv[0] == "retry":
        retry(spec, script, *(Path(arg).resolve() for arg in argv[1:]))
    elif len(argv) == 2 and argv[0] == "linux":
        linux(spec, script, Path(argv[1]).resolve())
    elif len(argv) in (1, 2) and all(Path(arg).exists() for arg in argv):
        drive(spec, script, *(Path(arg).resolve() for arg in argv))
    else:
        raise SystemExit(__doc__)


def cli_main(argv=None):
    """`python3 scripts/stage_validation.py retire [--apply]`: retention for
    every stage driver, without a spec."""
    argv = sys.argv[1:] if argv is None else argv
    if argv[:1] == ["retire"] and set(argv[1:]) <= {"--apply"}:
        retire(apply="--apply" in argv)
    else:
        raise SystemExit("usage: python3 scripts/stage_validation.py retire [--apply]")


if __name__ == "__main__":
    cli_main()
