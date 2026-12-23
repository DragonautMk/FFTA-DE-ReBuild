"""Census the EUR link string arguments of the original direct callers."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import struct
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from e685 import calls  # noqa: E402
from e693_readers import SPEC  # noqa: E402
from stage_proof import BASE, current_dataset, reader_operations, require_signatures  # noqa: E402
from stage_validation import WINE_ROOT, checksum, require, save, win, wine, wine_unit  # noqa: E402

SCRIPT = Path(__file__).resolve()
UNITS = WINE_ROOT / "target/validation/units"
READERS = (
    ("e693-eur-link-string-readers-wine-a6gt0wju",
     "b2b6d152f14cad18a31924c8f93f32c8ab68edda8f7dd69feb75344bdae1c52a",
     "5634be1e4fad58c1af918dcbeebba8ac9b98fd7312c75d70ef23b30c20356735"),
    ("e693-eur-link-string-consumer-wine-nf_emsbt",
     "ac940afd567fcf2ffc18783711b63707f8c6522f8c136659e1d27c9fcdf2844c",
     "892bbadbf408af94bfcf64c86030e3da6bc4c7b8bfc84cf4e58bd282355ae7a8"),
    ("e693-eur-link-string-helpers-wine-2z6135yr",
     "af3a270867b3ec979281f1619194b0731d8a0946c5e139d1d6351dbf60502a1b",
     "e70e6d8cbd4103b7da7eebe04c28a480088bd6cf494c26dde2df6defd64c443a"),
)
PAIRS = ((0xc949e, 0xc94a2), (0xc9b6e, 0xc9b90), (0xc9b7c, 0xc9b90),
         (0xc9b8c, 0xc9b90), (0xc9e36, 0xc9e48), (0xc9e44, 0xc9e48),
         (0xca3cc, 0xca3d0), (0xca3fc, 0xca400), (0xcaa02, 0xcaa06),
         (0xcaf4e, 0xcaf52))


def decode(rom):
    ops = {}
    for name, result_sha, text_sha in READERS:
        ops.update(reader_operations(UNITS / name, result_sha, text_sha, SPEC.manifest_sha))
    require_signatures(ops, {
        0x3b80: (0xb570, 0xb081, 0x1c04, 0x1c0d),
        0x3c58: (0x1c20, 0xf001, 0xf9fd), 0x3c62: (0x1c28, 0xf000, 0xf942),
        0x3f22: (0x1eae, 0x1c20, 0xf143, 0xffa9, 0x280b, 0xd806),
        0x3f50: (0x7820, 0x7028, 0x3401, 0x3501, 0x3201),
        0x505c: (0xf142, 0xff0e, 0x2801, 0xd90a),
        0x5068: (0xf142, 0xff08), 0x5072: (0xf142, 0xfe7f),
        0x147e7c: (0xb530, 0x1c01, 0x1c0d, 0x2003),
        0x147e8c: (0x6811, 0x4c02, 0x1908, 0x4388),
        0x147ea0: (0x3204, 0x6811, 0x1908, 0x4388),
    })
    destinations = dict(calls(rom))
    require({p for p, d in destinations.items() if d == 0x3b80} == {call for _, call in PAIRS})
    require(destinations[0x3f26] == destinations[0x3f30] == destinations[0x505c]
            == destinations[0x5068] == 0x147e7c)
    require(destinations[0x5072] == 0x147d74)
    fields = {}

    def add(offset, length, role):
        for at in range(offset, offset + length):
            require(at not in fields and at < len(rom), f"overlap or invalid offset {at:x}")
            fields[at] = role

    witnesses = []
    for load, call in PAIRS:
        require(ops[load] & 0xff00 == 0x4800 and ops[load + 2] & 0xff00 == 0x4900)
        if load + 4 != call:
            branch = ops[load + 4]
            require(branch & 0xf800 == 0xe000)
            displacement = (branch & 0x7ff) << 1
            require(load + 8 + (displacement ^ 0x800) - 0x800 == call)
        for reg, pc in enumerate((load, load + 2)):
            pool = ((pc + 4) & ~3) + 4 * (ops[pc] & 255)
            require(pool in ops and pool + 2 in ops)
            root = struct.unpack_from("<I", rom, pool)[0] - BASE
            require(root % 4 == 0 and 0x14d3a4 <= root < 0x14d480)
            end = rom.find(b"\0", root, root + 32)
            require(root < end < root + 32 and all(32 <= c <= 126 for c in rom[root:end]))
            size = (end - root + 4) & ~3
            add(root, size, "link-string-aligned")
            add(pool, 4, "link-string-literal")
            witnesses.append(dict(call=call, load=pc, register=reg, pool=pool, root=root,
                                  string_bytes=end - root + 1, aligned_bytes=size))
    add(0x147e98, 8, "link-strlen-literal")
    require(len(witnesses) == 20 and len(fields) == 308)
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
                        profile=SPEC.profile, banks=[dict(id="link-strings",
                        ranges=[dict(offset=s["offset"], length=s["length"]) for s in spans])]))
        raw = wine(SPEC.cli, work, "ownership.log", ["rom-data", "audit-ownership", win(manifest), win(plan)])
        audit = json.loads(raw[raw.index("{"):raw.rindex("}") + 1])
        require(audit["manifest_sha256"] == SPEC.manifest_sha and audit["plan_sha256"] == checksum(plan))
        require(audit["distinct"]["planned_bytes"] == audit["distinct"]["unowned_bytes"] == 308)
        require(all(not segment["owners"] for segment in audit["banks"][0]["segments"]))
        shutil.copyfile(SCRIPT, work / "proof.py")
        save(work / "result.json", dict(status="PASS", profile=SPEC.profile, manifest_sha256=SPEC.manifest_sha,
                                        source_rom_sha256=SPEC.rom_hash, source_bytes=308,
                                        witnesses=witnesses, new_ranges=spans))
    else:
        require(len(sys.argv) == 1)
        protected = [SCRIPT, SCRIPT.with_name("e685.py"), SCRIPT.with_name("e693_readers.py"),
                     SCRIPT.parents[1] / "stage_proof.py", SCRIPT.parents[1] / "stage_validation.py",
                     SPEC.cli, SPEC.rom, manifest, SPEC.stage_unit / "unit-result.json",
                     SPEC.stage_unit / "evidence/result.json", *SPEC.inputs,
                     *(UNITS / name / path for name, _, _ in READERS
                       for path in ("unit-result.json", "evidence/result.json", "evidence/readers.txt"))]
        wine_unit("e693-eur-link-strings-wine", SCRIPT, "check", protected, ["result.json"],
                  ["proof.py", "bank-plan.json", "ownership.log"])


if __name__ == "__main__":
    main()
