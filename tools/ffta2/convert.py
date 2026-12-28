#!/usr/bin/env python3
"""Convert FFTA2 graphics read by read.py into FFTA ones, by a recipe.

    python3 tools/ffta2/convert.py tools/ffta2/recipes/vaan.json --ffta path/to/export [--raw tools/ffta2/raw]

--ffta is the folder that `recomp assets export` wrote: the FFTA sheet, its frames and palettes come from there.
A recipe (schema ffta2-recipe-1) names an FFTA2 unit sprite and the FFTA sprite whose frames it draws again; the
FFTA sprite keeps its animations. The result goes to converted/<recipe>/:

    graphics/sprites/NNNN.png     the new sheet: this is what a mod needs
    data/sprites.json, data/animations/NNNN.json, data/palettes.json
                                  copies of the FFTA ones, so that the viewer can open the folder
    report.json                   frames, guessed colours and warnings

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
    part = recipe['sprite']
    source_entry = json.loads((raw / 'data' / 'sprites.json').read_text())['sprites'][part['source']]
    target_entry = json.loads((ffta / 'data' / 'sprites.json').read_text())['sprites'][part['target']]
    palettes = json.loads((ffta / 'data' / 'palettes.json').read_text())['palettes']

    source = sheet.read_sheet(raw / 'graphics' / 'sprites' / (part['source'] + '.png'), source_entry['frame_size'])
    first = source_entry.get('first_index', 0)
    for k, value in enumerate(source_entry['palettes'][part.get('source_palette', 0)]):
        source.palette[first + k] = rgb(value)
    target = sheet.read_sheet(ffta / 'graphics' / 'sprites' / (part['target'] + '.png'), target_entry['frame_size'])
    colors = palettes[part['target_palette']]
    colors = [rgb(c) for c in (colors.get('lcd_a') or colors['all'])]

    result, report = sheet.convert_sprite(dict(part, first_index=first), source, target, colors)

    folder = out / recipe_path.stem
    path = folder / 'graphics' / 'sprites' / (part['target'] + '.png')
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(png.indexed(result.width, result.height, result.pixels, [tuple(c) for c in result.palette]))
    # For the viewer: the sheet as the recipe's palette shows it, and FFTA's palettes to switch.
    shown = dict(target_entry, palette=part['target_palette'])
    write_json(folder / 'data' / 'sprites.json', {'schema': 'ffta-sprites-1', 'sprites': {part['target']: shown}})
    (folder / 'data' / 'palettes.json').write_bytes((ffta / 'data' / 'palettes.json').read_bytes())
    animations = ffta / 'data' / 'animations' / (part['target'] + '.json')
    (folder / 'data' / 'animations').mkdir(parents=True, exist_ok=True)
    (folder / 'data' / 'animations' / animations.name).write_bytes(animations.read_bytes())
    write_json(folder / 'report.json', dict(report, recipe=recipe_path.name, source=part['source'], target=part['target']))

    print('%s: FFTA2 sprite %s -> FFTA sprite %s, %d frames' % (recipe_path.name, part['source'], part['target'],
                                                                len(report['frames'])))
    if report['colors_guessed']:
        print('colours not in the recipe, taken by the nearest:', report['colors_guessed'])
    for warning in report['warnings']:
        print('warning:', warning)
    print('written to', folder)
    return folder


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('recipe', type=Path, help='a recipe, such as tools/ffta2/recipes/vaan.json')
    parser.add_argument('--ffta', type=Path, required=True, help='the output of `recomp assets export`')
    parser.add_argument('--raw', type=Path, default=HERE / 'raw', help='the output of read.py (default: tools/ffta2/raw)')
    parser.add_argument('--out', type=Path, default=HERE / 'converted', help='default: tools/ffta2/converted')
    args = parser.parse_args(argv)
    convert(args.recipe, args.raw, args.ffta, args.out)


if __name__ == '__main__':
    main()
