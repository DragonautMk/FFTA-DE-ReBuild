"""Verify EUR M4A post-jump commands against e392 and the original driver."""
import bisect
import hashlib
import json
import os
from pathlib import Path
import shutil
import sys
import tomllib

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from stage_proof import BASE, disassemble, require_signatures  # noqa: E402
from stage_validation import (EUR_HASH, EUR_ROM, ROOT, WINE_ROOT, checksum, passed,  # noqa: E402
                              require, save, win, wine, wine_unit)

SCRIPT = Path(__file__).resolve()
RETRY = WINE_ROOT / "target/validation/units/e680-conditional-audio-retry-wine-7m5bxhu9"
CLI = ROOT / ("stage/e680-validation/build/target/validation/units/"
              "e680-conditional-audio-windows-build-u_cnocj1/work/bin/recomp.exe")
MANIFEST_SHA = "0de4fedad3c306f8ed0a484820101e2f2d921c59b060e4e39d47ad5bd40b7161"


def inputs():
    require(passed(RETRY / "unit-result.json")["wine_server_drained"])
    result = passed(RETRY / "evidence/result.json")
    require(result["revision"] == "e392-d391" and result["manifest_sha256"] == MANIFEST_SHA)
    manifest = ROOT / result["dataset"] / "manifest.toml"
    require(checksum(manifest) == MANIFEST_SHA and checksum(EUR_ROM) == EUR_HASH)
    require(checksum(CLI) == "e7939949a3fde53ca86cb051a62ec3504a9b7e33c7dc4b0060429ef5b51ebce7")
    meta = tomllib.loads(manifest.read_text())
    files = []
    for rid in ("audio.m4a-directory", "audio.m4a-sequences"):
        row, = (r for r in meta["resources"] if r["id"] == rid)
        path = manifest.parent / row["path"]
        require(checksum(path) == row["sha256"], rid)
        files.append(path)
    return manifest, *files


def decode(rom, directory, seq):
    instructions = seq["instructions"]
    roots = {address - BASE: (h["id"], i) for h in directory["headers"]
             for i, address in enumerate(h["track_addresses"])}
    headers = {h["source_offset"]: h["id"] for h in directory["headers"]}
    bounds = sorted(headers.keys() | roots.keys())
    require(len(roots) == len(seq["tracks"]) == 1610 and len(headers) == 455)
    require(len(instructions) == 105253 and len(seq["driver"]["clocks"]) == 49)
    require(seq["driver"]["commands"][:2] == [0x081482c1, 0x08148331])
    for track in seq["tracks"]:
        entry = instructions[track["entry"]]["source_offset"]
        require(roots[entry] == (track["directory_header"], track["track_index"]))
    ranges, tracks, songs = [], set(), set()
    waits = notes = padding = at_header = 0
    for i, op in enumerate(instructions):
        if op["code"]["kind"] != "jump":
            continue
        pc = op["source_offset"]
        start = pc + 5
        target = instructions[op["code"]["target"]]["source_offset"]
        require(op["explicit"] and rom[pc] == 0xb2)
        require(int.from_bytes(rom[pc + 1:start], "little") == BASE + target)
        pos = bisect.bisect_right(bounds, pc)
        root, limit = bounds[pos - 1:pos + 1]
        song, track = roots[root]
        require(root <= target < pc and root not in tracks and instructions[i + 1]["source_offset"] >= limit)
        tracks.add(root)
        songs.add(song)
        at = start
        note = rom[at] >= 0xcf
        if note:
            require(at + 3 < limit and rom[at + 1] < 128 and rom[at + 2] < 128 and rom[at + 3] >= 128)
            notes += 1
            at += 3
        while at < limit and 0x80 <= rom[at] <= 0xb0:
            waits += 1
            at += 1
        require(at < limit and rom[at] == 0xb1, f"missing FINE at {at:#x}")
        end = at + 1
        if limit in headers:
            require(headers[limit] == song)
            at_header += 1
            # One track has another FINE before the aligned header. Stop at the first.
            after = end + int(end == 0x36fd2c)
            require(rom[end:after] in (b"", b"\xb1"))
            require((after + 3) & ~3 == limit and not any(rom[after:limit]))
            padding += limit - after
        else:
            require(end == limit and roots[limit] == (song, track + 1))
        role = "post-jump-note" if note else "post-jump-end" if end == start + 1 else "post-jump-waits"
        ranges.append(dict(offset=start, length=end - start, role=role,
                           sha256=hashlib.sha256(rom[start:end]).hexdigest()))
    require((len(songs), len(tracks), len(ranges), waits, notes, padding, at_header)
            == (56, 401, 401, 46523, 6, 85, 54))
    require(sum(s["length"] for s in ranges) == 46942)
    return dict(new_ranges=ranges, source_bytes=46942, headers=len(songs), jumps=len(tracks),
                waits=waits, notes=notes, ends=len(ranges), alignment_bytes=padding, excluded_end=0x36fd2c)


def check():
    work = Path(os.environ["FFTA_VALIDATION_WORK"])
    manifest, directory, sequences = inputs()
    rom = EUR_ROM.read_bytes()
    report = decode(rom, json.loads(directory.read_bytes()), json.loads(sequences.read_bytes()))
    ops, text = disassemble(CLI, work, [(0x1482c0, 0x1482ee), (0x148324, 0x148350),
                                        (0x1485ac, 0x148604), (0x1487cc, 0x148812)])
    require_signatures(ops, {
        0x1482e4: (0x2000, 0x7028), 0x148330: (0xb500, 0x6c0a),
        0x148348: (0x4318, 0x6408), 0x1485ac: (0x6c2a, 0x7811, 0x2980),
        0x1485b8: (0x3201, 0x642a, 0x29bd), 0x1485c2: (0x29cf,),
        0x1485d8: (0x29b0, 0xd90e, 0x1c08, 0x38b1),
        0x1485fa: (0x4854, 0x3980, 0x1809, 0x7808, 0x7068),
        0x1487ec: (0x6c2b, 0x7818, 0x2880, 0xd20e, 0x7168, 0x3301, 0x7818, 0x2880),
        0x1487fc: (0xd208, 0x71a8, 0x3301, 0x7818, 0x2880, 0xd203),
    })
    (work / "readers.txt").write_text(text)
    spans = [dict(offset=s["offset"], length=s["length"]) for s in report["new_ranges"]]
    plan = work / "bank-plan.json"
    save(plan, dict(schema=1, source_rom_sha256=EUR_HASH, source_rom_size=len(rom), profile="europe",
                    banks=[dict(id="track-tails", ranges=spans)]))
    raw = wine(CLI, work, "ownership.log", ["rom-data", "audit-ownership", win(manifest), win(plan)])
    audit = json.loads(raw[raw.index("{"):raw.rindex("}") + 1])
    require(audit["manifest_sha256"] == MANIFEST_SHA)
    require(audit["distinct"]["planned_bytes"] == audit["distinct"]["unowned_bytes"] == 46942)
    require(all(not s["owners"] for s in audit["banks"][0]["segments"]))
    shutil.copyfile(SCRIPT, work / "proof.py")
    save(work / "result.json", dict(status="PASS", profile="europe", manifest_sha256=MANIFEST_SHA,
                                    source_rom_sha256=EUR_HASH, halfwords=len(ops), **report))


if __name__ == "__main__":
    if sys.argv[1:] == ["check"]:
        check()
    else:
        require(len(sys.argv) == 1)
        protected = [SCRIPT, SCRIPT.parents[1] / "stage_proof.py", SCRIPT.parents[1] / "stage_validation.py",
                     CLI, EUR_ROM, RETRY / "unit-result.json", RETRY / "evidence/result.json", *inputs()]
        wine_unit("e683-eur-m4a-track-tails-wine", SCRIPT, "check", protected, ["result.json"],
                  ["proof.py", "readers.txt", "bank-plan.json", "ownership.log"])
