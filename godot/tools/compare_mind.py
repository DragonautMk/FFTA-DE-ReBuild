#!/usr/bin/env python3
"""Compares what the computer does with its units in ffta-engine and in the original EUR game.

    compare_mind.py FFTA-CALL FFTA-FIGHT ASSETS ROM STATE [CASES] [SEED] [SHOWN]

FFTA-CALL is the example `ffta_call` of gba-core, STATE a saved battle. Some units of the battle get random jobs, values,
items, statuses, reactions and places near each other; one of them then thinks in both versions. The answer is the
ability, its aim, the cell where the unit goes, where it looks and the random numbers that were drawn.

Not covered: the laws, which are cleared, units with Doublecast, and abilities that the engine does not carry out.
"""
import collections, json, random, struct, subprocess, sys
from original import BATTLE, SEED, Original

call, fight, assets, rom, state = sys.argv[1:6]
count = int(sys.argv[6]) if len(sys.argv) > 6 else 200
random.seed(int(sys.argv[7]) if len(sys.argv) > 7 else 1)
shown = int(sys.argv[8]) if len(sys.argv) > 8 else 5
game = Original(call, rom, state, assets)
START, THINK, MOVING, KNOWN, DOUBLES = '080c3be4', '080c3cf4', '080cdd30', '08137be8', '08137e64'
# The search of the cells that a unit can reach, which goes on in small steps until it is ready.
SEARCH, OBSTACLES, STEP, READY = '0809d5b8', '0809d618', '0809dcf8', '0814cd2c'
# Where the original keeps its thoughts, and memory that nobody uses here.
MIND, LIST, DONE, DAY, GRID, GIL = 0x020101f8, 0x0203fb00, 0x02001f70, 0x02002fbb, 0x02021a1c, 0x02001f64
read = lambda name: json.load(open(f'{assets}/data/{name}.json'))
abilities = {int(k): v for k, v in read('abilities')['abilities'].items()}
effects = read('effects')['effects']
RACES = ['human', 'bangaa', 'nu_mou', 'viera', 'moogle', 'goblin', 'jelly', 'bomb', 'drake', 'lamia', 'antlion',
         'toughskin', 'tonberry', 'panther', 'malboro', 'floateye', 'undead', 'fairy']
jobs = collections.defaultdict(list)
for number, job in read('ability_lists')['jobs'].items():
    if job['race'] in RACES and job['first']:
        jobs[RACES.index(job['race']) + 1].append(int(number))
# What the engine does not carry out, and what comes from the items of the clan.
MISSING = {'capture', 'morph', 'change_law', 'clear_yellow_card', 'yellow_card', 'steal_ability'}
DRAW_WEAPON = 265
# Feather Boots, Galmia Shoes and Fairy Shoes, with byte 3D of the unit.
SHOES = {343: 5, 345: 4, 346: 6}
BEHAVIORS = 3, 2, 1


def carried_out(id):
    a = abilities[id]
    used = [effects.get('%04d' % a[f'effect_{n}'], {}) for n in (1, 2, 3)]
    return not a['throw'] and id != DRAW_WEAPON and not any(u.get(f) in MISSING for u in used for f in ('action', 'amount'))


figures, record = game.figures()
places, number = list(figures), game.map()
rows = lambda u, kind, at: dict(game.rows.get(record[u][6], {}).get(kind, [(0, 0)])).get(record[u][at], 0)
field = read('maps')['maps'][number]
ground = {(x, int(y)) for y, row in field['ground'].items() for x, c in enumerate(row) if c in '.~'}
names = {a: i for i, a in enumerate(places)}
able = [u for u in places if not record[u][0x29] & 0x10]
plans, commands = [], []
while len(plans) < count:
    chosen = random.sample(able, random.randint(3, 8))
    now, skills = dict(record), {}
    ax, ay = random.choice(sorted(ground))
    far = random.choice([2, 4, 8])
    free = {c for c in ground if 0 < abs(c[0] - ax) + abs(c[1] - ay) <= far}
    used = {(record[u][0xf6], record[u][0xf7]) for u in places if u not in chosen}
    if (ax, ay) in used:
        continue
    for i, u in enumerate(chosen):
        race = random.choice([1, 2, 3, 4, 5, random.choice(sorted(jobs))])
        r, reaction, support = game.shuffled(record[u], race)
        job, second = random.choice(jobs[race]), random.choice(jobs[race])
        r[5], r[7], r[8], r[0x35], r[0x36], r[0x37] = job, job, second, 2, 2 * (race < 6 and second != job), 0
        r[0x40:0xd0] = bytes(0x80 * (random.random() < .6) for _ in range(0x90))
        r[0xd0:0xd6] = record[u][0xd0:0xd6]
        r[0x29] = record[u][0x29] & 0xf0 | r[0x29] & 0x0f
        if random.random() < .5 and not i:
            r[0xe8:0xf0] = bytes(8)
        skills[u] = reaction, support
        struct.pack_into('<H', r, 0xd6, random.randint(0, 10))
        struct.pack_into('<h', r, 0xd0, random.randint(0, 999))
        # The game writes down what shoes do when they are put on. One pair is enough.
        worn = list(struct.unpack_from('<5H', r, 0x2a))
        shoes = [item for item in worn if item in SHOES][:1]
        struct.pack_into('<5H', r, 0x2a, *[item if item not in SHOES or item in shoes else 0 for item in worn])
        r[0x3d] = SHOES[shoes[0]] if shoes else 0
        # Weapons that it could draw.
        r[0x105] = r[0x107] = 0
        r[0xf1], r[0xf4] = random.randint(0, 9), random.randint(0, 9)
        r[0xe7] = random.choice([0xff, 0xff, random.randint(0, 255)])
        cell = (ax, ay) if not i else random.choice(sorted(free - used) or [None])
        if cell is None:
            break
        used.add(cell)
        r[0xf6:0xf9] = bytes([*cell, random.randrange(4)])
        now[u] = r
    else:
        unit = chosen[0]
        if not struct.unpack_from('<H', now[unit], 0x18)[0]:
            continue
        plans.append((chosen, now, skills, unit, random.getrandbits(32), random.randint(1, 20), random.random() < .2))
for chosen, now, skills, unit, seed, day, acted in plans:
    # Laws are not rebuilt: there are none.
    commands += ['reset', 'w 2003c33 00', 'w %x %02x' % (DAY, day), 'w 2002190 00', 'w %x %s' % (GIL, struct.pack('<I', 5000).hex())]
    for u in chosen:
        r = now[u]
        x, y = r[0xf6] * 32 + 16, r[0xf7] * 32 + 16
        commands += ['w %x %s' % (u, r.hex()), 'c %s %x 0 0 0' % (MOVING, u),
                     'w %x %s' % (figures[u] + 8, struct.pack('<H', x).hex()),
                     'w %x %s' % (figures[u] + 12, struct.pack('<H', y).hex())]
    for u in places:
        for behavior in BEHAVIORS:
            commands += ['c %s %x %x %x 0' % (KNOWN, LIST, u, behavior), 'r %x 80' % LIST]
    commands += ['c %s %x 0 0 0' % (SEARCH, figures[unit]), 'c %s %x 0 0 0' % (OBSTACLES, figures[unit])]
    commands += ['c %s %x ff %x 0' % (STEP, BATTLE, figures[unit])] * 12
    commands += ['c %s %x 0 0 0' % (READY, GRID), 'w %x %02x' % (DONE, 8 * acted), 'w %x %s' % (SEED, struct.pack('<I', seed).hex()),
                 'c %s %x %x 0 0' % (START, MIND, figures[unit]), 'c %s %x 0 0 0' % (DOUBLES, unit), 'u %s %x 0 0 0' % (THINK, MIND),
                 'r %x 48' % (MIND + 0x54b0), 'r %x 4' % SEED]
out = iter(game.ask(commands))
cases, answers = [], []
for chosen, now, skills, unit, seed, day, acted in plans:
    for _ in chosen:
        next(out)
    known = []
    for u in places:
        known.append([])
        for _ in BEHAVIORS:
            found = int(next(out), 16)
            known[-1] += struct.unpack_from('<%dH' % found, bytes.fromhex(next(out)))
    for _ in range(2 + 12):
        next(out)
    if not int(next(out), 16):
        sys.exit('The original did not finish its search')
    next(out)
    doubles = int(next(out), 16) & 0xff
    next(out)
    mind, end = bytes.fromhex(next(out)), struct.unpack('<I', bytes.fromhex(next(out)))[0]
    if not all(map(carried_out, known[names[unit]])) or doubles:
        continue
    steps = list(mind[0x34:0x34 + mind[0x38]])
    acts = 3 in steps or 4 in steps
    ability = struct.unpack_from('<H', mind, 0xe)[0]
    answers.append(({'ability': ability if acts else None, 'aim': list(mind[2:4]) if acts else None, 'to': list(mind[4:6] if 2 in steps else now[unit][0xf6:0xf8]),
                     'facing': mind[0xa], 'again': 4 in steps}, end))
    cases.append({'units': [bytes(now[u]).hex() for u in places], 'seed': seed, 'unit': names[unit], 'day': day, 'gil': 5000,
                  'abilities': known, 'acted': acted,
                  'reactions': [skills[u][0] if u in skills else rows(u, 2, 0x3a) for u in places],
                  'supports': [skills[u][1] if u in skills else rows(u, 3, 0x3b) for u in places]})
done = subprocess.run([fight, assets, number], input='\n'.join(map(json.dumps, cases)) + '\n',
                      capture_output=True, text=True)
if done.returncode:
    sys.exit(done.stderr)


def draws(start, end):
    """How many random numbers lead from one state to another."""
    for n in range(20000):
        if start == end:
            return n
        start = (start * 0x41c64e6d + 0x3039) & 0xffffffff


wrong, kinds = 0, collections.Counter()
name = lambda id: 'nothing' if id is None else 'Fight' if not id else abilities[id]['name']
for at, (case, line, (theirs, end)) in enumerate(zip(cases, done.stdout.splitlines(), answers, strict=True)):
    mine = json.loads(line)
    plan = mine['plan']
    if plan['ability'] is None:
        plan['aim'] = None
    kinds['acts' if theirs['ability'] is not None else 'moves' if theirs['to'] != list(now_cell := bytes.fromhex(case['units'][case['unit']])[0xf6:0xf8]) else 'stays'] += 1
    if plan == theirs and end == mine['seed']:
        continue
    wrong += 1
    if wrong > shown:
        continue
    print('==== case', at, 'seed', case['seed'], 'acted', case['acted'])
    print('game', name(theirs['ability']), theirs, draws(case['seed'], end))
    print('here', name(plan['ability']), plan, draws(case['seed'], mine['seed']))
    print('abilities', [(id, name(id)) for id in case['abilities'][case['unit']]])
    for i, unit in enumerate(case['units']):
        r = bytes.fromhex(unit)
        if i == case['unit'] or places[i] in plans[0][1] and shown == 1:
            print('  unit', i, 'slot', r[0x104], 'job', r[7], 'flags', r[0x28:0x2a].hex(), 'hp/mp', struct.unpack_from('<4H', r, 0x18),
                  'items', struct.unpack_from('<5H', r, 0x2a), 'statuses', hex(int.from_bytes(r[0xe8:0xf0], 'little')), 'at', *r[0xf6:0xf9],
                  'reaction', case['reactions'][i], 'support', case['supports'][i])
print(f'{len(cases)} units thought ({dict(kinds)}), {wrong} differ')
sys.exit(bool(wrong))
