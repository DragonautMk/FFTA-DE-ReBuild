"""FFTA2 battles (formations) from system/rom/entrydata.pak.

Entrydata holds two files per battle: a 68-byte header and 60 bytes per unit. Battle N is the `battle` of the
missions that use it. The header has the law, the number of units, how many of the clan may fight
(`party_limit`) and 16 places (x, y) where the clan's units may start, 255 for none. Each unit has its
character (0 for none), job, a level range, a name (entry of strings/00), its place, six abilities of its job's
set, a second ability set with four abilities, reaction and passive, five items, the item tables its loot is
drawn from, and a `faction`.

The layout and the names follow Rurusachi's ffta2-editor (MIT License, Copyright (c) 2025 Rurusachi); FFTA's
battles.json names are used where they mean the same (character, job, name_entry, x, y, reaction).
"""
from ffta2.records import Layout, padded, trimmed, unknown

ENTRYDATA = ('system/rom/entrydata_rom.idx', 'system/rom/entrydata.pak')
NAME_TABLE = 0
PLACES = 16
NO_PLACE = 255

HEADER = Layout([('law', 'B'), ('unit_count', 'B'), ('x02', 'B'), ('party_limit', 'B'),
                 *(('place_%02d' % k, 'H') for k in range(PLACES)), *unknown(0x24, 0x43)])
UNIT = Layout([
    ('character', 'B'), ('job', 'B'), ('level_min', 'B'), ('level_max', 'B'), ('name_entry', 'H'),
    *unknown(0x06, 0x09), ('x', 'B'), ('y', 'B'), ('x0c', 'B'), ('x0d', 'B'),
    *(('ability_%d' % k, 'H') for k in range(6)), ('second_set', 'B'), ('x1b', 'B'),
    *(('second_ability_%d' % k, 'H') for k in range(4)), ('reaction', 'H'), ('passive', 'H'),
    *(('item_%d' % k, 'H') for k in range(5)), ('x32', 'B'), ('x33', 'B'),
    *(('loot_%d' % k, 'B') for k in range(6)), ('faction', 'B'), ('x3b', 'B')])
assert HEADER.size == 68 and UNIT.size == 60
LISTS = {'abilities': ('ability_%d', 6), 'second_abilities': ('second_ability_%d', 4), 'items': ('item_%d', 5),
         'loot': ('loot_%d', 6)}


def _place(v):
    x, y = v & 0xff, v >> 8
    return None if (x, y) == (NO_PLACE, NO_PLACE) else [x, y]


def unit(data, k, names=()):
    u = UNIT.read(data, k * UNIT.size)
    out = {'name': names[u['name_entry']] if u['name_entry'] and u['name_entry'] < len(names) else ''}
    for key, (field, count) in LISTS.items():
        values = [u.pop(field % i) for i in range(count)]
        u[key] = values if key == 'loot' else trimmed(values)
    out.update(u)
    return out


def pack_unit(item):
    u = dict(item)
    for key, (field, count) in LISTS.items():
        for i, v in enumerate(padded(item[key], count)):
            u[field % i] = v
    return UNIT.pack(u)


def battle(header, units, names=()):
    h = HEADER.read(header)
    places = [_place(h.pop('place_%02d' % k)) for k in range(PLACES)]
    count = len(units) // UNIT.size
    out = {'law': h.pop('law'), 'party_limit': h.pop('party_limit'), 'player_places': trimmed(places, None)}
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
    return HEADER.pack(h), b''.join(pack_unit(u) for u in item['units'])


def read_battles(entrydata, names=()):
    return {n: battle(entrydata[2 * n], entrydata[2 * n + 1], names) for n in range(len(entrydata) // 2)}


def pack_battles(found):
    """The files of entrydata in order, for checking that reading loses nothing."""
    return [part for n in sorted(found) for part in pack_battle(found[n])]
