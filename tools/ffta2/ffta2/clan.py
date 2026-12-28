"""FFTA2 clan privileges (sysdata file 35) and clan titles (file 12).

Privilege N (65 entries of 4 bytes) is named by strings/15 and described by strings/43; it can be chosen before
a battle once save flag `flag` (1819 + N) is set, which the clan trials do. `restricted` privileges (the Bonus
AP, Gil and CP ones) are greyed out in some battles. Title N (128 entries of 20 bytes, 1 to 70 used) is named by
strings/07; a clan trial grants one. The current title gives `fee_discount` (in percent, off the information
fee) and `price_discount` (off shop prices) and, when granted, changes the four clan talents (`_change`: set,
add or subtract `_value`, as missions' save operations). The three questions of a new game (file 44, 27
entries of 16 bytes, one per set of `answers`, each 0 to 2, written a x 100 + b x 10 + c) add to the talents and
set up to five save flags.

The layout follows itsporkchopper's FFTA2 decompilation (ffta2-decomp-public, CC0): MessageIndexRecord and
AdjustmentRecord.
"""
from ffta2 import abilities
from ffta2.records import Layout

SYSDATA = abilities.SYSDATA
TITLE_FILE, PRIVILEGE_FILE, ANSWER_FILE = 12, 35, 44
TITLE_NAMES, PRIVILEGE_NAMES, PRIVILEGE_DESCRIPTIONS = 7, 15, 43
TALENTS = ['negotiation', 'aptitude', 'teamwork', 'adaptability']
CHANGES = ['set', 'add', 'subtract']

PRIVILEGE = Layout([('restricted', 'H'), ('flag', 'H')])
TITLE = Layout([('x00', 'B'), ('x01', 'B'), ('x02', 'B'), ('x03', 'B'), ('x04', 'B'), ('x05', 'B'), ('x06', 'B'),
                ('x07', 'B'), ('x08', 'B'), ('fee_discount', 'B'), ('price_discount', 'B'),
                *[(t + suffix, 'B') for t in TALENTS for suffix in ('_change', '_value')], ('x13', 'B')])
ANSWER = Layout([('answers', 'B'), ('teamwork', 'b'), ('adaptability', 'b'), ('negotiation', 'b'), ('aptitude', 'b'),
                 ('x05', 'B'), *(('flag_%d' % k, 'H') for k in range(5))])
assert PRIVILEGE.size == 4 and TITLE.size == 20 and ANSWER.size == 16


def _name(names, n):
    return names[n] if n < len(names) else ''


def read_privileges(data, names=()):
    return {n: dict({'name': _name(names, n)}, **PRIVILEGE.read(data, n * PRIVILEGE.size))
            for n in range(len(data) // PRIVILEGE.size)}


def pack_privileges(privileges):
    return b''.join(PRIVILEGE.pack(privileges[n]) for n in sorted(privileges))


def read_titles(data, names=()):
    out = {}
    for n in range(len(data) // TITLE.size):
        v = TITLE.read(data, n * TITLE.size)
        for t in TALENTS:
            c = v[t + '_change']
            v[t + '_change'] = CHANGES[c] if c < len(CHANGES) else c
        out[n] = dict({'name': _name(names, n)}, **v)
    return out


def pack_titles(titles):
    out = b''
    for n in sorted(titles):
        v = dict(titles[n])
        for t in TALENTS:
            c = v[t + '_change']
            v[t + '_change'] = CHANGES.index(c) if isinstance(c, str) else c
        out += TITLE.pack(v)
    return out


def read_answers(data):
    out = {}
    for n in range(len(data) // ANSWER.size):
        v = ANSWER.read(data, n * ANSWER.size)
        v['flags'] = [v.pop('flag_%d' % k) for k in range(5)]
        while v['flags'] and not v['flags'][-1]:
            v['flags'].pop()
        out[n] = v
    return out


def pack_answers(answers):
    out = b''
    for n in sorted(answers):
        v = dict(answers[n])
        flags = v.pop('flags') + [0] * 5
        out += ANSWER.pack(dict(v, **{'flag_%d' % k: flags[k] for k in range(5)}))
    return out
