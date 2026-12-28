"""FFTA2 event scripts from event/rom/ev_all.pak.

Entry N of ev_all is the script of event N, the same number as the dialogue in event/rom/ev_msg (text/<lang>/
events/NNNN.json) and as a mission's event_before and event_after. A file starts with four offsets: messages,
secondary section, programs and scripts (the first three sections are empty in the ROM). The programs and the
scripts each start with a table of offsets, followed by commands. A command is a 16-bit opcode and operands; its
length is fixed per opcode (event_opcodes.json, 185 opcodes). Commands are found by following the scripts, branches,
jumps and forks from each table entry, like the game does; bytes not reached that way (fill, path lists) are kept
as data, so the file is rebuilt exactly.

The summary of an event names the save flags it writes and tests, the story points it sets (the
story_progress of missions) and the missions and battles it names.

The format and the opcodes are from itsporkchopper's FFTA2 decompilation (github.com/itsporkchopper/
ffta2-decomp-public, CC0, docs/formats/eventscript.md).
"""
import json
import struct
from pathlib import Path

ARCHIVE = ('event/rom/ev_all_rom.idx', 'event/rom/ev_all.pak')
OPCODES = {int(k, 16): v for k, v in json.loads(
    (Path(__file__).parent / 'event_opcodes.json').read_text(encoding='utf-8'))['opcodes'].items()}
NAMES = {v['name']: k for k, v in OPCODES.items()}
END = {NAMES['EndThread'], NAMES['End'], NAMES['JumpRelative']}
# Operand offset of the mission (quest) number of the commands that name one.
QUEST_OPERAND = {NAMES['SetOrClearEntryMapping']: 3, NAMES['ClearFlaggedEntryDayCountdown']: 2,
                 NAMES['WriteSavedThreeBitValue']: 2, NAMES['SetTransitionEntryAndQueuedScript']: 2}


def _s16(d, p):
    return struct.unpack_from('<h', d, p)[0]


def targets(d, o, op):
    """Offsets a command can continue at besides the next command."""
    name = OPCODES[op]['name']
    if name == 'ForkThread':
        return [o + 7 + struct.unpack_from('<i', d, o + 3)[0]]
    if name == 'ForkAnonymousThread':
        return [o + 6 + struct.unpack_from('<i', d, o + 2)[0]]
    if name == 'JumpRelative':
        return [o + 6 + _s16(d, o + 2)]
    if name == 'BranchOnSaveFlag':
        return [o + 6 + _s16(d, o + 4)]
    if name in ('BranchOnValueComparison', 'BranchOnUnitOrSceneCondition'):
        return [o + 9 + _s16(d, o + 7)]
    if name == 'BranchOnWirelessOverlayResultEquals':
        return [o + 8 + _s16(d, o + 6)]
    return []


def table(d, start, end):
    """Offsets of a table at start: u32 values, each relative to start, while they point past the table."""
    out = []
    while start + 4 * (len(out) + 1) <= min(end, len(d)):
        v = struct.unpack_from('<I', d, start + 4 * len(out))[0]
        if not start + 4 * (len(out) + 1) <= start + v < end:
            break
        out.append(v)
    return out


def read_event(d):
    header = list(struct.unpack_from('<4I', d, 0))
    programs, scripts = table(d, header[2], header[3]), table(d, header[3], len(d))
    todo = [header[2] + v for v in programs] + [header[3] + v for v in scripts]
    seen, commands = set(), {}
    while todo:
        o = todo.pop()
        while o not in seen and 0 <= o <= len(d) - 2:
            seen.add(o)
            op = d[o] | d[o + 1] << 8
            if op not in OPCODES or o + OPCODES[op]['length'] > len(d):
                break
            length = OPCODES[op]['length']
            commands[o] = d[o:o + length]
            todo += [t for t in targets(d, o, op) if 0 <= t < len(d)]
            if op in END:
                break
            o += length
    covered = bytearray(len(d))
    for start, size in [(0, 16), (header[2], 4 * len(programs)), (header[3], 4 * len(scripts))]:
        covered[start:start + size] = b'\1' * size
    for o, c in commands.items():
        covered[o:o + len(c)] = b'\1' * len(c)
    data, o = [], 0
    while o < len(d):
        if covered[o]:
            o += 1
            continue
        end = covered.find(1, o)
        end = len(d) if end < 0 else end
        data.append([o, d[o:end].hex()])
        o = end
    return {'header': header, 'programs': programs, 'scripts': scripts, 'size': len(d),
            'commands': [[o, OPCODES[c[0] | c[1] << 8]['name'], c[2:].hex()] for o, c in sorted(commands.items())],
            'data': data}


def pack_event(event):
    d = bytearray(event['size'])
    struct.pack_into('<4I', d, 0, *event['header'])
    for start, values in ((event['header'][2], event['programs']), (event['header'][3], event['scripts'])):
        for i, v in enumerate(values):
            struct.pack_into('<I', d, start + 4 * i, v)
    for o, name, args in event['commands']:
        c = struct.pack('<H', NAMES[name]) + bytes.fromhex(args)
        d[o:o + len(c)] = c
    for o, hexed in event['data']:
        b = bytes.fromhex(hexed)
        d[o:o + len(b)] = b
    return bytes(d)


def summary(event):
    """Flags written ([flag, value]) and tested ([flag, wanted]), story points set, missions and battles named, and
    the commands it uses."""
    out = {'commands': len(event['commands']), 'writes_flags': [], 'tests_flags': [], 'story_points': [],
           'quests': [], 'battles': [], 'uses': sorted({name for _, name, _ in event['commands']})}
    for _, name, args in event['commands']:
        a = bytes.fromhex(args)
        op = NAMES[name]
        if name == 'WriteSaveFlag':
            out['writes_flags'].append([a[0] | a[1] << 8, a[2]])
        elif name == 'BranchOnSaveFlag':
            v = a[0] | a[1] << 8
            out['tests_flags'].append([v & 0x7fff, v >> 15])
        elif name == 'SetSavedEventState':
            out['story_points'].append(a[0] | a[1] << 8)
        elif name == 'BeginEntryDataPairLoads':
            v = a[0] | a[1] << 8
            if v not in (0, 0xffff) and v not in out['battles']:
                out['battles'].append(v)
        elif op in QUEST_OPERAND:
            p = QUEST_OPERAND[op] - 2
            v = a[p] | a[p + 1] << 8
            if 0 < v < 512 and v not in out['quests']:
                out['quests'].append(v)
    return out


def command_uses(found):
    """{name: [commands in all events, events that use it]} for every opcode."""
    out = {v['name']: [0, 0] for v in OPCODES.values()}
    for event in found.values():
        names = [name for _, name, _ in event['commands']]
        for name in names:
            out[name][0] += 1
        for name in set(names):
            out[name][1] += 1
    return out


def read_events(files):
    """Events of ev_all by number; files of 4 bytes or less are not events."""
    return {n: read_event(d) for n, d in enumerate(files) if d and len(d) > 4}
