#!/usr/bin/env python3
"""Compares the battle rules of ffta-engine with the functions of the original EUR game.

    compare_rules.py FFTA-CALL FFTA-RULES ASSETS ROM STATE [CASES] [SEED]

FFTA-CALL is the example `ffta_call` of gba-core, STATE a saved battle. Two units of the battle get random values,
items, statuses, reactions and places; both sides then answer the same questions.
"""
import json, random, struct, subprocess, sys
from original import SEED, Original

call, rules, assets, rom, state = sys.argv[1:6]
count = int(sys.argv[6]) if len(sys.argv) > 6 else 300
random.seed(int(sys.argv[7]) if len(sys.argv) > 7 else 1)
game = Original(call, rom, state, assets)
units = [0x02000080 + 0x108 * i for i in range(24)]
records = [bytes.fromhex(r) for r in game.ask(['r %x 108' % a for a in units])]
alive = [(a, r) for a, r in zip(units, records) if r[4] and struct.unpack_from('<H', r, 0x18)[0]]
(left, first), (right, second) = alive[:2]


cases, commands = [], []
for _ in range(count):
    (a, ar, asup), (t, tr, tsup) = game.shuffled(first), game.shuffled(second)
    # A cell without ground keeps reactions from working, so all cells are in the middle of the map.
    ax, ay = random.randint(2, 6), random.randint(2, 6)
    tx, ty = random.choice([(ax + 1, ay), (ax, ay + 1), (ax + random.randint(0, 4), ay + random.randint(0, 4))])
    a[0xf6:0xf9], t[0xf6:0xf9] = bytes([ax, ay, random.randrange(4)]), bytes([tx, ty, random.randrange(4)])
    hands = [i for i in struct.unpack_from('<5H', a, 0x2a) if i in game.weapons]
    weapon = random.choice(hands or [0])
    seed = random.getrandbits(32)
    cases.append({'attacker': a.hex(), 'target': t.hex(), 'reactions': [ar, tr], 'supports': [asup, tsup],
                  'weapon': weapon, 'seed': seed})
    L, T = '%x' % left, '%x' % right
    again = ['w %x %s' % (SEED, struct.pack('<I', seed).hex())]
    commands += ['w %s %s' % (L, a.hex()), 'w %s %s' % (T, t.hex())]
    for reaction, mode in ((0, 0), (0, 1), (0, 2), (10, 0)):
        commands += again + ['c 08133ac0 %s %s 0 %x %x %x 0' % (L, T, weapon, reaction, mode), 'r %x 4' % SEED]
    commands += ['c 08132c1c %s %s %x %x %x' % (L, T, weapon, flag, flag) for flag in (1, 0)]
    commands += ['c 08131d84 %s 0 0 0' % L, 'c 08131ff0 %s 0 0 0' % L, 'w 0203f000 00000000',
                 'c 08132d60 %s 203f000 0 0' % L, 'r 0203f000 4', 'c 0813232c %s 0 0 0' % T,
                 'c 0813223c %s %s 0 0' % (L, T)]
    commands += again + ['c 08134084 %s 0 0 0' % L, 'r %x 4' % SEED] + again + ['c 08134034 %s 0 0 0' % L, 'r %x 4' % SEED]
    commands += ['c 080d10fc %s 0 0 0' % L] + again + ['c 08132e64 %x 0 0 0' % (seed % 101), 'r %x 4' % SEED]

out = iter(game.ask(commands))
signed = lambda: struct.unpack('<i', struct.pack('<I', int(next(out), 16)))[0]
word = lambda: struct.unpack('<I', bytes.fromhex(next(out)))[0]
done = subprocess.run([rules, assets], input='\n'.join(map(json.dumps, cases)) + '\n', capture_output=True, text=True, check=True)
NAMES = ['damage', 'critical damage', 'average damage', 'damage of a return blow', 'chance', 'chance without reactions',
         'critical chance', 'speed', 'weapons', 'reaction', 'experience', 'regen', 'poison', 'helpless', 'roll']
wrong = {}
for case, line in zip(cases, done.stdout.splitlines(), strict=True):
    theirs_all = [[signed(), word()] for _ in range(4)] + [signed(), signed(), signed(), signed()]
    next(out)
    both = bytes.fromhex(next(out))
    theirs_all += [list(struct.unpack('<2H', both)), signed(), struct.unpack('<h', struct.pack('<H', signed() & 0xffff))[0]]
    theirs_all += [[signed(), word()], [signed(), word()], bool(signed()), [signed(), word()]]
    for name, theirs, mine in zip(NAMES, theirs_all, json.loads(line), strict=True):
        if theirs != mine:
            wrong.setdefault(name, []).append((theirs, mine, case))
for name, found in wrong.items():
    print(f'{name}: {len(found)} of {count} differ')
    for theirs, mine, case in found[:4]:
        t, a = bytes.fromhex(case['target']), bytes.fromhex(case['attacker'])
        print('  game', theirs, 'here', mine, 'weapon', case['weapon'], 'kinds', case['reactions'], case['supports'],
              'statuses', a[0xe8:0xee].hex(), t[0xe8:0xee].hex(), 'cells', *a[0xf6:0xf9], '-', *t[0xf6:0xf9],
              'items', struct.unpack_from('<5H', a, 0x2a), struct.unpack_from('<5H', t, 0x2a))
print(f'{count} cases, {len(NAMES) - len(wrong)} of {len(NAMES)} rules equal everywhere')
sys.exit(bool(wrong))
