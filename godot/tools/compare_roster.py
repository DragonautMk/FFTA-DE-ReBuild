#!/usr/bin/env python3
"""Compares how ffta-engine creates the units of a battle with the original EUR game, value by value.

    compare_roster.py FFTA-CALL FFTA-ROSTER ASSETS ROM STATE [SEED]

Takes every unit of `data/battles.json` once. The assets must come from the same ROM.
"""
import json, random, struct, subprocess, sys
from original import Original

call, roster, assets, rom, state = sys.argv[1:6]
random.seed(int(sys.argv[6]) if len(sys.argv) > 6 else 1)
game = Original(call, rom, state, assets)
image = open(rom, 'rb').read()
SEED, BUILD, AVERAGE, SCENES = 0x030034b0, '080ccf9c', '080cdad8', 0x0870c8cc

# A place outside the clan, whose levels count.
record = 0x02002fc4
battles = json.load(open(assets + '/data/battles.json'))['battles']
# The clan of the saved battle gives the average level.
average = int(game.ask(['c %s 0' % AVERAGE])[0], 16)
cases, commands = [], []
for key, battle in battles.items():
    units = struct.unpack_from('<I', image, SCENES + 40 * int(key) + 4 - 0x08000000)[0]
    for unit in battle['units']:
        seed = random.getrandbits(32)
        cases.append({'battle': key, 'unit': unit, 'average': average, 'seed': seed})
        commands += ['reset', 'w %x %s' % (SEED, struct.pack('<I', seed).hex()),
                     'c %s %x %x 0' % (BUILD, record, units + 48 * (int(unit) - 1)), 'r %x 108' % record]

out = iter(game.ask(commands))
done = subprocess.run([roster, assets], input='\n'.join(map(json.dumps, cases)) + '\n', capture_output=True, text=True)
if done.returncode:
    sys.exit(done.stderr)
image_at = lambda a, f: struct.unpack_from(f, image, a - 0x08000000)[0]
RACES = 0x086df4d4
wrong = 0
for case, line in zip(cases, done.stdout.splitlines(), strict=True):
    next(out)
    r = bytes.fromhex(next(out))
    half = lambda at: struct.unpack_from('<H', r, at)[0]
    ability = lambda row: image_at(image_at(RACES + 4 * r[6], '<I') + 8 * row + 4, '<B') if row else 0
    theirs = {'jobs': [r[5], r[7]], 'level': r[9], 'values': [half(a) for a in (0x18, 0x1a, 0x1c, 0x1e, 0x20, 0x22, 0x24, 0x26, 0xd2)],
              'flags': [bool(half(0x28) & f) for f in (0x8000, 0x4000, 0x2000, 0x1000, 0x800)],
              'items': [half(0x2a + 2 * i) for i in range(5)], 'cell': [r[0xf6], r[0xf7]], 'facing': r[0xf8],
              'affinities': list(r[0xd:0x15]), 'reaction': ability(r[0x3a]), 'support': ability(r[0x3b])}
    mine = json.loads(line)
    if mine != theirs:
        wrong += 1
        if wrong <= 8:
            print(case, {k: (theirs[k], mine[k]) for k in theirs if theirs[k] != mine[k]})
print(f'{len(cases)} units, {wrong} differ')
sys.exit(bool(wrong))
