"""Tests of tools/ffta2 with small synthetic data; no ROM is needed or included."""
import json
import struct
import sys
import unittest
import zlib
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'tools' / 'ffta2'))

from ffta2 import (abilities, auction, battles, bazaar, characters, clan, events, items, jobs, laws, missions,  # noqa: E402
                   notices, png, quest_links, statuses, text, worldmap)
from ffta2.faces import Face  # noqa: E402
from ffta2.maps import Map, animation_bytes, animations, control  # noqa: E402
from ffta2.rom import Archive, Nds, idx_pak, lz10, name_hash  # noqa: E402
from ffta2.units import UnitSprite  # noqa: E402


def literal_lz10(data):
    """LZ10 that only uses literals."""
    out = bytearray(struct.pack('<I', 0x10 | len(data) << 8))
    for i in range(0, len(data), 8):
        out += b'\0' + data[i:i + 8]
    return bytes(out)


def padded(data, align=16):
    return data + bytes(-len(data) % align)


class Lz10Test(unittest.TestCase):
    def test_literals_and_back_reference(self):
        data = b'\x10\x09\x00\x00' + b'\x10ABC' + b'\x30\x02'
        self.assertEqual(lz10(data), (b'ABCABCABC', 10))

    def test_literal_encoder_round_trip(self):
        self.assertEqual(lz10(literal_lz10(b'0123456789abcdef!'))[0], b'0123456789abcdef!')

    def test_refuses_other_compression(self):
        with self.assertRaises(ValueError):
            lz10(b'\x11\x04\x00\x00abcd')


class ContainerTest(unittest.TestCase):
    def test_nitrofs_root_file(self):
        image = bytearray(0x400)
        struct.pack_into('<4I', image, 0x40, 0x200, 0x20, 0x240, 8)
        struct.pack_into('<IHH', image, 0x200, 8, 0, 1)
        image[0x208:0x210] = b'\x05a.bin\x00'
        struct.pack_into('<2I', image, 0x240, 0x300, 0x304)
        image[0x300:0x304] = b'data'
        image[0:12] = b'TEST'.ljust(12, b'\0')
        image[12:16] = b'ABCD'
        nds = Nds(bytes(image))
        self.assertEqual((nds.title, nds.game_code), ('TEST', 'ABCD'))
        self.assertEqual(nds.file('a.bin'), b'data')

    def test_archive_single_file(self):
        name = 'char/rom/pak/Test.pak'
        slots = 1024
        idx = bytearray(8 + 9 * slots)
        struct.pack_into('<I', idx, 0, slots)
        offset, size = 32, 8
        a = offset // 2 | (size // 4 & 0x3F) << 26
        struct.pack_into('<II', idx, 8 + 9 * name_hash(name), a, size // 4 >> 6)
        binary = bytes(32) + b'12345678'
        self.assertEqual(Archive(bytes(idx), binary).get(name), b'12345678')

    def test_idx_pak_with_empty_number(self):
        pak = b'A' * 32 + b'B' * 32
        words = [0, 2 * 32 + 7, 2 * 32, 2 * 64 + 7]
        idx = b'\0\0\0\0' + b''.join(struct.pack('<IH', w, 0) for w in words)
        self.assertEqual(idx_pak(idx, pak), [b'A' * 32, None, b'B' * 32])


class PngTest(unittest.TestCase):
    def test_indexed(self):
        data = png.indexed(2, 1, [0, 1], [(0, 0, 0), (255, 0, 0)])
        self.assertTrue(data.startswith(b'\x89PNG\r\n\x1a\n'))
        width, height, depth, kind = struct.unpack('>IIBB', data[16:26])
        self.assertEqual((width, height, depth, kind), (2, 1, 8, 3))
        start = data.index(b'IDAT') + 4
        length = struct.unpack('>I', data[start - 8:start - 4])[0]
        self.assertEqual(zlib.decompress(data[start:start + length]), b'\0\0\1')


def synthetic_unit():
    """One 2x4 frame at (-2, -4), a 32-colour palette and one action with one mirrored step."""
    layout = struct.pack('<HHI', 8, 0, 0) + struct.pack('<I4h', 1, -2, -4, 2, 4)
    palette = struct.pack('<32H', *([0] + [31] + [31 << 5] + [0] * 29))
    action = struct.pack('<Hh', 1, 0) + struct.pack('<hhhBBhhhh', 1, 5, 0, 3, 0, 0, 0, 0, 0)
    values = [(0xFF, layout), (0xF0, palette), (0x0100, action)]
    header_size = 32
    nodes, body = bytearray(), bytearray()
    for i, (key, value) in enumerate(values):
        offset = header_size + len(body)
        left, right = (1, 2) if i == 0 else (-1, -1)
        nodes += struct.pack('<hHhh', key if key < 0x8000 else key - 0x10000, offset // 16, left, right)
        body += padded(b'\0\0\3\0' + literal_lz10(value))
    sst = bytes(nodes.ljust(header_size, b'\0') + body)
    cg = literal_lz10(bytes([0, 225, 226, 0, 225, 225, 0, 0]))
    return UnitSprite(sst, cg)


class UnitSpriteTest(unittest.TestCase):
    def test_sheet(self):
        unit = synthetic_unit()
        width, height, pixels, info = unit.sheet()
        self.assertEqual((width, height), (32, 4))
        self.assertEqual(info['frame_size'], [2, 4])
        self.assertEqual(info['origin'], [2, 4])
        self.assertEqual(info['colors'], 32)
        self.assertEqual(info['palettes'][0][:3], ['#000000', '#ff0000', '#00ff00'])
        self.assertEqual([pixels[y * width:y * width + 2] for y in range(4)],
                         [bytes([0, 225]), bytes([226, 0]), bytes([225, 225]), bytes([0, 0])])
        self.assertEqual(unit.png_palette()[225], (255, 0, 0))

    def test_animations(self):
        self.assertEqual(synthetic_unit().animations(),
                         {'01': {'front': [{'frame': 0, 'time': 5, 'flip': 'x', 'op': 1, 'flags': 3}]}})


class FaceTest(unittest.TestCase):
    def test_pieces_count_up_from_the_bottom(self):
        # A 2x2 texture: the top row goes to the bottom of a 2x3 face, the bottom row to its top.
        sources = struct.pack('<4h', 0, 0, 2, 1) + struct.pack('<4h', 0, 1, 2, 1)
        targets = struct.pack('<4h', 0, 1, 2, 1) + struct.pack('<4h', 0, 3, 2, 1)
        palette = struct.pack('<256H', *([0, 31] + [0] * 254))
        data = struct.pack('<BBHHBB', 0, 2, 2, 2, 2, 2) + sources + targets + bytes([1, 2, 3, 4]) + palette + bytes(8)
        face = Face(data)
        self.assertEqual(face.image(), (2, 3, bytes([3, 4, 0, 0, 1, 2])))
        self.assertEqual(face.palette[1], (255, 0, 0))
        info = face.info(2, 3, face.image()[2])
        self.assertEqual((info['size'], info['colors_used'], info['rest']), ([2, 3], 4, '00' * 8))
        self.assertNotIn('header', info)


def section(name, body):
    return name + struct.pack('<I', 8 + len(body)) + body


class MapTest(unittest.TestCase):
    def synthetic(self):
        corners = [(0, 0), (0, 2), (4, 2), (4, 0)]
        part = b''.join(struct.pack('<hhxxhhxx', x, y, x, y) for x, y in corners) + bytes(12)
        prts = section(b'PRTS', struct.pack('<I', 1) + part)
        panels = bytes([3, 3] + [0] * 10) + bytes(12)
        panl = section(b'PANL', bytes([2, 1, 0, 0]) + panels)
        data = b'MapData '.ljust(32, b'\0') + prts + panl + section(b'ANIM', b'\1\2\3\4')
        texture = bytearray(256 * 2)
        texture[0:4] = bytes([1, 2, 0, 3])
        texture[256:260] = bytes([4, 5, 6, 7])
        palette = struct.pack('<256H', *([0, 31] + [0] * 254))
        return Map(data, bytes(texture), [palette])

    def test_picture_heights_and_sections(self):
        game_map = self.synthetic()
        self.assertEqual(game_map.picture(), (4, 2, bytes([1, 2, 0, 3, 4, 5, 6, 7]), (0, 0)))
        self.assertEqual(game_map.panel_size, (2, 1))
        self.assertEqual(game_map.heights(), {'00': ' 3  -'})
        self.assertEqual(set(game_map.sections), {'PRTS', 'PANL', 'ANIM'})
        self.assertEqual(game_map.palettes[0][1], (255, 0, 0))

    def test_terrain(self):
        panels = bytes([3, 2, 0, 0]) + struct.pack('<I', 1 << 1 | 1 << 4 | 1 << 16 | 1 << 19) + bytes(4)
        panels += bytes(4) + struct.pack('<I', 1 << 31) + bytes(4)
        data = b'MapData '.ljust(32, b'\0') + section(b'PANL', bytes([2, 1, 0, 0]) + panels)
        self.assertEqual(Map(data, bytes(256), [bytes(512)]).terrain(), {'00': 'wWnd    -'})

    def test_parts_are_drawn_from_back_to_front(self):
        # The file lists the parts from front to back: the piece without a panel, then panel (1, 1) at height 2,
        # then (0, 0). Drawn in reverse, the earlier covers the later.
        def part(source_x, width, place, group):
            corners = [(0, 0), (0, 2), (width, 2), (width, 0)]
            body = b''.join(struct.pack('<hhxxhhxx', x, y, x + source_x, y) for x, y in corners)
            return body + struct.pack('<H', place) + bytes([6, 0, 31, 1, group, 0, 0, 0, 0, 0])

        parts = part(8, 2, 0x7fff, 0) + part(0, 4, 1 | 2 << 5 | 1 << 10, 19) + part(4, 3, 0, 3)
        prts = section(b'PRTS', struct.pack('<I', 3) + parts)
        panl = section(b'PANL', bytes([2, 2, 0, 0]) + bytes(12 * 4))
        texture = bytearray(256 * 2)
        for row in (0, 1):
            texture[256 * row:256 * row + 10] = bytes([1, 1, 1, 1, 2, 2, 2, 2, 0, 3])
        game_map = Map(b'MapData '.ljust(32, b'\0') + prts + panl, bytes(texture), [])
        self.assertEqual(game_map.alternatives(), [])
        self.assertEqual(game_map.picture()[2], bytes([1, 3, 1, 1] * 2))
        front = game_map.parts[1].info()
        self.assertEqual((front['panel'], front['height'], front['texture'], front['group']), ([1, 1], 2, 6, 19))
        self.assertNotIn('target_corners', front)
        self.assertNotIn('panel', game_map.parts[0].info())

    def test_alternative_groups(self):
        # Groups 0 and 4 cover the same rectangle: the higher group is taken as shown.
        corners = [(0, 0), (0, 2), (4, 2), (4, 0)]

        def part(source_x, order, group):
            body = b''.join(struct.pack('<hhxxhhxx', x, y, x + source_x, y) for x, y in corners)
            return body + bytes([0, 0, order, 0, 31, 0, group, 0, 0, 0, 0, 0])

        prts = section(b'PRTS', struct.pack('<I', 2) + part(0, 0, 0) + part(4, 1, 4))
        texture = bytearray(256 * 2)
        for row in (0, 1):
            texture[256 * row:256 * row + 8] = bytes([1, 1, 1, 1, 0, 2, 2, 2])
        game_map = Map(b'MapData '.ljust(32, b'\0') + prts, bytes(texture), [])
        self.assertEqual(game_map.alternatives(), [[4, 0]])
        self.assertEqual(game_map.picture()[2], bytes([0, 2, 2, 2] * 2))

    def test_animations(self):
        # One door (kind 1) with 2 frames on parts 3 and 4, and one still group; it reads back byte for byte.
        door = struct.pack('<BBHHH', 2, 2, 10, 0, 2) + struct.pack('<III', 12, 1, 20)
        door += struct.pack('<IHHHH', 3, 0, 8, 16, 8) + struct.pack('<IHHHH', 4, 0, 16, 16, 16)
        still = struct.pack('<BBHHH', 5, 1, 4, 7, 1) + struct.pack('<III', 8, 3, 20) + struct.pack('<IHH', 9, 32, 0)
        data = struct.pack('<III', 2, 12 + 8, 12 + len(door) + 8) + door + still
        entries = animations(data)
        self.assertEqual(entries[0], {'group': 2, 'kind': 1, 'frames': 2, 'ticks': 10,
                                      'parts': [[3, [0, 8], [16, 8]], [4, [0, 16], [16, 16]]]})
        self.assertEqual(entries[1], {'group': 5, 'kind': 3, 'frames': 1, 'ticks': 4, 'delay': 7, 'parts': [[9, [32, 0]]]})
        self.assertEqual(animation_bytes(entries), data)

    def test_control(self):
        data = b'MapCtrl '.ljust(20, b'\0') + struct.pack('<HBB', 3006, 1, 2) + bytes(16)
        self.assertEqual(control(data), [{'number': 3006, 'textures': 1, 'palettes': 2, 'rest': '00' * 16}])


class TextTest(unittest.TestCase):
    def test_markup_both_ways(self):
        # "Hi" newline "Al", a page, a choice of two answers, an inserted name, a literal brace, end of message.
        data = bytes([0x09, 0x24, 0xC0, 0, 0x02, 0x27, 0xC3, 0, 0xC1, 0, 0xC7, 18, 0x1A, 0xC8, 0, 0x0F, 0xC8, 0,
                      0xCA, 3, 0x8A, 0xCE, 2, 0xC2, 0, 0xC1, 0])
        markup = 'Hi\nAl{more}{clear}{choice:18}Y{option}N{option}{insert:3}{lbrace}{sound:2}{wait}{clear}'
        self.assertEqual(text.decode(data), markup)
        self.assertEqual(text.encode(markup), data)
        # A name ends with 00 instead.
        self.assertEqual(text.decode(bytes([0x14, 0x30, 0])), 'Su')
        self.assertEqual(text.encode('Su'), bytes([0x14, 0x30, 0]))
        # Named commands keep decimal values; unnamed ones are written by number in hex.
        data = bytes([0xCD, 12, 0x02, 0xC6, 0xFF, 0xC9, 0, 0xC1, 0])
        self.assertEqual(text.decode(data), '{skip:12}A{pause:255}{hold}{clear}')
        self.assertEqual(text.encode('{skip:12}A{pause:255}{hold}{clear}'), data)
        self.assertIn(4, text.MEANINGS['icon'])

    def test_opcodes_file(self):
        # Every code of opcodes.json has a comment and its own byte, and comes back as itself.
        codes = text.OPCODES['codes']
        self.assertEqual(len({c['byte'] for c in codes.values()}), len(codes))
        for name, c in codes.items():
            self.assertTrue(c['comment'], name)
            byte = int(c['byte'], 16)
            # A string ends with 00, or with {clear}, whose value 00 ends it.
            data = bytes([byte, 0]) if byte < 0xC0 or name == 'clear' else bytes([byte, 0, 0])
            self.assertEqual(text.decode(data), '{%s}' % name)
            self.assertEqual(text.encode('{%s}' % name), data)
        self.assertEqual(text.MEANINGS['icon'][17], 'Fire')

    def test_lines(self):
        self.assertEqual(text.lines_of('a\nb\nc{more}{clear}d{wait}{clear}'), 3)
        self.assertEqual(text.lines_of('Go?\n{choice:1}Yes{option}No{option}{clear}'), 3)

    def test_table_and_single(self):
        strings = [text.encode('Sword'), text.encode('Ok{wait}{clear}')]
        head, body = struct.pack('<H', 2), b''
        offset = 2 + 10 * 2
        for s in strings:
            head += struct.pack('<IIH', len(s), offset + len(body), 1)
            body += s
        self.assertEqual(text.read_table(head + body), [('Sword', 1), ('Ok{wait}{clear}', 1)])
        single = struct.pack('<HHIIH', 0, 1, len(strings[1]), 12, 1) + strings[1]
        self.assertEqual(text.read_single(single), ('Ok{wait}{clear}', 1, [0, 1, 12]))
        value = text.table_json('en', 'strings/11', 'Item names', [('Sword', 0), ('Axe', 0)])
        self.assertEqual(value['entries'], {'0000': 'Sword', '0001': 'Axe'})
        self.assertFalse(value['box_lines'])
        self.assertEqual(text.index_entry('', ['AAAA', 'Hello {insert:1}\nthere']), {'entries': 2, 'first': 'Hello there'})


class ItemsTest(unittest.TestCase):
    def test_items_both_ways(self):
        sword = {'name': '', 'kind': 'equipment', 'type': 'sword', 'place': 'hands', 'order': 21, 'element': 'holy',
                 'range': 1, 'buy_price': 1850, 'sell_price': 925, 'attack': 22, 'defense': 0, 'magic_power': 0,
                 'magic_resistance': 5, 'speed': 0, 'evade': 4, 'move': 0, 'jump': 0, 'bonus': 2,
                 'teaches': [{'ability': 45, 'job_group': 1}, {'ability': 165, 'job_group': 16}],
                 'flags': ['dual_wield', 'bladed', 'bit_20'], 'attack_sprite': 167, 'attack_palette': 1,
                 'attack_effect': 375, 'hit_effect': 1, 'hit_sound': 12}
        data = items.pack_equipment(sword)
        self.assertEqual(len(data), items.EQUIPMENT_SIZE)
        self.assertEqual(data[0:2], b'\x02\x00')
        effects = [''] * items.BONUS_FIRST + ['Absorb: {icon:17} Fire', 'Immune: {icon:17} Fire']
        sword['bonus_name'] = 'Immune: Fire'
        sysdata = [b''] * 46
        sysdata[items.EQUIPMENT_FILE] = data
        sysdata[items.CONSUMABLE_FILE] = struct.pack('<4H', 30, 15, 1, 220)
        sysdata[items.LOOT_FILE] = struct.pack('<HHBBH', 1400, 700, 1, 3, 0)
        sysdata[items.TABLE_FILE] = struct.pack('<4H', 2, 1, 0, 0)
        sysdata[items.JOB_GROUP_FILE] = bytes([0, 0, 0, 0, 1, 0, 0, 0])
        found, tables, groups = items.read_items(sysdata, ['', 'Potion', 'Tarkov Crystal'], effects)
        got = dict(found[0], name='')
        self.assertEqual({k: got[k] for k in sword}, sword)
        self.assertEqual(found[1], {'name': 'Potion', 'kind': 'consumable', 'buy_price': 30, 'sell_price': 15,
                                    'order': 1, 'progress': 220})
        self.assertEqual((found[2]['category'], found[2]['rank']), ('magicite', 3))
        self.assertEqual((tables, groups), ([[2, 1, 0, 0]], [[0, 0, 0, 0], [1, 0, 0, 0]]))
        self.assertEqual(items.pack_items(found), tuple(sysdata[n] for n in (16, 17, 18)))

    def test_icons(self):
        # Icon 0 and 1 of a file; icon 1 uses palette 2. Two pixels a byte, the left one in the low half.
        pak = bytearray(256)
        pak[128] = 0x21
        head = bytes([0, 1, 0x80, 3, 0x20])
        icons = items.read_icons([bytes(pak)], [head])
        self.assertEqual(icons[1][1], 2)
        self.assertEqual(icons[1][0][:2], bytes([1, 2]))
        self.assertEqual(items.pack_icons(icons), [bytes(pak)])
        self.assertEqual(items.icon_palettes(struct.pack('<16H', 0x7FFF, *[31] * 15))[0][:2], [(255, 255, 255), (255, 0, 0)])


class AbilitiesTest(unittest.TestCase):
    def sysdata(self):
        fire = {'name': '', 'kind': 'active', 'help': 187, 'element': 'fire', 'mp_cost': 8, 'power': 20,
                'weapon': 'none', 'special': 'none', 'area_type': 'none', 'range': 4, 'area': 5, 'height': 1,
                'menu': 'none', 'x04': 30,
                'effects': [{'targets': 'all', 'effect': 'hp_damage', 'accuracy': 'normal', 'modifier': 97}],
                'flags': ['is_magickal', 'listed_without_stock'], 'races': [{'race': 'hume', 'slot': 114}],
                'animation': {'visual': 16, 'subtype': 1, 'start': 255, 'unit': 62, 'second': 255, 'until_third': 0,
                              'third': 255, 'until_fourth': 0, 'fourth': 255, 'until_end': 0, 'result_animation': 21,
                              'flinch_glee': 19, 'script': 0, 'x16': 0}}
        data, anim = abilities.pack_active(fire)
        self.assertEqual((len(data), len(anim)), (abilities.ACTIVE_SIZE, abilities.ANIMATION_SIZE))
        sysdata = [b''] * 46
        sysdata[abilities.ACTIVE_FILE], sysdata[abilities.ANIMATION_FILE] = data, anim
        sysdata[abilities.REACTION_FILE] = struct.pack('<BBH', 45, 12, 0)
        sysdata[abilities.PASSIVE_FILE] = struct.pack('<BBH', 15, 46, 0)
        # One set (White Magick-like) listing entry 1 of three; entries 0 and 2 belong to no set.
        sysdata[abilities.SET_FILE] = struct.pack('<hh', 1, 1) + (2 | 1 << 35).to_bytes(6, 'little') + bytes([18, 0])
        entry = struct.pack('<HhBBBBBBBB', 0, 7, 0, 0, 255, 255, 255, 10, 0, 0)
        sysdata[abilities.SET_ABILITY_FILE] = entry.replace(b'\x07\x00', b'\xff\x00', 1) * 1 + entry + bytes(12)
        return fire, sysdata

    def test_abilities_both_ways(self):
        fire, sysdata = self.sysdata()
        found = abilities.read_abilities(sysdata, ['Fire', 'Critical: Quicken', 'Attack Up'])
        self.assertEqual(dict(found[0], name=''), fire)
        self.assertEqual(found[1], {'name': 'Critical: Quicken', 'kind': 'reaction', 'max_ap': 45, 'slot': 12})
        self.assertEqual(found[2]['kind'], 'passive')
        self.assertEqual(abilities.pack_abilities(found), tuple(sysdata[n] for n in (4, 5, 6, 7)))

    def test_sets_and_unit_actions(self):
        _, sysdata = self.sysdata()
        sets = abilities.read_sets(sysdata, ['White Magick'])
        self.assertEqual(sets[0]['races'], ['hume', 'bit_35'])
        self.assertEqual(sets[0]['abilities'], [{'ability': 0, 'cast_animation': 7, 'max_ap': 10}])
        spare = abilities.unlisted(sysdata, sets)
        self.assertEqual(sorted(spare), [0, 2])
        self.assertEqual(abilities.pack_sets(sets, spare), (sysdata[2], sysdata[3]))
        found = abilities.read_abilities(sysdata)
        self.assertEqual(abilities.unit_actions(found, sets), {7: {'performs': [], 'casts': [0]},
                                                               62: {'performs': [0], 'casts': []}})


class JobsTest(unittest.TestCase):
    def test_jobs_both_ways(self):
        soldier = {'name': '', 'race': 'hume', 'gender': 'male', 'ability_set': 1, 'move': 4, 'jump': 2,
                   'move_type': 'grounded', 'water': 'stands_in', 'evade': 100, 'status_hit_rate': 60, 'unarmed_attack': 18}
        for k, stat in enumerate(jobs.STATS):
            soldier['base_' + stat], soldier['growth_' + stat] = 50 + k, k
        soldier.update({'affinity_' + e: 'normal' for e in jobs.ELEMENTS})
        soldier.update({'affinity_ice': 'absorb', 'equip': ['sword', 'shield', 'accessory', 'bit_39'],
                        'flags': ['can_change_jobs', 'battle_object', 'full_unit'], 'portrait': 1, 'enemy_portrait': 2, 'sprite': 0,
                        'alternate_sprite': 249, 'enemy_sprite': 0, 'enemy_alternate_sprite': -1, 'palette': 0,
                        'enemy_palette': 1, 'top_sprite': 1, 'enemy_top_sprite': 2, 'job_requirement': 1, 'x2a': 20})
        data = jobs.pack_job(soldier)
        self.assertEqual(len(data), jobs.JOB_SIZE)
        need = {'job': 1, 'order': 0, 'flag': 655, 'characters': [6, 0], 'needs': [{'set': 2, 'abilities': 4}]}
        sysdata = [b''] * 46
        sysdata[jobs.JOB_FILE] = bytes(jobs.JOB_SIZE) + data
        sysdata[jobs.REQUIREMENT_FILE] = jobs.pack_requirement(need)
        menu = [''] * 92 + ['Hume']
        found, requirements, races = jobs.read_jobs(sysdata, ['', 'Soldier'], menu)
        self.assertEqual(dict(found[1], name=''), soldier)
        self.assertEqual(requirements, {0: need})
        self.assertEqual(races, {1: {'name': 'Hume', 'jobs': [1]}})
        self.assertEqual(jobs.pack_jobs(found, requirements), (sysdata[1], sysdata[19]))


class CharactersTest(unittest.TestCase):
    def test_characters_both_ways(self):
        look = {'dialogue_role': 0, 'gender': 'male', 'portrait': 230, 'enemy_portrait': 230, 'sprite': 128,
                'alternate_sprite': 128, 'enemy_sprite': 128, 'enemy_alternate_sprite': -1, 'palette': 3,
                'enemy_palette': 3, 'name_entry': 2, 'job': 111, 'voice': 8, 'top_sprite': 186, 'enemy_top_sprite': 186}
        ewen = dict(look, name_entry=3, job=9, voice=1, job_name=163, job_description=163, x1b=4)
        data = bytes(characters.CHARACTER_SIZE) + characters.pack_character(look) + characters.pack_character(ewen)
        self.assertEqual(data[2 * characters.CHARACTER_SIZE + 20:2 * characters.CHARACTER_SIZE + 24], struct.pack('<HH', 1163, 38163))
        found = characters.read_characters([data], ['', 'Luso', 'Cid', 'Ewen'])
        self.assertEqual(found[1], dict(look, name=''))
        self.assertEqual(found[2], dict(ewen, name='Ewen'))
        self.assertEqual(characters.pack_characters(found), data)


class MissionsTest(unittest.TestCase):
    def test_missions_both_ways(self):
        grounded = {'name': '', 'battle': 10, 'battle_script': 0, 'event_before': 121, 'event_after': 120, 'type': 1,
                    'group': 0, 'rank': 21, 'story_progress': 470, 'flag': 0, 'requirement_index': 0,
                    'requirement_value': 0, 'month': 'skyfrost', 'day': 0, 'listing_days': 0, 'required_ability': 0, 'days': 0,
                    'retry_delay_days': 0, 'repeat_delay_days': 254, 'information_fee': 4, 'required_item_1': 3,
                    'required_item_1_count': 1, 'required_item_2': 0, 'required_item_2_count': 0, 'negotiation': 0,
                    'aptitude': 0, 'teamwork': 0, 'adaptability': 0, 'map_marker': 12, 'location': 61, 'map': 1601,
                    'palette_variant': 1, 'result_unlock': 255, 'dispatch': 0, 'quest_type': 6, 'dispatch_favored_job': 0, 'reward_gil': 4780, 'reward_ap': 8,
                    'reward_negotiation': 1, 'reward_aptitude': 0, 'reward_teamwork': 0, 'reward_adaptability': 2,
                    'reward_cp': 42, 'result_flag': 0, 'reward_exp': 60, 'report_order': 290,
                    'on_success_1_flag': 644, 'on_success_1': 0, 'on_success_1_change': 'set', 'on_success_1_value': 0,
                    'on_failure_1_flag': 0, 'on_failure_1': 489, 'on_failure_1_change': 'add', 'on_failure_1_value': 1,
                    'regions': ['in_report', 'targ', 'retry_on_defeat?'], 'rewards': [{'item': 607, 'count': 2}, {'item': 0, 'count': 0},
                                                                        {'item': 585, 'count': 63}],
                    'report': 290, 'report_lines': ['east', 'southwest']}
        info, data = missions.pack_mission(grounded)
        self.assertEqual((len(info), len(data)), (8, 100))
        self.assertEqual(data[0x22:0x24], struct.pack('<H', 1601))
        self.assertEqual(data[0x34:0x3a], struct.pack('<HHBB', 644, 0, 0, 0))
        self.assertEqual(data[0x40:0x46], struct.pack('<HHBB', 0, 489, 1, 1))
        grid = missions.pack_report(grounded)
        self.assertEqual(grid, bytes([9, 14, 0b100001, 0]))  # place 290: column 9, row 14
        unplaced = bytes([255, 255, 0, 0])
        sysdata = [b''] * 10 + [bytes(8) + info, bytes(100) + data] + [b''] * 3 + [unplaced + grid]
        found = missions.read_missions(sysdata, ['', 'Grounded!'])
        self.assertEqual(found[1], dict(grounded, name='Grounded!'))
        self.assertEqual(found[0]['rewards'], [])
        self.assertEqual((found[0]['report'], found[0]['report_lines']), (0, []))
        self.assertNotIn('on_success_1_flag', found[0])
        self.assertEqual(missions.pack_missions(found), (bytes(8) + info, bytes(100) + data))
        self.assertEqual(missions.pack_report_grid(found), unplaced + grid)

    def test_battles_both_ways(self):
        ed = {'name': 'Genius Ed', 'character': 0, 'job': 31, 'level_min': 19, 'level_max': 24, 'name_entry': 2,
              'title_entry': 0, 'help_entry': 0x9503, 'x': 4, 'y': 7, 'facing': 2, 'ai': 255, 'second_set': 15,
              'reaction': 822, 'passive': 863, 'x32': 5, 'x33': 10, 'flags': ['strong', 'reserve'],
              'flags_2': ['cannot_fall'], 'abilities': [190, 0, 241], 'second_abilities': [92], 'items': [265, 374],
              'loot': [5, 14, 28, 42, 59, 67]}
        fight = {'law': 23, 'party_limit': 5, 'player_facing': 2, 'player_places': [[1, 6], None, [2, 5]],
                 'spawn_places': [None, [6, 9]], 'objects': [{'kind': 1, 'x': 3, 'y': 4, 'value': 25}], 'units': [ed]}
        header, units = battles.pack_battle(fight)
        self.assertEqual((len(header), len(units)), (68, 60))
        self.assertEqual(header[4:10], bytes([1, 6, 255, 255, 2, 5]))
        self.assertEqual(header[0x1c:0x24], bytes([255, 255, 6, 9, 255, 255, 255, 255]))
        self.assertEqual(header[0x24:0x2c], bytes([1, 3, 4, 25, 0, 0, 0, 0]))
        self.assertEqual(units[0x3a:0x3c], bytes([0b101, 0b10]))
        found = battles.read_battles([header, units, header[:1] + bytes([2]) + header[2:], units], ['', '', 'Genius Ed'])
        self.assertEqual(found[0], fight)
        self.assertEqual(found[1]['unit_count'], 2)
        self.assertEqual(battles.pack_battles(found), [header, units, header[:1] + bytes([2]) + header[2:], units])


class FieldsTest(unittest.TestCase):
    def test_notes_name_fields_of_the_readers(self):
        notes = json.loads((Path(jobs.__file__).parent / 'fields.json').read_text())
        self.assertEqual(notes['schema'], 'ffta2-fields-1')
        self.assertIn('job_requirement', notes['jobs'])
        self.assertIn('flags:full_unit', notes['jobs'])
        self.assertEqual(jobs.FLAGS[5], 'full_unit')
        for key in notes['jobs']:
            if key.startswith('x'):
                self.assertIn(key, jobs.UNKNOWN)
        for key in notes['abilities']:
            if key.startswith('animation.'):
                self.assertIn(key.split('.')[1], abilities.ANIMATION_FIELDS)
        fields = {name for name, _ in missions.INFO.fields + missions.DATA.fields} | {'regions', 'rewards', 'report', 'report_lines'}
        for key in notes['missions']:
            self.assertIn(key.split(':')[0], fields)


def event_file(commands):
    """An event: header; at 0x10 a program table with one entry, the program (End) and fill; at 0x18 a script table
    with one entry, then the commands of the script."""
    body = b''.join(struct.pack('<H', events.NAMES[name]) + args for name, args in commands)
    return struct.pack('<4I', 16, 16, 16, 0x18) + struct.pack('<I', 4) + struct.pack('<H', 0x1e) + b'\xff\xff' + struct.pack('<I', 4) + body


class EventsTest(unittest.TestCase):
    def test_opcodes(self):
        self.assertEqual(len(events.OPCODES), 185)
        self.assertEqual(events.OPCODES[0x20], {'length': 5, 'name': 'WriteSaveFlag', 'operands': '[2]u16; [4]u8'})
        self.assertEqual(events.OPCODES[0x1e]['length'], 2)

    def test_event_both_ways(self):
        # The program (0x10 + 8) ends at once; the script writes flags, sets a story point, branches over a
        # command and ends; the fill after End is kept as data.
        d = event_file([('WriteSaveFlag', struct.pack('<HB', 644, 1)), ('SetSavedEventState', struct.pack('<H', 380)),
                        ('BranchOnSaveFlag', struct.pack('<Hh', 0x8000 | 140, 5)), ('WriteSaveFlag', struct.pack('<HB', 58, 0)),
                        ('SetOrClearEntryMapping', struct.pack('<BH', 255, 7)), ('End', b'')]) + b'\xff\xff'
        e = events.read_event(d)
        self.assertEqual([c[1] for c in e['commands']], ['End', 'WriteSaveFlag', 'SetSavedEventState', 'BranchOnSaveFlag',
                                                         'WriteSaveFlag', 'SetOrClearEntryMapping', 'End'])
        self.assertEqual(e['data'], [[0x16, 'ffff'], [len(d) - 2, 'ffff']])
        self.assertEqual(events.pack_event(e), d)
        s = events.summary(e)
        self.assertEqual(s['writes_flags'], [[644, 1], [58, 0]])
        self.assertEqual(s['tests_flags'], [[140, 1]])
        self.assertEqual((s['story_points'], s['quests']), ([380], [7]))

    def test_branch_target_is_followed(self):
        # The script jumps over 6 bytes of data to a WriteSaveFlag; the data is not read as commands.
        d = event_file([('JumpRelative', struct.pack('<hH', 6, 0))]) + bytes(6) + struct.pack('<HHB', 0x20, 70, 1) + struct.pack('<H', 0x1e)
        e = events.read_event(d)
        self.assertEqual([c[1] for c in e['commands']], ['End', 'JumpRelative', 'WriteSaveFlag', 'End'])
        self.assertEqual(events.pack_event(e), d)


class QuestLinksTest(unittest.TestCase):
    def test_what_provides_a_mission(self):
        found = {1: {'event_after': 30, 'on_success_1_flag': 644, 'on_success_1': 489},
                 2: {'flag': 737}, 3: {'flag': 644}, 4: {'requirement_index': 489, 'requirement_value': 1},
                 5: {'story_progress': 370}, 6: {'flag': 58}, 52: {}}
        summaries = {30: {'writes_flags': [[58, 1]], 'story_points': [380], 'quests': []},
                     31: {'writes_flags': [], 'story_points': [400], 'quests': [52]}}
        links = quest_links.quest_links(found, summaries)
        self.assertEqual(links[2], [{'mission': 1, 'by': 'done', 'flag': 737}])
        self.assertEqual(links[3], [{'mission': 1, 'by': 'on_success', 'flag': 644}])
        self.assertEqual(links[4], [{'mission': 1, 'by': 'on_success', 'counter': 489}])
        self.assertEqual(links[5], [{'mission': 1, 'by': 'event', 'event': 30, 'story_point': 380}])
        self.assertEqual(links[6], [{'mission': 1, 'by': 'event', 'event': 30, 'flag': 58}])
        self.assertEqual(quest_links.event_missions(found, summaries)[31], [52])


class ViewerTest(unittest.TestCase):
    def test_table_rows_carry_their_number(self):
        # A click on a row picks the record by data-n; an empty data-n makes rows unselectable.
        viewer = (Path(jobs.__file__).parents[1] / 'viewer' / 'index.html').read_text()
        self.assertIn('<tr data-n="${n}"', viewer)
        self.assertIn('this.pick(tr.dataset.n)', viewer)
        self.assertIn('this.table().picked = n', viewer)

    def test_report_cells_pick_missions(self):
        # The Quest Report grid has 400 places; a click on a cell picks its mission like a table row.
        viewer = (Path(jobs.__file__).parents[1] / 'viewer' / 'index.html').read_text()
        self.assertIn('new Array(400)', viewer)
        self.assertIn('cells[m.report - 1] = n', viewer)
        self.assertIn("c.addEventListener('click', () => this.pick(c.dataset.n))", viewer)
        self.assertIn("this.folder.get('data/quest-report.png')", viewer)


class OthersTest(unittest.TestCase):
    """Laws, bazaar, auctions, rumors and notices, clan, world map and statuses: read and packed back."""

    def test_bazaar(self):
        recipes = bytearray(8 * 20)
        struct.pack_into('<4H', recipes, 8 * 15, 476, 573, 596, 0)
        groups = bytearray(44 * 2)
        struct.pack_into('<HHHBBHBB', groups, 44, 0, 2, 15, 1, 0, 305, 2, 0)
        groups[44 + 0x2b] = 5
        found = bazaar.read_groups(bytes(groups))
        self.assertEqual(found[1], {'name': '', 'progress': 0, 'flag': 2, 'order': 5,
                                    'recipes': [{'item': 15, 'grade': 'E'}, {'item': 305, 'grade': 'D'}]})
        self.assertEqual(bazaar.pack_groups(found), bytes(groups))
        self.assertEqual(bazaar.read_recipes(bytes(recipes))[15]['ingredients'], [476, 573, 596])
        self.assertEqual(bazaar.pack_recipes(bazaar.read_recipes(bytes(recipes)), 20), bytes(recipes))

    def test_auction(self):
        files = [bytearray(n) for n in (28 * 3, 48 * 2, 4 * 2, 4 * 2, 4 * 2, 16 * 2, 32 * 2, 32 * 2)]
        struct.pack_into('<HBBBBBBH', files[0], 28, 500, 0, 1, 1, 2, 14, 0, 900)
        files[0][28 + 10:28 + 12] = bytes([30, 100])
        files[0][28 + 18] = 2
        files[1][48 + 0x0d] = 35
        struct.pack_into('<BBHHBB', files[5], 16, 2, 0, 370, 20, 4, 6)
        struct.pack_into('<BBH', files[2], 4, 20, 8, 312)
        sysdata = [b''] * 27 + [bytes(f) for f in files]
        found = auction.read_auction(sysdata)
        self.assertEqual(found['areas'][1]['ticks'], [{'percent': 30, 'bonus_rank': 2}, {'percent': 100, 'bonus_rank': 0}])
        self.assertEqual((found['milestones'][1]['reward'], found['houses'][1]['progress']), ('item', 370))
        self.assertEqual(auction.pack_auction(found), [bytes(f) for f in files])

    def test_notices_and_rumors(self):
        rumor = struct.pack('<HHBBHHBB', 391, 511, 1, 0, 170, 0, 0, 8)
        notice = struct.pack('<HHBBHHBBBBBB', 923, 628, 3, 0x41 | 0x02, 0, 0, 0, 7, 0, 0, 0, 0)
        found = notices.read_notices(notice)
        self.assertEqual((found[0]['pubs'], found[0]['keeps_done']), ([3, 7], True))
        self.assertEqual(notices.pack_notices(found), notice)
        self.assertEqual(notices.pack_rumors(notices.read_rumors(rumor)), rumor)

    def test_clan_laws_worldmap_statuses(self):
        title = bytes([2, 2, 50, 0, 210, 0, 32, 0, 5, 5, 5, 1, 4, 2, 3, 0, 4, 1, 4, 0])
        titles = clan.read_titles(title)
        self.assertEqual((titles[0]['aptitude_change'], titles[0]['aptitude_value']), ('subtract', 3))
        self.assertEqual(clan.pack_titles(titles), title)
        answers = struct.pack('<BbbbbB5H', 220, 2, 2, 2, 3, 0, 1820, 1825, 0, 0, 0)
        self.assertEqual(clan.read_answers(answers)[0]['flags'], [1820, 1825])
        self.assertEqual(clan.pack_answers(clan.read_answers(answers)), answers)
        bonus = struct.pack('<4H', 1, 2, 412, 0)
        self.assertEqual(laws.pack_bonus_items(laws.read_bonus_items(bonus)), bonus)
        self.assertEqual(laws.read_laws(['-', 'Fire'], {7: {'law': 1}})[1]['battles'], [7])
        self.assertEqual(laws.read_laws(['-', 'Fire'], {})[1]['checked'], 'effect')
        self.assertEqual(sorted(laws.RULES), list(range(1, 72)))
        self.assertFalse(laws.rules_match(b'other'))
        area = bytes([0, 1, 2, 30, 1, 1, 0, 0]) * 2
        node = bytearray(24 * 3)
        struct.pack_into('<BBBBBBHHBB', node, 24, 0, 0, 0, 1, 10, 0, 130, 0, 0, 11)
        node[24 * 2 + 0x15] = 7
        areas = worldmap.read_areas(area)
        found = worldmap.read_locations(bytes(node), areas=areas)
        self.assertEqual((found[1]['area'], found[2]['menu']), (1, ['shop', 'pub', 'auction_house']))
        self.assertEqual(worldmap.pack_locations(found), bytes(node))
        status = struct.pack('<BBHHBB', 0, 1, 0, 0, 0x81, 3)
        self.assertEqual(statuses.pack_statuses(statuses.read_statuses(status)), status)
        bits = (0b0110).to_bytes(20, 'little') * 181
        effects, reactions = statuses.read_bits(bits)
        self.assertEqual((effects[0]['works_on'], effects[0]['removes'], reactions[822]['clears']), ([1], [0], [0]))
        self.assertEqual(statuses.pack_bits(effects, reactions), bits)

    def test_worldmap_routes_and_pictures(self):
        routes = struct.pack('<ii', 3, 2) + struct.pack('<6h', 10, 20, 30, 40, 50, 60) + struct.pack('<8h', 0, 1, 0, 1, 1, 2, 2, 4)
        routes += struct.pack('<10h', 10, 20, 30, 40, 30, 40, 40, 50, 50, 60)
        found = worldmap.read_routes(routes)
        self.assertEqual(found['routes'][1], {'ends': [1, 2], 'path': [[30, 40], [40, 50], [50, 60]]})
        self.assertEqual(worldmap.pack_routes(found), routes)
        hidden = struct.pack('<4h', 3, 5, 1, 2) + bytes([0x21, 0x43])
        self.assertEqual(worldmap.read_hidden_picture(hidden), (6, 5, 2, 2, bytes([1, 2, 3, 4])))
        self.assertIsNone(worldmap.read_hidden_picture(hidden + b'\0'))
        tex = struct.pack('<hhbBhi', 2, 2, 1, 0, 4, 2) + bytes(4) + bytes([0x10, 0x00]) + struct.pack('<2H', 0, 31)
        self.assertEqual(worldmap.read_area_picture(tex), (2, 2, bytes([0, 1, 0, 0]), [(0, 0, 0), (255, 0, 0)]))
        record = struct.pack('<HHII', 32, 48, 0, 0x600) + bytes(4) + bytes([7] * 0x600) + struct.pack('<256H', *([0] * 7 + [0x7c00] + [0] * 248))
        width, height, pixels, colors = worldmap.read_node_pictures(record)[0]
        self.assertEqual((width, height, pixels[0], colors[7]), (32, 48, 7, (0, 0, 255)))
        self.assertTrue(png.rgba(1, 1, b'\1\2\3\4').startswith(b'\x89PNG'))


if __name__ == '__main__':
    unittest.main()
