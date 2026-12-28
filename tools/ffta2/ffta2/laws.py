"""FFTA2 laws and the items for keeping them (sysdata file 45).

There is no table of laws: a battle's `law` (battles.json) is the law's number, named by strings/14 and
described by strings/42; what it forbids is checked by the battle program battle/low/low000.sbn. When a battle
starts, save flag 1620 + N (`seen_flag`) is set. Each quest finished without breaking a law raises a streak
(up to 3, back to 0 on breaking one) and gives that many `bonus_items`: file 45 holds 50 entries of up to three
items, entry k for slot 1 to 3; the first 10, 20, 30, 40 or 50 entries are used as the story goes on (story
points above 200, 400, 680 and 1030), in order and then at random.

After itsporkchopper's FFTA2 decompilation (ffta2-decomp-public, CC0): ItemRewardSelectionRecord,
docs/mechanics/law.md.
"""
import struct

from ffta2 import abilities

SYSDATA = abilities.SYSDATA
BONUS_FILE = 45
NAME_TABLE, DESCRIPTION_TABLE = 14, 42
SEEN_FLAG = 0x654
POOL_STEPS = [200, 400, 680, 1030]


def read_laws(names, battles):
    """{law: {name, seen_flag, battles}} for each name of strings/14, with the battles that have it."""
    used = {}
    for n, b in battles.items():
        used.setdefault(b['law'], []).append(n)
    return {k: {'name': name, 'seen_flag': SEEN_FLAG + k, 'battles': used.get(k, [])} for k, name in enumerate(names)}


def read_bonus_items(data):
    out = {}
    for k in range(len(data) // 8):
        *items, x06 = struct.unpack_from('<4H', data, k * 8)
        out[k] = {'items': items}
        if x06:
            out[k]['x06'] = x06
    return out


def pack_bonus_items(entries):
    return b''.join(struct.pack('<4H', *entries[k]['items'], entries[k].get('x06', 0)) for k in sorted(entries))
