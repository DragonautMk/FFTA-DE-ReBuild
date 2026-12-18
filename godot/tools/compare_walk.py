#!/usr/bin/env python3
"""Compares every picture of a move of ffta-engine with the original EUR game: the place of the unit, where it looks,
its action and, where it stands still, the step of the action.

    compare_walk.py FFTA-CALL FFTA-WALK ASSETS ROM STATE [CASES] [SEED]

A unit of the saved battle goes over random ways of its map, on foot or flying, with random jumps, speeds of the
original and the other units where they are. One case in five is the push of a hard blow instead, up to the landing.
"""
import json, random, struct, subprocess, sys
from original import Original

call, walk, assets, rom, state = sys.argv[1:6]
count = int(sys.argv[6]) if len(sys.argv) > 6 else 200
random.seed(int(sys.argv[7]) if len(sys.argv) > 7 else 1)
game = Original(call, rom, state, assets)
START, NEXT = '080a0840', '080a0a10'
PUSH, PUSH_NEXT = '080a0f84', '080a0fcc'
MODES, CLASSES = ['none', 'walk', 'fly', 'teleport'], ['none', 'dry', 'wade', 'water_walk', 'hover', 'climb']
# Number of the animation, as the original counts them, to the action of the assets.
ACTION = lambda number: '%02d' % (number // 4)
WAYS = [(0, 1), (-1, 0), (0, -1), (1, 0)]

figures, record = game.figures()
field = json.load(open(assets + '/data/maps.json'))['maps'][game.map()]
heights = {(x, int(y)): int(h) for y, row in field['heights'].items() for x, h in enumerate(row.split()) if h != '-'}
jobs = json.load(open(assets + '/data/jobs.json'))['jobs']
# Sprites that can fly: the others have no such action, and the original would read nonsense.
flying = []
for number in {job['sprite'] for job in jobs.values() if job['movement_mode'] == 'fly'}:
    actions = json.load(open(f'{assets}/data/animations/{number:04d}.json'))['actions']
    if '16' in actions:
        flying.append(number)
# Room for the list of moves and the way, from the game itself.
ROOM = 'c 080239b0 d00'
LIST = int(game.ask(['reset', ROOM])[0], 16)
WAY = LIST + 0xc00
units = [u for u in figures if record[u][4] < 100]
PUSHED = int(game.ask(['reset', ROOM, 'c %s %x 0 0' % (PUSH, figures[units[0]])])[1], 16)
steps = dict(zip(units, (int.from_bytes(bytes.fromhex(a), 'little') for a in game.ask(['d %x c 2' % (figures[u] + 0x44) for u in units]))))


def random_way():
    cell = random.choice(list(heights))
    way = [(cell, heights[cell])]
    while len(way) < random.randint(2, 8) or len(way) < 2:
        x, y = random.choice(WAYS)
        far = random.choice([1, 1, 1, 2])
        cell = (way[-1][0][0] + far * x, way[-1][0][1] + far * y)
        if cell not in heights:
            return random_way() if len(way) < 2 else way
        way.append((cell, heights[cell]))
    return way


def place(stop):
    (x, y), h = stop
    return [32 * x + 16, 16 * h, 32 * y + 16]


def pictures_of(way):
    """More than any move takes."""
    return 60 * len(way) + 120


cases, commands = [], []
for _ in range(count):
    unit = random.choice(units)
    r, way = bytearray(record[unit]), random_way()
    pushed = random.random() < 0.2
    if pushed:
        (x, y), h = way[0]
        near = [(x + dx, y + dy) for dx, dy in WAYS if heights.get((x + dx, y + dy), 99) <= h]
        if not near:
            pushed = False
        else:
            way = [way[0], (random.choice(near),)]
            way[1] += (heights[way[1][0]],)
    r[0xfc], r[0xfd], jump = random.choice([1, 2]), random.randint(1, 5), random.randint(1, 6)
    r[0xfe], r[0xff] = jump, ~jump & 255
    (r[0xf6], r[0xf7]), _ = way[0]
    facing = random.randint(0, 3)
    # These ways may cross their start, where the original then finds the unit itself.
    others = [[r2[0xf6], r2[0xf7], bool((r2[0x29] ^ r[0x29]) & 0x80) or jobs['%04d' % r2[7]]['move'] == 0]
              for u, r2 in {**record, unit: r}.items()]
    sprite = [] if r[0xfc] != 2 else ['w %x %s' % (figures[unit] + 0x34, struct.pack('<H', random.choice(flying)).hex())]
    cases.append({'mode': MODES[r[0xfc]], 'class': CLASSES[r[0xfd]], 'jump': jump, 'facing': facing, 'step': steps[unit], 'character': r[4],
                  'way': way, 'others': others, 'push': pushed, 'hurt': random.random() < 0.5})
    (x, y), h = way[0]
    figure = figures[unit]
    stops = b''.join(bytes([c[0], c[1], h, 0]) for c, h in way)
    commands += ['reset', ROOM, 'w %x %s' % (LIST, bytes(0xd00).hex()), 'w %x %s' % (unit, r.hex()), 'w %x %s' % (figure + 8, struct.pack('<3h', *place(way[0])).hex()),
                 'w %x %02x' % (figure + 0x1f, facing), 'w %x %s' % (WAY, stops.hex()), *sprite]
    if pushed:
        (x2, y2), _ = way[1]
        # The action of a blow, then the push.
        commands += ['c 0809ba84 %x 5 %x 0' % (figure, facing),
                     'c %s %x %x %x' % (PUSH, figure, WAYS.index((x2 - x, y2 - y)), cases[-1]['hurt'])]
    else:
        commands.append('c %s %x %x %x %x' % (START, LIST, figure, WAY, len(way)))
    for _ in range(pictures_of(way)):
        # The pushes of this state are all at the same address, where the game found room.
        commands += ['c %s %x' % ((PUSH_NEXT, PUSHED) if pushed else (NEXT, LIST)), 'r %x 60' % figure,
                     'd %x c 2' % (figure + 0x44), 'd %x 0 4' % (figure + 0x44)]

done = subprocess.run([walk, assets, game.map()], input='\n'.join(map(json.dumps, cases)) + '\n', capture_output=True, text=True)
if done.returncode:
    sys.exit(done.stderr)
out, wrong, pictures = iter(game.ask(commands)), 0, 0
for number, (case, line) in enumerate(zip(cases, done.stdout.splitlines(), strict=True)):
    next(out), next(out), case['push'] and next(out)
    theirs, ended = [], False
    for _ in range(pictures_of(case['way'])):
        running, f = int(next(out), 16), bytes.fromhex(next(out))
        step, flags = int.from_bytes(bytes.fromhex(next(out)), 'little'), int.from_bytes(bytes.fromhex(next(out)), 'little')
        if not ended:
            held = step if flags & 0x100 else None
            theirs.append([*struct.unpack_from('<3h', f, 8), f[0x1f], ACTION(struct.unpack_from('<H', f, 0x36)[0]), held])
        ended |= not running
    # A step that stays says nothing where the action has only one, and the last picture runs on.
    mine = [[*p['at'], p['facing'], p['action'], p['step']] for p in json.loads(line)]
    if case['push']:
        # After the landing the original waits for the end of an action, which does not go on here.
        end = next(i for i, p in enumerate(mine) if p[:3] == place(case['way'][1])) + 1
        theirs, mine = theirs[:end], mine[:end]
    pictures += len(theirs)
    if theirs[:-1] == mine[:-1] and theirs[-1][:5] == mine[-1][:5]:
        continue
    wrong += 1
    if wrong <= 4:
        at = next((i for i, (a, b) in enumerate(zip(theirs, mine)) if a != b), min(len(theirs), len(mine)))
        print(f'case {number}: {case["mode"]} {case["class"]} jump {case["jump"]} {case["way"]}\n  {len(theirs)} and {len(mine)} pictures, from {at}:')
        for i in range(max(at - 2, 0), at + 5):
            print('   ', theirs[i] if i < len(theirs) else '-', mine[i] if i < len(mine) else '-')
print(f'{count} moves, {pictures} pictures, {wrong} moves differ')
