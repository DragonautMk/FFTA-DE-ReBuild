#!/usr/bin/env python3
"""Read Final Fantasy Tactics A2 data from your own ROM into files that DE-ReBuild tools can read.

    python3 tools/ffta2/read.py path/to/ffta2.nds [--out tools/ffta2/raw]

The output keeps the original sizes and colours of FFTA2 and is laid out like `recomp assets export`:

    raw/rom.json                     which ROM was read, and what is in the folder
    raw/data/sprites.json            schema ffta2-sprites-1: frame size, origin, palettes of each sheet
    raw/data/animations/NNNN.json    schema ffta2-animations-1: steps of each action
    raw/graphics/sprites/NNNN.png    every frame of a unit, 16 in a row
    raw/data/portraits.json          schema ffta2-portraits-1: size, colours and pieces of each face
    raw/graphics/portraits/NNNN.png  each face, with its 256 colours

It is not a mod: FFTA cannot show it as it is. Nothing of the ROM goes into the repository (see .gitignore).
Only the Python standard library is needed.
"""
import argparse
import hashlib
import json
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from ffta2 import faces, png  # noqa: E402
from ffta2.rom import Rom  # noqa: E402
from ffta2.units import UnitSprite  # noqa: E402

READER_VERSION = 1


def _flat(value):
    if isinstance(value, dict):
        return all(not isinstance(v, (dict, list)) or (isinstance(v, list) and _flat(v)) for v in value.values())
    if isinstance(value, list):
        return all(not isinstance(v, (dict, list)) for v in value)
    return True


def dumps(value, indent=''):
    """JSON with one line per step, palette or frame, like the files of `recomp assets export`."""
    if _flat(value):
        return json.dumps(value, ensure_ascii=False, separators=(', ', ': '))
    inner = indent + '  '
    if isinstance(value, dict):
        items = ['%s%s: %s' % (inner, json.dumps(k), dumps(v, inner)) for k, v in value.items()]
        return '{\n' + ',\n'.join(items) + '\n' + indent + '}'
    return '[\n' + ',\n'.join(inner + dumps(v, inner) for v in value) + '\n' + indent + ']'


def write_json(path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(dumps(value) + '\n', encoding='utf-8')


def read_sprites(rom, out, log):
    ssts, cgs = rom.pak(Rom.UNIT_SST), rom.pak(Rom.UNIT_CG)
    sheets, failed = {}, {}
    for number, (sst, cg) in enumerate(zip(ssts, cgs)):
        name = '%04d' % number
        if sst is None or cg is None:
            continue
        try:
            unit = UnitSprite(sst, cg)
            width, height, pixels, info = unit.sheet()
            animations = unit.animations()
        except (ValueError, IndexError, KeyError) as error:
            failed[name] = str(error)
            continue
        path = out / 'graphics' / 'sprites' / (name + '.png')
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(png.indexed(width, height, pixels, unit.png_palette()))
        write_json(out / 'data' / 'animations' / (name + '.json'),
                   {'schema': 'ffta2-animations-1', 'actions': animations})
        sheets[name] = info
    write_json(out / 'data' / 'sprites.json', {'schema': 'ffta2-sprites-1', 'sprites': sheets})
    log('sprites: %d sheets%s' % (len(sheets), ', %d failed' % len(failed) if failed else ''))
    return {'sprites': len(sheets), 'failed': failed}


def read_portraits(rom, out, log):
    entries, failed = {}, {}
    for number, data in enumerate(rom.pak(faces.FACE)):
        name = '%04d' % number
        if not data:
            continue
        try:
            face = faces.Face(data)
            width, height, pixels = face.image()
        except (ValueError, IndexError, struct.error) as error:
            failed[name] = str(error)
            continue
        path = out / 'graphics' / 'portraits' / (name + '.png')
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(png.indexed(width, height, pixels, face.palette))
        entries[name] = face.info(width, height, pixels)
    write_json(out / 'data' / 'portraits.json', {'schema': 'ffta2-portraits-1', 'portraits': entries})
    log('portraits: %d faces%s' % (len(entries), ', %d failed' % len(failed) if failed else ''))
    return {'portraits': len(entries), 'failed': failed}


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('rom', type=Path, help='your FFTA2 ROM (.nds)')
    parser.add_argument('--out', type=Path, default=Path(__file__).resolve().parent / 'raw',
                        help='output folder (default: tools/ffta2/raw)')
    args = parser.parse_args(argv)

    data = args.rom.read_bytes()
    rom = Rom(data)
    print('%s (%s), sha1 %s' % (rom.nds.title, rom.nds.game_code, hashlib.sha1(data).hexdigest()))
    contents = {'sprites': read_sprites(rom, args.out, print), 'portraits': read_portraits(rom, args.out, print)}
    write_json(args.out / 'rom.json', {
        'schema': 'ffta2-raw-1', 'reader': READER_VERSION,
        'rom': {'title': rom.nds.title, 'game_code': rom.nds.game_code, 'sha1': hashlib.sha1(data).hexdigest()},
        'contents': contents,
    })
    print('written to', args.out)


if __name__ == '__main__':
    main()
