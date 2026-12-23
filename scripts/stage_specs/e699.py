"""Join seven EUR timed-sound calls to their controlled record sources."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import struct
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from e685 import calls  # noqa: E402
from e699_readers import SPEC  # noqa: E402
from stage_proof import BASE, current_dataset, reader_operations, require_signatures  # noqa: E402
from stage_validation import WINE_ROOT, checksum, require, save, win, wine, wine_unit  # noqa: E402

SCRIPT = Path(__file__).resolve()
UNITS = WINE_ROOT / "target/validation/units"
READERS = (
    ("e699-eur-timed-sound-readers-wine-nep07qad",
     "cae98b3270fd13ea4b7887798f9d4b300b565405f249634a0b3edf872390b112",
     "5b6af4df1487f5c4946b19ccf473b638d00927452dad7c62a0e8f8196a266f11"),
    ("e699-eur-timed-sound-callback-wine-kwi83ja9",
     "100177015f73ac81dedc56471584417a6f5d65e1adebb207215b8fb1e51bf161",
     "5924a312946c78888b9cbd248309598fb262918777647937897dd4f4eb4bd292"),
)
LOADS = ((0xe2636, 0x39a5e0, 1), (0xe2640, 0x39a5e8, 1),
         (0xedac8, 0x39d888, 3), (0xf68d2, 0x39f8b8, 1), (0xf68e4, 0x39f8b0, 1),
         (0xf8b70, 0x3a0228, 1), (0xf8b84, 0x3a0230, 2), (0xf8b94, 0x3a0240, 2),
         (0xfe08a, 0x3a17b0, 1), (0xfe09c, 0x3a17b8, 2),
         (0x10fdf0, 0x3a7390, 1), (0x10fdf8, 0x3a7388, 1),
         (0x110080, 0x3a74ac, 1), (0x110088, 0x3a74a4, 1))
NEW = ((0x0e263c, 4, "timed-sound-literal"), (0x0f68e0, 4, "timed-sound-literal"),
       (0x0f8b7c, 4, "timed-sound-literal"), (0x0f8b8c, 4, "timed-sound-literal"),
       (0x0fe098, 4, "timed-sound-literal"), (0x10fdf4, 4, "timed-sound-literal"),
       (0x110084, 4, "timed-sound-literal"), (0x39a5e0, 8, "timed-sound-records"),
       (0x39d888, 16, "timed-sound-records"), (0x39f8b8, 8, "timed-sound-records"),
       (0x3a0228, 24, "timed-sound-records"), (0x3a17b0, 8, "timed-sound-records"),
       (0x3a7390, 8, "timed-sound-records"), (0x3a74ac, 8, "timed-sound-records"))
PRIOR = ((0x0e265c, 4), (0x0edaf0, 4), (0x0f68fc, 4), (0x0f8c0c, 4),
         (0x0fe0b4, 4), (0x10fe30, 4), (0x1100c0, 4), (0x39a5e8, 8),
         (0x39d898, 8), (0x39f8b0, 8), (0x3a0240, 16), (0x3a17b8, 16),
         (0x3a7388, 8), (0x3a74a4, 8))


def trace(rom):
    ops = {}
    for name, result_sha, text_sha in READERS:
        ops.update(reader_operations(UNITS / name, result_sha, text_sha, SPEC.manifest_sha))
    require_signatures(ops, {
        0xe2630: (0x89b0, 0x28a0, 0xd104, 0x4801, 0xe003),
        0xedab6: (0x7821, 0x2902, 0xd100, 0x2100, 0x0600, 0x2800),
        0xedac6: (0x00c8, 0x4909, 0x1840, 0x9700, 0x2101, 0x2204),
        0xf68cc: (0x7920, 0x2809, 0xd108, 0x4803, 0xe007),
        0xf8b6a: (0x7930, 0x2800, 0xd107, 0x4802, 0x4651, 0x9100, 0x2101, 0xe010),
        0xf8b80: (0x2801, 0xd105, 0x4801, 0x4652, 0x9200, 0xe006),
        0xf8b90: (0x2802, 0xd108, 0x481d, 0x4651, 0x9100, 0x2102),
        0xfe084: (0x7920, 0x2800, 0xd108, 0x4803, 0x9700, 0x2101),
        0x10fde8: (0x79a0, 0x2800, 0xd004, 0x2734, 0x4800, 0xe002),
        0x110078: (0x79a0, 0x2800, 0xd004, 0x2734, 0x4800, 0xe002),
        0xe3676: (0x786a, 0x7828, 0x4684, 0x88af, 0x4562, 0xd270),
        0xe3682: (0x68eb, 0x00d1, 0x18c8, 0x8800),
    })
    targets = dict(calls(rom))
    sites = (0xe264a, 0xedad4, 0xf68ee, 0xf8ba0, 0xfe0a6, 0x10fe02, 0x110092)
    require(all(targets[pc] == 0xe389c and pc in ops for pc in sites))
    witnesses = []
    for load, root, count in LOADS:
        op = ops[load]
        require(op & 0xf800 == 0x4800)
        pool = ((load + 4) & ~3) + 4 * (op & 255)
        require(pool in ops and pool + 2 in ops)
        require(struct.unpack_from("<I", rom, pool)[0] == BASE + root)
        witnesses.append(dict(load=load, pool=pool, root=root, count=count,
                              indexed=(load == 0xedac8)))
    return witnesses


def main():
    manifest = current_dataset(SPEC.stage_unit, SPEC.manifest_sha, SPEC.revision)
    require(checksum(SPEC.cli) == SPEC.cli_sha)
    if sys.argv[1:] == ["check"]:
        work = Path(os.environ["FFTA_VALIDATION_WORK"])
        rom = SPEC.rom.read_bytes()
        witnesses = trace(rom)
        plan = work / "bank-plan.json"
        save(plan, dict(schema=1, source_rom_sha256=SPEC.rom_hash, source_rom_size=len(rom),
                        profile=SPEC.profile, banks=[
                            dict(id="new", ranges=[dict(offset=a, length=n) for a, n, _ in NEW]),
                            dict(id="prior", ranges=[dict(offset=a, length=n) for a, n in PRIOR])]))
        raw = wine(SPEC.cli, work, "ownership.log", ["rom-data", "audit-ownership", win(manifest), win(plan)])
        audit = json.loads(raw[raw.index("{"):raw.rindex("}") + 1])
        require(audit["manifest_sha256"] == SPEC.manifest_sha and audit["plan_sha256"] == checksum(plan))
        require(audit["distinct"]["unowned_bytes"] == 108)
        for bank in audit["banks"]:
            require(all(bool(segment["owners"]) == (bank["id"] == "prior") for segment in bank["segments"]))
        spans = [dict(offset=a, length=n, role=role, sha256=hashlib.sha256(rom[a:a+n]).hexdigest())
                 for a, n, role in NEW]
        shutil.copyfile(SCRIPT, work / "proof.py")
        save(work / "result.json", dict(status="PASS", profile=SPEC.profile, manifest_sha256=SPEC.manifest_sha,
                                        source_rom_sha256=SPEC.rom_hash, source_bytes=108,
                                        witnesses=witnesses, new_ranges=spans,
                                        indexed_domain="0..2 controlled; other values remain raw"))
    else:
        require(len(sys.argv) == 1)
        protected = [SCRIPT, SCRIPT.with_name("e685.py"), SCRIPT.with_name("e699_readers.py"),
                     SCRIPT.parents[1] / "stage_proof.py", SCRIPT.parents[1] / "stage_validation.py",
                     SPEC.cli, SPEC.rom, manifest, SPEC.stage_unit / "unit-result.json",
                     SPEC.stage_unit / "evidence/result.json", *SPEC.inputs,
                     *(UNITS / name / path for name, _, _ in READERS
                       for path in ("unit-result.json", "evidence/result.json", "evidence/readers.txt"))]
        wine_unit("e699-eur-timed-sound-sources-wine", SCRIPT, "check", protected, ["result.json"],
                  ["proof.py", "bank-plan.json", "ownership.log"])


if __name__ == "__main__":
    main()
