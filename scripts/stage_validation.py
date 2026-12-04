"""Shared driver for "publish one new EUR packed source and test it under Wine".

A stage driver (`stage/eNNN-validation/validate.py`, not committed) declares a
`Spec` and calls `main(spec, __file__)`. The library runs three nested modes:

    validate.py CLI_EXE TEST_EXE   drive: stage unit that keeps the new dataset
    validate.py wine               inside the stage unit: leased Wine unit
    validate.py check              inside the Wine unit: CLI + reader test
    validate.py sources DATASET    cheap re-check of a published dataset
    validate.py retire [--apply] [--keep-predecessor]
                                   list (or pack) superseded stage outputs
    python3 scripts/stage_validation.py retire [--apply]
                                   the same for any stage driver, without a spec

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
import cold_storage  # noqa: E402
from validation_unit import run_unit  # noqa: E402

EUR_ROM = ROOT / "rom/1194 - Final Fantasy Tactics Advance (E)(Surplus).gba"
EUR_HASH = "8fab1e390cb9d5e695bfdb86e81246892e1aa8c0cb4014db8235ff76538ea632"
WINE_ROOT = ROOT / "stage/e614-validation/wine"
WINESERVER = "/usr/lib/x86_64-linux-gnu/wine/wineserver"
DLL_OVERRIDES = "winemenubuilder.exe=d;winebth.sys=d"
KEEP_FILE = ROOT / "stage/retention-keep.json"
HANDOFF = ROOT / "docs/development/TASK_HANDOFF.md"
SPACE_EXCEPTION = "User requested no disk-space floor for European validation."


@dataclass
class Spec:
    task: str                       # "e670"
    revision: tuple[int, int]       # (extractor, decoder) of the new dataset
    previous: Path                  # predecessor generation directory
    previous_manifest_sha: str
    resource: str                   # manifest id
    filename: str
    format: str
    sources: list[tuple[int, int, str]]
    test: str                       # full libtest path of the ignored test
    test_env: dict[str, str]        # env name -> "previous" | "dataset" | "result"
    expected: dict = field(default_factory=dict)
    dependencies: list[str] = field(default_factory=list)
    rom: Path = EUR_ROM
    rom_hash: str = EUR_HASH
    profile: str = "europe"
    timeout: int = 1800

    @property
    def label(self):
        return f"e{self.revision[0]}-d{self.revision[1]}"

    @property
    def previous_revision(self):
        return (self.revision[0] - 1, self.revision[1] - 1)


class CheckFailed(AssertionError):
    """An acceptance check failed. Raised by `require`, never skipped by -O."""


def require(condition, message="acceptance check failed"):
    """Acceptance check that also runs under `python -O` (unlike `assert`)."""
    if not condition:
        raise CheckFailed(message)


def checksum(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def save(path, data):
    Path(path).write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")


def passed(path):
    data = json.loads(Path(path).read_text())
    require(data["status"] == "PASS", data)
    return data


def win(path):
    return "Z:" + str(path).replace("/", "\\")


def wine(exe, work, log, args, env=None, timeout=1800):
    environment = dict(os.environ, **(env or {}))
    environment.setdefault("WINEDLLOVERRIDES", DLL_OVERRIDES)
    proc = subprocess.run(["wine", str(exe), *args], capture_output=True, text=True,
                          errors="replace", env=environment, timeout=timeout)
    text = proc.stdout + proc.stderr
    (work / log).write_text(text, encoding="utf-8")
    require(proc.returncode == 0, f"{log}: exit {proc.returncode}")
    return text


def cli(spec, exe, work, verb, target, expected):
    text = wine(exe, work, f"{verb}-{expected}.log", ["rom-data", verb, win(spec.rom), win(target)])
    line, = (line for line in text.splitlines() if line.startswith(f"ROM_DATA action={expected} "))
    return line


def inventory(root):
    return {p.relative_to(root).as_posix(): checksum(p) for p in sorted(root.rglob("*")) if p.is_file()}


def check_sources(spec, dataset):
    """Compare the new dataset with its predecessor and the ROM; return the resource sha."""
    old = tomllib.loads((spec.previous / "manifest.toml").read_text())
    new = tomllib.loads((dataset / "manifest.toml").read_text())
    require(old["profile"] == new["profile"] == spec.profile and new["source_rom_sha256"] == spec.rom_hash)
    require((old["extractor_revision"], old["decoder_revision"]) == spec.previous_revision)
    require((new["extractor_revision"], new["decoder_revision"]) == spec.revision)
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


def check(spec):
    work = Path(os.environ["FFTA_VALIDATION_WORK"])
    stage = Path(os.environ["FFTA_STAGE_WORK"])
    cli_exe, test_exe = Path(os.environ["FFTA_STAGE_CLI"]), Path(os.environ["FFTA_STAGE_TEST"])
    require(checksum(spec.rom) == spec.rom_hash)
    require(checksum(spec.previous / "manifest.toml") == spec.previous_manifest_sha)
    resources = stage / "resources"
    resources.mkdir()
    created = cli(spec, cli_exe, work, "prepare", resources, "created")
    revision = resources / spec.rom_hash / "v1" / spec.label
    generation = (revision / "current").read_text().strip()
    require(re.fullmatch(r"generation-[a-zA-Z0-9_-]+", generation))
    dataset = revision / generation
    require(created.endswith(f" directory={win(dataset)}"))
    resource_sha, unchanged, files = check_sources(spec, dataset)
    require(sum(path.is_file() for path in dataset.iterdir()) == files)
    before = inventory(resources)
    verified = cli(spec, cli_exe, work, "verify", dataset, "verified")
    require(f" files={files} runtime=offline" in verified, f"verify did not accept the dataset: {verified}")
    reused = cli(spec, cli_exe, work, "prepare", resources, "reused")
    require(reused.endswith(f" directory={win(dataset)}"), f"prepare did not reuse the dataset: {reused}")
    require(inventory(resources) == before)
    # The stage unit keeps the dataset manifest as evidence; the receipt keeps its hash.
    receipt = dict(status="PASS", revision=spec.label, dataset=dataset.relative_to(stage).as_posix(),
                   manifest_sha256=checksum(dataset / "manifest.toml"), resource_sha256=resource_sha,
                   predecessor_manifest_sha256=spec.previous_manifest_sha, unchanged_resources=unchanged,
                   verified_files=files, cli_created_verified_reused=True)
    save(work / "cli-result.json", receipt)
    test_result = work / "test-result.json"
    paths = dict(previous=spec.previous, dataset=dataset, result=test_result)
    env = dict(FFTA_STATE_TEST_ROM=win(spec.rom), **{k: win(paths[v]) for k, v in spec.test_env.items()})
    log = wine(test_exe, work, "wine-test.log",
               [spec.test, "--ignored", "--exact", "--nocapture", "--test-threads=1"], env, spec.timeout)
    require("1 passed; 0 failed; 0 ignored" in log)
    result = passed(test_result)
    require(all(result.get(key) == value for key, value in spec.expected.items()), result)
    require(inventory(resources) == before)
    result.update(receipt, ordinary="pending", translated="pending", linux="pending", usa="pending",
                  native_windows="pending")
    save(work / "result.json", result)


def under_wine(spec, script):
    stage = Path(os.environ["FFTA_VALIDATION_WORK"])
    cli_exe, test_exe = os.environ["FFTA_STAGE_CLI"], os.environ["FFTA_STAGE_TEST"]
    protected = [script, Path(__file__).resolve(), spec.rom, cli_exe, test_exe, spec.previous]
    unit = run_unit(Namespace(
        name=f"{spec.task}-wine", protect=list(map(str, protected)),
        result=["result.json", "cli-result.json"],
        evidence=["test-result.json", "wine-test.log", "prepare-created.log",
                  "verify-verified.log", "prepare-reused.log"],
        env=[f"FFTA_STAGE_CLI={cli_exe}", f"FFTA_STAGE_TEST={test_exe}", f"FFTA_STAGE_WORK={stage}"],
        wine=False, wine_host=True, wineserver=WINESERVER, keep_path=[], keep_reason=None,
        keep_work=None, keep_hot=None, timeout=spec.timeout, min_free_gib=0, reserve_gib=0,
        space_exception=SPACE_EXCEPTION,
        command=["/usr/bin/env", f"WINEDLLOVERRIDES={DLL_OVERRIDES}", sys.executable, str(script), "check"],
    ), root=WINE_ROOT)
    require(passed(unit / "unit-result.json")["wine_server_drained"])
    result = passed(unit / "evidence/result.json")
    dataset = stage / result["dataset"]
    require(checksum(dataset / "manifest.toml") == result["manifest_sha256"])
    require(checksum(dataset / spec.filename) == result["resource_sha256"])
    result.update(wine_unit=unit.relative_to(ROOT).as_posix(), wine_server_drained=True)
    shutil.copyfile(script, stage / "driver.py")
    save(stage / "result.json", result)


def drive(spec, script, cli_exe, test_exe):
    staging = Path(script).parent / "staging"
    staging.mkdir(exist_ok=True)
    # Keeping `resources` under stage/<task>/staging makes validation_unit run
    # retire(apply=True) once this unit passes.
    run_unit(Namespace(
        name=f"{spec.task}-{spec.label.split('-')[0]}-stage",
        protect=list(map(str, [script, Path(__file__).resolve(), cli_exe, test_exe])),
        result=["result.json"], evidence=["driver.py"],
        env=[f"FFTA_STAGE_CLI={cli_exe}", f"FFTA_STAGE_TEST={test_exe}"],
        wine=False, wine_host=False, wineserver=None, timeout=spec.timeout + 600, keep_work=None,
        keep_path=["resources"], keep_reason=f"Current {spec.profile} {spec.label} dataset for later validation",
        # Peak growth: one new dataset (~0.55 GiB EUR) plus logs.
        keep_hot=f"Current verified {spec.profile} {spec.label} dataset", min_free_gib=0, reserve_gib=1,
        space_exception=SPACE_EXCEPTION, command=[sys.executable, str(script), "wine"],
    ), root=staging)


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
    elif argv[:1] == ["retire"] and set(argv[1:]) <= {"--apply", "--keep-predecessor"}:
        retire_superseded(spec, apply="--apply" in argv, keep_predecessor="--keep-predecessor" in argv)
    elif len(argv) == 2 and argv[0] == "sources":
        print(json.dumps(dict(zip(("resource_sha256", "unchanged", "files"),
                                  check_sources(spec, Path(argv[1]).resolve())))))
    elif len(argv) == 2:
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
