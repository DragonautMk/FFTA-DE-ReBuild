"""What compare_rules.py and compare_fight.py share: calls of the original game and random units for it."""
import json, random, struct, subprocess, sys

RACES, SEED, STATUSES = 0x086df4d4, 0x030034b0, 44
BATTLE, MAP = 0x0201f13c, 0x02007f10


class Original:
    """The original game in a saved battle, through the example `ffta_call` of gba-core."""

    def __init__(self, call, rom, state, assets):
        self.command = [call, rom, state]
        image = open(rom, 'rb').read()
        at = lambda a, f: struct.unpack_from(f, image, a - 0x08000000)[0]
        # The rows of the ability list of each race that hold a reaction (2) or support (3).
        self.rows = {race: {kind: [(0, 0)] + [(row, at(at(RACES + 4 * race, '<I') + 8 * row + 4, '<B'))
                                              for row in range(1, count)
                                              if at(at(RACES + 4 * race, '<I') + 8 * row + 6, '<B') == kind]
                            for kind in (2, 3)} for race, count in self.counts(lambda r: at(RACES + 4 * r, '<I'))}
        self.items = {int(k): v for k, v in json.load(open(assets + '/data/items.json'))['items'].items()}
        self.jobs = [int(k) for k in json.load(open(assets + '/data/jobs.json'))['jobs'] if int(k) < 90]
        hand = lambda v: v['place'] in ('one_hand', 'two_hands')
        self.weapons = [k for k, v in self.items.items() if hand(v) and v['type'] != 'shield']
        self.others = [k for k, v in self.items.items() if not hand(v) and v['type'] != 'consumable']
        self.shields = [k for k, v in self.items.items() if v['type'] == 'shield']

    @staticmethod
    def counts(table):
        """Rows in the list of each race, monsters too: the lists follow each other."""
        starts = [table(race) for race in range(30)]
        end = next((i for i in range(1, 30) if not 0 < starts[i] - starts[i - 1] < 0x1000), 30)
        return [(race, (starts[race + 1] - starts[race]) // 8) for race in range(1, end - 1)]

    def figures(self):
        """The figures on the map of the saved battle by the address of their unit, and the records of the units."""
        ram = bytes.fromhex(self.ask(['r 2000000 40000'])[0])
        word = lambda a: struct.unpack_from('<I', ram, a - 0x02000000)[0]
        self.ram = ram
        found = {word(a): a for a in range(0x02000000, 0x0203ff00, 4)
                 if word(a + 0x80) == BATTLE and 0x02000080 <= word(a) < 0x02004000}
        found = {u: a for u, a in found.items() if ram[u - 0x02000000 + 4]}
        return found, {u: bytearray(ram[u - 0x02000000:][:0x108]) for u in found}

    def map(self):
        """Number of the map, as the assets write it. After `figures`."""
        return '%04d' % struct.unpack_from('<H', self.ram, MAP - 0x02000000)[0]

    def ask(self, commands):
        done = subprocess.run(self.command, input='\n'.join(commands) + '\n', capture_output=True, text=True)
        if done.returncode:
            sys.exit(done.stderr)
        return done.stdout.split()

    def shuffled(self, record, race=None):
        """The record with random values, items, statuses and abilities, and the ids of its reaction and support."""
        u = bytearray(record)
        put = lambda a, *v: struct.pack_into('<%dH' % len(v), u, a, *v)
        race = race or random.randint(1, 5)
        u[5], u[7], u[6], u[9], u[0xa] = random.choice(self.jobs + 4 * [80, 81, 82, 85]), random.choice(self.jobs), race, random.randint(1, 50), random.randint(0, 99)
        hp, mp = random.randint(1, 999), random.randint(1, 999)
        put(0x18, random.choice([0, 1, hp // 4, hp // 2, hp, hp, hp]), hp, random.randint(0, mp), mp)
        put(0x20, *(random.randint(1, 600) for _ in range(4)))
        u[0xd:0x15] = bytes(random.randint(0, 4) if random.random() < .4 else 1 for _ in range(8))
        flags = random.choice([1, 0x8001]) | (0x800 if random.random() < .1 else 0)
        worn = [random.choice(self.weapons)] * (random.random() < .8) + [random.choice(self.weapons)] * (random.random() < .3)
        worn += [random.choice(self.others) for _ in range(random.randint(0, 5 - len(worn)))]
        if len(worn) < 5 and random.random() < .2:
            worn.append(random.choice(self.shields))
        random.shuffle(worn)
        put(0x28, flags)
        # Four items have a power that grows with the story. The comparison leaves them out.
        put(0x2a, *([i if i not in (0x33, 0x94, 0x11e, 0x12e) else 0 for i in worn] + [0] * 5)[:5])
        put(0x38, 0)
        reaction, support = (random.choice(self.rows.get(race, {}).get(kind) or [(0, 0)]) for kind in (2, 3))
        u[0x3a], u[0x3b] = reaction[0], support[0]
        put(0xd0, 0, random.randint(0, 250), 0)
        put(0xe8, 0, 0, 0)
        for _ in range(random.choice([0, 0, 0, 1, 2, 4])):
            bit = random.randrange(1, STATUSES)
            u[0xe8 + bit // 8] |= 1 << bit % 8
        return u, reaction[1], support[1]


def missed(record):
    """The slots of the last two units against whom a blow went wrong, the newest first."""
    return [slot for slot in (record[0xe7] & 15, record[0xe7] >> 4) if slot != 15]
