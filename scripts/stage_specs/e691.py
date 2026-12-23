"""Census EUR effect record and scanline-run sources for two constructors."""
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import struct
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from e685 import calls  # noqa: E402
from e691_readers import SPEC  # noqa: E402
from stage_proof import BASE, current_dataset, reader_operations, require_signatures  # noqa: E402
from stage_validation import WINE_ROOT, checksum, require, save, win, wine, wine_unit  # noqa: E402

SCRIPT = Path(__file__).resolve()
UNITS = WINE_ROOT / "target/validation/units"
READERS = (
    (UNITS / "e685-eur-effect-record-readers-wine-5xd6b67z",
     "cba76b87466e699ab9053e0cab725ef4f2add689ca713e3d3168c5b9e3262441",
     "5ef7b27d5793bdfecc47c3876ebc793eab4e9d85711a4a93cd855c2e833ba349",
     "6f73cc198402c6099c741a284305c8987590b1c5507c3724f27a42ac4b94d071"),
    (UNITS / "e691-eur-effect-table-readers-wine-wcirxsb3", SPEC.manifest_sha,
     "4d374cd345a4861f916079dfca828edd80f950e41ed31a420274aa98cfe57b9f",
     "fa2fe9bba7c328ebf7ced58848ed29ea97d40bfd8c42cc283b8819718f0dac5f"),
    (UNITS / "e691-eur-effect-table-callbacks-wine-7n0kyzt6", SPEC.manifest_sha,
     "8167106c9acb27f2593c0f77fa1b3decde4a1d6060d86d3017320f135c2a09b5",
     "5bcf8c8e4cac01aa4f23f04ca3162ddb3293df62b5f7ce1c280418d857a40a2c"),
    (UNITS / "e691-eur-effect-table-callers-wine-p5idinbr", SPEC.manifest_sha,
     "aa0ad3d16a398c0537e16fd0c65c5326374605eabee34baff8b61e1afe8a9d4b",
     "6c479e8a431af6b072aff2fc01af89fe6454d57afe50c9d41b0cf4f47e189694"),
    (UNITS / "e691-eur-effect-table-pools-wine-pozvw7hm", SPEC.manifest_sha,
     "954169f0a7cb49d65cfa56858ea3981471e567da3986cf2ad173f37496f29234",
     "098c512bd5484994648392b7a953501def4ec20ce914476035cbf335b915df3c"),
)


def decode(rom):
    ops = {}
    assembly = {}
    for unit, manifest_sha, result_sha, text_sha in READERS:
        ops.update(reader_operations(unit, result_sha, text_sha, manifest_sha))
        for line in (unit / "evidence/readers.txt").read_text().splitlines():
            if match := re.match(r"^([0-9a-f]{8}):\s+[0-9a-f]{4}\s+(.+)$", line):
                assembly[int(match[1], 16) - BASE] = match[2].split(" ;")[0]
    require_signatures(ops, {
        0xdd2ac: (0xb530, 0xb087, 0x9d0a), 0xdd2c8: (0x9301, 0x4805),
        0xdd3e4: (0xb570, 0xb089, 0x9d0d, 0x9e0e), 0xdd404: (0x6045, 0x9001, 0x4805),
        0xdc950: (0x2400, 0x9812, 0x6846, 0x8a80),
        0xdc964: (0x0600, 0x0e00, 0x2800, 0xd101, 0x2401, 0xe006,
                   0x2801, 0xd101, 0x2402, 0xe002, 0x2802, 0xd100, 0x2404),
        0xdc984: (0x0099, 0x186a, 0x1989, 0x7808, 0x7610, 0x7848, 0x7650,
                   0x7888, 0x7690, 0x78c8, 0x76d0),
        0xdce96: (0x687c, 0x8820, 0x8168, 0x8860, 0x81a8),
        0xdcec2: (0x6862,), 0xdced6: (0x1c57, 0x7810, 0x4283, 0xd210),
        0xdcefa: (0x7810, 0x4283, 0xd3ef), 0xdcf00: (0x1c3a, 0x2e9f, 0xd9e1),
    })
    require(struct.unpack_from("<I", rom, 0xdd2e0)[0] == BASE + 0xdc911)
    require(struct.unpack_from("<I", rom, 0xdd420)[0] == BASE + 0xdce61)
    destinations = dict(calls(rom))
    sites = sorted(p for p, d in destinations.items() if d in (0xdd2ac, 0xdd3e4))
    require(len(sites) == 17 and sum(destinations[p] == 0xdd2ac for p in sites) == 11)
    fields = {}

    def add(offset, length, role):
        require(0 <= offset < len(rom) and 0 < length <= len(rom) - offset)
        for at in range(offset, offset + length):
            require(at not in fields, f"overlapping new field {at:x}")
            fields[at] = role

    add(0xdd2e0, 4, "effect-table-literal")
    add(0xdd420, 4, "effect-table-literal")
    witnesses = []
    for pc in sites:
        kind = "records" if destinations[pc] == 0xdd2ac else "scanline"
        reg = 3 if kind == "records" else 0
        candidates = [p for p in range(pc - 32, pc, 2)
                      if p in ops and ops[p] & 0xff00 == 0x4800 | (reg << 8)]
        require(candidates, hex(pc))
        load = candidates[-1]
        pool = ((load + 4) & ~3) + 4 * (ops[load] & 255)
        require(pool in ops and pool + 2 in ops)
        root = struct.unpack_from("<I", rom, pool)[0] - BASE
        require(0x390000 <= root < 0x3b0000)
        if kind == "scanline":
            require(ops[load + 2] == 0x9000, f"missing pointer stack store at {pc:x}")
        else:
            require(not any(re.match(r"(?:movs?|adds?|subs|ldr[bh]?) r3(?:,|$)", assembly[p])
                            for p in range(load + 2, pc, 2)), f"r3 overwritten at {pc:x}")
        mode = next((p for p in range(pc - 2, load, -2)
                     if re.match(r"(?:movs?|adds?|subs|ldr[bh]?) r0(?:,|$)", assembly[p])), None)
        require(mode is not None and ops[mode] & 0xff00 == 0x2000)
        variant = ops[mode] & 255
        if kind == "records":
            require(variant <= 2)
            length = 4 << variant
        else:
            require(variant <= 3)
            length = total = 0
            while total < 160:
                require(length < 160 and root + length < len(rom))
                count = rom[root + length]
                require(count > 0 and total + count <= 255)
                total += count
                length += 1
            require(total == 160, f"unexpected scanline total at {root:x}")
        add(root, length, "effect-records" if kind == "records" else "effect-scanline-runs")
        add(pool, 4, "effect-table-literal")
        witnesses.append(dict(call=pc, load=load, pool=pool, root=root, length=length,
                              variant=variant, kind=kind))
    require(len(fields) == 350)
    spans = []
    for offset, role in sorted(fields.items()):
        if spans and spans[-1]["offset"] + spans[-1]["length"] == offset and spans[-1]["role"] == role:
            spans[-1]["length"] += 1
        else:
            spans.append(dict(offset=offset, length=1, role=role))
    for span in spans:
        span["sha256"] = hashlib.sha256(rom[span["offset"]:span["offset"] + span["length"]]).hexdigest()
    return witnesses, spans


def main():
    manifest = current_dataset(SPEC.stage_unit, SPEC.manifest_sha, SPEC.revision)
    require(checksum(SPEC.cli) == SPEC.cli_sha)
    if sys.argv[1:] == ["check"]:
        work = Path(os.environ["FFTA_VALIDATION_WORK"])
        rom = SPEC.rom.read_bytes()
        witnesses, spans = decode(rom)
        plan = work / "bank-plan.json"
        save(plan, dict(schema=1, source_rom_sha256=SPEC.rom_hash, source_rom_size=len(rom),
                        profile=SPEC.profile, banks=[dict(id="effect-tables",
                        ranges=[dict(offset=s["offset"], length=s["length"]) for s in spans])]))
        raw = wine(SPEC.cli, work, "ownership.log", ["rom-data", "audit-ownership", win(manifest), win(plan)])
        audit = json.loads(raw[raw.index("{"):raw.rindex("}") + 1])
        require(audit["manifest_sha256"] == SPEC.manifest_sha and audit["plan_sha256"] == checksum(plan))
        require(audit["distinct"]["planned_bytes"] == audit["distinct"]["unowned_bytes"] == 350)
        require(all(not segment["owners"] for segment in audit["banks"][0]["segments"]))
        shutil.copyfile(SCRIPT, work / "proof.py")
        save(work / "result.json", dict(status="PASS", profile=SPEC.profile, manifest_sha256=SPEC.manifest_sha,
                                        source_rom_sha256=SPEC.rom_hash, source_bytes=350,
                                        witnesses=witnesses, new_ranges=spans))
    else:
        require(len(sys.argv) == 1)
        protected = [SCRIPT, SCRIPT.with_name("e685.py"), SCRIPT.with_name("e691_readers.py"),
                     SCRIPT.parents[1] / "stage_proof.py", SCRIPT.parents[1] / "stage_validation.py",
                     SPEC.cli, SPEC.rom, manifest, SPEC.stage_unit / "unit-result.json",
                     SPEC.stage_unit / "evidence/result.json", *SPEC.inputs,
                     *(unit / path for unit, _, _, _ in READERS
                       for path in ("unit-result.json", "evidence/result.json", "evidence/readers.txt"))]
        wine_unit("e691-eur-effect-tables-wine", SCRIPT, "check", protected, ["result.json"],
                  ["proof.py", "bank-plan.json", "ownership.log"])


if __name__ == "__main__":
    main()
