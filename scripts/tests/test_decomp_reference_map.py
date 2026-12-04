"""USA->EUR reference mapping on synthetic ROMs and a synthetic reference clone."""
from pathlib import Path
import hashlib
import json
import random
import sys
import tempfile
import unittest
import unittest.mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import decomp_reference_map as m

SIZE = 0x8000
SHIFT = 0x1000  # EUR = USA + SHIFT for everything below


def le(value, size=4):
    return value.to_bytes(size, "little")


class MappingTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        rng = random.Random(7)
        usa = bytearray(rng.randbytes(SIZE))
        eur = bytearray(SIZE + SHIFT)
        # exact: a plain Thumb function; masked: one with a BL and a literal RAM address.
        plain = bytes.fromhex("0b2370470000") + rng.randbytes(26)
        call = (bytes.fromhex("01b5") + bytes.fromhex("00f0") + bytes.fromhex("01f8")
                + bytes.fromhex("0148") + bytes.fromhex("02bd") + bytes.fromhex("0000") + rng.randbytes(16))
        literal_slot = 0xC  # ((6 + 4) & ~3) + 1 * 4
        call = call[:literal_slot] + le(0x03001000) + call[literal_slot + 4:]
        usa[0x100:0x100 + len(plain)] = plain
        usa[0x200:0x200 + len(call)] = call
        # A table of 8-byte records {ROM pointer, u16, u16}, relocated by SHIFT in EUR.
        table = b"".join(le(0x08004000 + 16 * i) + le(i, 2) + le(0x7F, 2) for i in range(40))
        usa[0x1000:0x1000 + len(table)] = table
        eur[SHIFT:] = usa
        e_call = bytearray(call)
        e_call[4:6] = bytes.fromhex("02f8")  # the BL now lands elsewhere
        e_call[literal_slot:literal_slot + 4] = le(0x03001040)  # RAM moved by 0x40
        eur[SHIFT + 0x200:SHIFT + 0x200 + len(e_call)] = e_call
        e_table = b"".join(le(0x08004000 + SHIFT + 16 * i) + le(i, 2) + le(0x7F, 2) for i in range(40))
        eur[SHIFT + 0x1000:SHIFT + 0x1000 + len(e_table)] = e_table
        # call: a function whose EUR bytes changed entirely, found through its caller's BL.
        changed = rng.randbytes(16)
        usa[0x300:0x310] = changed
        offset = 0x300 - (0x400 + 4)
        bl = le(0xF000 | ((offset >> 12) & 0x7FF), 2) + le(0xF800 | ((offset >> 1) & 0x7FF), 2)
        usa[0x400:0x404] = bl
        eur[SHIFT + 0x300:SHIFT + 0x310] = rng.randbytes(16)
        eur[SHIFT + 0x400:SHIFT + 0x404] = bl
        self.usa, self.eur = self.root / "usa.gba", self.root / "eur.gba"
        self.usa.write_bytes(usa)
        self.eur.write_bytes(eur)

        decomp = self.root / "decomp/data"
        decomp.mkdir(parents=True)
        functions = [dict(name=f"sub_{m.ROM_BASE + off:08X}", offset=off, size=len(code),
                          sha256=hashlib.sha256(code).hexdigest())
                     for off, code in ((0x100, plain), (0x200, call), (0x300, changed))]
        (decomp / "functions.json").write_text(json.dumps(
            dict(rom_sha1=hashlib.sha1(usa).hexdigest(), functions=functions)))
        (decomp / "symbols.txt").write_text("/* globals */\ngRam = 0x03001000;\n"
                                            "gTable = 0x08001000;  /* 40 x 8-byte records */\n")
        seeds = dict(rom_sha256=hashlib.sha256(eur).hexdigest(), entries=[f"{m.ROM_BASE + SHIFT + 0x101:08x}"])
        self.seeds = self.root / "seeds.json"
        self.seeds.write_text(json.dumps(seeds))

    def run_map(self, *extra):
        out = self.root / "out/map.json"
        with unittest.mock.patch("builtins.print"):
            m.main(["--decomp", str(self.root / "decomp"), "--usa", str(self.usa), "--eur", str(self.eur),
                    "--output", str(out), "--code-seeds", str(self.seeds), *extra])
        return json.loads(out.read_text())

    def test_exact_masked_literal_and_relocated_table(self):
        report = self.run_map("--table", "records=0x08001000:8:40")
        exact, masked, called = report["functions"]
        self.assertEqual((called["method"], called["eur"], called["callers"]), ("call", "08001300", dict(sites=1, votes=1)))
        self.assertEqual((exact["method"], exact["shift"], exact["code_seed"]), ("exact", SHIFT, True))
        self.assertEqual((masked["method"], masked["shift"], masked["code_seed"]), ("masked", SHIFT, False))
        self.assertEqual(report["ram"]["symbols"], [dict(name="gRam", usa="03001000", eur="03001040",
                                                         method="literal", votes=1, conflicts=0)])
        table = next(t for t in report["tables"] if t["name"] == "records")
        self.assertEqual((table["status"], table["method"], table["eur"]), ("unique", "masked", "08002000"))
        self.assertEqual((table["pointers"], table["deltas"]), (40, [[SHIFT, 40]]))
        named = next(n for n in report["named"] if n["name"] == "gTable")
        self.assertEqual((named["size"], named["eur"]), (320, "08002000"))
        self.assertNotIn(b"\x0b\x23", (self.root / "out/map.json").read_bytes())  # no ROM bytes

    def test_seed_supplement_measures_added_analyzer_blocks(self):
        analyzer = self.root / "analyzer.py"  # one 4-byte block per seed, like a leaf-only analysis
        analyzer.write_text("#!/usr/bin/env python3\nimport sys\n"
                            "seeds = [int(l, 16) for l in open(sys.argv[2]).read().split()]\n"
                            "print(f'# rom_bytes=0 rom_fnv64=0 seeds={len(seeds)}')\n"
                            "print('start\\tend\\tmode\\tinstructions\\tretained_entry')\n"
                            "for k in seeds:\n"
                            "    a = (k & ~1) - 0x08000000\n"
                            "    print(f'{a}\\t{a + 4}\\tthumb\\t2\\t1')\n")
        analyzer.chmod(0o755)
        report = self.run_map("--analyzer", str(analyzer))
        self.assertEqual(report["summary"]["seed_supplement"],
                         dict(reference_entries=3, new_entries=2, base_blocks=1, plus_blocks=3,
                              base_code_bytes=4, added_code_bytes=8))
        self.assertEqual((self.root / "out/reference-seeds.txt").read_text(), "08001101\n08001201\n08001301\n")

    def test_labels_name_functions_by_reference_identity(self):
        labels = self.root / "out/debug-labels.toml"
        self.run_map("--labels", str(labels))
        text = labels.read_text()
        self.assertIn('format = "gba-labels"\nversion = 2', text)
        self.assertIn(f'sha256 = "{hashlib.sha256(self.eur.read_bytes()).hexdigest()}"', text)
        self.assertIn('name = "usa_sub_08000100"\naddress = 0x08001100\nend = 0x08001120\nmode = "thumb"', text)
        self.assertEqual(text.count("[[functions]]"), 3)
        self.assertIn('[[data]]\nname = "gRam"\naddress = 0x03001040\nsize = 1', text)

    def test_wrong_usa_rom_or_seed_file_refuses(self):
        self.usa.write_bytes(b"\0" * SIZE)
        with self.assertRaisesRegex(SystemExit, "SHA-1 differs"):
            self.run_map()
        self.setUp()
        self.seeds.write_text(json.dumps(dict(rom_sha256="0" * 64, entries=[])))
        with self.assertRaisesRegex(SystemExit, "another ROM"):
            self.run_map()


class TextTests(unittest.TestCase):
    def test_selectors_parse_and_tables_pair_by_content(self):
        with tempfile.TemporaryDirectory() as temp:
            roots = Path(temp) / "text_roots.rs"
            roots.write_text("pub const POINTER_READERS: [u32; 1] = [\n    0x8016588,\n];\n"
                             "pub const POINTER_COUNTS: [usize; 1] = [3];\n"
                             "pub const POINTER_ROOTS: [[u32; 5]; 1] = [\n"
                             "    [0x100, 0x200, 0x300, 0x400, 0x500],\n];\n")
            selectors = m.eur_text_selectors(roots)
        self.assertEqual(selectors, [dict(reader=0x8016588, count=3, roots=[0x100, 0x200, 0x300, 0x400, 0x500])])

        def rom(tables):  # {table offset: [strings]} with each table's strings after it
            data = bytearray(0x1000)
            for at, texts in tables.items():
                cursor = at + 0x40
                for i, text in enumerate(texts):
                    data[at + 4 * i:at + 4 * i + 4] = le(m.ROM_BASE + cursor)
                    data[cursor:cursor + len(text)] = text
                    cursor += len(text)
            return bytes(data)
        english = [b"Alpha\xff", b"Bravo team\xff", b"Charlie\xff"]
        edited = [english[0], b"Bravo squad\xff", english[2]]
        other = [b"Alfa\xff", b"Bravo equipo\xff", b"Carlos\xff"]
        eur = rom({0x100: edited, 0x200: other, 0x300: other, 0x400: other, 0x500: other})
        usa = rom({0x800: english})
        (entry,) = m.map_text(usa, eur, selectors)
        self.assertEqual((entry["reference_name"], entry["content_usa"]), (None, "08000800"))
        self.assertEqual(entry["identical_per_language"], [2, 0, 0, 0, 0])
        self.assertEqual((entry["english_language"], entry["english_edited"], entry["english_moved"]), (0, 1, 0))


if __name__ == "__main__":
    unittest.main()
