#!/usr/bin/env python3
"""Convert FFTA2 graphics read by read.py into FFTA's formats, by a recipe.

    python3 tools/ffta2/convert.py tools/ffta2/recipes/vaan.json --ffta path/to/export [--raw tools/ffta2/raw]

A recipe (schema ffta2-recipe-1) holds only numbers: which FFTA2 unit sprite, which of FFTA's unit palettes its
colours go to, and which FFTA2 action plays as which FFTA action. The result is a new unit sprite, made only of
FFTA2's pictures and steps; no FFTA sprite is used. --ffta is the folder that `recomp assets export` wrote: only
its palettes are read. The result goes to converted/<recipe>/:

    graphics/sprites/<name>.png     the sheet: FFTA2's frames as FFTA's 32x40 unit frames, in 15 colours
    data/animations/<name>.json     ffta-animations-1: FFTA2's steps under FFTA's action numbers
    data/sprites.json               ffta-sprites-1: size, origin and palette of the sheet
    data/palettes.json              a copy of FFTA's, so that the viewer can switch palettes
    report.json                     frames, squares, guessed colours and warnings

Only the Python standard library is needed.
"""
import argparse
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

from ffta2 import png, sheet  # noqa: E402
from read import write_json  # noqa: E402


def rgb(value):
    return (0, 0, 0) if value == 'transparent' else tuple(int(value[i:i + 2], 16) for i in (1, 3, 5))


def convert(recipe_path, raw, ffta, out):
    recipe = json.loads(recipe_path.read_text(encoding='utf-8'))
    if recipe.get('schema') != 'ffta2-recipe-1':
        raise SystemExit('%s: not an ffta2-recipe-1 file' % recipe_path)
    name, part = recipe.get('name', recipe_path.stem), recipe['sprite']
    entry = json.loads((raw / 'data' / 'sprites.json').read_text())['sprites'][part['source']]
    source_actions = json.loads((raw / 'data' / 'animations' / (part['source'] + '.json')).read_text())['actions']
    palettes = json.loads((ffta / 'data' / 'palettes.json').read_text())['palettes']

    source = sheet.read_sheet(raw / 'graphics' / 'sprites' / (part['source'] + '.png'), entry['frame_size'])
    first = entry.get('first_index', 0)
    for k, value in enumerate(entry['palettes'][part.get('source_palette', 0)]):
        source.palette[first + k] = rgb(value)
    colors = palettes[part['palette']]
    colors = [rgb(c) for c in (colors.get('lcd_a') or colors['all'])]

    result, actions, report = sheet.convert_unit(dict(part, first_index=first, origin=entry['origin']),
                                                 source, source_actions, colors)

    folder = out / recipe_path.stem
    path = folder / 'graphics' / 'sprites' / (name + '.png')
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(png.indexed(result.width, result.height, result.pixels, colors))
    write_json(folder / 'data' / 'animations' / (name + '.json'), {'schema': 'ffta-animations-1', 'actions': actions})
    write_json(folder / 'data' / 'sprites.json', {'schema': 'ffta-sprites-1', 'sprites': {name: {
        'used_by': [recipe.get('title', name)], 'palette': part['palette'], 'frames': len(report['frames']),
        'frame_size': list(sheet.FRAME_SIZE), 'origin': list(sheet.ORIGIN), 'squares': sheet.SQUARES}}})
    (folder / 'data' / 'palettes.json').write_bytes((ffta / 'data' / 'palettes.json').read_bytes())
    write_json(folder / 'report.json', dict(report, recipe=recipe_path.name, source=part['source']))

    print('%s: FFTA2 sprite %s -> %s: %d frames, %d actions' % (recipe_path.name, part['source'], name,
                                                               len(report['frames']), len(actions)))
    if report['colors_guessed']:
        print('colours not in the recipe, taken by the nearest:', report['colors_guessed'])
    if report['dropped_steps']:
        print('steps of no time left out (FFTA needs at least 1):', report['dropped_steps'])
    for warning in report['warnings']:
        print('warning:', warning)
    print('written to', folder)
    return folder


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('recipe', type=Path, help='a recipe, such as tools/ffta2/recipes/vaan.json')
    parser.add_argument('--ffta', type=Path, required=True, help='the output of `recomp assets export` (for its palettes)')
    parser.add_argument('--raw', type=Path, default=HERE / 'raw', help='the output of read.py (default: tools/ffta2/raw)')
    parser.add_argument('--out', type=Path, default=HERE / 'converted', help='default: tools/ffta2/converted')
    args = parser.parse_args(argv)
    convert(args.recipe, args.raw, args.ffta, args.out)


if __name__ == '__main__':
    main()
