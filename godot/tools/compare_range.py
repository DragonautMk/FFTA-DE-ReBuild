#!/usr/bin/env python3
"""Compares the move range of ffta-engine with the one the original EUR game has in memory.

    compare_range.py FFTA-RANGE ASSETS RAM-DUMP

RAM-DUMP is written by `ffta_unit_probe ROM FRAMES STATE --save-ram FILE` while the blue cells of Move are on the
screen. The game then keeps the steps to each cell at 02021A1C: 7 bytes a cell, 16 cells a row, steps at +4.
"""
import json, struct, subprocess, sys

tool, assets, dump = sys.argv[1:]
ram = open(dump, 'rb').read()
jobs = json.load(open(assets + '/data/jobs.json'))['jobs']
items = json.load(open(assets + '/data/items.json'))['items']
maps = json.load(open(assets + '/data/maps.json'))['maps']
number = struct.unpack_from('<H', ram, 0x7f10)[0]
units = []
for base, count in ((0x80, 24), (0x2fc4, 12)):
    for i in range(count):
        unit = ram[base + 0x108 * i:][:0x108]
        if unit[4] and struct.unpack_from('<H', unit, 0x18)[0] and unit[0x28] & 1:
            units.append({'cell': (unit[0xf6], unit[0xf7]), 'job': unit[7], 'items': struct.unpack_from('<5H', unit, 0x2a),
                          'judge': 20 <= unit[4] <= 23, 'enemy': bool(unit[0x29] & 0x80)})
game = {}
for y in range(16):
    for x in range(16):
        cell = ram[0x21a1c + 7 * (16 * y + x):][:7]
        if cell[0] & 0x80 and (cell[5] & 0x7f, cell[6] & 0x7f) == (x, y):
            game[x, y] = cell[4]
start = next((u for u in units if game.get(u['cell']) == 0), None)
if not start:
    sys.exit('No move range in this dump')
job = dict(jobs['%04d' % start['job']])
for item in (items['%04d' % i] for i in start['items'] if i):
    job['move'] += item['move']
    job['jump'] += item['jump']
    if item['ability_set'] in (218, 220, 221):
        sys.exit(f'{item["name"]} are not compared')
# A judge walks through everybody but those who cannot move; these stop their own side too.
enemies = ['%d,%d' % u['cell'] for u in units if u is not start and
           (jobs['%04d' % u['job']]['move'] == 0 or u['enemy'] != start['enemy'] and not start['judge'])]
out = subprocess.run([tool, '99', str(job['jump']), job['movement_mode'], job['movement_class'], '%d,%d' % start['cell'], *enemies],
                     input=json.dumps(maps['%04d' % number]), capture_output=True, text=True, check=True).stdout
mine = {(int(x), int(y)): int(s) for x, y, s in (line.split() for line in out.splitlines())}
wrong = {c: (game.get(c), mine.get(c)) for c in set(game) | set(mine) if game.get(c) != mine.get(c)}
near = {c for c in wrong if min(s for s in wrong[c] if s is not None) <= job['move']}
print(f'map {number}, {job["name"]} at {start["cell"]}, move {job["move"]}, jump {job["jump"]}: '
      f'{len(game)} cells, {len(wrong)} differ, {len(near)} of them within the move')
for c in sorted(wrong):
    print('  ', c, 'game', wrong[c][0], 'here', wrong[c][1])
sys.exit(bool(near))
