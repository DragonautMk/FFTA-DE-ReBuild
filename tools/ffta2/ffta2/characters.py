"""FFTA2 characters from system/rom/sysdata.pak.

Sysdata file 0 holds 114 characters, 28 bytes each: the look of a named unit (portraits, unit sprites, palettes),
its name, default job, gender and voice. Entries 1 to 9 are the main cast (Luso, Cid, Adelle, Hurdy, Vaan,
Penelo, Al-Cid, Montblanc, Illua). A character can show another job name and description than its job's
(Ewen: Nightfall); these are written as table * 1000 + entry, 1163 for entry 163 of strings/01.

From entry 48 on most characters have name entry 2 (Cid) while their faces show others: there it fills the
field, and the reader leaves `name` empty. Levels, abilities and equipment are not in this table.

The layout follows Rurusachi's ffta2-editor (MIT License, Copyright (c) 2025 Rurusachi).
"""
import struct

from ffta2 import abilities, jobs

SYSDATA = abilities.SYSDATA
CHARACTER_FILE, CHARACTER_SIZE = 0, 28
NAME_TABLE = 0
FILLER_NAME = 2
TEXT_TABLES = {'job_name': 1, 'job_description': 38}

CHARACTER = '<BBHHhhhhBBHBBHHBBBB'


def character(data, n, names=()):
    (role, gender, portrait, enemy_portrait, sprite, alternate, enemy_sprite, enemy_alternate, palette, enemy_palette,
     name, job, voice, job_name, job_description, top, enemy_top, x1a, x1b) = struct.unpack_from(
        CHARACTER, data, n * CHARACTER_SIZE)
    shown = names[name] if name < len(names) and (name != FILLER_NAME or n == FILLER_NAME) else ''
    out = {'name': shown, 'name_entry': name, 'job': job, 'gender': jobs._named(jobs.GENDERS, gender),
           'voice': voice, 'dialogue_role': role}
    for key, value in (('job_name', job_name), ('job_description', job_description)):
        if value and value // 1000 == TEXT_TABLES[key]:
            out[key] = value % 1000
        elif value:
            out[key + '_raw'] = value
    out.update({'portrait': portrait, 'enemy_portrait': enemy_portrait, 'sprite': sprite, 'alternate_sprite': alternate,
                'enemy_sprite': enemy_sprite, 'enemy_alternate_sprite': enemy_alternate, 'palette': palette,
                'enemy_palette': enemy_palette, 'top_sprite': top, 'enemy_top_sprite': enemy_top})
    out.update({k: v for k, v in (('x1a', x1a), ('x1b', x1b)) if v})
    return out


def pack_character(item):
    def text(key):
        if key in item:
            return TEXT_TABLES[key] * 1000 + item[key]
        return item.get(key + '_raw', 0)
    return struct.pack(
        CHARACTER, item['dialogue_role'], jobs._number(jobs.GENDERS, item['gender']), item['portrait'],
        item['enemy_portrait'], item['sprite'], item['alternate_sprite'], item['enemy_sprite'],
        item['enemy_alternate_sprite'], item['palette'], item['enemy_palette'], item['name_entry'], item['job'],
        item['voice'], text('job_name'), text('job_description'), item['top_sprite'], item['enemy_top_sprite'],
        item.get('x1a', 0), item.get('x1b', 0))


def read_characters(sysdata, names=()):
    data = sysdata[CHARACTER_FILE]
    return {n: character(data, n, names) for n in range(len(data) // CHARACTER_SIZE)}


def pack_characters(found):
    """Bytes of file 0, for checking that reading loses nothing."""
    return b''.join(pack_character(found[n]) for n in sorted(found))
