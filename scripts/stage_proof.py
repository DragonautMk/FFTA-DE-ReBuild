"""Shared helpers for stage proof units (the odd E-units).

A proof unit attests ROM facts that a later publish unit relies on: which
reader code touches a table, which spans a resource needs. Its spec lives in
scripts/stage_specs/ and imports these helpers and scripts/stage_validation.py
instead of loading another stage directory's scripts.

    current_dataset     the PASS dataset of a stage unit, receipts and manifest checked
    disassemble         Thumb disassembly of reader windows with `recomp dis` under
                        Wine, every halfword checked against the ROM
    reader_operations   a PASS reader unit's pinned disassembly, re-checked
    require_signatures  instruction sequences expected at given addresses
    Readers + readers_main
                        a whole reader-attestation unit (the E671-E681
                        explore.py pattern) as a declarative spec
"""

from dataclasses import dataclass, field
import os
from pathlib import Path
import re
import shutil
import sys
import tomllib

sys.path.insert(0, str(Path(__file__).resolve().parent))
from stage_validation import (EUR_HASH, EUR_ROM, ROOT, checksum, passed, require, save,  # noqa: E402
                              win, wine, wine_unit)

BASE = 0x08000000
LINE = re.compile(r"^([0-9a-f]{8}):\s+([0-9a-f]{4})\s+.*$")


def current_dataset(stage_unit, manifest_sha, revision, profile="europe", rom=EUR_ROM, rom_hash=EUR_HASH):
    """Manifest path of a stage unit's PASS dataset ("e391-d390") after
    checking the unit, its drained Wine unit, the manifest and the ROM."""
    passed(stage_unit / "unit-result.json")
    result = passed(stage_unit / "evidence/result.json")
    require(result["revision"] == revision and result.get("wine_server_drained"), f"{stage_unit.name}: {revision}?")
    if "wine_unit" in result:
        require(passed(ROOT / result["wine_unit"] / "unit-result.json")["wine_server_drained"])
    require(result["manifest_sha256"] == manifest_sha, f"{stage_unit.name}: another manifest")
    manifest = stage_unit / "work" / result["dataset"] / "manifest.toml"
    require(checksum(manifest) == manifest_sha, f"{manifest} changed")
    require(checksum(rom) == rom_hash, "ROM hash differs")
    data = tomllib.loads(manifest.read_text())
    numbers = tuple(int(part[1:]) for part in revision.split("-"))
    require((data["profile"], data["extractor_revision"], data["decoder_revision"]) == (profile, *numbers))
    return manifest


def parse_disassembly(text, rom_bytes):
    """{pc: halfword} from `recomp dis` output; each halfword must be the ROM's."""
    found = {}
    for line in text.splitlines():
        if match := LINE.fullmatch(line):
            pc, value = int(match[1], 16) - BASE, int(match[2], 16)
            require(pc not in found, f"{pc:#x} listed twice")
            require(value == int.from_bytes(rom_bytes[pc:pc + 2], "little"), f"{pc:#x} differs from the ROM")
            found[pc] = value
    return found


def disassemble(cli, work, windows, rom=EUR_ROM):
    """Disassemble each [begin, end) ROM window under Wine; return
    ({pc: halfword}, combined report) with every window complete."""
    data = rom.read_bytes()
    operations, reports = {}, []
    for begin, end in windows:
        report = wine(cli, work, f"reader-{begin:06x}.log",
                      ["dis", win(rom), "--thumb", "--addr", f"{BASE + begin:08x}", "--count", str((end - begin) // 2)])
        window = parse_disassembly(report, data)
        require(set(window) == set(range(begin, end, 2)), f"window {begin:#x}..{end:#x} incomplete")
        operations.update(window)
        reports.append(report)
    return operations, "\n".join(reports)


def reader_operations(reader_unit, result_sha, text_sha, manifest_sha, rom=EUR_ROM, rom_hash=EUR_HASH,
                      text="readers.txt"):
    """{pc: halfword} of a PASS reader unit, its result and disassembly
    pinned by hash and every halfword re-checked against the ROM."""
    require(passed(reader_unit / "unit-result.json")["wine_server_drained"])
    require(checksum(reader_unit / "evidence/result.json") == result_sha, "reader result changed")
    require(checksum(reader_unit / "evidence" / text) == text_sha, "reader disassembly changed")
    result = passed(reader_unit / "evidence/result.json")
    require(result["manifest_sha256"] == manifest_sha and result["source_rom_sha256"] == rom_hash)
    operations = parse_disassembly((reader_unit / "evidence" / text).read_text(), rom.read_bytes())
    expected = {pc for begin, end in result["windows"] for pc in range(begin, end, 2)}
    require(set(operations) == expected and len(operations) == result["halfwords"], "reader windows incomplete")
    return operations


def require_signatures(operations, signatures):
    """Each {pc: (halfword, ...)} sequence appears at its address."""
    for pc, expected in signatures.items():
        actual = tuple(operations.get(pc + 2 * i) for i in range(len(expected)))
        require(actual == tuple(expected), f"signature at {pc:#x}: {actual}")


@dataclass(kw_only=True)
class Readers:
    """Attest reader code windows against the current dataset."""
    name: str                          # unit name stem, e.g. "e679-eur-m4a-note-readers"
    stage_unit: Path                   # stage unit of the current dataset
    revision: str                      # its label, e.g. "e391-d390"
    manifest_sha: str
    cli: Path                          # Windows recomp.exe used for `dis`
    cli_sha: str
    windows: tuple[tuple[int, int], ...]
    inputs: list[Path] = field(default_factory=list)  # further protected inputs
    profile: str = "europe"
    rom: Path = EUR_ROM
    rom_hash: str = EUR_HASH
    timeout: int = 720


def readers_check(spec, script):
    work = Path(os.environ["FFTA_VALIDATION_WORK"])
    current_dataset(spec.stage_unit, spec.manifest_sha, spec.revision, spec.profile, spec.rom, spec.rom_hash)
    require(checksum(spec.cli) == spec.cli_sha, "CLI executable changed")
    operations, report = disassemble(spec.cli, work, spec.windows, spec.rom)
    (work / "readers.txt").write_text(report, encoding="utf-8")
    shutil.copyfile(script, work / "explore.py")
    save(work / "result.json", dict(status="PASS", profile=spec.profile, manifest_sha256=spec.manifest_sha,
                                    source_rom_sha256=spec.rom_hash, halfwords=len(operations),
                                    windows=[list(window) for window in spec.windows]))


def readers_drive(spec, script):
    manifest = current_dataset(spec.stage_unit, spec.manifest_sha, spec.revision, spec.profile, spec.rom,
                               spec.rom_hash)
    require(checksum(spec.cli) == spec.cli_sha, "CLI executable changed")
    protected = [script, Path(__file__).resolve(), ROOT / "scripts/stage_validation.py", spec.rom, spec.cli,
                 manifest, spec.stage_unit / "unit-result.json", spec.stage_unit / "evidence/result.json",
                 *spec.inputs]
    return wine_unit(f"{spec.name}-wine", script, "check", protected, ["result.json"],
                     ["explore.py", "readers.txt"], timeout=spec.timeout)


def readers_main(spec, script, argv=None):
    script = Path(script).resolve()
    argv = sys.argv[1:] if argv is None else argv
    if argv == ["check"]:
        readers_check(spec, script)
    elif argv == []:
        readers_drive(spec, script)
    else:
        raise SystemExit(f"usage: {script.name} [check]")
