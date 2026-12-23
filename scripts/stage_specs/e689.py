"""Census branch-selected EUR palette programs absent from the e395 catalog."""
from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import shutil
import struct
import sys
import tomllib

sys.path.insert(0, str(Path(__file__).resolve().parent))
from e685 import calls  # noqa: E402
from e689_readers import SPEC  # noqa: E402
from stage_proof import BASE, current_dataset, reader_operations  # noqa: E402
from stage_validation import WINE_ROOT, checksum, require, save, win, wine, wine_unit  # noqa: E402

SCRIPT = Path(__file__).resolve()
UNITS = WINE_ROOT / "target/validation/units"
READERS = (
    (UNITS / "e685-eur-effect-record-readers-wine-5xd6b67z",
     "cba76b87466e699ab9053e0cab725ef4f2add689ca713e3d3168c5b9e3262441",
     "5ef7b27d5793bdfecc47c3876ebc793eab4e9d85711a4a93cd855c2e833ba349",
     "6f73cc198402c6099c741a284305c8987590b1c5507c3724f27a42ac4b94d071"),
    (UNITS / "e689-eur-palette-branch-readers-wine-mshz2x3x", SPEC.manifest_sha,
     "b781ab8fdd6cdb7aec3ae58192f86aa85113c93703c3b9c2449e6d1768049954",
     "b5fec33674416cd486d90e6aa5cedc64cd5cd3b6605b2c111b5fb1dd5a08197a"),
)
ROOTS = (0xb45f14, 0xb46438, 0xb465c0, 0xb46684, 0xb46830, 0xb469d4, 0xb46eec,
         0xb479c0, 0xb48144, 0xb48ab8, 0xb49248, 0xb4971c, 0xb499bc)


def decode(rom, manifest):
    """Reconstruct exactly the fields read by the established palette model."""
    meta = tomllib.loads(manifest.read_text())
    row, = (r for r in meta["resources"] if r["id"] == "graphics.palette-programs")
    data = manifest.parent / row["path"]
    require(checksum(data) == row["sha256"])
    previous = json.loads(data.read_text())
    old = {p["source_offset"] for p in previous["programs"]}
    require(len(old) == 230)
    ops = {}
    for unit, manifest_sha, result_sha, text_sha in READERS:
        ops.update(reader_operations(unit, result_sha, text_sha, manifest_sha))
    destinations = dict(calls(rom))
    sites = sorted(pc for pc, target in destinations.items() if target in (0xd8214, 0xd8234))
    require(len(sites) == 308 and all(pc in ops and pc + 2 in ops for pc in sites))
    witnesses = []
    for call in sites:
        # A literal load and its unconditional branch join directly at the
        # r1 setup immediately before the constructor, preserving r0.
        setup = ops[call - 2]
        require(call - 2 in ops)
        if setup & 0xfe07 != 0x1c01 and setup & 0xff00 != 0x9900:
            continue
        for pc in range(call - 256, call - 4, 2):
            if pc not in ops or pc + 2 not in ops or ops[pc] & 0xff00 != 0x4800:
                continue
            branch = ops[pc + 2]
            if branch & 0xf800 != 0xe000:
                continue
            displacement = (branch & 0x7ff) << 1
            destination = pc + 6 + (displacement ^ 0x800) - 0x800
            if destination != call - 2:
                continue
            pool = ((pc + 4) & ~3) + 4 * (ops[pc] & 255)
            require(pool in ops and pool + 2 in ops)
            root = struct.unpack_from("<I", rom, pool)[0] - BASE
            if 0xb45500 <= root < 0xb4b000 and root not in old:
                witnesses.append(dict(root=root, pc=pc, pool=pool, call=call,
                                      constructor=destinations[call]))
    roots = sorted({w["root"] for w in witnesses})
    require(tuple(roots) == ROOTS and len(witnesses) == 14)

    fields = {}

    def add(offset, length, role):
        require(0 <= offset < len(rom) and 0 < length <= len(rom) - offset)
        for at in range(offset, offset + length):
            require(at not in fields, f"overlapping new field {at:x}")
            fields[at] = role

    commands = 0
    for root in roots:
        first, flags, width, count = rom[root:root + 4]
        require(count > 0)
        add(root, 6 + 6 * count, "palette-branch-program")
        for i in range(count):
            op, mode, _, relative = struct.unpack_from("<BBHH", rom, root + 6 + 6 * i)
            parameter = root + relative
            if op == 0:
                start = first + (256 if flags & 2 else 0)
                end = min((start + width - 1) & 0xffff, 511)
                length = 2 * (width if mode == 0 else max(0, end - start + 1))
            elif op in (1, 2, 13) or op == 12 and mode != 0:
                length = 0
            elif op in (3, 6, 12):
                length = 6
            elif op in (4, 5, 10):
                length = 2
            elif op == 7:
                length = 4
            elif op in (8, 9):
                length = 1
            elif op == 11:
                require(parameter < len(rom))
                length = 2 + 2 * max(1, rom[parameter])
            else:
                raise ValueError(f"unknown palette opcode {op} at {root:x}")
            if length:
                add(parameter, length, "palette-branch-program")
        commands += count
    for witness in witnesses:
        add(witness["pool"], 4, "palette-branch-literal")
    require(commands == 67 and len(fields) == 1136)
    ranges = []
    for offset, role in sorted(fields.items()):
        if ranges and ranges[-1]["offset"] + ranges[-1]["length"] == offset and ranges[-1]["role"] == role:
            ranges[-1]["length"] += 1
        else:
            ranges.append(dict(offset=offset, length=1, role=role))
    for span in ranges:
        span["sha256"] = hashlib.sha256(rom[span["offset"]:span["offset"] + span["length"]]).hexdigest()
    return witnesses, roots, ranges


def main():
    manifest = current_dataset(SPEC.stage_unit, SPEC.manifest_sha, SPEC.revision)
    require(checksum(SPEC.cli) == SPEC.cli_sha)
    if sys.argv[1:] == ["check"]:
        work = Path(os.environ["FFTA_VALIDATION_WORK"])
        rom = SPEC.rom.read_bytes()
        witnesses, roots, ranges = decode(rom, manifest)
        plan = work / "bank-plan.json"
        save(plan, dict(schema=1, source_rom_sha256=SPEC.rom_hash, source_rom_size=len(rom),
                        profile=SPEC.profile, banks=[dict(id="palette-branches",
                        ranges=[dict(offset=s["offset"], length=s["length"]) for s in ranges])]))
        raw = wine(SPEC.cli, work, "ownership.log", ["rom-data", "audit-ownership", win(manifest), win(plan)])
        audit = json.loads(raw[raw.index("{"):raw.rindex("}") + 1])
        require(audit["manifest_sha256"] == SPEC.manifest_sha and audit["plan_sha256"] == checksum(plan))
        require(audit["distinct"]["planned_bytes"] == audit["distinct"]["unowned_bytes"] == 1136)
        require(all(not segment["owners"] for segment in audit["banks"][0]["segments"]))
        shutil.copyfile(SCRIPT, work / "proof.py")
        save(work / "result.json", dict(status="PASS", profile=SPEC.profile, manifest_sha256=SPEC.manifest_sha,
                                        source_rom_sha256=SPEC.rom_hash, source_bytes=1136,
                                        roots=roots, commands=67, witnesses=witnesses, new_ranges=ranges))
    else:
        require(len(sys.argv) == 1)
        meta = tomllib.loads(manifest.read_text())
        row, = (r for r in meta["resources"] if r["id"] == "graphics.palette-programs")
        protected = [SCRIPT, SCRIPT.with_name("e685.py"), SCRIPT.with_name("e685_readers.py"),
                     SCRIPT.with_name("e689_readers.py"), SCRIPT.parents[1] / "stage_proof.py",
                     SCRIPT.parents[1] / "stage_validation.py", SPEC.cli, SPEC.rom, manifest,
                     manifest.parent / row["path"], SPEC.stage_unit / "unit-result.json",
                     SPEC.stage_unit / "evidence/result.json", *SPEC.inputs,
                     *(unit / path for unit, _, _, _ in READERS
                       for path in ("unit-result.json", "evidence/result.json", "evidence/readers.txt"))]
        wine_unit("e689-eur-palette-branches-wine", SCRIPT, "check", protected, ["result.json"],
                  ["proof.py", "bank-plan.json", "ownership.log"])


if __name__ == "__main__":
    main()
