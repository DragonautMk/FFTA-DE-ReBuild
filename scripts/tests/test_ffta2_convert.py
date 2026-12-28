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
from ffta2.sheet import Sheet, convert_unit, squares  # noqa: E402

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


class ConvertUnitTest(unittest.TestCase):
    def setUp(self):
        # FFTA2 sheet of two 32x48 frames: a 3x4 block of colour 3 standing on row 43 at x 15-17 (origin 16, 48),
        # with colour 7 on top; frame 1 is the block moved up by 30 rows, so its top row and colour 7 leave the frame.
        pixels = bytearray(64 * 48)
        for n, lift in ((0, 0), (1, 30)):
            for x in (15, 16, 17):
                for y in range(39 - lift, 43 - lift):
                    pixels[y * 64 + n * 32 + x] = FIRST + 3
            pixels[(38 - lift) * 64 + n * 32 + 16] = FIRST + 7
        self.source = Sheet(64, 48, pixels, [(0, 0, 0)] * 256, (32, 48))
        self.source.palette[FIRST + 7] = (255, 255, 0)
        self.colors = [(0, 0, 0)] * 7 + [(250, 250, 0)] + [(0, 0, 0)] * 8
        self.actions = {'00': {'front': [{'frame': 0, 'time': 1}]},
                        '05': {'front': [{'frame': 0, 'time': 300}, {'frame': 1, 'time': 0}, {'frame': 1, 'time': 4}]},
                        '06': {'same_as': '05'}}

    def test_frames_steps_and_shadow(self):
        recipe = {'first_index': FIRST, 'origin': [16, 48], 'colors': {'body': {'3': 4}},
                  'actions': {'00': '00', '01': '06'}}
        result, actions, report = convert_unit(recipe, self.source, self.actions, self.colors)
        # Standing frame 0 has the shadow; the walk shows FFTA2 frame 0 again without it, then frame 1.
        self.assertEqual([(f['source'], f['shadow']) for f in report['frames']], [(0, True), (0, False), (1, False)])
        self.assertEqual(actions['00'], {'front': [{'frame': 0, 'at': [0, 8], 'time': 1}]})
        self.assertEqual(actions['01']['front'], [{'frame': 1, 'at': [0, 8], 'time': 255}, {'frame': 1, 'at': [0, 8], 'time': 45},
                                                  {'frame': 2, 'at': [0, 8], 'time': 4}])
        self.assertEqual(report['dropped_steps'], 1)
        # The feet end on FFTA's row 33: the block's rows 39-42 go to 29-32; origin over origin.
        standing, walking = result.frame(0), result.frame(1)
        self.assertEqual([x for x, v in enumerate(walking[32]) if v], [15, 16, 17])
        self.assertEqual(walking[32][16], 4)
        self.assertEqual(walking[28][16], 7)   # not in the recipe: the nearest colour
        self.assertEqual(report['colors_guessed'], {'7': 7})
        self.assertEqual(standing[34][12:20], bytearray([1] * 8))   # the shadow's last row
        self.assertFalse(any(walking[34]))
        self.assertEqual(report['frames'][2]['cut'], 4)
        self.assertEqual(report['placed'], [0, -10])

    def test_squares(self):
        self.assertEqual(squares([[1] * 8] + [[0] * 8] * 7), 1)
        self.assertEqual(squares([[1, 0, 0, 0, 0, 0, 0, 0, 0, 1]]), 2)


class ConvertCommandTest(unittest.TestCase):
    def test_writes_sheet_animations_and_viewer_files(self):
        with tempfile.TemporaryDirectory() as tmp:
            tmp = Path(tmp)
            raw, ffta = tmp / 'raw', tmp / 'ffta'
            for folder in (raw / 'graphics' / 'sprites', raw / 'data' / 'animations', ffta / 'data'):
                folder.mkdir(parents=True)
            pixels = bytearray(32 * 48)
            pixels[42 * 32 + 16] = FIRST + 1
            (raw / 'graphics' / 'sprites' / '0001.png').write_bytes(png.indexed(32, 48, pixels, [(0, 0, 0)] * 256))
            (raw / 'data' / 'sprites.json').write_text(json.dumps({'sprites': {'0001': {
                'frame_size': [32, 48], 'origin': [16, 48], 'first_index': FIRST, 'palettes': [['#000000', '#ff0000']]}}}))
            (raw / 'data' / 'animations' / '0001.json').write_text(json.dumps({'actions': {'00': {'front': [{'frame': 0, 'time': 1}]}}}))
            (ffta / 'data' / 'palettes.json').write_text(json.dumps({'palettes': {'units/blue': {
                'lcd_a': ['transparent'] + ['#000000'] * 4 + ['#ff0000'] + ['#000000'] * 10}}}))
            recipe = tmp / 'test.json'
            recipe.write_text(json.dumps({'schema': 'ffta2-recipe-1', 'name': 'test', 'sprite': {
                'source': '0001', 'palette': 'units/blue', 'actions': {'00': '00'}}}))
            folder = convert.convert(recipe, raw, ffta, tmp / 'converted')
            width, height, pixels, _ = png.read((folder / 'graphics' / 'sprites' / 'test.png').read_bytes())
            self.assertEqual((width, height, pixels[32 * 512 + 16]), (512, 40, 5))
            animations = json.loads((folder / 'data' / 'animations' / 'test.json').read_text())
            self.assertEqual(animations['actions']['00']['front'][0]['frame'], 0)
            entry = json.loads((folder / 'data' / 'sprites.json').read_text())['sprites']['test']
            self.assertEqual((entry['frame_size'], entry['origin'], entry['frames']), ([32, 40], [16, 40], 1))


if __name__ == '__main__':
    unittest.main()
