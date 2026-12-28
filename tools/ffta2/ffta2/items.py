"""FFTA2 items: equipment, consumables and loot from system/rom/sysdata.pak, and the item icons.

Item N is named by entry N of the text table strings/11 and described by strings/39. Numbers 0 to 411 are
equipment (sysdata file 16, 40 bytes each), then 19 consumables (file 17, 8 bytes each), then 204 kinds of loot
(file 18, 8 bytes each). Equipment teaches up to three abilities, each to the jobs of a job group (file 36, up
to four jobs a group; group 0 with an ability is only on the Judge-Sal accessories). File 24 holds tables of four
items that battle units drop. The layouts follow Rurusachi's ffta2-editor (MIT License, Copyright (c) 2025
Rurusachi); the counts come from the sizes of the files.

Icons: menu/icon_rom/itemicon00.pak to 02.pak hold 256 icons each, 16x16 pixels of 4 bits, a row of 8 bytes, the
low half first. itemicon00.bhd to 02.bhd give each icon one of the three palettes of itemicon.plt (16 colours
each, colour 0 transparent), one half-byte per icon after a head of 4 bytes. Icon N is the picture of item N.
"""
import re
import struct

SYSDATA = ('system/rom/sysdata_rom.idx', 'system/rom/sysdata.pak')
EQUIPMENT_FILE, CONSUMABLE_FILE, LOOT_FILE, TABLE_FILE, JOB_GROUP_FILE = 16, 17, 18, 24, 36
EQUIPMENT_SIZE, SMALL_SIZE = 40, 8
NAME_TABLE, DESCRIPTION_TABLE, EFFECT_TABLE = 11, 39, 18
BONUS_FIRST = 0x75   # bonus N is the text of entry 0x75 + N - 1 of strings/18; 0 is none

TYPES = ['none', 'knife', 'sword', 'blade', 'saber', 'knightsword', 'rapier', 'greatsword', 'broadsword', 'katana',
         'spear', 'rod', 'staff', 'pole', 'knuckles', 'bow', 'greatbow', 'gun', 'instrument', 'hand_cannon',
         'grenade', 'axe', 'hammer', 'mace', 'card', 'book', 'shield', 'helm', 'hair_accessory', 'hat',
         'heavy_armor', 'light_armor', 'robe', 'boots', 'gloves', 'accessory']
PLACES = ['none', 'hands', 'head', 'body', 'feet', 'arms', 'accessory']
ELEMENTS = ['none', 'fire', 'wind', 'earth', 'water', 'ice', 'lightning', 'holy', 'dark']
FLAGS = ['two_hands', 'dual_wield', 'melee_one_hand', 'melee_two_hands', 'sellable', 'limited_stock',
         'starts_in_shop', 'bow', 'bladed', 'piercing', 'blunt', 'ranged', 'instrument_or_book', 'female_only']
LOOT_CATEGORIES = ['none', 'magicite', 'metals', 'skins', 'bones', 'flora', 'timber', 'philtres', 'cloth']
STATS = ['attack', 'defense', 'magic_power', 'magic_resistance', 'speed', 'evade', 'move', 'jump']

ICON_PAKS = ['menu/icon_rom/itemicon%02d.pak' % n for n in range(3)]
ICON_HEADS = ['menu/icon_rom/itemicon%02d.bhd' % n for n in range(3)]
ICON_PALETTES = 'menu/icon_rom/itemicon.plt'
ICON_SIZE = 16


def _name(names, n):
    return names[n] if n < len(names) else ''


def _named(table, value):
    return table[value] if value < len(table) else value


def _number(table, value):
    return table.index(value) if isinstance(value, str) else value


def _flags(word):
    return [FLAGS[b] if b < len(FLAGS) else 'bit_%d' % b for b in range(32) if word >> b & 1]


def _word(flags):
    return sum(1 << (FLAGS.index(f) if f in FLAGS else int(f[4:])) for f in flags)


def equipment(data, number, names, effects):
    (kind, order, element, reach, place, palette, sprite, attack_effect, hit_effect, hit_sound, buy, sell,
     bonus) = struct.unpack_from('<HHBBBBhHBBHHB', data, number * EQUIPMENT_SIZE)
    base = number * EQUIPMENT_SIZE
    item = {'name': _name(names, number), 'kind': 'equipment', 'type': _named(TYPES, kind),
            'place': _named(PLACES, place), 'order': order, 'element': _named(ELEMENTS, element), 'range': reach,
            'buy_price': buy, 'sell_price': sell}
    item.update(zip(STATS, data[base + 19:base + 27]))
    item['bonus'] = bonus
    if bonus:
        item['bonus_name'] = re.sub(r'\{[^}]*\}\s*', '', _name(effects, BONUS_FIRST + bonus - 1))
    # Slots are filled from the first: empty ones (ability 0, group 0) are left out.
    item['teaches'] = [{'ability': a, 'job_group': g}
                       for a, g in zip(struct.unpack_from('<3H', data, base + 30), data[base + 27:base + 30]) if a or g]
    item['flags'] = _flags(struct.unpack_from('<I', data, base + 36)[0])
    item.update({'attack_sprite': sprite, 'attack_palette': palette, 'attack_effect': attack_effect,
                 'hit_effect': hit_effect, 'hit_sound': hit_sound})
    return item


def pack_equipment(item):
    slots = item['teaches'] + [{'ability': 0, 'job_group': 0}] * (3 - len(item['teaches']))
    return (struct.pack('<HHBBBBhHBBHHB', _number(TYPES, item['type']), item['order'],
                        _number(ELEMENTS, item['element']), item['range'], _number(PLACES, item['place']),
                        item['attack_palette'], item['attack_sprite'], item['attack_effect'], item['hit_effect'],
                        item['hit_sound'], item['buy_price'], item['sell_price'], item['bonus'])
            + bytes(item[s] for s in STATS) + bytes(t['job_group'] for t in slots)
            + struct.pack('<3HI', *(t['ability'] for t in slots), _word(item['flags'])))


def consumable(data, k, number, names):
    buy, sell, order, progress = struct.unpack_from('<4H', data, k * SMALL_SIZE)
    return {'name': _name(names, number), 'kind': 'consumable', 'buy_price': buy, 'sell_price': sell,
            'order': order, 'progress': progress}


def pack_consumable(item):
    return struct.pack('<4H', item['buy_price'], item['sell_price'], item['order'], item['progress'])


def loot(data, k, number, names):
    buy, sell, category, rank, x06 = struct.unpack_from('<HHBBH', data, k * SMALL_SIZE)
    item = {'name': _name(names, number), 'kind': 'loot', 'buy_price': buy, 'sell_price': sell,
            'category': _named(LOOT_CATEGORIES, category), 'rank': rank}
    if x06:
        item['x06'] = x06
    return item


def pack_loot(item):
    return struct.pack('<HHBBH', item['buy_price'], item['sell_price'], _number(LOOT_CATEGORIES, item['category']),
                       item['rank'], item.get('x06', 0))


def read_items(sysdata, names=(), effects=()):
    """(items, tables, job_groups) of sysdata's files; items by number, with English names where given."""
    equip, consum, loots = sysdata[EQUIPMENT_FILE], sysdata[CONSUMABLE_FILE], sysdata[LOOT_FILE]
    items = {}
    n_equip = len(equip) // EQUIPMENT_SIZE
    for n in range(n_equip):
        items[n] = equipment(equip, n, names, effects)
    n_consum = len(consum) // SMALL_SIZE
    for k in range(n_consum):
        items[n_equip + k] = consumable(consum, k, n_equip + k, names)
    for k in range(len(loots) // SMALL_SIZE):
        items[n_equip + n_consum + k] = loot(loots, k, n_equip + n_consum + k, names)
    table = sysdata[TABLE_FILE]
    tables = [list(struct.unpack_from('<4H', table, 8 * k)) for k in range(len(table) // 8)]
    groups = sysdata[JOB_GROUP_FILE]
    job_groups = [list(groups[4 * k:4 * k + 4]) for k in range(len(groups) // 4)]
    return items, tables, job_groups


def pack_items(items):
    """The bytes of files 16, 17 and 18 of a list of items, for checking that reading loses nothing."""
    files = {'equipment': b'', 'consumable': b'', 'loot': b''}
    pack = {'equipment': pack_equipment, 'consumable': pack_consumable, 'loot': pack_loot}
    for n in sorted(items):
        kind = items[n]['kind']
        files[kind] += pack[kind](items[n])
    return files['equipment'], files['consumable'], files['loot']


def icon_palettes(plt):
    """The three palettes of itemicon.plt as lists of 16 (r, g, b)."""
    colors = []
    for k in range(len(plt) // 2):
        c = struct.unpack_from('<H', plt, 2 * k)[0]
        colors.append(((c & 31) * 255 // 31, (c >> 5 & 31) * 255 // 31, (c >> 10 & 31) * 255 // 31))
    return [colors[16 * p:16 * p + 16] for p in range(len(colors) // 16)]


def read_icons(paks, heads):
    """[(pixels, palette)] of every icon: 256 indices (0 transparent) and the number of its palette."""
    icons = []
    for pak, head in zip(paks, heads):
        for k in range(len(pak) // 128):
            pixels = bytearray(ICON_SIZE * ICON_SIZE)
            for i, b in enumerate(pak[128 * k:128 * k + 128]):
                pixels[2 * i], pixels[2 * i + 1] = b & 15, b >> 4
            icons.append((bytes(pixels), head[4 + k // 2] >> 4 * (k % 2) & 15))
    return icons


def pack_icons(icons):
    """Pixels of the icons as the .pak files store them, 256 icons a file."""
    out = bytearray()
    for pixels, _ in icons:
        out += bytes(pixels[i] | pixels[i + 1] << 4 for i in range(0, len(pixels), 2))
    return [bytes(out[k:k + 32768]) for k in range(0, len(out), 32768)]
