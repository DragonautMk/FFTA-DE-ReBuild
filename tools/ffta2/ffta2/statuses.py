"""FFTA2 statuses (sysdata file 21) and which statuses effects and reactions work with (file 20).

Status N (73 entries of 8 bytes) is named by strings/12: the `icon` over the unit (0 for none), the `palette`
effect (1 Stone, 2 Charm, 3 Poison, 4 Confuse), a `sprite` shown instead of the unit's (100: Toad), the unit's
`pose` (65535 for none), the `speed` of its animation (1 Haste, 2 Slow), whether it is `timed`, and the
per-unit `counter` that counts it down (255 for none). File 20 holds 209 entries of 80 bit pairs, one pair per
status (and 7 more): entries 0 to 179 are the effects of abilities.json (`works_on`: statuses a target may
have for the effect to work; `removes`: statuses it takes away; pair 75 `harmful`), entries 180 to 208 the
reactions 822 to 850 (`allowed_with`: statuses with which the reaction may fire; `clears`: statuses it ends).

After itsporkchopper's FFTA2 decompilation (ffta2-decomp-public, CC0): UnitFlagRecord and SystemDataBitRecord.
"""
import struct

from ffta2 import abilities

SYSDATA = abilities.SYSDATA
BITS_FILE, STATUS_FILE = 20, 21
NAME_TABLE = 12
EFFECTS, FIRST_REACTION = 180, 822
PAIRS = 80
HARMFUL = 75  # pair 75 of an effect: it harms the target (the law program's test, e.g. Harming Humes)


def read_statuses(data, names=()):
    out = {}
    for n in range(len(data) // 8):
        icon, palette, sprite, pose, bits, counter = struct.unpack_from('<BBHHBB', data, n * 8)
        out[n] = {'name': names[n] if n < len(names) else '', 'icon': icon, 'palette': palette, 'sprite': sprite,
                  'pose': pose, 'speed': bits & 0x7f, 'timed': bool(bits & 0x80), 'counter': counter}
    return out


def pack_statuses(statuses):
    return b''.join(struct.pack('<BBHHBB', s['icon'], s['palette'], s['sprite'], s['pose'],
                                s['speed'] | (0x80 if s['timed'] else 0), s['counter']) for _, s in sorted(statuses.items()))


def read_bits(data):
    """(effects, reactions): per effect operation and per reaction ability, the statuses of each half of the pairs."""
    effects, reactions = {}, {}
    for k in range(len(data) // 20):
        value = int.from_bytes(data[k * 20:(k + 1) * 20], 'little')
        first = [p for p in range(PAIRS) if value >> 2 * p & 1]
        second = [p for p in range(PAIRS) if value >> 2 * p + 1 & 1]
        if k < EFFECTS:
            effects[k] = {'effect': abilities.term('effect', k), 'works_on': first, 'removes': second}
        else:
            reactions[FIRST_REACTION + k - EFFECTS] = {'allowed_with': first, 'clears': second}
    return effects, reactions


def pack_bits(effects, reactions):
    out = b''
    for record in [effects[k] for k in sorted(effects)] + [reactions[k] for k in sorted(reactions)]:
        first, second = (record['works_on'], record['removes']) if 'works_on' in record else (record['allowed_with'], record['clears'])
        value = sum(1 << 2 * p for p in first) | sum(1 << 2 * p + 1 for p in second)
        out += value.to_bytes(20, 'little')
    return out
