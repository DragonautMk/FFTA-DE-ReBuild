"""Census of EUR 20-byte effect parameters passed to 080e0af4."""
from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import struct
import sys
import tomllib

sys.path.insert(0, str(Path(__file__).resolve().parent))
from e685_readers import SPEC  # noqa: E402
from stage_proof import BASE, current_dataset, reader_operations, require_signatures  # noqa: E402
from stage_validation import WINE_ROOT, checksum, require, save, win, wine, wine_unit  # noqa: E402

SCRIPT = Path(__file__).resolve()
UNITS = WINE_ROOT / "target/validation/units"
READERS = (
    (UNITS / "e685-eur-effect-record-readers-wine-5xd6b67z",
     "5ef7b27d5793bdfecc47c3876ebc793eab4e9d85711a4a93cd855c2e833ba349",
     "6f73cc198402c6099c741a284305c8987590b1c5507c3724f27a42ac4b94d071"),
    (UNITS / "e685-eur-effect-record-callback-wine-hgka4p0v",
     "4262ef23249b0ea21c8b999de1ffd0ddce45c83cf796c60951a41c84ed1d0c0f",
     "e8fc77e1caa7d9eaa6a340e12d6870911ada2777a9b2cdb162b0da55cdacff47"),
)
# A separate PC-relative load of the next object bounds each array below.
# The remaining arrays end at the start of a verified timed-sound schedule.
NEXT_LOAD = {
    0x39ba78: 0xe7eaa, 0x39d860: 0xedac8, 0x39fe84: 0xf7888, 0x3a0114: 0xf8208,
    0x3a0a00: 0xfab00, 0x3a0d64: 0xfb774, 0x3a19e4: 0xfe386, 0x3a2548: 0x100c7e,
    0x3a311c: 0x102c0e, 0x3a43c0: 0x107bea, 0x3a4a8c: 0x108f74, 0x3a6dcc: 0x10e9f2,
    0x3a7898: 0x111624,
}
# The source is copied into writable task state before the call. Only the
# ROM template belongs to the bank. Include the helper pointer literals too.
TEMPLATES = {
    # call: (load, context + displacement, last argument instruction)
    0xf15f8: (0xf1564, (0x1c30, 0x301c), 0x1c39),
    0xf6dfc: (0xf6d94, (0x1c3c, 0x3438), 0x1c21),
    0xfcb40: (0xfcb14, (0x1c3c, 0x342c), 0x1c21),
    0x10939c: (0x1092e6, (0x1c20, 0x3028), 0x3128),
    0x119492: (0x1193ba, (0x1c30, 0x301c), 0x4641),
}
SAVED = {0xf7736: (0xf7720, 9), 0xf775e: (0xf7720, 9),
         0xfc04c: (0xfc036, 8), 0xfc074: (0xfc036, 8)}
PREVIOUS_ARRAYS = {0x39b7d0, 0x3a4fe0}


def calls(rom):
    """All direct Thumb BL pairs in the EUR code area, including negative offsets."""
    for pc in range(0, 0x150000, 2):
        hi, lo = struct.unpack_from("<HH", rom, pc)
        if hi & 0xf800 == 0xf000 and lo & 0xf800 == 0xf800:
            displacement = ((hi & 0x7ff) << 12) | ((lo & 0x7ff) << 1)
            target = pc + 4 + (displacement ^ 0x400000) - 0x400000
            yield pc, target


def producer(pc, assembly):
    """Find the last local r1 definition. Reject unhandled instructions and branches."""
    for pos in range(pc - 2, pc - 32, -2):
        line = assembly[pos]
        if line.startswith("str "):
            continue
        match = re.match(r"(?:movs?|adds?|subs|ands|orrs|ldr[bh]?) r(\d+),", line)
        require(match, f"unhandled argument setup at {pos:x}: {line}")
        if match[1] == "1":
            return pos
    raise ValueError(f"missing effect argument at {pc:x}")


def census(rom, manifest):
    ops = {}
    for unit, result_sha, text_sha in READERS:
        ops.update(reader_operations(unit, result_sha, text_sha, SPEC.manifest_sha))
    assembly = {int(m[1], 16) - BASE: m[2] for line in
                (READERS[0][0] / "evidence/readers.txt").read_text().splitlines()
                if (m := re.match(r"^([0-9a-f]{8}):\s+[0-9a-f]{4}\s+(.+)$", line))}
    targets = dict(calls(rom))
    sites = sorted(pc for pc, dest in targets.items() if dest == 0xe0af4)
    require(len(sites) == 197 and all(pc in ops and pc + 2 in ops for pc in sites))
    require_signatures(ops, {
        0xe0b00: (0x468c,), 0xe0b1a: (0x89a0, 0x09c0), 0xe0b30: (0x4660, 0x2800, 0xd032),
        0xe0b4a: (0x4661, 0x9102, 0xaa03), 0xe0b58: (0x9104, 0x4801, 0x2138, 0xe017),
        0xe009a: (0x9805, 0x6841), 0xe00b2: (0x4a07, 0x1c28, 0x3010, 0x6889, 0x6813, 0x2214),
        0x145c14: (0x4718,), 0x102212: (0x79aa, 0x0090, 0x1840, 0x6801),
        0x10938c: (0x1c21, 0x3128), 0x119438: (0x201c, 0x1980, 0x4680),
        0xf15a0: (0x1c37, 0x371c),
    })
    require(targets[0xe0b92] == 0x5bd0 and targets[0xe00be] == 0x145c14)
    sources = {r["id"]: r["sources"] for r in tomllib.loads(manifest.read_text())["resources"]}
    sounds = sorted(s["offset"] for s in sources["audio.m4a-directory"])
    pools, records, witnesses = {}, set(), []

    def word(at):
        return struct.unpack_from("<I", rom, at)[0]

    def load(pos, register=None, *, include=True):
        op = ops[pos]
        require(op & 0xf800 == 0x4800 and (register is None or (op >> 8) & 7 == register), hex(pos))
        pool = ((pos + 4) & ~3) + 4 * (op & 255)
        require(pool in ops and pool + 2 in ops)
        if include:
            pools[pos] = pool
        return word(pool) - BASE

    require(load(0xe0b5a, 0) == 0xe006d and load(0xe00b2, 2) == 0x370eb4 and word(0x370eb4) == 0x03005ee9)
    for pc in sites:
        pos = producer(pc, assembly)
        op = ops[pos]
        count = 1
        if op == 0x2100:
            kind, root, count = "null", None, 0
        elif op & 0xff00 == 0x4900:
            kind, root = "direct", load(pos, 1)
        elif op in (0x1889, 0x1809):
            # r1 = ((index << 2) + index) << 2, then add the literal.
            shift, add = ops[pos - 8], ops[pos - 6]
            index = (shift >> 3) & 7
            require(shift == 0x81 | index << 3 and ops[pos - 4] == 0x0089)
            if add == 0x4441:
                require(index == 2 and ops[pos - 10] == 0x4642)  # index is r8
            else:
                require(add == 0x1809 | index << 6)
            kind, root = "indexed", load(pos - 2, 2 if op == 0x1889 else 0)
            if root in PREVIOUS_ARRAYS:
                end = root + 40  # E666 and E675
            elif root in NEXT_LOAD:
                end = load(NEXT_LOAD[root], include=False)
            else:
                end = next(offset for offset in sounds if offset > root)
            count, remainder = divmod(end - root, 20)
            require(not remainder and 2 <= count <= 11, hex(root))
        elif pc in SAVED:
            at, reg = SAVED[pc]
            require(ops[at + 2] == 0x4680 + reg - 8 and op == 0x4601 + 8 * reg)
            kind, root = "saved", load(at, 0)
        elif pc in TEMPLATES:
            at, setup, arg = TEMPLATES[pc]
            require(op == arg)
            via_r4 = setup[0] == 0x1c3c
            require(load(at - 6, 0 if via_r4 else 2) == 0x370eb4)
            suffix = (0x6803, 0x1c20, 0x2214) if via_r4 else (0x6813, 0x2214)
            require_signatures(ops, {at - 4: setup, at + 2: suffix})
            require(targets[at + 2 + 2 * len(suffix)] == 0x145c14)
            kind, root = "template", load(at, 1)
        else:
            require(pc == 0x102232 and pos == 0x102218 and load(0x102210, 1) == 0x3a2bd4)
            kind, root, count = "directory", 0x3a2b70, 5  # E673
            require(all(word(0x3a2bd4 + i * 4) == BASE + root + i * 20 for i in range(count)))
        witnesses.append(dict(call=pc, argument=pos, kind=kind, root=root, count=count))
        for i in range(count):
            offset = root + 20 * i
            fields = struct.unpack_from("<10H", rom, offset)
            require(0x39b000 <= offset < 0x3ac000 and offset % 4 == 0)
            require(fields[1] <= 10 and fields[3] in {12, *range(0xfffb, 0x10000)} and fields[8:] == (0, 0))
            records.add(offset)
    require(Counter(w["kind"] for w in witnesses) ==
            dict(direct=139, indexed=30, template=5, directory=1, saved=4, null=18))
    require(len(records) == 232 and len(set(pools.values())) == 184)
    require(sum(w["count"] for w in witnesses if w["kind"] == "indexed") == 83)
    return witnesses, records, pools


def audit(work, rom, manifest, records, pools):
    # Keep each record separate so that aliases, the old arrays and the
    # five old literals retain their original manifest owners.
    prior = {0xe76dc, 0xeb9d0, 0x10226c, 0x1099ec, 0x1193d8, 0x3a8cf8,
             *(p + i * 20 for p in PREVIOUS_ARRAYS for i in range(2)),
             *(0x3a2b70 + i * 20 for i in range(5))}
    require(prior <= (records | set(pools.values())))
    ranges = [(p, 20, "effect-parameter") for p in records]
    ranges.extend((p, 4, "effect-parameter-literal") for p in set(pools.values()))
    ranges.sort()
    require(all(a + length <= b for (a, length, _), (b, _, _) in zip(ranges, ranges[1:])))
    added, existing = [], [dict(offset=0x370eb4, length=4), dict(offset=0x3a2bd4, length=20)]
    for pos, length, role in ranges:
        if pos in prior:
            existing.append(dict(offset=pos, length=length))
        else:
            added.append(dict(offset=pos, length=length, role=role,
                              sha256=hashlib.sha256(rom[pos:pos + length]).hexdigest()))
    plan = work / "bank-plan.json"
    save(plan, dict(schema=1, source_rom_sha256=SPEC.rom_hash, source_rom_size=len(rom), profile=SPEC.profile,
                    banks=[dict(id="new", ranges=[dict(offset=s["offset"], length=s["length"]) for s in added]),
                           dict(id="prior", ranges=sorted(existing, key=lambda s: s["offset"]))]))
    raw = wine(SPEC.cli, work, "ownership.log", ["rom-data", "audit-ownership", win(manifest), win(plan)])
    result = json.loads(raw[raw.index("{"):raw.rindex("}") + 1])
    require(result["manifest_sha256"] == SPEC.manifest_sha and result["plan_sha256"] == checksum(plan))
    require(result["distinct"]["planned_bytes"] == 5400 and result["distinct"]["unowned_bytes"] == 5156)
    require({b["id"] for b in result["banks"]} == {"new", "prior"})
    for bank in result["banks"]:
        require(all(bool(s["owners"]) == (bank["id"] == "prior") for s in bank["segments"]))
    return added


def main():
    manifest = current_dataset(SPEC.stage_unit, SPEC.manifest_sha, SPEC.revision)
    require(checksum(SPEC.cli) == SPEC.cli_sha)
    if sys.argv[1:] == ["check"]:
        work = Path(os.environ["FFTA_VALIDATION_WORK"])
        rom = SPEC.rom.read_bytes()
        witnesses, records, pools = census(rom, manifest)
        added = audit(work, rom, manifest, records, pools)
        shutil.copyfile(SCRIPT, work / "proof.py")
        save(work / "result.json", dict(status="PASS", profile=SPEC.profile, manifest_sha256=SPEC.manifest_sha,
                                        source_rom_sha256=SPEC.rom_hash, source_bytes=5156, new_ranges=added,
                                        calls=witnesses, records=sorted(records),
                                        literals=[dict(pc=pc, offset=offset) for pc, offset in sorted(pools.items())]))
    else:
        require(len(sys.argv) == 1)
        protected = [SCRIPT, SCRIPT.with_name("e685_readers.py"), SCRIPT.parents[1] / "stage_proof.py",
                     SCRIPT.parents[1] / "stage_validation.py", SPEC.cli, SPEC.rom, manifest,
                     SPEC.stage_unit / "unit-result.json", SPEC.stage_unit / "evidence/result.json",
                     *SPEC.inputs, *(unit / path for unit, _, _ in READERS
                                     for path in ("unit-result.json", "evidence/result.json", "evidence/readers.txt"))]
        wine_unit("e685-eur-effect-parameters-wine", SCRIPT, "check", protected, ["result.json"],
                  ["proof.py", "bank-plan.json", "ownership.log"])


if __name__ == "__main__":
    main()
