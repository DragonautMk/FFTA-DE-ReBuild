import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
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


def synthetic_getter():
    image = bytearray(survey.GETTER_RETURN - 0x08000000 + 6)

    def write(address, value, size):
        start = address - 0x08000000
        image[start:start + size] = value.to_bytes(size, 'little')

    distance = survey.GETTER_POOL - ((survey.GETTER_LOAD + 4) & ~3)
    write(survey.GETTER_LOAD, 0x4800 | (distance // 4), 2)
    write(survey.GETTER_POOL, survey.GETTER_TABLE, 4)
    for selector, target, width, offset in survey.GETTER_FIELDS:
        write(survey.GETTER_TABLE + 4 * selector, target, 4)
        stride = 1 if width == 'byte' else 2
        opcode = (0x7800 if width == 'byte' else 0x8800) | ((offset // stride) << 6) | (4 << 3)
        write(target, opcode, 2)
        displacement = (survey.GETTER_RETURN - (target + 6)) // 2
        write(target + 2, 0xE000 | (displacement & 0x7FF), 2)
    for index, opcode in enumerate((0xBC30, 0xBC02, 0x4708)):
        write(survey.GETTER_RETURN + 2 * index, opcode, 2)
    return image


class FacingLayoutTests(unittest.TestCase):
    def test_real_sprite_helper_coverage_includes_finish(self):
        report = {'status': 'PASS', 'cases': 14660, 'real_sprite_helpers': True,
                  'real_helper_calls': {'flags': 1, 'mode': 1, 'palette': 1, 'finish': 1}}
        with patch.object(survey, 'execute', return_value=SimpleNamespace(stdout=json.dumps(report), stderr='')):
            result, _ = survey.run_harness(Path('.'), Path('rom'), real_sprite_helpers=True)
            self.assertEqual(result['real_helper_calls']['finish'], 1)
        report['real_helper_calls']['finish'] = 0
        with patch.object(survey, 'execute', return_value=SimpleNamespace(stdout=json.dumps(report), stderr='')):
            with self.assertRaisesRegex(ValueError, 'all four'):
                survey.run_harness(Path('.'), Path('rom'), real_sprite_helpers=True)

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

    def test_getter_widths_and_wrong_field_are_checked(self):
        image = synthetic_getter()
        self.assertEqual(survey.inspect_item_getter(image), [
            {'selector': 3, 'width': 'byte', 'record_offset': 8},
            {'selector': 8, 'width': 'byte', 'record_offset': 13},
            {'selector': 9, 'width': 'halfword', 'record_offset': 14},
        ])
        for address in (survey.GETTER_POOL, survey.GETTER_TABLE + 9 * 4, 0x080CE284, 0x080CE286,
                        survey.GETTER_RETURN):
            changed = bytearray(image)
            changed[address - 0x08000000] ^= 0x40
            with self.subTest(address=hex(address)), self.assertRaises(ValueError):
                survey.inspect_item_getter(changed)

    def test_source_mutation_accepts_one_known_form(self):
        for name, alternatives in survey.MUTATIONS:
            for previous, changed in alternatives:
                with self.subTest(name=name, previous=previous):
                    self.assertEqual(survey.mutate_source(previous, name, alternatives), changed)
            with self.subTest(name=name), self.assertRaises(ValueError):
                survey.mutate_source(b'not present', name, alternatives)
            with self.subTest(name=name), self.assertRaises(ValueError):
                survey.mutate_source(b' '.join(before for before, _ in alternatives), name, alternatives)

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
