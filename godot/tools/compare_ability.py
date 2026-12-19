#!/usr/bin/env python3
"""Compares abilities of ffta-engine with the original EUR game: targets, effects, reactions, the
items of the clan and random numbers.

    compare_ability.py FFTA-CALL FFTA-FIGHT ASSETS ROM STATE [CASES] [SEED] [ABILITIES] [SHOWN]

FFTA-CALL is the example `ffta_call` of gba-core, STATE a saved battle. Some units of the battle get random values,
items, statuses, reactions and places near each other; one then uses an ability in both versions. ABILITIES limits the
cases to some ids, as `17,91`.
"""
import collections, json, random, struct, subprocess, sys
from original import SEED, Original, missed

call, fight, assets, rom, state = sys.argv[1:6]
count = int(sys.argv[6]) if len(sys.argv) > 6 else 300
random.seed(int(sys.argv[7]) if len(sys.argv) > 7 else 1)
only = [int(i) for i in sys.argv[8].split(',')] if len(sys.argv) > 8 and sys.argv[8] else None
shown = int(sys.argv[9]) if len(sys.argv) > 9 else 5
game = Original(call, rom, state, assets)
ACT, MOVING = '080ab940', '080cdd30'
STRIKE, TARGET, COUNT = 0x2c4, 0x2c, 0x26bd
GIL, DAY = 0x02001f64, 0x02002fbb
# The items of the clan: 361 places for what can be worn, then 14 for what is used up. Each has the item, how many, and how many worn.
OWNED, ALL_ITEMS = 0x02001940, 375
OUTCOMES = {1: 'hit', 2: 'miss', 3: 'evaded', 4: 'caught', 5: 'reflected', 6: 'caught_item'}
# What the engine does not carry out: the bodies of monsters, laws, cards and the ability list of a thief.
MISSING = {'capture', 'morph', 'change_law', 'clear_yellow_card', 'yellow_card', 'steal_ability'}
DRAW_WEAPON = 265
read = lambda name: json.load(open(f'{assets}/data/{name}.json'))
effects = read('effects')['effects']
abilities = {int(k): v for k, v in read('abilities')['abilities'].items()}


def works(ability):
    used = [effects.get('%04d' % ability[f'effect_{n}'], {}) for n in (1, 2, 3)]
    return any(u.get('action', 'none') != 'none' for u in used) and not any(
        u.get(f) in MISSING for u in used for f in ('action', 'amount'))


known = [i for i, a in abilities.items() if (i in only if only else works(a))]
figures, record = game.figures()
places, number = list(figures), game.map()
rows = lambda u, kind, at: dict(game.rows.get(record[u][6], {}).get(kind, [(0, 0)])).get(record[u][at], 0)
field = read('maps')['maps'][number]
ground = {(x, int(y)) for y, row in field['ground'].items() for x, c in enumerate(row) if c == '.'}
names = {a: i for i, a in enumerate(places)}
able = [u for u in places if not record[u][0x29] & 0x10]
# Abilities that change what somebody wears: the original then also takes off whatever the job cannot wear.
TAKES_OFF, DRESS = {'steal', 'destroy_armor', 'destroy_weapon', 'munch', 'drop_weapon', 'draw_weapon'}, '080cef7c'
undresses = lambda a: any(effects.get('%04d' % a[f'effect_{n}'], {}).get('action') in TAKES_OFF for n in (1, 2, 3))
plans, dressing, cases, commands = [], [], [], []
while len(plans) < count:
    ability = random.choice(known)
    a = abilities[ability]
    chosen = random.sample(able, 6)
    now, skills = dict(record), {}
    ax, ay = random.choice(sorted(ground))
    free = {c for c in ground if 0 < abs(c[0] - ax) + abs(c[1] - ay) <= 3}
    mode, reach = a['targeting_mode'], a['horizontal_range']
    used = {(record[u][0xf6], record[u][0xf7]) for u in places if u not in chosen}
    if (ax, ay) in used:
        continue
    for i, u in enumerate(chosen):
        r, reaction, support = game.shuffled(record[u])
        # The original keeps the order of the turns apart from these records: who covers depends on it.
        r[0xd0:0xd6] = record[u][0xd0:0xd6]
        side = record[u][0x29] & 0xf0
        r[0x29] = side | r[0x29] & 0x0f
        skills[u] = reaction, support
        if random.random() < .25:
            r[6], r[0x3a], r[0x3b], skills[u] = random.randint(6, 23), 0, 0, (0, 0)
        # An ability that needs somebody fallen, healthy or with few points is rare otherwise.
        struct.pack_into('<H', r, 0xd6, random.randint(0, 10))
        r[0xf1], r[0xf4] = random.randint(0, 9), random.randint(0, 9)
        for at, item in enumerate(struct.unpack_from('<5H', r, 0x2a)):
            if item and game.items[item]['ability_set'] in range(217, 222):
                struct.pack_into('<H', r, 0x2a + 2 * at, 0)
        cell = (ax, ay) if not i else random.choice(sorted(free - used) or [None])
        if cell is None:
            break
        used.add(cell)
        r[0xf6:0xf9] = bytes([*cell, random.randrange(4)])
        now[u] = r
    else:
        unit = chosen[0]
        r = now[unit]
        if not struct.unpack_from('<H', r, 0x18)[0]:
            continue
        struct.pack_into('<2H', r, 0x1c, *([random.randint(60, 999)] * 2))
        if mode in ('everyone', 'around_user'):
            to = ax, ay
        else:
            others = [tuple(now[u][0xf6:0xf8]) for u in chosen[1:]]
            near = reach == 'weapon' or mode != 'cursor' or reach == 'direction'
            if near:
                others = [c for c in others if abs(c[0] - ax) + abs(c[1] - ay) == 1]
            if a['self_target'] and random.random() < .4:
                others = [(ax, ay)]
            if not others:
                continue
            to = random.choice(others)
        item = 0
        if a['throw'] or ability == DRAW_WEAPON:
            item = random.choice(game.weapons)
        seed, gil, day = random.getrandbits(32), random.choice([0, 500, 99999990]), random.randint(1, 20)
        plans.append((ability, chosen, now, skills, unit, to, item, seed, gil, day))
        if undresses(a):
            for u in chosen:
                dressing += ['w %x %s' % (u, now[u].hex()), 'c %s %x 1 0 0' % (DRESS, u), 'r %x 108' % u]
dressed = iter(game.ask(dressing) if dressing else [])
for ability, chosen, now, skills, unit, to, item, seed, gil, day in plans:
    if undresses(abilities[ability]):
        for u in chosen:
            next(dressed)
            now[u] = bytearray.fromhex(next(dressed))
        if ability == DRAW_WEAPON:
            # One of its own weapons, which it did not wear before.
            worn = struct.unpack_from('<5H', now[unit], 0x2a)
            item = next((i for i in worn if i in game.weapons), 0)
            struct.pack_into('<5H', now[unit], 0x2a, *([i for i in worn if i != item] + [0] * 5)[:5])
            if not item:
                continue
    worn = collections.Counter(i for u in places if 0x02000080 <= u < 0x02000080 + 24 * 0x108
                               for i in struct.unpack_from('<5H', now[u], 0x2a) if i)
    stock = {i: [min(99, worn[i] + random.choice([0, 1, 1, 2, 98])), worn[i]] for i in range(1, ALL_ITEMS + 1)}
    cases.append({'stock': stock, 'units': [bytes(now[u]).hex() for u in places], 'seed': seed, 'unit': names[unit], 'to': to,
                  'ability': ability, 'item': item, 'gil': gil, 'day': day,
                  'reactions': [skills[u][0] if u in skills else rows(u, 2, 0x3a) for u in places],
                  'supports': [skills[u][1] if u in skills else rows(u, 3, 0x3b) for u in places]})
    commands += ['reset', 'w 2002190 00', 'w %x %s' % (GIL, struct.pack('<I', gil).hex()), 'w %x %02x' % (DAY, day)]
    commands += ['w %x %s' % (OWNED, b''.join(struct.pack('<H2B', i, *n) for i, n in stock.items()).hex())]
    for u in chosen:
        r = now[u]
        x, y = r[0xf6] * 32 + 16, r[0xf7] * 32 + 16
        commands += ['w %x %s' % (u, r.hex()), 'c %s %x 0 0 0' % (MOVING, u),
                     'w %x %s' % (figures[u] + 8, struct.pack('<H', x).hex()),
                     'w %x %s' % (figures[u] + 12, struct.pack('<H', y).hex())]
    commands += ['w %x %s' % (SEED, struct.pack('<I', seed).hex()),
                 'c %s %x %x %x %x %x 0 ff' % (ACT, figures[unit], ability, item, *to)]
    commands += ['r 2015900 3000', 'r %x 4' % SEED, 'r %x 4' % GIL, 'r %x %x' % (OWNED, 4 * ALL_ITEMS)] + ['r %x 108' % u for u in places]

out = iter(game.ask(commands))
done = subprocess.run([fight, assets, number], input='\n'.join(map(json.dumps, cases)) + '\n',
                      capture_output=True, text=True)
if done.returncode:
    sys.exit(done.stderr)
who = {a: names[u] for u, a in figures.items()}


def original(sequence, at):
    """The results of the original's list: reason, who, whom, result, HP, MP, fall, flags."""
    found = []
    for i in range(sequence[at + COUNT] if at is not None else 0):
        s = at + STRIKE * i
        actor = who.get(struct.unpack_from('<I', sequence, s)[0])
        for j in range(sequence[s + 0x2c0]):
            e = s + 0x20 + TARGET * j
            target, flags = who.get(struct.unpack_from('<I', sequence, e)[0]), struct.unpack_from('<H', sequence, e + 12)[0]
            result = struct.unpack_from('<H', sequence, e + 14)[0]
            found.append((sequence[s + 9], actor, target, OUTCOMES.get(result, result),
                          *struct.unpack_from('<3h', sequence, e + 0x1c), hex(flags)))
    return found


def draws(start, end):
    """How many random numbers lead from one state to another."""
    for n in range(2000):
        if start == end:
            return n
        start = (start * 0x41c64e6d + 0x3039) & 0xffffffff


FIELDS = ['hp', 'mp', 'x', 'y', 'facing', 'statuses', 'turns', 'jp', 'experience', 'defeated', 'parleyed', 'items',
          'affinities', 'gone', 'charge', 'carry', 'bound_to', 'missed']
wrong, by = 0, collections.Counter()
for case, line in zip(cases, done.stdout.splitlines(), strict=True):
    for _ in range(6):
        next(out)
    pointer, sequence = int(next(out), 16), bytes.fromhex(next(out))
    seed, gil = (struct.unpack('<I', bytes.fromhex(next(out)))[0] for _ in range(2))
    stock = {i: list(n) for i, *n in struct.iter_unpack('<H2B', bytes.fromhex(next(out)))}
    units = []
    for u in places:
        r = bytes.fromhex(next(out))
        half = lambda at: struct.unpack_from('<h', r, at)[0]
        units.append([half(0x18), half(0x1c), *r[0xf6:0xf9], int.from_bytes(r[0xe8:0xf0], 'little') & (1 << 44) - 1,
                      list(r[0xd8:0xe6]), half(0xd6), r[0xa], r[0xf1], r[0xf4], list(struct.unpack_from('<5H', r, 0x2a)),
                      list(r[0xd:0x15]), bool(r[0xed] & 0x40), half(0xd0), half(0xd4), r[0xe6], missed(r)])
    mine = json.loads(line)
    results = original(sequence, pointer - 0x02015900 if pointer else None)
    # The original takes who leaves off the map only when the player has seen it.
    if any(effects.get('%04d' % abilities[case['ability']][f'effect_{n}'], {}).get('action') == 'remove' for n in (1, 2, 3)):
        for _, _, target, _, _, _, _, flags in results:
            units[target][FIELDS.index('gone')] |= bool(int(flags, 16) & 0x80)
    mine['stock'] = {int(i): [n['owned'], n['worn']] for i, n in mine['stock'].items()}
    by['all', case['ability']] += 1
    if seed == mine['seed'] and units == mine['units'] and gil == mine['gil'] and stock == mine['stock']:
        continue
    wrong += 1
    by['wrong', case['ability']] += 1
    if wrong > shown:
        continue
    a = abilities[case['ability']]
    print('====', case['ability'], a['name'], {k: v for k, v in a.items() if v and k not in ('name', 'ap_cost', 'ai_behavior', 'ai_priority', 'announcement', 'stealable', 'double_cast', 'learnable_by_hit', 'allowed_in_link_battle')})
    for n in (1, 2, 3):
        e = effects.get('%04d' % a[f'effect_{n}'])
        if e and e['action'] != 'none':
            print('   effect', n, *(e[f] for f in ('target', 'action', 'chance', 'amount')))
    print('game', *results, (draws(case['seed'], seed), gil), sep='\n     ')
    print('here', *mine['events'], (draws(case['seed'], mine['seed']), mine['gil']), sep='\n     ')
    print('stock (before, game, here)', {i: (case['stock'][i], n, mine['stock'][i]) for i, n in stock.items() if n != mine['stock'][i]})
    print('reactions', case['reactions'])
    print('unit', case['unit'], 'to', case['to'], 'item', case['item'], 'day', case['day'])
    for i, (t, m) in enumerate(zip(units, mine['units'])):
        r = bytes.fromhex(case['units'][i])
        different = {f: (x, y) for f, x, y in zip(FIELDS, t, m) if x != y}
        if different or i == case['unit'] or any(i in r[1:3] for r in results):
            print('  unit', i, '(game, here)', different, 'race', r[6], 'base', r[5], 'job', r[7], 'level', r[9], 'hp/mp',
                  struct.unpack_from('<4H', r, 0x18), 'flags', r[0x28:0x2a].hex(), 'items', struct.unpack_from('<5H', r, 0x2a),
                  'statuses', hex(int.from_bytes(r[0xe8:0xf0], 'little')), 'at', *r[0xf6:0xf9], 'reaction', case['reactions'][i],
                  'support', case['supports'][i])
for (kind, ability), n in sorted(by.items()):
    if kind == 'wrong':
        a = abilities[ability]
        used = [effects.get('%04d' % a[f'effect_{i}'], {}).get('action') for i in (1, 2, 3)]
        print(f'{ability} {a["name"]}: {n} of {by["all", ability]}', used)
print(f'{len(cases)} abilities used, {wrong} differ')
sys.exit(bool(wrong))
