#!/usr/bin/env python3
"""Compares whole Fight commands of ffta-engine with the original EUR game: every blow, reaction, push and fall.

    compare_fight.py FFTA-CALL FFTA-FIGHT ASSETS ROM STATE [CASES] [SEED] [ITEM-TYPES]

FFTA-CALL is the example `ffta_call` of gba-core, STATE a saved battle. Two units of the battle get random values,
items, statuses, reactions and places on its map; one then strikes the other in both versions. ITEM-TYPES leaves out
the cases whose attacker has none of these weapons, as `spear,bow`.
"""
import json, random, struct, subprocess, sys
from original import SEED, Original, missed

call, fight, assets, rom, state = sys.argv[1:6]
count = int(sys.argv[6]) if len(sys.argv) > 6 else 300
random.seed(int(sys.argv[7]) if len(sys.argv) > 7 else 1)
kinds = sys.argv[8].split(',') if len(sys.argv) > 8 else None
game = Original(call, rom, state, assets)
FIGHT, MOVING = '080ab940', '080cdd30'
STRIKE, TARGET, COUNT = 0x2c4, 0x2c, 0x26bd
REASONS = {0: 'fight', 3: 'return_fire', 4: 'counter', 5: 'strikeback', 6: 'bonecrusher', 11: 'reaction'}
OUTCOMES = {1: 'hit', 2: 'miss', 3: 'evaded', 4: 'caught'}

# Who is on the map: each has a figure that points to the record of the unit and to the battle.
figures, record = game.figures()
places, number = list(figures), game.map()
rows = lambda u, kind, at: dict(game.rows.get(record[u][6], {}).get(kind, [(0, 0)])).get(record[u][at], 0)
field = json.load(open(assets + '/data/maps.json'))['maps'][number]
ground = {(x, int(y)) for y, row in field['ground'].items() for x, c in enumerate(row) if c == '.'}

cases, commands, names = [], [], {a: i for i, a in enumerate(places)}
while len(cases) < count:
    attacker, target = random.sample([u for u in places if not record[u][0x29] & 0x10], 2)
    (a, ar, asup), (t, tr, tsup) = game.shuffled(record[attacker]), game.shuffled(record[target])
    for u, of in (a, attacker), (t, target):
        u[0x3d] = 0
        # The original keeps the order of the turns apart from these records: who covers depends on it.
        u[0xd0:0xd6] = record[of][0xd0:0xd6]
        for i, item in enumerate(struct.unpack_from('<5H', u, 0x2a)):
            if item and (game.items[item]['ability_set'] in range(217, 222)):
                struct.pack_into('<H', u, 0x2a + 2 * i, 0)
    if not struct.unpack_from('<H', a, 0x18)[0] or not struct.unpack_from('<H', t, 0x18)[0]:
        continue
    types = [game.items[i]['type'] for i in struct.unpack_from('<5H', a, 0x2a) if i in game.weapons]
    if kinds and not set(kinds) & set(types):
        continue
    used = {(record[u][0xf6], record[u][0xf7]) for u in places if u not in (attacker, target)}
    ax, ay = random.choice(sorted(ground - used))
    reach = max([1] + [2 if k == 'spear' else 8 if k in ('bow', 'greatbow', 'gun') else 1 for k in types])
    near = [c for c in ground - used if 0 < abs(c[0] - ax) + abs(c[1] - ay) <= reach
            and (reach != 2 or ax == c[0] or ay == c[1])]
    if not near:
        continue
    tx, ty = random.choice(sorted(near))
    a[0xf6:0xf9], t[0xf6:0xf9] = bytes([ax, ay, random.randrange(4)]), bytes([tx, ty, random.randrange(4)])
    seed = random.getrandbits(32)
    # Llednar, whom nothing hurts in mission 26.
    llednar = random.random() < .05
    if llednar:
        t[4] = 13
    now = {**record, attacker: a, target: t}
    cases.append({'unhurt': names[target] if llednar else None, 'units': [bytes(now[u]).hex() for u in places], 'seed': seed, 'unit': names[attacker], 'to': [tx, ty],
                  'reactions': [ar if u == attacker else tr if u == target else rows(u, 2, 0x3a) for u in places],
                  'supports': [asup if u == attacker else tsup if u == target else rows(u, 3, 0x3b) for u in places]})
    commands += ['reset', 'w 2002190 %02x' % (26 if llednar else 0)]
    for u, r in ((attacker, a), (target, t)):
        x, y = r[0xf6] * 32 + 16, r[0xf7] * 32 + 16
        commands += ['w %x %s' % (u, r.hex()), 'c %s %x 0 0 0' % (MOVING, u),
                     'w %x %s' % (figures[u] + 8, struct.pack('<H', x).hex()),
                     'w %x %s' % (figures[u] + 12, struct.pack('<H', y).hex())]
    commands += ['w %x %s' % (SEED, struct.pack('<I', seed).hex()),
                 'c %s %x 0 0 %x %x 0 ff' % (FIGHT, figures[attacker], tx, ty)]
    commands += ['r 2015900 3000', 'r %x 4' % SEED] + ['r %x 108' % u for u in places]

out = iter(game.ask(commands))
done = subprocess.run([fight, assets, number], input='\n'.join(map(json.dumps, cases)) + '\n',
                      capture_output=True, text=True)
if done.returncode:
    sys.exit(done.stderr)
who = {a: names[u] for u, a in figures.items()}


def original(sequence, at):
    """The blows of the original's list, as ours."""
    found = []
    for i in range(sequence[at + COUNT] if at is not None else 0):
        s = at + STRIKE * i
        actor, weapon, reason = who.get(struct.unpack_from('<I', sequence, s)[0]), *struct.unpack_from('<H', sequence, s + 0x12), sequence[s + 9]
        for j in range(sequence[s + 0x2c0]):
            e = s + 0x20 + TARGET * j
            target, flags = who.get(struct.unpack_from('<I', sequence, e)[0]), struct.unpack_from('<H', sequence, e + 12)[0]
            result = struct.unpack_from('<H', sequence, e + 14)[0]
            fall, damage, mp = struct.unpack_from('<3h', sequence, e + 0x1c)
            found.append((REASONS.get(reason, reason), actor, target, weapon, OUTCOMES.get(result, result),
                          mp if flags & 2 else damage, bool(flags & 2), bool(flags & 0x20), fall))
    return found


wrong, worked = 0, {}
shown = int(sys.argv[9]) if len(sys.argv) > 9 else 5
for case, line in zip(cases, done.stdout.splitlines(), strict=True):
    for _ in range(2):
        next(out)
    pointer, sequence = int(next(out), 16), bytes.fromhex(next(out))
    seed = struct.unpack('<I', bytes.fromhex(next(out)))[0]
    units = []
    for u in places:
        r = bytes.fromhex(next(out))
        units.append([*struct.unpack_from('<H', r, 0x18), *struct.unpack_from('<H', r, 0x1c), *r[0xf6:0xf9],
                      int.from_bytes(r[0xe8:0xf0], 'little') & (1 << 44) - 1, list(r[0xd8:0xe6]), r[0xf1], missed(r)])
    theirs = original(sequence, pointer - 0x02015900 if pointer else None)
    mine = json.loads(line)
    # HP, MP, place, statuses, turns, how many the unit defeated and whom it missed.
    mine['units'] = [u[:7] + [u[9], u[-1]] for u in mine['units']]
    ours = [('reaction', e['unit'], e['target'], 0, 'hit', 0, False, False, 0) if e['event'] == 'reaction' else
            (e['reason'], e['unit'], e['target'], e['weapon'], e['outcome'], e['damage'], e['to_mp'], e['critical'], e['fall'])
            for e in mine['events'] if e['event'] in ('strike', 'reaction')]
    # Who a reaction gives its status to shows in the units: the original writes a target even when nobody takes it.
    same = [t[:2] if t[0] == 'reaction' else t for t in theirs] == [t[:2] if t[0] == 'reaction' else t for t in ours]
    for t in theirs:
        if t[0] == 'reaction':
            kind = case['reactions'][t[1]], t[2] is not None, t[4]
            worked[kind] = worked.get(kind, 0) + 1
    if same and seed == mine['seed'] and units == mine['units']:
        continue
    wrong += 1
    if wrong > shown:
        continue
    print('game', *theirs, seed, sep='\n     ')
    print('here', *ours, mine['seed'], sep='\n     ')
    print('reactions', case['reactions'], 'supports', case['supports'], 'to', case['to'])
    for i, (t, m) in enumerate(zip(units, mine['units'])):
        if t != m or i == case['unit']:
            r = bytes.fromhex(case['units'][i])
            print('  unit', i, 'game', t, 'here', m, 'base', r[5], 'job', r[7], 'items', struct.unpack_from('<5H', r, 0x2a),
                  'statuses', r[0xe8:0xee].hex(), 'at', *r[0xf6:0xf9])
print('self effects (reaction, target, result):', worked)
print(f'{count} fights, {wrong} differ')
sys.exit(bool(wrong))
