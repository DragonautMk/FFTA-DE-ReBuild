"""Exercise the reference adapter with invented images and reports."""
from __future__ import annotations

from pathlib import Path
import contextlib
import hashlib
import io
import json
import random
import sys
import tempfile
import unittest
import unittest.mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import fftadecomp_reference as adapter

BASE = 0x08000000
REVISION = "a" * 40


def report(address: int, data: bytes, *, compiled: bytes | None = None,
           extent: str = "complete ELF function symbol, including literal pools",
           compiler: str = "/tool/agbcc -mthumb-interwork -O2",
           counts: tuple[int, int] | None = None) -> str:
    compiled = data if compiled is None else compiled
    counts = counts or (len(data), len(data))
    return (
        f"# match report - 0x{address:08X}\n"
        "* verification: `elf-symbol-thumb-data-v1`\n"
        f"* compiler: `{compiler}`\n"
        f"* verified extent: {extent}\n"
        f"* ROM bytes: `{data.hex()}` ({len(data)} bytes)\n"
        f"* compiled : `{compiled.hex()}`\n"
        f"**MATCH - byte identical** - {counts[0]}/{counts[1]} bytes\n"
    )


def bl(source: int, destination: int) -> bytes:
    displacement = destination - (source + 4)
    if displacement % 2:
        raise ValueError("Thumb destinations must be halfword aligned")
    high = 0xF000 | ((displacement >> 12) & 0x7FF)
    low = 0xF800 | ((displacement >> 1) & 0x7FF)
    return high.to_bytes(2, "little") + low.to_bytes(2, "little")


class ReferenceTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        (self.root / "symbols").mkdir()
        (self.root / "docs/match").mkdir(parents=True)

    def write_index(self, rows: list[tuple[int, int]]) -> None:
        lines = ["# invented functions"]
        for address, size in rows:
            lines.append(f"{address:08X} {address + size:08X} {size} {size // 2} return")
        (self.root / "symbols/functions.txt").write_text("\n".join(lines) + "\n")

    def write_report(self, address: int, data: bytes, **kwargs) -> None:
        (self.root / f"docs/match/{address:08X}.md").write_text(report(address, data, **kwargs))

    def test_inventory_is_deterministic_and_excludes_payload(self):
        data = bytes(range(20, 52))
        address = BASE + 0x100
        self.write_index([(address, len(data)), (BASE + 0x200, 8)])
        self.write_report(address, data)
        first = adapter.inspect_reference(self.root, REVISION)
        second = adapter.inspect_reference(self.root, REVISION)
        self.assertEqual(first, second)
        self.assertEqual(first["summary"]["eligible"], 1)
        self.assertEqual(first["summary"]["excluded_reasons"], {"report_missing": 1})
        eligible = first["entries"][0]
        self.assertEqual(eligible["sha256"], hashlib.sha256(data).hexdigest())
        self.assertNotIn(data.hex(), json.dumps(first))
        self.assertFalse(first["reference"]["revision_verified"])

    def test_partial_mismatch_wrong_address_and_unsupported_mode_are_excluded(self):
        data = bytes(range(16))
        addresses = [BASE + 0x100 + 0x100 * n for n in range(5)]
        self.write_index([(a, len(data)) for a in addresses])
        self.write_report(addresses[0], data, counts=(15, 16))
        self.write_report(addresses[1], data, compiled=data[:-1] + b"\xff")
        self.write_report(addresses[2], data, compiler="/tool/agbcc -marm -mthumb-interwork")
        self.write_report(addresses[3], data, extent="partial ELF symbol")
        self.write_report(addresses[4], data)
        wrong = self.root / f"docs/match/{addresses[4]:08X}.md"
        wrong.write_text(report(addresses[0], data))
        entries = adapter.inspect_reference(self.root, REVISION)["entries"]
        self.assertEqual([e["reasons"] for e in entries], [
            ["incomplete_report"], ["report_bytes_mismatch"], ["unsupported_mode"],
            ["incomplete_report"], ["report_address_mismatch"],
        ])

    def test_invalid_lines_duplicate_and_overlapping_extents_are_reported(self):
        data = bytes(range(32))
        first, overlap, duplicate = BASE + 0x100, BASE + 0x110, BASE + 0x400
        self.write_index([(first, 32), (overlap, 32), (duplicate, 32), (duplicate, 32)])
        with (self.root / "symbols/functions.txt").open("a") as out:
            out.write("broken row\n")
        for address in (first, overlap, duplicate):
            self.write_report(address, data)
        result = adapter.inspect_reference(self.root, REVISION)
        self.assertEqual(result["summary"]["invalid_lines"], [6])
        self.assertEqual(result["summary"]["eligible"], 0)
        self.assertEqual(result["summary"]["excluded_reasons"]["overlapping_verified_extent"], 2)
        self.assertEqual(result["summary"]["excluded_reasons"]["duplicate_start"], 2)

    def test_extent_and_revision_validation(self):
        address = BASE + 0x100
        self.write_index([(address, 16)])
        self.write_report(address, b"\x00" * 14)
        self.assertEqual(adapter.inspect_reference(self.root, REVISION)["entries"][0]["reasons"],
                         ["extent_mismatch"])
        with self.assertRaisesRegex(ValueError, "revision"):
            adapter.inspect_reference(self.root, "bad")

    def test_supported_headings_still_check_the_address(self):
        data, address = bytes(range(16)), BASE + 0x100
        self.write_index([(address, len(data))])
        path = self.root / f"docs/match/{address:08X}.md"
        original = report(address, data)
        for heading in (f"# 0x{address:08X}", f"# Match {address:08X}"):
            path.write_text(original.replace(f"# match report - 0x{address:08X}", heading))
            self.assertEqual(adapter.inspect_reference(self.root, REVISION)["summary"]["eligible"], 1)
        path.write_text(original.replace(f"# match report - 0x{address:08X}", "# 0x08000200"))
        self.assertEqual(adapter.inspect_reference(self.root, REVISION)["entries"][0]["reasons"],
                         ["report_address_mismatch"])

    def test_explicit_thumb_verification_accepts_a_missing_compiler_line(self):
        data, address = bytes(range(16)), BASE + 0x100
        self.write_index([(address, len(data))])
        path = self.root / f"docs/match/{address:08X}.md"
        original = report(address, data).replace("* compiler: `/tool/agbcc -mthumb-interwork -O2`\n", "")
        path.write_text(original)
        self.assertEqual(adapter.inspect_reference(self.root, REVISION)["summary"]["eligible"], 1)
        path.write_text(original.replace("elf-symbol-thumb-data-v1", "unknown-verification"))
        self.assertEqual(adapter.inspect_reference(self.root, REVISION)["entries"][0]["reasons"],
                         ["unknown_verification"])

    def test_cli_writes_new_deterministic_report_without_overwriting(self):
        address = BASE + 0x100
        self.write_index([(address, 8)])
        self.write_report(address, b"\x12\x34\x56\x78\x9a\xbc\xde\xf0")
        first, second = self.root / "first.json", self.root / "second.json"
        def run(path):
            with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
                return adapter.main(["inspect", "--reference", str(self.root), "--revision", REVISION,
                                     "--output", str(path)])
        self.assertEqual(run(first), 0)
        self.assertEqual(run(second), 0)
        self.assertEqual(first.read_bytes(), second.read_bytes())
        before = first.read_bytes()
        self.assertEqual(run(first), 1)
        self.assertEqual(first.read_bytes(), before)

    def test_map_cli_checks_reference_preimage_with_synthetic_images(self):
        address, data = BASE + 0x100, bytes(range(16))
        self.write_index([(address, len(data))])
        self.write_report(address, data)
        index = self.root / "index.json"
        index.write_text(json.dumps(adapter.inspect_reference(self.root, REVISION)))
        usa, eur, seeds = self.root / "usa.bin", self.root / "eur.bin", self.root / "seeds.json"
        usa.write_bytes(b"\0" * 0x100 + data + b"\0" * 0x100)
        eur.write_bytes(b"\0" * 0x120 + data + b"\0" * 0x100)
        seeds.write_text(json.dumps({"rom_sha256": hashlib.sha256(eur.read_bytes()).hexdigest()}))
        output = self.root / "map.json"
        args = ["map", "--reference", str(self.root), "--index", str(index),
                "--usa", str(usa), "--eur", str(eur), "--address", f"{address:08X}",
                "--output", str(output)]
        with unittest.mock.patch.object(adapter, "SEEDS", seeds), \
                unittest.mock.patch.object(adapter, "USA_SHA1", hashlib.sha1(usa.read_bytes()).hexdigest()), \
                contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
            self.assertEqual(adapter.main(args), 0)
            self.assertEqual(json.loads(output.read_text())["entries"][0]["eur"], "08000120")
            path = self.root / f"docs/match/{address:08X}.md"
            path.write_text(path.read_text() + "\n")
            args[-1] = str(self.root / "changed.json")
            self.assertEqual(adapter.main(args), 1)
            self.assertFalse(Path(args[-1]).exists())

    def test_map_cli_checks_a_frozen_selection_with_synthetic_images(self):
        address, data = BASE + 0x100, bytes(range(16))
        self.write_index([(address, len(data))])
        self.write_report(address, data)
        index = self.root / "index.json"
        inspected = adapter.inspect_reference(self.root, REVISION)
        index.write_text(json.dumps(inspected))
        usa, eur, seeds = self.root / "usa.bin", self.root / "eur.bin", self.root / "seeds.json"
        usa.write_bytes(b"\0" * 0x100 + data + b"\0" * 0x100)
        eur.write_bytes(b"\0" * 0x120 + data + b"\0" * 0x100)
        seeds.write_text(json.dumps({"rom_sha256": hashlib.sha256(eur.read_bytes()).hexdigest()}))
        selection = self.root / "selection.json"
        frozen = {"schema": 1, "metadata_index_sha256": hashlib.sha256(index.read_bytes()).hexdigest(),
                  "reference_revision_claimed": REVISION,
                  "reference_index_sha256": inspected["reference"]["index_sha256"],
                  "indexed_reports_sha256": inspected["reference"]["indexed_reports_sha256"],
                  "selection": [{"usa": f"{address:08X}", "usa_size": len(data),
                                 "report_sha256": inspected["entries"][0]["report_sha256"],
                                 "reported_bytes_sha256": hashlib.sha256(data).hexdigest()}]}
        selection.write_text(json.dumps(frozen))
        output = self.root / "map.json"
        args = ["map", "--reference", str(self.root), "--index", str(index),
                "--usa", str(usa), "--eur", str(eur), "--selection", str(selection),
                "--output", str(output)]
        with unittest.mock.patch.object(adapter, "SEEDS", seeds), \
                unittest.mock.patch.object(adapter, "USA_SHA1", hashlib.sha1(usa.read_bytes()).hexdigest()), \
                contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
            self.assertEqual(adapter.main(args), 0)
            self.assertEqual(json.loads(output.read_text())["entries"][0]["eur"], "08000120")
            frozen["metadata_index_sha256"] = "0" * 64
            selection.write_text(json.dumps(frozen))
            args[-1] = str(self.root / "changed.json")
            self.assertEqual(adapter.main(args), 1)
            self.assertFalse(Path(args[-1]).exists())
            frozen["metadata_index_sha256"] = hashlib.sha256(index.read_bytes()).hexdigest()
            frozen["selection"][0]["usa_size"] += 2
            selection.write_text(json.dumps(frozen))
            self.assertEqual(adapter.main(args), 1)
            self.assertFalse(Path(args[-1]).exists())


class MappingTests(unittest.TestCase):
    def setUp(self):
        self.rng = random.Random(351)
        self.usa = bytearray(self.rng.randbytes(0x3000))
        self.eur = bytearray(self.rng.randbytes(0x3000))

    def index(self, regions: list[tuple[int, int]]) -> dict:
        return {"schema": 1, "reference": {"revision_claimed": REVISION},
                "entries": [{"usa": f"{BASE + off:08X}", "size": size, "status": "eligible",
                             "sha256": hashlib.sha256(self.usa[off:off + size]).hexdigest()}
                            for off, size in regions]}

    def run_mapping(self, index, addresses, usa_hash=None, eur_hash=None):
        return adapter.map_selected(index, bytes(self.usa), bytes(self.eur), addresses,
                                    usa_hash or hashlib.sha1(self.usa).hexdigest(),
                                    eur_hash or hashlib.sha256(self.eur).hexdigest())

    def test_exact_and_ambiguous_mappings(self):
        first, repeated, size = 0x100, 0x200, 24
        self.eur[0x400:0x400 + size] = self.usa[first:first + size]
        for off in (0x600, 0x900):
            self.eur[off:off + size] = self.usa[repeated:repeated + size]
        result = self.run_mapping(self.index([(first, size), (repeated, size)]),
                                  [BASE + first, BASE + repeated])
        a, b = result["entries"]
        self.assertEqual((a["status"], a["method"], a["eur"]), ("unique", "exact", "08000400"))
        self.assertFalse(a["eur_extent_verified"])
        self.assertEqual((b["status"], b["body_candidate_count"]), ("multiple", 2))
        self.assertNotIn("eur", b)
        self.assertNotIn(bytes(self.usa[first:first + size]).hex(), json.dumps(result))

    def test_thumb_literal_mask_uses_absolute_pc_alignment(self):
        data = bytearray(b"\x00\x48" + b"\x71\x46" * 7)
        mask = adapter.thumb_mask(data, BASE + 0x102)
        self.assertEqual(mask[2:6], b"\x00" * 4)
        self.assertEqual(mask[6], 1)

    def test_masked_mapping_and_low_information_mask(self):
        first, size = 0x102, 32
        self.usa[first:first + 2] = b"\x00\x48"
        self.eur[0x502:0x502 + size] = self.usa[first:first + size]
        self.eur[0x504:0x508] = b"\xff\xee\xdd\xcc"
        result = self.run_mapping(self.index([(first, size)]), [BASE + first])["entries"][0]
        self.assertEqual((result["status"], result["method"], result["eur"]),
                         ("unique", "masked", "08000502"))
        self.assertEqual(result["body_compared_bytes"], 28)
        self.assertFalse(adapter.comparable(bytearray([1, 0] * 8)))

    def test_wrong_rom_and_report_digest_are_rejected(self):
        off, size = 0x100, 16
        index = self.index([(off, size)])
        with self.assertRaisesRegex(ValueError, "USA image"):
            self.run_mapping(index, [BASE + off], usa_hash="0" * 40)
        with self.assertRaisesRegex(ValueError, "EUR image"):
            self.run_mapping(index, [BASE + off], eur_hash="0" * 64)
        self.usa[off] ^= 1
        result = self.run_mapping(index, [BASE + off])["entries"][0]
        self.assertEqual(result["status"], "excluded")
        self.assertEqual(result["reasons"], ["usa_report_digest_mismatch"])

    def test_callers_need_two_agreeing_sites_and_never_resolve_conflicts(self):
        target, size = 0x300, 32
        sites = [0x1000, 0x1400]
        for n, at in enumerate(sites):
            context = self.rng.randbytes(52)
            self.usa[at - 24:at + 28] = context
            self.eur[at - 24:at + 28] = context
            self.usa[at:at + 4] = bl(BASE + at, BASE + target)
            self.eur[at:at + 4] = bl(BASE + at, BASE + (0x600 if n == 0 else 0x800))
        index = self.index([(target, size)])
        entry = self.run_mapping(index, [BASE + target])["entries"][0]
        self.assertEqual(entry["status"], "none")
        self.assertEqual(entry["callers"]["candidate_targets"], 2)
        self.assertEqual(entry["callers"]["targets"], [
            {"eur": "08000600", "votes": 1}, {"eur": "08000800", "votes": 1}])
        self.eur[sites[1]:sites[1] + 4] = bl(BASE + sites[1], BASE + 0x600)
        entry = self.run_mapping(index, [BASE + target])["entries"][0]
        self.assertEqual((entry["status"], entry["method"], entry["eur"]),
                         ("unique", "call", "08000600"))
        self.assertEqual(entry["callers"]["matched_sites"], 2)
        self.assertEqual(entry["body_candidate_count"], 0)
        self.assertFalse(entry["eur_extent_verified"])

    def test_one_matching_caller_never_counts_as_unique(self):
        target, size, at = 0x300, 32, 0x1000
        context = self.rng.randbytes(52)
        self.usa[at - 24:at + 28] = context
        self.eur[at - 24:at + 28] = context
        self.usa[at:at + 4] = bl(BASE + at, BASE + target)
        self.eur[at:at + 4] = bl(BASE + at, BASE + 0x600)
        entry = self.run_mapping(self.index([(target, size)]), [BASE + target])["entries"][0]
        self.assertEqual(entry["status"], "none")
        self.assertEqual(entry["callers"]["matched_sites"], 1)
        self.assertEqual(entry["callers"]["targets"], [{"eur": "08000600", "votes": 1}])

    def test_ineligible_duplicate_and_out_of_bounds_selection(self):
        off, size = 0x100, 16
        index = self.index([(off, size)])
        with self.assertRaisesRegex(ValueError, "distinct"):
            self.run_mapping(index, [BASE + off, BASE + off])
        with self.assertRaisesRegex(ValueError, "not an eligible"):
            self.run_mapping(index, [BASE + 0x200])
        index["entries"][0]["size"] = len(self.usa)
        with self.assertRaisesRegex(ValueError, "outside"):
            self.run_mapping(index, [BASE + off])


if __name__ == "__main__":
    unittest.main()
