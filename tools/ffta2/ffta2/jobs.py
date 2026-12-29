"""FFTA2 jobs, their requirements, and races from system/rom/sysdata.pak.

Job N is named by entry N of the text table strings/01 and described by strings/38. Sysdata file 1 holds the 163
jobs, 72 bytes each: portraits, unit sprites and palettes, race, movement, base and growth of each stat, what
each element does to the job, its ability set, and what it can equip (one bit per item type). File 19 holds the
66 requirements of jobs: a story flag, the characters it is for, and up to three counts of abilities of a set.
Races are a field of jobs, as in FFTA: the seven of the clan are named by entries 92 to 98 of strings/09.

The layouts follow Rurusachi's ffta2-editor (MIT License, Copyright (c) 2025 Rurusachi), and so do the names of
the fields; the counts come from the sizes of the files.
"""
import struct

from ffta2 import abilities, items

SYSDATA = abilities.SYSDATA
JOB_FILE, REQUIREMENT_FILE = 1, 19
JOB_SIZE, REQUIREMENT_SIZE = 72, 12
NAME_TABLE, DESCRIPTION_TABLE, RACE_NAME_TABLE, RACE_NAME_FIRST = 1, 38, 9, 91
CLAN_RACES = 7   # Hume to Gria: race N is named by entry 91 + N of strings/09

JOB = '<HHhhhhBBBBBBB14B8BBBBBBBBBBBBB6bBBBBBBBB5s'
STATS = ['hp', 'mp', 'speed', 'attack', 'defense', 'magic_power', 'magic_resistance']
ELEMENTS = items.ELEMENTS[1:]
AFFINITY = ['weak', 'normal', 'half', 'null', 'absorb']
MOVE_TYPES = ['none', 'grounded', 'flying', 'teleport']
WATER = ['none', 'cannot_enter', 'stands_in', 'stands_on', 'floats_over', 'galmia_shoes']
GENDERS = ['male', 'female', 'none']
FLAGS = {2: 'can_change_jobs', 3: 'undead', 4: 'battle_object', 5: 'full_unit', 6: 'can_always_use_items', 7: 'cannot_attack'}
# Left out when they are 0. effect_N_x/y: where spell effects attach to the unit (signed).
UNKNOWN = ['x2a', 'x2b', 'x2c', 'x2f', 'voice', 'size', 'x34', 'effect_1_x', 'effect_1_y', 'effect_2_x', 'effect_2_y',
           'effect_3_x', 'effect_3_y', 'x3b', 'x3c', 'x3d', 'dialogue_role']


def _named(table, value):
    return table[value] if value < len(table) else value


def _number(table, value):
    return table.index(value) if isinstance(value, str) else value


def job(data, n, names):
    v = struct.unpack_from(JOB, data, n * JOB_SIZE)
    (portrait, enemy_portrait, sprite, alternate, enemy_sprite, enemy_alternate, palette, enemy_palette, race,
     move_type, water, move, jump) = v[:13]
    stats, affinity = v[13:27], v[27:35]
    (evade, x2a, x2b, x2c, status_hit_rate, ability_set, x2f, unarmed, x31, x32, gender) = v[35:46]
    x34_3b = v[46:54]
    x3c, x3d, x3e, top, enemy_top, requirement, flags, equip = v[54:62]
    out = {'name': names[n] if n < len(names) else '', 'race': abilities.term('race', race),
           'gender': _named(GENDERS, gender), 'ability_set': ability_set, 'move': move, 'jump': jump,
           'move_type': _named(MOVE_TYPES, move_type), 'water': _named(WATER, water), 'evade': evade,
           'status_hit_rate': status_hit_rate, 'unarmed_attack': unarmed}
    for k, stat in enumerate(STATS):
        out['base_' + stat] = stats[2 * k]
    for k, stat in enumerate(STATS):
        out['growth_' + stat] = stats[2 * k + 1]
    for element, a in zip(ELEMENTS, affinity):
        out['affinity_' + element] = _named(AFFINITY, a)
    mask = int.from_bytes(equip, 'little')
    out['equip'] = [_named(items.TYPES, b) if b < len(items.TYPES) else 'bit_%d' % b for b in range(40) if mask >> b & 1]
    out['flags'] = [FLAGS.get(b, 'bit_%d' % b) for b in range(8) if flags >> b & 1]
    out.update({'portrait': portrait, 'enemy_portrait': enemy_portrait, 'sprite': sprite, 'alternate_sprite': alternate,
                'enemy_sprite': enemy_sprite, 'enemy_alternate_sprite': enemy_alternate, 'palette': palette,
                'enemy_palette': enemy_palette, 'top_sprite': top, 'enemy_top_sprite': enemy_top,
                'job_requirement': requirement})
    raw = dict(zip(UNKNOWN, (x2a, x2b, x2c, x2f, x31, x32) + tuple(x34_3b) + (x3c, x3d, x3e)))
    out.update({k: value for k, value in raw.items() if value})
    return out


def pack_job(item):
    x = [item.get(k, 0) for k in UNKNOWN]
    stats = []
    for stat in STATS:
        stats += [item['base_' + stat], item['growth_' + stat]]
    mask = 0
    for t in item['equip']:
        mask |= 1 << (int(t[4:]) if t.startswith('bit_') else items.TYPES.index(t))
    flags = 0
    for f in item['flags']:
        flags |= 1 << (int(f[4:]) if f.startswith('bit_') else next(b for b, n in FLAGS.items() if n == f))
    return struct.pack(
        JOB, item['portrait'], item['enemy_portrait'], item['sprite'], item['alternate_sprite'], item['enemy_sprite'],
        item['enemy_alternate_sprite'], item['palette'], item['enemy_palette'], abilities.number('race', item['race']),
        _number(MOVE_TYPES, item['move_type']), _number(WATER, item['water']), item['move'], item['jump'], *stats,
        *(_number(AFFINITY, item['affinity_' + e]) for e in ELEMENTS), item['evade'], x[0], x[1], x[2],
        item['status_hit_rate'], item['ability_set'], x[3], item['unarmed_attack'], x[4], x[5],
        _number(GENDERS, item['gender']), *x[6:14], x[14], x[15], x[16], item['top_sprite'], item['enemy_top_sprite'],
        item['job_requirement'], flags, mask.to_bytes(5, 'little'))


def requirement(data, k):
    flag, order, unlocks, c1, c2, *needs = struct.unpack_from('<HBBBBBBBBBB', data, k * REQUIREMENT_SIZE)
    out = {'job': unlocks, 'order': order, 'flag': flag, 'characters': [c1, c2],
           'needs': [{'set': needs[2 * i], 'abilities': needs[2 * i + 1]} for i in range(3)
                     if needs[2 * i] or needs[2 * i + 1]]}
    return out


def pack_requirement(item):
    needs = item['needs'] + [{'set': 0, 'abilities': 0}] * (3 - len(item['needs']))
    return struct.pack('<HBBBB', item['flag'], item['order'], item['job'], *item['characters']) + bytes(
        v for n in needs for v in (n['set'], n['abilities']))


def read_jobs(sysdata, names=(), race_names=()):
    """(jobs, requirements, races): jobs by number, requirements by number, and each race with its jobs."""
    data = sysdata[JOB_FILE]
    found = {n: job(data, n, names) for n in range(len(data) // JOB_SIZE)}
    req = sysdata[REQUIREMENT_FILE]
    requirements = {k: requirement(req, k) for k in range(len(req) // REQUIREMENT_SIZE)}
    races = {}
    for n, item in found.items():
        if n == 0:
            continue
        number = abilities.number('race', item['race'])
        entry = races.setdefault(number, {'name': item['race'], 'jobs': []})
        if 0 < number <= CLAN_RACES and RACE_NAME_FIRST + number < len(race_names):
            entry['name'] = race_names[RACE_NAME_FIRST + number]
        entry['jobs'].append(n)
    return found, requirements, {k: races[k] for k in sorted(races)}


def pack_jobs(found, requirements):
    """Bytes of files 1 and 19, for checking that reading loses nothing."""
    return (b''.join(pack_job(found[n]) for n in sorted(found)),
            b''.join(pack_requirement(requirements[k]) for k in sorted(requirements)))
