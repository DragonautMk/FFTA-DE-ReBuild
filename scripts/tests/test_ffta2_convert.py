"""Tests of tools/ffta2/convert.py on made-up sheets: no ROM and no FFTA export needed."""
import json
import struct
import sys
import tempfile
import unittest
import zlib
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'tools' / 'ffta2'))

import convert  # noqa: E402
from ffta2 import png  # noqa: E402
from ffta2.sheet import Sheet, convert_sprite, turn  # noqa: E402

FIRST = 224


def chunk(kind, body):
    return struct.pack('>I', len(body)) + kind + body + struct.pack('>I', zlib.crc32(kind + body) & 0xFFFFFFFF)


class PngReadTest(unittest.TestCase):
    def test_reads_what_it_writes(self):
        pixels = bytes([0, 1, 2, 3, 3, 2, 1, 0])
        data = png.indexed(4, 2, pixels, [(0, 0, 0), (255, 0, 0), (0, 255, 0), (0, 0, 255)])
        self.assertEqual(png.read(data), (4, 2, pixels, [(0, 0, 0), (255, 0, 0), (0, 255, 0), (0, 0, 255)]))

    def test_four_bits_and_sub_filter(self):
        # Two rows of 4 pixels at 4 bits: 1 2 3 4, then 5 5 5 5 stored with the Sub filter.
        rows = b'\0' + bytes([0x12, 0x34]) + b'\1' + bytes([0x55, 0x00])
        data = (b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', 4, 2, 4, 3, 0, 0, 0))
                + chunk(b'PLTE', bytes(range(18))) + chunk(b'IDAT', zlib.compress(rows)) + chunk(b'IEND', b''))
        self.assertEqual(png.read(data)[2], bytes([1, 2, 3, 4, 5, 5, 5, 5]))


def sheet(frames, size, value_at):
    w, h = size
    pixels = bytearray(w * frames * h)
    for n in range(frames):
        for (x, y), v in value_at(n).items():
            pixels[y * w * frames + n * w + x] = v
    return pixels


class ConvertSpriteTest(unittest.TestCase):
    def setUp(self):
        # FFTA sheet: frame 0 with its feet at x 15-16, frame 1 with a drawn shadow, frame 2 kept as it is.
        def target_frame(n):
            body = {(x, y): 2 for x in (15, 16) for y in (37, 38, 39)}
            if n == 1:
                body.update({(x, 31): 1 for x in range(10, 22)})
            if n == 2:
                return {(0, 0): 9}
            return body
        self.target = Sheet(96, 40, sheet(3, (32, 40), target_frame), [(0, 0, 0)] * 16 + [(0x60, 0, 0x60)], (32, 40))
        # FFTA2 sheet: one frame, a 3-pixel-wide block of colour 3 standing at x 10-12, plus colour 7.
        block = {(x, y): FIRST + 3 for x in (10, 11, 12) for y in (44, 45, 46, 47)}
        block[(11, 43)] = FIRST + 7
        self.source = Sheet(32, 48, sheet(1, (32, 48), lambda n: block), [(0, 0, 0)] * 256, (32, 48))
        self.source.palette[FIRST + 7] = (255, 255, 0)
        self.colors = [(0, 0, 0)] * 7 + [(250, 250, 0)] + [(0, 0, 0)] * 8

    def test_feet_colours_shadow_and_original(self):
        recipe = {'first_index': FIRST, 'colors': {'body': {'3': 4}}, 'shadow_frame': 1,
                  'frames': {'0': 0, '1': 0, '2': {'original': True}}}
        result, report = convert_sprite(recipe, self.source, self.target, self.colors)
        frame = result.frame(0)
        # Feet: the target's x 15.5 rounds to 16 and the block's middle 11 goes there, one row above y 40.
        self.assertEqual([x for x, v in enumerate(frame[39]) if v], [15, 16, 17])
        self.assertEqual(frame[39][16], 4)
        self.assertEqual(frame[35][16], 7)   # colour 7 is not in the recipe: the nearest is index 7
        self.assertEqual(report['colors_guessed'], {'7': 7})
        self.assertEqual(result.frame(1)[31][9:23], bytearray([0] + [1] * 12 + [0]))   # the shadow of frame 1
        self.assertFalse(any(result.frame(0)[31]))
        self.assertEqual(result.frame(2)[0][0], 9)
        self.assertEqual(report['warnings'], [])

    def test_turn(self):
        self.assertEqual(turn([[1, 2], [3, 4]], 90), [[2, 4], [1, 3]])
        self.assertEqual(turn([[1, 2], [3, 4]], 360), [[1, 2], [3, 4]])


class ConvertCommandTest(unittest.TestCase):
    def test_writes_sheet_and_viewer_files(self):
        with tempfile.TemporaryDirectory() as tmp:
            tmp = Path(tmp)
            raw, ffta = tmp / 'raw', tmp / 'ffta'
            for folder in (raw / 'graphics' / 'sprites', raw / 'data', ffta / 'graphics' / 'sprites', ffta / 'data' / 'animations'):
                folder.mkdir(parents=True)
            pixels = bytearray(32 * 48)
            pixels[47 * 32 + 16] = FIRST + 1
            (raw / 'graphics' / 'sprites' / '0001.png').write_bytes(png.indexed(32, 48, pixels, [(0, 0, 0)] * 256))
            (raw / 'data' / 'sprites.json').write_text(json.dumps({'sprites': {'0001': {
                'frame_size': [32, 48], 'first_index': FIRST, 'palettes': [['#000000', '#ff0000']]}}}))
            target = bytearray(32 * 40)
            target[39 * 32 + 16] = 2
            (ffta / 'graphics' / 'sprites' / '0055.png').write_bytes(png.indexed(32, 40, target, [(0, 0, 0)] * 16))
            (ffta / 'data' / 'sprites.json').write_text(json.dumps({'sprites': {'0055': {'frame_size': [32, 40]}}}))
            (ffta / 'data' / 'palettes.json').write_text(json.dumps({'palettes': {'units/blue': {
                'lcd_a': ['transparent'] + ['#000000'] * 4 + ['#ff0000'] + ['#000000'] * 10}}}))
            (ffta / 'data' / 'animations' / '0055.json').write_text('{"schema": "ffta-animations-1", "actions": {}}')
            recipe = tmp / 'test.json'
            recipe.write_text(json.dumps({'schema': 'ffta2-recipe-1', 'sprite': {
                'source': '0001', 'target': '0055', 'target_palette': 'units/blue', 'frames': {'0': 0}}}))
            folder = convert.convert(recipe, raw, ffta, tmp / 'converted')
            width, height, pixels, _ = png.read((folder / 'graphics' / 'sprites' / '0055.png').read_bytes())
            self.assertEqual((width, height, pixels[39 * 32 + 16]), (32, 40, 5))
            self.assertTrue((folder / 'data' / 'animations' / '0055.json').exists())
            self.assertIn('0055', json.loads((folder / 'data' / 'sprites.json').read_text())['sprites'])


if __name__ == '__main__':
    unittest.main()
