"""FFTA2 texts: the character set, the markup, and the two file formats.

One byte is one character. Bytes C0 to CF are commands followed by one value. A string ends with 00, unless it
ends with the command C1, whose value 00 ends it too. The markup follows FFTA's (`ffta-text-1`) where the
command does the same: `{wait}{clear}` ends a message, `{more}{clear}` separates its pages.

The character set is the one of Rurusachi's ffta2-editor (MIT License, Copyright (c) 2025 Rurusachi), checked on
the 132,792 texts of the European ROM: none uses a byte outside it.
"""
import re
import struct

CHARACTERS = (
    ' ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz'
    'ÀÁÂÄÆÇÈÉÊËÌÍÎÏÑÒÓÔÖŒÙÚÛÜßàáâäæçèéêëìíîïñòóôöœùúûü'
    '0123456789~`!?#%^&*/_+=,.;:¥\'"„()[]{}|-ー—«»·¡¿°'
)
# Bytes 01 to 95 are the characters above; then these glyphs, which have no character of their own.
GLYPHS = {0x96: '{square_left}', 0x97: '{square_right}', 0x98: '♪', 0x99: '↓', 0x9A: '←', 0x9B: '↑', 0x9C: '→',
          0x9D: '™', 0x9E: '®', 0x9F: '©', 0xA0: '{small2}', 0xA1: '{small3}', 0xA2: '{small4}', 0xA3: '{small5}',
          0xA4: '<', 0xA5: '>', 0xA6: '≠', 0xA7: '≤', 0xA8: '≥'}
# Commands by what they do, named as in FFTA where they do the same; the others are written by number, such as
# {ce:02}. A value of 0 is left out. Values are decimal, except those of commands written by number.
COMMANDS = {0xC1: 'clear', 0xC2: 'wait', 0xC3: 'more', 0xC7: 'choice', 0xC8: 'option', 0xC9: 'hold',
            0xCA: 'insert', 0xCB: 'icon', 0xCD: 'skip'}
NAMES = {v: k for k, v in COMMANDS.items()}
DECIMAL = {'insert', 'icon', 'choice', 'skip'}

# What the values of {insert:N} and {icon:N} show, and what the unnamed commands seem to do: read from the texts
# that use them (in English). A '?' marks a guess.
MEANINGS = {
    'insert': {
        0: "hero's name", 1: 'clan name', 2: 'unit that must be in the party', 3: 'job or race that must be in the party?',
        4: 'item', 5: 'how many', 6: 'item', 7: 'how many', 12: 'quest fee (gil)', 13: 'winner (clan)',
        14: 'clan points', 15: 'auction lot or region?', 17: 'quest name', 19: 'price (gil)', 20: 'item given',
        21: 'item obtained', 24: 'job', 25: 'gil', 26: 'how many', 27: 'round', 29: 'number', 31: 'clan points (CP)',
        32: 'what was mastered?', 33: 'reward', 34: 'ability', 37: 'days', 40: 'unit name', 45: 'status effect?',
    },
    'icon': {
        2: 'Control Pad', 4: 'A button', 5: 'B button', 6: 'X button?', 7: 'Y button?', 8: 'L button?', 9: 'R button?',
        10: 'item', 12: '1-coin token', 13: '2-coin token', 14: '3-coin token', 15: '5-coin token', 17: 'Fire',
        18: 'Wind', 19: 'Earth', 20: 'Water', 21: 'Ice', 22: 'Lightning', 23: 'Holy', 24: 'Dark', 25: 'saving',
    },
    'commands': {
        'hold': 'leave the box until the game closes it (quest texts, "Loading data.")',
        'skip': 'move right by this many pixels, to line up columns',
        'ce': "speaker's expression? 0 to 3 at the start of a page, changing with the mood of the line",
        'c6': 'pause? (ff, in a diary)',
    },
}

DECODE = {i + 1: c for i, c in enumerate(CHARACTERS)}
DECODE.update(GLYPHS)
DECODE[0x8A], DECODE[0x8B] = '{lbrace}', '{rbrace}'   # the braces would read as markup
ENCODE = {v: k for k, v in DECODE.items()}
TOKEN = re.compile(r'\{([a-z_0-9]+)(?::([0-9a-f]+))?\}|\n|.', re.S)


def decode(data):
    """Markup of a string's bytes."""
    out, i = [], 0
    while i < len(data):
        b = data[i]
        if b >= 0xC0:
            value = data[i + 1] if i + 1 < len(data) else 0
            i += 2
            if b == 0xC0 and value == 0:
                out.append('\n')
                continue
            name = COMMANDS.get(b, 'c%x' % (b & 0xF))
            if name in DECIMAL:
                out.append('{%s:%d}' % (name, value) if value else '{%s}' % name)
            else:
                out.append('{%s:%02x}' % (name, value) if value else '{%s}' % name)
            continue
        i += 1
        if b == 0 and i == len(data):
            break
        if b not in DECODE:
            out.append('{x%02x}' % b)
            continue
        out.append(DECODE[b])
    return ''.join(out)


def encode(text):
    """Bytes of a string's markup, with its end."""
    out = bytearray()
    last_command = False
    for m in TOKEN.finditer(text):
        token, name, value = m.group(0), m.group(1), m.group(2)
        last_command = False
        if token == '\n':
            out += b'\xc0\x00'
            last_command = True
        elif token in ENCODE:
            out.append(ENCODE[token])
        elif name and name.startswith('x') and len(name) == 3:
            out.append(int(name[1:], 16))
        elif name in NAMES or (name and re.fullmatch('c[0-9a-f]', name)):
            code = NAMES[name] if name in NAMES else 0xC0 + int(name[1:], 16)
            base = 10 if name in DECIMAL else 16
            out += bytes([code, int(value, base) if value else 0])
            last_command = code == 0xC1
        else:
            raise ValueError('cannot write %r' % token)
    if not last_command:
        out.append(0)
    return bytes(out)


def lines_of(text):
    """Lines the box needs: the most of any page, counting each answer of a choice after the first."""
    pages = re.split(r'\{(?:more|wait)\}\{clear\}', text)
    best = 0
    for page in pages:
        if not page:
            continue
        n = page.count('\n') + 1 + max(0, page.count('{option}') - 1)
        best = max(best, n)
    return best


# Texts in the ROM: one .idx/.pak pair per language and kind; the number is the language.
LOCALES = ['en', 'de', 'es', 'fr']
PACKS = {
    'strings': ('system/rom/JD_message_rom_%d.idx', 'system/rom/JD_message_%d.pak'),
    'quests': ('system/rom/JH_questtext_rom_%d.idx', 'system/rom/JH_questtext_%d.pak'),
    'rumors': ('system/rom/JH_uwasatext_rom_%d.idx', 'system/rom/JH_uwasatext_%d.pak'),
    'notices': ('system/rom/JH_freepapermes_rom_%d.idx', 'system/rom/JH_freepapermes_%d.pak'),
    'events': ('event/rom/ev_msg%d_rom.idx', 'event/rom/ev_msg%d.pak'),
}
SINGLE = {'quests', 'rumors', 'notices'}   # one text per file
# What the tables of JD_message hold, as ffta2-editor names them; '' where it does not know.
STRING_TABLES = [
    'Character names', 'Job names', 'Ability set names', 'Ability names', 'Region names', 'Location names',
    'Quest names', 'Clan titles and auction text', 'Rumor titles', 'Menu texts', 'Notice titles', 'Item names',
    'Status names', 'Clan names', 'Law names', 'Clan privilege names', 'Auction menu texts', 'Quest menu texts',
    'Item types and effects', 'Keyboard 1', 'Keyboard 2', 'Keyboard 3', '', '', 'Bazaar texts', '', '', '', '', '',
    'Ability set descriptions', 'Ability descriptions', 'Region descriptions', 'Location descriptions', '',
    'Quest descriptions (short)', '', 'Battle texts', 'Job descriptions', 'Item descriptions', 'Ally death texts',
    'Status descriptions', 'Law descriptions', 'Clan privilege descriptions', 'Auction house texts', 'Pub texts',
    '', 'Ability help texts', 'Unit dismissal and intro texts', 'New notice texts', 'Shop texts',
    'Opportunity texts', 'Menu texts and job requirements', 'Bazaar category descriptions', 'Clan descriptions',
]


def table_json(locale, table, title, items):
    """ffta2-text-1 of a list of (text, lines): the lines are kept where they differ from what the text needs."""
    value = {'schema': 'ffta2-text-1', 'locale': locale, 'table': table}
    if title:
        value['title'] = title
    has_lines = any(lines for _, lines in items)
    value['entries'] = {'%04d' % k: t for k, (t, _) in enumerate(items)}
    if not has_lines:
        value['box_lines'] = False
    odd = {'%04d' % k: lines for k, (t, lines) in enumerate(items) if has_lines and lines != max(1, lines_of(t))}
    if odd:
        value['lines'] = odd
    return value


def index_entry(title, texts):
    """What the viewer lists for a table: its title, or else its first words."""
    entry = {'entries': len(texts)}
    if title:
        entry['title'] = title
    plain = [re.sub(r'\{[^}]*\}|\n', ' ', t).strip() for t in texts]
    words = next((p for p in plain if len(p) > 3 and not set(p) <= {'A', ' '}), '')
    if words:
        entry['first'] = ' '.join(words.split())[:60]
    return entry


def read_table(data):
    """[(text, lines)] of a table: u16 count, then per entry u32 length, u32 offset, u16 lines."""
    count = struct.unpack_from('<H', data, 0)[0]
    out = []
    for k in range(count):
        length, offset, lines = struct.unpack_from('<IIH', data, 2 + 10 * k)
        out.append((decode(data[offset:offset + length]), lines))
    return out


def read_single(data):
    """(text, lines, head) of a one-text file: u16, u16, u32 length, u32, u16 lines, then the text."""
    a, b, length, c, lines = struct.unpack_from('<HHIIH', data, 0)
    return decode(data[14:14 + length]), lines, [a, b, c]


def raw_strings(data, single=False):
    """The bytes of each string, for checking that decode and encode give them back."""
    if single:
        return [data[14:14 + struct.unpack_from('<I', data, 4)[0]]]
    count = struct.unpack_from('<H', data, 0)[0]
    out = []
    for k in range(count):
        length, offset, _ = struct.unpack_from('<IIH', data, 2 + 10 * k)
        out.append(data[offset:offset + length])
    return out
