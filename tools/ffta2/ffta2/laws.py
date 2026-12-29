"""FFTA2 laws and the items for keeping them (sysdata file 45).

There is no table of laws: a battle's `law` (battles.json) is the law's number, named by strings/14 and
described by strings/42; what it forbids is checked by the battle program battle/low/low000.sbn. When a battle
starts, save flag 1620 + N (`seen_flag`) is set. Each quest finished without breaking a law raises a streak
(up to 3, back to 0 on breaking one) and gives that many `bonus_items`: file 45 holds 50 entries of up to three
items, entry k for slot 1 to 3; the first 10, 20, 30, 40 or 50 entries are used as the story goes on (story
points above 200, 400, 680 and 1030), in order and then at random.

What breaks each law (RULES) was read by hand from low000.sbn of the European ROM (LOW_PROGRAM_SHA1) with the
decompilation's ScriptVm tools; the program holds no tables, only code. The game reads the current law from
saved byte 370 and calls the program at fixed points (`checked`): `effect` after each effect of an action that
lands on a unit (and after a knockback), `turn_end` at the end of each unit's turn, `opportunity_command`,
`reaction`, `knockback` and `miss`. Only the player's units can break a law (not enemies, nor guests other
than Cid), except where a rule names the target. Breaking one is shown at the end of the turn, once a battle:
the judge's protection, the clan privilege and the bonus items are lost. Terms: "the attack" is ability 799
(Attack), whose element is the weapon's; "harms" means the effect is marked harmful (sysdata 20 pair 75,
statuses.json `harmful`); "cost" is the MP paid.

After itsporkchopper's FFTA2 decompilation (ffta2-decomp-public, CC0): ItemRewardSelectionRecord,
docs/mechanics/law.md, docs/formats/scriptvm.md.
"""
import hashlib
import struct

from ffta2 import abilities

SYSDATA = abilities.SYSDATA
BONUS_FILE = 45
NAME_TABLE, DESCRIPTION_TABLE = 14, 42
SEEN_FLAG = 0x654
POOL_STEPS = [200, 400, 680, 1030]
LOW_PROGRAM = 'battle/low/low000.sbn'
LOW_PROGRAM_SHA1 = 'fdf92a6329935575d67d6f5e97f3c3c38f82be75'

_E, _T = 'effect', 'turn_end'
_HARM = 'an effect that harms a target %s'
_ACTS = 'a %s acts with anything but the attack'
_DAMAGE = 'HP damage %s %d (MP damage does not count)'
_HP = "a player's unit is left with 1 to %d HP, by anyone's action or at the end of its turn"
RULES = {
    1: (_E, 'an effect of element fire lands (the attack: the weapon\'s element)'),
    2: (_E, 'an effect of element ice lands'),
    3: (_E, 'an effect of element lightning lands'),
    4: (_E, 'an effect of element fire, ice or lightning lands'),
    5: (_E, 'an effect without element lands: items and unarmed attacks too; with the privilege Non-Elemental Attacks, every action'),
    6: (_E, 'an effect with an element lands'),
    7: (_E, 'the attack with a weapon flagged bladed'),
    8: (_E, 'the attack with a weapon flagged piercing'),
    9: (_E, 'the attack with a weapon flagged blunt and not instrument_or_book'),
    10: (_E, 'the attack with a weapon flagged ranged'),
    11: (_E, 'the attack with a weapon flagged instrument_or_book'),
    12: (_E, _HARM % 'of a monster race (above 7)'),
    13: (_E, _HARM % 'of race hume'), 14: (_E, _HARM % 'of race bangaa'), 15: (_E, _HARM % 'of race nu mou'),
    16: (_E, _HARM % 'of race viera'), 17: (_E, _HARM % 'of race moogle'), 18: (_E, _HARM % 'of race seeq'),
    19: (_E, _HARM % 'of race gria'),
    20: (_E, _HARM % 'that is not female: by gender, not race, so monsters without a gender count'),
    21: (_E, _HARM % 'that is female (by job or character gender; female monsters too)'),
    22: (_E, _HARM % 'of the other gender than the actor'),
    23: (_E, _HARM % 'of a lower level than the actor'),
    24: (_E, 'the attack, if it cost no MP (an attack paid by Charged Attacks does not count)'),
    25: (_E, 'an ability 1 to 38 (the items Potion to Mirror Matter)'),
    26: (_E, 'an ability 649 to 661 (the Scions)'),
    27: ('opportunity_command', 'an opportunity command is chosen'),
    28: (_E, _ACTS % 'hume (checked even when nothing is hit)'), 29: (_E, _ACTS % 'bangaa'),
    30: (_E, _ACTS % 'nu mou'), 31: (_E, _ACTS % 'viera'), 32: (_E, _ACTS % 'moogle'),
    33: (_E, _ACTS % 'seeq (checked even when nothing is hit)'), 34: (_E, _ACTS % 'gria'),
    35: (_E, 'an effect lands on a unit next to the actor (per unit hit; revive abilities, menu 1, do not count)'),
    36: (_E, 'an effect lands on a unit neither next to the actor nor the actor (revive abilities do not count)'),
    37: (_E, 'the ability\'s area is above 1 (even if one unit is hit)'),
    38: (_E, 'an effect lands on the actor itself (Raise does not count)'),
    39: (_E, 'the ability\'s area_type is all_units'),
    40: (_E, 'an effect restores HP (or damage is absorbed)'),
    41: (_E, 'an effect restores MP (or MP damage is absorbed)'),
    42: (_E, 'a player\'s unit uses the same command as the unit that acted before it (enemies included)'),
    43: ('knockback', 'a player\'s unit knocks a unit back'),
    44: (_E, _HARM % 'from behind (the actor inside the target\'s rear 90 degrees)'),
    45: ('miss', 'an action of a player\'s unit misses'),
    46: (_E, 'a debuff lands during the turn (status ailments, stat downs; set by the effect program e_calc.sbn)'),
    47: (_E, 'a buff lands during the turn (set by e_calc.sbn)'),
    48: (_E, 'a buff or debuff lands during the turn'),
    49: (_E, 'a buff or debuff lands on a player\'s unit, by anyone'),
    50: (_E, 'gil or an item is stolen from a player\'s unit (or guest)'),
    51: ('reaction', 'a reaction ability of a player\'s unit fires'),
    52: (_E, _DAMAGE % ('below', 20)), 53: (_E, _DAMAGE % ('below', 50)), 54: (_E, _DAMAGE % ('below', 100)),
    55: (_E, _DAMAGE % ('above', 20)), 56: (_E, _DAMAGE % ('above', 50)), 57: (_E, _DAMAGE % ('above', 100)),
    58: (_E + ', ' + _T, _HP % 20), 59: (_E + ', ' + _T, _HP % 100), 60: (_E + ', ' + _T, _HP % 200),
    61: (_E, 'an ability costs 20 MP or more (not with Blood Price)'),
    62: (_E, 'an ability costs MP (not with Blood Price)'),
    63: (_E, 'an ability costs no MP, or is paid by Blood Price; items too; the attack does not count'),
    64: (_E, 'the actor\'s or the target\'s Smash gauge is 60 or more (any action, if one of them is the player\'s)'),
    65: (_T, 'a unit ends its turn next to another unit'),
    66: (_T, 'a unit ends its turn with no unit next to it'),
    67: (_T, 'a unit has not moved exactly 1 panel at the end of its turn'),
    68: (_T, 'a unit has not moved exactly 3 panels at the end of its turn'),
    69: (_T, 'a unit has not moved at the end of its turn'),
    70: (_E + ', ' + _T, 'a player\'s unit is on a water panel (maps.json terrain w or W) after an effect or at the end of its turn'),
    71: (_E + ', ' + _T, 'a player\'s unit stands higher than height 9 after an effect or at the end of its turn'),
}


def read_laws(names, battles):
    """{law: {name, seen_flag, battles, checked, breaks_when}} for each name of strings/14, with the battles that
    have it and its rule (RULES)."""
    used = {}
    for n, b in battles.items():
        used.setdefault(b['law'], []).append(n)
    out = {}
    for k, name in enumerate(names):
        out[k] = {'name': name, 'seen_flag': SEEN_FLAG + k, 'battles': used.get(k, [])}
        if k in RULES:
            out[k]['checked'], out[k]['breaks_when'] = RULES[k]
    return out


def rules_match(program):
    """Whether the ROM's law program is the one RULES were read from."""
    return hashlib.sha1(program).hexdigest() == LOW_PROGRAM_SHA1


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
