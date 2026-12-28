"""FFTA2 abilities and ability sets from system/rom/sysdata.pak.

Ability N is named by entry N of the text table strings/03 and described by strings/31. Numbers 0 to 821 are
active abilities (sysdata file 4, 52 bytes each; how they look, file 5, 24 bytes each), then 29 reactions (file
6) and 40 passive abilities (file 7), 4 bytes each. File 2 holds the 96 ability sets of the jobs (12 bytes each),
each a range of file 3, which gives every ability of the set with the animation the user casts it with and the AP
it needs. Item effects are abilities too: Potion is ability 1.

The layouts follow Rurusachi's ffta2-editor (MIT License, Copyright (c) 2025 Rurusachi), and so do the names of
the numbers, in ability_terms.json next to this file; the counts come from the sizes of the files.
"""
import json
import struct
from pathlib import Path

SYSDATA = ('system/rom/sysdata_rom.idx', 'system/rom/sysdata.pak')
SET_FILE, SET_ABILITY_FILE, ACTIVE_FILE, ANIMATION_FILE, REACTION_FILE, PASSIVE_FILE = 2, 3, 4, 5, 6, 7
ACTIVE_SIZE, ANIMATION_SIZE, SUPPORT_SIZE, SET_SIZE = 52, 24, 4, 12
NAME_TABLE, DESCRIPTION_TABLE, HELP_TABLE, SET_NAME_TABLE, SET_DESCRIPTION_TABLE = 3, 31, 47, 2, 30
HELP_FIRST = 0xB798   # the help field is the number of a text: entry help - 0xB798 of strings/47

TERMS = json.loads((Path(__file__).parent / 'ability_terms.json').read_text(encoding='utf-8'))

ACTIVE = '<HBBBBhHBBBBBB'
ANIMATION = '<HBBhBBBBBBHHBBBBHBB'
ANIMATION_FIELDS = ['visual', 'subtype', 'start', 'unit', 'second', 'until_third', 'third', 'until_fourth', 'fourth',
                    'until_end', 'result_animation', 'flinch_glee', 'x10', 'x11', 'x12', 'x13', 'script', 'x16', 'x17']
SET_ENTRY = '<HhBBBBBBBB'
SET_ENTRY_FIELDS = ['ability', 'cast_animation', 'x04', 'x05', 'x06', 'x07', 'x08', 'max_ap', 'x0a', 'x0b']
# Fields named by offset are left out when they have these values, which nearly all records have.
DEFAULTS = {'active': {'x04': 2, 'x05': 0, 'x30': 0, 'x31': 0},
            'animation': {'x10': 0, 'x11': 0, 'x12': 0, 'x13': 0, 'x17': 0},
            'set_entry': {'x04': 0, 'x05': 0, 'x06': 255, 'x07': 255, 'x08': 255, 'x0a': 0, 'x0b': 0}}


def term(table, n):
    return TERMS[table].get(str(n), n)


def number(table, value):
    if not isinstance(value, str):
        return value
    for k, v in TERMS[table].items():
        if v == value:
            return int(k)
    raise ValueError('%s: no %r' % (table, value))


def bits(word, size, table):
    return [TERMS[table].get(str(b), 'bit_%d' % b) for b in range(size) if word >> b & 1]


def word(names, table):
    out = 0
    for n in names:
        out |= 1 << (int(n[4:]) if n.startswith('bit_') else number(table, n))
    return out


def _drop_defaults(value, kind):
    for k, v in DEFAULTS[kind].items():
        if value.get(k) == v:
            del value[k]
    return value


def active(data, animations, n, names):
    (help_text, element, mp, x04, x05, power, weapon, special, area_type, reach, area, height,
     menu) = struct.unpack_from(ACTIVE, data, n * ACTIVE_SIZE)
    base = n * ACTIVE_SIZE
    item = {'name': names[n] if n < len(names) else '', 'kind': 'active'}
    if help_text >= HELP_FIRST:
        item['help'] = help_text - HELP_FIRST
    else:
        item['help_raw'] = help_text
    item.update({'element': term('element', element), 'mp_cost': mp, 'power': power, 'weapon': term('weapon', weapon),
                 'special': term('special', special), 'area_type': term('area_type', area_type), 'range': reach,
                 'area': area, 'height': height, 'menu': term('menu', menu), 'x04': x04, 'x05': x05})
    slots = [data[base + 16 + 4 * k:base + 20 + 4 * k] for k in range(4)]
    while slots and not any(slots[-1]):
        slots.pop()
    item['effects'] = [{'targets': term('targets', s[0]), 'effect': term('effect', s[1]),
                        'accuracy': term('accuracy', s[2]), 'modifier': term('modifier', s[3])} for s in slots]
    item['flags'] = bits(struct.unpack_from('<I', data, base + 32)[0], 32, 'flags')
    pairs = [tuple(data[base + 36 + 2 * k:base + 38 + 2 * k]) for k in range(6)]
    while pairs and not any(pairs[-1]):
        pairs.pop()
    # Each race that learns it, and a number per race: maybe the place of the ability in what a unit has mastered.
    item['races'] = [{'race': term('race', r), 'slot': s} for r, s in pairs]
    item['x30'], item['x31'] = data[base + 48], data[base + 49]
    blue = struct.unpack_from('<h', data, base + 50)[0]
    if blue:
        item['blue_magick'] = blue
    anim = dict(zip(ANIMATION_FIELDS, struct.unpack_from(ANIMATION, animations, n * ANIMATION_SIZE)))
    item['animation'] = _drop_defaults(anim, 'animation')
    return _drop_defaults(item, 'active')


def pack_active(item):
    help_text = item['help'] + HELP_FIRST if 'help' in item else item['help_raw']
    out = struct.pack(ACTIVE, help_text, number('element', item['element']), item['mp_cost'], item.get('x04', 2),
                      item.get('x05', 0), item['power'], number('weapon', item['weapon']),
                      number('special', item['special']), number('area_type', item['area_type']), item['range'],
                      item['area'], item['height'], number('menu', item['menu']))
    effects = item['effects'] + [None] * (4 - len(item['effects']))
    for e in effects:
        out += bytes(4) if e is None else bytes([number('targets', e['targets']), number('effect', e['effect']),
                                                 number('accuracy', e['accuracy']), number('modifier', e['modifier'])])
    out += struct.pack('<I', word(item['flags'], 'flags'))
    races = item['races'] + [None] * (6 - len(item['races']))
    for r in races:
        out += bytes(2) if r is None else bytes([number('race', r['race']), r['slot']])
    out += bytes([item.get('x30', 0), item.get('x31', 0)]) + struct.pack('<h', item.get('blue_magick', 0))
    anim = dict(DEFAULTS['animation'], **item['animation'])
    return out, struct.pack(ANIMATION, *(anim[f] for f in ANIMATION_FIELDS))


def support(data, k, n, kind, names):
    max_ap, slot, x02 = struct.unpack_from('<BBH', data, k * SUPPORT_SIZE)
    item = {'name': names[n] if n < len(names) else '', 'kind': kind, 'max_ap': max_ap, 'slot': slot}
    if x02:
        item['x02'] = x02
    return item


def pack_support(item):
    return struct.pack('<BBH', item['max_ap'], item['slot'], item.get('x02', 0))


def read_abilities(sysdata, names=()):
    """Abilities by number: actives with their animation, then reactions, then passive abilities."""
    actives, animations = sysdata[ACTIVE_FILE], sysdata[ANIMATION_FILE]
    out = {}
    count = len(actives) // ACTIVE_SIZE
    for n in range(count):
        out[n] = active(actives, animations, n, names)
    for kind, file in (('reaction', REACTION_FILE), ('passive', PASSIVE_FILE)):
        for k in range(len(sysdata[file]) // SUPPORT_SIZE):
            out[count] = support(sysdata[file], k, count, kind, names)
            count += 1
    return out


def pack_abilities(abilities):
    """Bytes of files 4, 5, 6 and 7, for checking that reading loses nothing."""
    files = {'active': b'', 'animation': b'', 'reaction': b'', 'passive': b''}
    for n in sorted(abilities):
        item = abilities[n]
        if item['kind'] == 'active':
            data, anim = pack_active(item)
            files['active'] += data
            files['animation'] += anim
        else:
            files[item['kind']] += pack_support(item)
    return files['active'], files['animation'], files['reaction'], files['passive']


def read_sets(sysdata, names=()):
    """Ability sets by number: races that have it, and its abilities with cast animation and AP."""
    sets, entries = sysdata[SET_FILE], sysdata[SET_ABILITY_FILE]
    out = {}
    for s in range(len(sets) // SET_SIZE):
        first, last = struct.unpack_from('<hh', sets, s * SET_SIZE)
        races = int.from_bytes(sets[s * SET_SIZE + 4:s * SET_SIZE + 10], 'little')
        order, x0b = sets[s * SET_SIZE + 10], sets[s * SET_SIZE + 11]
        abilities = [_drop_defaults(dict(zip(SET_ENTRY_FIELDS, struct.unpack_from(SET_ENTRY, entries, k * SET_SIZE))),
                                    'set_entry') for k in range(first, last + 1)]
        item = {'name': names[s] if s < len(names) else '', 'order': order,
                'races': [r for r in bits(races, 48, 'race')], 'first': first, 'abilities': abilities}
        if last != first + len(abilities) - 1:
            item['last'] = last
        if x0b:
            item['x0b'] = x0b
        out[s] = item
    return out


def unlisted(sysdata, sets):
    """Entries of file 3 that no set lists, by their place."""
    used = {item['first'] + k for item in sets.values() for k in range(len(item['abilities']))}
    entries = sysdata[SET_ABILITY_FILE]
    return {k: _drop_defaults(dict(zip(SET_ENTRY_FIELDS, struct.unpack_from(SET_ENTRY, entries, k * SET_SIZE))), 'set_entry')
            for k in range(len(entries) // SET_SIZE) if k not in used}


def pack_sets(sets, spare=None):
    """Bytes of files 2 and 3."""
    head, entries = b'', {}
    for k, entry in (spare or {}).items():
        full = dict(DEFAULTS['set_entry'], **entry)
        entries[k] = struct.pack(SET_ENTRY, *(full[f] for f in SET_ENTRY_FIELDS))
    for s in sorted(sets):
        item = sets[s]
        last = item.get('last', item['first'] + len(item['abilities']) - 1)
        head += struct.pack('<hh', item['first'], last) + word(item['races'], 'race').to_bytes(6, 'little')
        head += bytes([item['order'], item.get('x0b', 0)])
        for k, entry in enumerate(item['abilities']):
            full = dict(DEFAULTS['set_entry'], **entry)
            entries[item['first'] + k] = struct.pack(SET_ENTRY, *(full[f] for f in SET_ENTRY_FIELDS))
    body = b''.join(entries.get(k, bytes(SET_SIZE)) for k in range(max(entries) + 1)) if entries else b''
    return head, body


def unit_actions(abilities, sets):
    """Which abilities play each unit action (their animation's 'unit'), and which sets cast with it."""
    out = {}
    for n, item in abilities.items():
        unit = item.get('animation', {}).get('unit')
        if unit is not None and 0 <= unit < 255:
            out.setdefault(unit, {'performs': [], 'casts': []})['performs'].append(n)
    for s, item in sets.items():
        for entry in item['abilities']:
            cast = entry['cast_animation']
            if 0 < cast < 255:
                found = out.setdefault(cast, {'performs': [], 'casts': []})
                if s not in found['casts']:
                    found['casts'].append(s)
    return {k: out[k] for k in sorted(out)}
