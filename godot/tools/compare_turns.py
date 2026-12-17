#!/usr/bin/env python3
"""Compares the clock of ffta-engine with the original EUR game: who has the next turn, every charge, and the statuses
that end.

    compare_turns.py FFTA-CALL FFTA-FIGHT ASSETS ROM STATE [CASES] [SEED]

All units of the saved battle get random values, items, statuses, turns left and charges.
"""
import json, random, struct, subprocess, sys
from original import Original

call, fight, assets, rom, state = sys.argv[1:6]
count = int(sys.argv[6]) if len(sys.argv) > 6 else 300
random.seed(int(sys.argv[7]) if len(sys.argv) > 7 else 1)
game = Original(call, rom, state, assets)
BATTLE, NEXT = 0x0201f13c, '080a2f68'
FLAGS = {1: 'haste', 2: 'slow', 3: 'stop', 4: 'shell', 5: 'protect', 6: 'sleep', 7: 'silence', 8: 'confuse', 9: 'charm', 10: 'immobilize', 11: 'disable', 12: 'addle'}
# Where the turns that are left of each status are, and the bit of the status.
TIMED = [11, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]

figures, record = game.figures()
places = list(figures)
cases, commands = [], []
for _ in range(count):
    units = []
    commands.append('reset')
    for u in places:
        r = game.shuffled(record[u])[0] if record[u][4] < 100 else bytearray(record[u])
        for i, bit in enumerate(TIMED):
            on = r[0xe8 + bit // 8] >> bit % 8 & 1
            r[0xd8 + i] = random.choice([0, 1, 1, 2, 3]) if on or bit == 11 else 0
        struct.pack_into('<3h', r, 0xd0, random.choice([0, random.randint(0, 1100)]), random.randint(0, 250), random.choice([0, 0, random.randint(0, 500)]))
        r[0x104], r[0xe6] = record[u][0x104], 0xff
        units.append(r)
        commands.append('w %x %s' % (u, r.hex()))
    cases.append({'units': [bytes(r).hex() for r in units], 'reactions': [0] * len(places), 'supports': [0] * len(places), 'seed': 1})
    commands.append('c %s %x' % (NEXT, BATTLE))
    for u in places:
        commands += ['r %x 108' % u, 'r %x 4' % (figures[u] + 0x28)]

out = iter(game.ask(commands))
done = subprocess.run([fight, assets, game.map()], input='\n'.join(map(json.dumps, cases)) + '\n', capture_output=True, text=True)
if done.returncode:
    sys.exit(done.stderr)
who, wrong = {a: i for i, a in enumerate(figures.values())}, 0
for case, line in zip(cases, done.stdout.splitlines(), strict=True):
    actor, units, flags = who.get(int(next(out), 16)), [], []
    for u in places:
        r = bytes.fromhex(next(out))
        flags.append(struct.unpack('<I', bytes.fromhex(next(out)))[0])
        units.append([*struct.unpack_from('<h', r, 0xd0), *struct.unpack_from('<h', r, 0xd4),
                      int.from_bytes(r[0xe8:0xf0], 'little') & (1 << 44) - 1, list(r[0xd8:0xe6])])
    f = flags[actor] if actor is not None else 0
    theirs = [actor, sorted(n for b, n in FLAGS.items() if f >> b & 1), bool(f & 0x4000), bool(f & 1), bool(f & 0x2000)]
    mine = json.loads(line)
    ours = mine['next'] and [mine['next'][0], sorted(mine['next'][1]), *mine['next'][2:]]
    if theirs == ours and units == mine['units']:
        continue
    wrong += 1
    if wrong <= 5:
        print('game', theirs, '\nhere', ours)
        for i, (t, m) in enumerate(zip(units, mine['units'])):
            if t != m or i == actor or ours and i == ours[0]:
                r = bytes.fromhex(case['units'][i])
                print('  unit', i, 'game', t, 'here', m, 'before', struct.unpack_from('<3h', r, 0xd0), 'hp', *struct.unpack_from('<H', r, 0x18),
                      'statuses', r[0xe8:0xee].hex(), 'turns', list(r[0xd8:0xe6]), 'slot', r[0x104])
print(f'{count} turns, {wrong} differ')
sys.exit(bool(wrong))
