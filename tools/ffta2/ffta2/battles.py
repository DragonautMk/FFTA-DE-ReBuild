"""FFTA2 battles (formations) from system/rom/entrydata.pak.

Entrydata holds two files per battle: a 68-byte header and 60 bytes per unit. Battle N is the `battle` of the
missions that use it. The header has the law, the number of units, the facing of the clan's units, how many of
them may fight (`party_limit`), 12 places (x, y) where they may start, 4 `spawn_places` where an ability can
call in a unit held back, and up to 8 map `objects` (kind 1 to 4, place, a value). Each unit has its character
(0 for none), job, a level range (the clan's level is kept within it), a name (entry of strings/00), title and
help texts, its place and facing, its AI program (battle/ai/aiNNNN.sbn), six abilities of its job's set, a
second ability set with four abilities, reaction and passive, five items, the stock records its loot is drawn
from, and `flags`: strong (a higher level), guest (an ally), reserve (not placed at the start), clan_member
(battle 0: put into the clan at the start), and statuses it starts with.

The layout and the names follow Rurusachi's ffta2-editor (MIT License, Copyright (c) 2025 Rurusachi) and
itsporkchopper's FFTA2 decompilation (ffta2-decomp-public, CC0); FFTA's battles.json names are used where they
mean the same (character, job, name_entry, title_entry, x, y, facing, player_facing, reaction, guest).
"""
from ffta2.records import Layout, padded, trimmed

ENTRYDATA = ('system/rom/entrydata_rom.idx', 'system/rom/entrydata.pak')
NAME_TABLE = 0
PLACES, SPAWNS, OBJECTS = 12, 4, 8
NO_PLACE = 255
OBJECT_FIELDS = ('kind', 'x', 'y', 'value')

HEADER = Layout([('law', 'B'), ('unit_count', 'B'), ('player_facing', 'B'), ('party_limit', 'B'),
                 *(('place_%02d' % k, 'H') for k in range(PLACES)), *(('spawn_%d' % k, 'H') for k in range(SPAWNS)),
                 *(('object_%d_%s' % (k, f), 'B') for k in range(OBJECTS) for f in OBJECT_FIELDS)])
UNIT = Layout([
    ('character', 'B'), ('job', 'B'), ('level_min', 'B'), ('level_max', 'B'), ('name_entry', 'H'),
    ('title_entry', 'H'), ('help_entry', 'H'), ('x', 'B'), ('y', 'B'), ('facing', 'B'), ('ai', 'B'),
    *(('ability_%d' % k, 'H') for k in range(6)), ('second_set', 'B'), ('x1b', 'B'),
    *(('second_ability_%d' % k, 'H') for k in range(4)), ('reaction', 'H'), ('passive', 'H'),
    *(('item_%d' % k, 'H') for k in range(5)), ('x32', 'B'), ('x33', 'B'),
    *(('loot_%d' % k, 'B') for k in range(6)), ('flags', 'B'), ('flags_2', 'B')])
assert HEADER.size == 68 and UNIT.size == 60
LISTS = {'abilities': ('ability_%d', 6), 'second_abilities': ('second_ability_%d', 4), 'items': ('item_%d', 5),
         'loot': ('loot_%d', 6)}
# Unit flags: strong adds 3 levels instead of 1; the last four start the unit with a status (decomp numbers).
FLAGS = ['strong', 'guest', 'reserve', 'clan_member', 'status_1f', 'status_0d', 'status_2e', 'status_0c']
FLAGS_2 = ['status_20', 'cannot_fall']


def _bits(value, names):
    return [names[b] if b < len(names) else 'bit_%d' % b for b in range(8) if value >> b & 1]


def _unbits(values, names):
    return sum(1 << (names.index(v) if v in names else int(v[4:])) for v in values)


def _place(v):
    x, y = v & 0xff, v >> 8
    return None if (x, y) == (NO_PLACE, NO_PLACE) else [x, y]


def unit(data, k, names=()):
    u = UNIT.read(data, k * UNIT.size)
    out = {'name': names[u['name_entry']] if u['name_entry'] and u['name_entry'] < len(names) else ''}
    for key, (field, count) in LISTS.items():
        values = [u.pop(field % i) for i in range(count)]
        u[key] = values if key == 'loot' else trimmed(values)
    u['flags'], u['flags_2'] = _bits(u['flags'], FLAGS), _bits(u['flags_2'], FLAGS_2)
    out.update(u)
    return out


def pack_unit(item):
    u = dict(item, flags=_unbits(item['flags'], FLAGS), flags_2=_unbits(item['flags_2'], FLAGS_2))
    for key, (field, count) in LISTS.items():
        for i, v in enumerate(padded(item[key], count)):
            u[field % i] = v
    return UNIT.pack(u)


def battle(header, units, names=()):
    h = HEADER.read(header)
    places = [_place(h.pop('place_%02d' % k)) for k in range(PLACES)]
    spawns = trimmed([_place(h.pop('spawn_%d' % k)) for k in range(SPAWNS)], None)
    objects = trimmed([{f: h.pop('object_%d_%s' % (k, f)) for f in OBJECT_FIELDS} for k in range(OBJECTS)],
                      dict.fromkeys(OBJECT_FIELDS, 0))
    count = len(units) // UNIT.size
    out = {'law': h.pop('law'), 'party_limit': h.pop('party_limit'), 'player_facing': h.pop('player_facing'),
           'player_places': trimmed(places, None)}
    if spawns:
        out['spawn_places'] = spawns
    if objects:
        out['objects'] = objects
    if h['unit_count'] == count:
        h.pop('unit_count')
    out.update(h)
    out['units'] = [unit(units, k, names) for k in range(count)]
    return out


def pack_battle(item):
    h = dict(item, unit_count=item.get('unit_count', len(item['units'])))
    for k, place in enumerate(padded(item['player_places'], PLACES, None)):
        x, y = place or (NO_PLACE, NO_PLACE)
        h['place_%02d' % k] = x | y << 8
    for k, place in enumerate(padded(item.get('spawn_places', []), SPAWNS, None)):
        x, y = place or (NO_PLACE, NO_PLACE)
        h['spawn_%d' % k] = x | y << 8
    for k, obj in enumerate(padded(item.get('objects', []), OBJECTS, dict.fromkeys(OBJECT_FIELDS, 0))):
        for f in OBJECT_FIELDS:
            h['object_%d_%s' % (k, f)] = obj[f]
    return HEADER.pack(h), b''.join(pack_unit(u) for u in item['units'])


def read_battles(entrydata, names=()):
    return {n: battle(entrydata[2 * n], entrydata[2 * n + 1], names) for n in range(len(entrydata) // 2)}


def pack_battles(found):
    """The files of entrydata in order, for checking that reading loses nothing."""
    return [part for n in sorted(found) for part in pack_battle(found[n])]
