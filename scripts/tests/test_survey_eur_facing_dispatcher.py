import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

from scripts import survey_eur_facing_dispatcher as survey


def encoded_call(address, target):
    displacement = target - (address + 4)
    if displacement & 1 or not -(1 << 22) <= displacement < (1 << 22):
        raise ValueError('Synthetic Thumb call is out of range')
    high = 0xF000 | ((displacement >> 12) & 0x7FF)
    low = 0xF800 | ((displacement >> 1) & 0x7FF)
    return high.to_bytes(2, 'little') + low.to_bytes(2, 'little')


def synthetic_image():
    image = bytearray(survey.END - 0x08000000)

    def write(address, data):
        start = address - 0x08000000
        image[start:start + len(data)] = data

    for load, address, value in survey.LITERALS:
        distance = address - ((load + 4) & ~3)
        assert 0 <= distance <= 1020 and distance % 4 == 0
        write(load, (0x4800 | (distance // 4)).to_bytes(2, 'little'))
        write(address, value.to_bytes(4, 'little'))
    for address, targets in survey.TABLES:
        for index, target in enumerate(targets):
            write(address + 4 * index, target.to_bytes(4, 'little'))
    for address, target in survey.CALLS:
        write(address, encoded_call(address, target))
    return image


class FacingLayoutTests(unittest.TestCase):
    def test_synthetic_layout_and_call_inventory(self):
        result = survey.inspect_original(synthetic_image())
        self.assertEqual(result['jump_tables'], 6)
        self.assertEqual(result['table_entries'], 58)
        self.assertEqual(result['literal_loads'], 8)
        self.assertEqual(result['direct_calls'], 37)
        self.assertEqual(result['trailing_literal_bytes'], 4)

    def test_changed_literal_table_or_call_is_rejected(self):
        for address in (0x0809BACC, 0x0809BE8C, 0x0809BB38):
            image = synthetic_image()
            image[address - 0x08000000] ^= 1
            with self.subTest(address=hex(address)), self.assertRaises(ValueError):
                survey.inspect_original(image)

    def test_unexpected_direct_call_is_rejected(self):
        image = synthetic_image()
        offset = survey.ENTRY - 0x08000000
        image[offset:offset + 4] = encoded_call(survey.ENTRY, 0x08022D44)
        with self.assertRaises(ValueError):
            survey.inspect_original(image)

    def test_receipt_must_not_overwrite_source(self):
        with tempfile.TemporaryDirectory() as name:
            root = Path(name)
            paths = [root / item for item in ('rom', 'source.c', 'agbcc', 'rustc', 'gba.rlib')]
            for path in paths:
                path.write_bytes(b'protected input')
            rom, source, compiler, rustc, rlib = paths
            result = subprocess.run([
                sys.executable, '-B', str(Path(survey.__file__).resolve()),
                '--rom', str(rom), '--source', str(source), '--compiler', str(compiler),
                '--tool-bin', str(root), '--rustc', str(rustc), '--gba-core-rlib', str(rlib),
                '--output', str(source),
            ], capture_output=True, text=True)
            self.assertEqual(result.returncode, 2)
            self.assertIn('must not overwrite', result.stderr)
            self.assertEqual(source.read_bytes(), b'protected input')


if __name__ == '__main__':
    unittest.main()
