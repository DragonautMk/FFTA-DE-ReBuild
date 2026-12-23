"""Census EUR four-byte effect groups passed through 080e1a78."""
from collections import Counter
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
from e687_readers import SPEC  # noqa: E402
from stage_proof import BASE, current_dataset, reader_operations, require_signatures  # noqa: E402
from stage_validation import WINE_ROOT, checksum, require, save, win, wine, wine_unit  # noqa: E402

SCRIPT = Path(__file__).resolve()
UNITS = WINE_ROOT / "target/validation/units"
OLD_SHA = "cba76b87466e699ab9053e0cab725ef4f2add689ca713e3d3168c5b9e3262441"
READERS = (
    (UNITS / "e685-eur-effect-record-readers-wine-5xd6b67z", OLD_SHA,
     "5ef7b27d5793bdfecc47c3876ebc793eab4e9d85711a4a93cd855c2e833ba349",
     "6f73cc198402c6099c741a284305c8987590b1c5507c3724f27a42ac4b94d071"),
    (UNITS / "e687-eur-effect-argument-readers-wine-dc7hu2t6", SPEC.manifest_sha,
     "d10dc5505de9811fe6cc1294b474e5053029b6b8022cde5ac2806dd2c6a188d3",
     "0d6ace4bbbfd57d2f5a472150c8f89b9eb0be62dfdd2425fb94edd6d467de89e"),
    (UNITS / "e687-eur-effect-argument-callback-wine-0cptufhp", SPEC.manifest_sha,
     "df24b4f267b402d322e694a4a45589104defaf8bbcb8d2c3020bf221675ce396",
     "1a642354c1704f39e7037f8f726ad591e9c4343f33d27cba451d77cdecce97f9"),
    (UNITS / "e687-eur-effect-argument-register-wine-sbr2t3b4", SPEC.manifest_sha,
     "48b176d0c8d1e494047c2293af9b417d09b00b84f10e575e906384c058cf0e8f",
     "f059f17d8506130b9482868fd98fd57c17ded9bd68c2b781f6ebc06f6300ed8f"),
    (UNITS / "e687-eur-effect-argument-register-callee-wine-w_g1btlv", SPEC.manifest_sha,
     "aa13b011d49a75ec65ba90e3785480b6f78ca7c58993edf70974c0386fef4c36",
     "12428139aed42edd360edc4a5fd59bf955bedbf69982b12bebcbb638601b0c0d"),
    (UNITS / "e687-eur-effect-argument-register-leaf-wine-n19i0ypt", SPEC.manifest_sha,
     "54945df24099540ea17dd7e932ceff91b8ba083c0a7a5ff5ea6cf9e7b836ebb7",
     "7c51d8e15ba74e8b8e915151b7421c3909a9cd7f570858ab6024d2cee634af55"),
)
INDEXED = {
    0x10b40a: (0x10b3e8, 0x10b3f4, 0x3a5cc0),
    0x10bcda: (0x10bcb8, 0x10bcc4, 0x3a5e84),
    0x10c982: (0x10c960, 0x10c96c, 0x3a61dc),
    0x10e45a: (0x10e436, 0x10e444, 0x3a6c70),
}
CONDITIONAL = {
    0x11164c: ((0x111624, 1), (0x111630, 2)),
    0x111a42: ((0x111a04, 1), (0x111a22, 2)),
}


def census(rom):
    ops = {}
    for unit, manifest_sha, result_sha, text_sha in READERS:
        ops.update(reader_operations(unit, result_sha, text_sha, manifest_sha))
    lines = (READERS[0][0] / "evidence/readers.txt").read_text().splitlines()
    assembly = {int(m[1], 16) - BASE: m[2] for line in lines
                if (m := re.match(r"^([0-9a-f]{8}):\s+[0-9a-f]{4}\s+(.+)$", line))}
    targets = dict(calls(rom))
    sites = sorted(pc for pc, dest in targets.items() if dest == 0xe1a78)
    require(len(sites) == 85 and all(pc in ops and pc + 2 in ops for pc in sites))
    require_signatures(ops, {
        0xe1b20: (0x9818, 0x6088, 0x9819, 0x60c8),
        0xe1a8e: (0x061b, 0x0e1b, 0x930e),
        0xe1b1a: (0xaa0e, 0x7812, 0x710a),
        0xe1b5e: (0x9401, 0x4807, 0x212c),
        0xe1764: (0x7910, 0x7130, 0x6890, 0x60b0, 0x68d0, 0x60f0),
        0xe17bc: (0x7931, 0x4588), 0xe17c2: (0x68f0, 0x4642, 0x0097, 0x183c, 0x7825),
        0xe17d8: (0x2301, 0x56e3, 0x2202, 0x56a2, 0x9200, 0x78e2),
        0x111624: (0x4d0d, 0x2301), 0x111630: (0x4d0b, 0x2302),
        0x111640: (0x9501,), 0x111a04: (0x4912, 0x4689, 0x2301, 0x469a),
        0x111a22: (0x480c, 0x4681, 0x2102, 0x468a),
        0x111a30: (0x464b, 0x9301), 0x111a40: (0x4653,),
        0xe1218: (0xb500, 0x6800, 0x2104),
        0xcb7fc: (0xb500, 0x1c02, 0x0609, 0x0e08, 0x2844, 0xd900, 0xe161,
                  0x0080, 0x4901, 0x1840, 0x6800, 0x4687),
        0xcb828: (0xb93c, 0x080c), 0xcb93c: (0x79d0, 0xe0c7),
        0xcbad0: (0xbc02, 0x4708),
    })
    require(targets[0xe1b68] == 0x5bd0 and targets[0x111a0c] == 0xe1218
            and targets[0xe121e] == 0xcb7fc)
    literals, items, selectors, witnesses = {}, set(), set(), []

    def word(at):
        return struct.unpack_from("<I", rom, at)[0]

    def load(pos, register=None):
        op = ops[pos]
        require(op & 0xf800 == 0x4800 and (register is None or (op >> 8) & 7 == register), hex(pos))
        pool = ((pos + 4) & ~3) + 4 * (op & 255)
        require(pool in ops and pool + 2 in ops)
        literals[pos] = pool
        return word(pool) - BASE

    require(load(0xe1b60, 0) == 0xe1729)

    def add_items(root, count):
        require(root % 4 == 0 and 0x39b000 <= root < 0x3ac000 and count in (1, 2), hex(root))
        items.update(root + 4 * i for i in range(count))

    def last_write(pc, register):
        for pos in range(pc - 2, pc - 100, -2):
            line = assembly[pos]
            if re.match(r"(?:movs?|adds?|subs|ands|orrs|ldr[bh]?) r%d(?:,|$)" % register, line):
                return pos
            require(not line.startswith(("bl.", "b ")), f"branch before argument at {pc:x}")
        raise ValueError(f"missing r{register} assignment at {pc:x}")

    for pc in sites:
        if pc in INDEXED:
            count_load, table_load, table = INDEXED[pc]
            require(load(count_load, 3) == table + 8 and load(table_load, 4) == table)
            # The same context byte indexes the count and pointer arrays.
            require(ops[count_load + 2] == ops[table_load + 2])
            require_signatures(ops, {
                count_load + 4: (0x18d2, 0x7813),
                table_load + 4: (0x0092, 0x1912, 0x6812, 0x9201),
            })
            require(rom[table + 8:table + 10] == b"\x01\x02")
            selectors.update(((table, 8), (table + 8, 2)))
            for i in range(2):
                add_items(word(table + 4 * i) - BASE, rom[table + 8 + i])
            witnesses.append(dict(call=pc, kind="indexed", table=table))
        elif pc in CONDITIONAL:
            for pos, count in CONDITIONAL[pc]:
                add_items(load(pos), count)
            witnesses.append(dict(call=pc, kind="conditional"))
        else:
            store = next((p for p in range(pc - 2, pc - 64, -2)
                          if ops[p] & 0xf800 == 0x9000 and ops[p] & 255 == 1), None)
            require(store is not None, hex(pc))
            reg = (ops[store] >> 8) & 7
            source = last_write(store, reg)
            root = load(source, reg)
            count_pc = last_write(pc, 3)
            require(ops[count_pc] in (0x2301, 0x2302), hex(pc))
            count = ops[count_pc] & 255
            add_items(root, count)
            witnesses.append(dict(call=pc, kind="direct", root=root, count=count))
    require(Counter(w["kind"] for w in witnesses) == dict(direct=79, indexed=4, conditional=2))
    require(len(items) == 126 and len(literals) == 92 and len(selectors) == 8)
    return witnesses, items, literals, selectors


def audit(work, rom, manifest, items, literals, selectors):
    ranges = [(offset, 4, "effect-group-item") for offset in items]
    ranges.extend((offset, 4, "effect-group-literal") for offset in set(literals.values()))
    ranges.extend((offset, length, "effect-group-selector") for offset, length in selectors)
    ranges.sort()
    require(len(ranges) == 226 and sum(length for _, length, _ in ranges) == 912)
    require(all(a + length <= b for (a, length, _), (b, _, _) in zip(ranges, ranges[1:])))
    added = [dict(offset=offset, length=length, role=role,
                  sha256=hashlib.sha256(rom[offset:offset + length]).hexdigest())
             for offset, length, role in ranges]
    plan = work / "bank-plan.json"
    save(plan, dict(schema=1, source_rom_sha256=SPEC.rom_hash, source_rom_size=len(rom), profile=SPEC.profile,
                    banks=[dict(id="effect-groups",
                                ranges=[dict(offset=s["offset"], length=s["length"]) for s in added])]))
    raw = wine(SPEC.cli, work, "ownership.log", ["rom-data", "audit-ownership", win(manifest), win(plan)])
    result = json.loads(raw[raw.index("{"):raw.rindex("}") + 1])
    require(result["manifest_sha256"] == SPEC.manifest_sha and result["plan_sha256"] == checksum(plan))
    require(result["distinct"]["planned_bytes"] == result["distinct"]["unowned_bytes"] == 912)
    require(all(not segment["owners"] for segment in result["banks"][0]["segments"]))
    return added


def main():
    manifest = current_dataset(SPEC.stage_unit, SPEC.manifest_sha, SPEC.revision)
    require(checksum(SPEC.cli) == SPEC.cli_sha)
    if sys.argv[1:] == ["check"]:
        work = Path(os.environ["FFTA_VALIDATION_WORK"])
        rom = SPEC.rom.read_bytes()
        witnesses, items, literals, selectors = census(rom)
        added = audit(work, rom, manifest, items, literals, selectors)
        shutil.copyfile(SCRIPT, work / "proof.py")
        save(work / "result.json", dict(status="PASS", profile=SPEC.profile, manifest_sha256=SPEC.manifest_sha,
                                        source_rom_sha256=SPEC.rom_hash, source_bytes=912, new_ranges=added,
                                        calls=witnesses, items=sorted(items),
                                        literals=[dict(pc=pc, offset=offset) for pc, offset in sorted(literals.items())],
                                        selectors=[dict(offset=offset, length=length)
                                                   for offset, length in sorted(selectors)]))
    else:
        require(len(sys.argv) == 1)
        protected = [SCRIPT, SCRIPT.with_name("e685.py"), SCRIPT.with_name("e685_readers.py"),
                     SCRIPT.with_name("e687_readers.py"), SCRIPT.parents[1] / "stage_proof.py",
                     SCRIPT.parents[1] / "stage_validation.py", SPEC.cli, SPEC.rom, manifest,
                     SPEC.stage_unit / "unit-result.json", SPEC.stage_unit / "evidence/result.json",
                     *SPEC.inputs, *(unit / path for unit, _, _, _ in READERS
                                     for path in ("unit-result.json", "evidence/result.json", "evidence/readers.txt"))]
        wine_unit("e687-eur-effect-groups-wine", SCRIPT, "check", protected, ["result.json"],
                  ["proof.py", "bank-plan.json", "ownership.log"])


if __name__ == "__main__":
    main()
