"""Census the ten EUR effect groups passed through 080e2004."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import struct
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from e685 import calls  # noqa: E402
from e696_readers import SPEC  # noqa: E402
from stage_proof import BASE, current_dataset, reader_operations, require_signatures  # noqa: E402
from stage_validation import WINE_ROOT, checksum, require, save, win, wine, wine_unit  # noqa: E402

SCRIPT = Path(__file__).resolve()
UNITS = WINE_ROOT / "target/validation/units"
READERS = (
    ("e696-eur-effect-constructor-readers-wine-y9j8vi0m", SPEC.manifest_sha,
     "fb2625a50a2a07da852cd9e64af23e78fafd846ca8ec35e6faabfe9e35bfd753",
     "d23b2a2e5984ec257b66c71b61ecfdd8c0636c2e07c1ecf6b67b2942633e05b8"),
    ("e687-eur-effect-argument-callback-wine-0cptufhp",
     "bb4c46a1644c71f9aa124d6958e09e03013af5ed52f0bdfc3c7c5cf7fa21edf4",
     "df24b4f267b402d322e694a4a45589104defaf8bbcb8d2c3020bf221675ce396",
     "1a642354c1704f39e7037f8f726ad591e9c4343f33d27cba451d77cdecce97f9"),
)


def census(rom):
    ops = {}
    for name, manifest_sha, result_sha, text_sha in READERS:
        ops.update(reader_operations(UNITS / name, result_sha, text_sha, manifest_sha))
    require_signatures(ops, {
        0xe2004: (0xb570, 0xb08d, 0x9d12, 0x9e13),
        0xe200c: (0xac07, 0x9007, 0x7121, 0x60a2, 0x60e3, 0x8225),
        0xe2018: (0x9401, 0x4805, 0x212c),
        0xe1764: (0x7910, 0x7130, 0x6890, 0x60b0, 0x68d0, 0x60f0),
        0xe17bc: (0x7931, 0x4588),
        0xe17c2: (0x68f0, 0x4642, 0x0097, 0x183c, 0x7825),
        0xe17d8: (0x2301, 0x56e3, 0x2202, 0x56a2, 0x9200, 0x78e2),
    })
    require(struct.unpack_from("<I", rom, 0xe2030)[0] == BASE + 0xe1729)
    sites = sorted(pc for pc, dest in calls(rom) if dest == 0xe2004)
    require(len(sites) == 10 and all(pc in ops and pc + 2 in ops for pc in sites))
    fields = {}

    def add(offset, length, role):
        for at in range(offset, offset + length):
            require(at not in fields and 0 <= at < len(rom))
            fields[at] = role

    witnesses = []
    add(0xe2030, 4, "effect-group-callback-literal")
    for pc in sites:
        require(ops[pc - 2] == 0x2101)
        loads = [at for at in range(pc - 16, pc - 2, 2)
                 if at in ops and ops[at] & 0xff00 == 0x4b00]
        require(len(loads) == 1, hex(pc))
        load, = loads
        for at in range(load + 2, pc - 2, 2):
            op = ops[at]
            require(op & 0xf000 == 0x9000 or op & 0xff00 == 0x4600, f"unexpected r3 setup {at:x}")
        pool = ((load + 4) & ~3) + 4 * (ops[load] & 255)
        require(pool in ops and pool + 2 in ops)
        root = struct.unpack_from("<I", rom, pool)[0] - BASE
        require(root % 4 == 0 and 0x390000 <= root < 0x3ac000)
        add(pool, 4, "effect-group-producer-literal")
        add(root, 4, "effect-group-element")
        witnesses.append(dict(call=pc, load=load, pool=pool, root=root, count=1))
    require(len(fields) == 84 and len({w["root"] for w in witnesses}) == 10)
    spans = []
    for at, role in sorted(fields.items()):
        if spans and spans[-1]["offset"] + spans[-1]["length"] == at and spans[-1]["role"] == role:
            spans[-1]["length"] += 1
        else:
            spans.append(dict(offset=at, length=1, role=role))
    for span in spans:
        span["sha256"] = hashlib.sha256(rom[span["offset"]:span["offset"] + span["length"]]).hexdigest()
    return witnesses, spans


def main():
    manifest = current_dataset(SPEC.stage_unit, SPEC.manifest_sha, SPEC.revision)
    require(checksum(SPEC.cli) == SPEC.cli_sha)
    if sys.argv[1:] == ["check"]:
        work = Path(os.environ["FFTA_VALIDATION_WORK"])
        rom = SPEC.rom.read_bytes()
        witnesses, spans = census(rom)
        plan = work / "bank-plan.json"
        save(plan, dict(schema=1, source_rom_sha256=SPEC.rom_hash, source_rom_size=len(rom),
                        profile=SPEC.profile, banks=[dict(id="effect-groups",
                        ranges=[dict(offset=s["offset"], length=s["length"]) for s in spans])]))
        raw = wine(SPEC.cli, work, "ownership.log", ["rom-data", "audit-ownership", win(manifest), win(plan)])
        audit = json.loads(raw[raw.index("{"):raw.rindex("}") + 1])
        require(audit["manifest_sha256"] == SPEC.manifest_sha and audit["plan_sha256"] == checksum(plan))
        require(audit["distinct"]["planned_bytes"] == audit["distinct"]["unowned_bytes"] == 84)
        require(all(not segment["owners"] for segment in audit["banks"][0]["segments"]))
        shutil.copyfile(SCRIPT, work / "proof.py")
        save(work / "result.json", dict(status="PASS", profile=SPEC.profile, manifest_sha256=SPEC.manifest_sha,
                                        source_rom_sha256=SPEC.rom_hash, source_bytes=84,
                                        witnesses=witnesses, new_ranges=spans))
    else:
        require(len(sys.argv) == 1)
        protected = [SCRIPT, SCRIPT.with_name("e685.py"), SCRIPT.with_name("e696_readers.py"),
                     SCRIPT.parents[1] / "stage_proof.py", SCRIPT.parents[1] / "stage_validation.py",
                     SPEC.cli, SPEC.rom, manifest, SPEC.stage_unit / "unit-result.json",
                     SPEC.stage_unit / "evidence/result.json", *SPEC.inputs,
                     *(UNITS / name / path for name, _, _, _ in READERS
                       for path in ("unit-result.json", "evidence/result.json", "evidence/readers.txt"))]
        wine_unit("e696-eur-single-effect-groups-wine", SCRIPT, "check", protected, ["result.json"],
                  ["proof.py", "bank-plan.json", "ownership.log"])


if __name__ == "__main__":
    main()
