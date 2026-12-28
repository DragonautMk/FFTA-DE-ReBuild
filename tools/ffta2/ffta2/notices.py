"""FFTA2 rumors and notices of the pubs: when each is offered (sysdata files 13 and 14).

Rumor N (file 13, 128 entries of 12 bytes) is entry N of text/<lang>/rumors.json, titled by strings/08; notice N
(file 14, 128 entries of 16 bytes) is entry N of notices.json, titled by strings/10. Reading rumor N sets save
flag 388 + N (`read_flag`), notice N flag 516 + N. A rumor is offered from story point `story_progress` on, when
byte counter `requirement_index` reaches `requirement_value`, and can set a byte counter when read
(`sets_index`, `sets_value`); `category` sorts the list (15: an unused entry). A notice needs, besides,
save flag `flag` (736 + N: mission N is done; 516 + N: notice N was read), a `month` and `day`, and is shown
only at the `pubs` set (none: at all of them); `category` sorts the notices and picks their picture, and
`keeps_done` keeps a notice marked as read. A mission's `result_unlock` puts notice N on the board.

The layout follows itsporkchopper's FFTA2 decompilation (ffta2-decomp-public, CC0): MenuTextContentRecord and
MenuMessageImageRecord; the requirement names are those of missions.json.
"""
from ffta2 import abilities
from ffta2.records import Layout

SYSDATA = abilities.SYSDATA
RUMOR_FILE, NOTICE_FILE = 13, 14
RUMOR_TITLES, NOTICE_TITLES = 8, 10
RUMOR_FLAG, NOTICE_FLAG = 0x184, 0x204
# The world map places of the six pubs, in the order of the bits of `pubs` (strings/05).
PUBS = [3, 7, 33, 60, 68, 118]

RUMOR = Layout([('read_flag', 'H'), ('sets_index', 'H'), ('sets_value', 'B'), ('x05', 'B'),
                ('story_progress', 'H'), ('requirement_index', 'H'), ('requirement_value', 'B'), ('category', 'B')])
NOTICE = Layout([('flag', 'H'), ('read_flag', 'H'), ('category', 'B'), ('bits', 'B'), ('story_progress', 'H'),
                 ('requirement_index', 'H'), ('requirement_value', 'B'), ('month', 'B'), ('day', 'B'),
                 ('x0d', 'B'), ('x0e', 'B'), ('x0f', 'B')])
assert RUMOR.size == 12 and NOTICE.size == 16


def read_rumors(data, titles=()):
    return {n: dict({'title': titles[n] if n < len(titles) else ''}, **RUMOR.read(data, n * RUMOR.size))
            for n in range(len(data) // RUMOR.size)}


def pack_rumors(rumors):
    return b''.join(RUMOR.pack(rumors[n]) for n in sorted(rumors))


def read_notices(data, titles=()):
    out = {}
    for n in range(len(data) // NOTICE.size):
        v = NOTICE.read(data, n * NOTICE.size)
        bits = v.pop('bits')
        v['pubs'] = [PUBS[b] for b in range(6) if bits >> b & 1]
        v['keeps_done'] = bool(bits & 0x40)
        if bits & 0x80:
            v['bit_7'] = True
        out[n] = dict({'title': titles[n] if n < len(titles) else ''}, **v)
    return out


def pack_notices(notices):
    out = b''
    for n in sorted(notices):
        v = dict(notices[n])
        v['bits'] = (sum(1 << PUBS.index(p) for p in v['pubs']) | (0x40 if v['keeps_done'] else 0)
                     | (0x80 if v.get('bit_7') else 0))
        out += NOTICE.pack(v)
    return out
