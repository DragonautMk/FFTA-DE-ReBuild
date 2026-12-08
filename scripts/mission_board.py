#!/usr/bin/env python3
"""Read and extend the EUR pub mission board in a RAM dump.

The board layout and the entry builder follow the EUR code at 080D3704
(see docs/rom_data_gameplay.md, "Pub mission board (EUR)"). The input is an
EWRAM dump starting at 0x02000000, as written by
`ffta_unit_probe --save-ram` (EWRAM first). Nothing is written back to a save:
`post` prints a `--ram-poke` list for scratch experiments with the probe.

  mission_board.py list ROM RAM
  mission_board.py post ROM RAM MISSION[,MISSION...] [--head] [--seed N]

Random fields are drawn the way the game draws them (same tables, weights and
story gates), with Python's RNG seeded by --seed instead of the game's RNG.
"""
import argparse
import random
import struct

TABLE, STRIDE = 0x713B3C, 70          # EUR mission records
EWRAM = 0x02000000
ENTRIES, POOL, HEAD = 0x21C8, 0x25C8, 0x28C8
SLOTS = 64
ANY_REWARD = 0x6E9124                  # 20 halfwords: record value 0xFFFF
CLASS_REWARD = 0x6E900C                # 20 halfwords per class: 0xFFF1 + class
TIER_ITEMS, ITEM_RECORDS = 0x6E8994, 0x6E8AAC
STORY_FLAGS = 0x1F70                   # 080CCE98: bit (id & 7) of byte id >> 3
CLEARED_BASE = 0x2FF                   # flag 0x2FF + mission: "CLEARED" on the pub screen
TIER_FLAGS = (0x206, 0x209, 0x20C, 0x211, 0x215, 0x21D)


def u16(b, o):
    return b[o] | b[o + 1] << 8


def record(rom, idx):
    return rom[TABLE + STRIDE * idx: TABLE + STRIDE * (idx + 1)]


def mission_of(entry):
    return entry[0] | (entry[1] & 3) << 8


def story_flag(ram, flag):
    return ram[STORY_FLAGS + (flag >> 3)] >> (flag & 7) & 1


def tier_item(rom, ram, rng):
    """080D5CC8: a weighted draw over the tiers the story has unlocked."""
    tiers = 1
    for n, flag in enumerate(TIER_FLAGS, 1):
        if story_flag(ram, flag):
            tiers = n + 1
    choices = []
    for t in range(tiers):
        choices.append(0xAB + t)
        for i in range(20):
            item = u16(rom, TIER_ITEMS + 40 * t + 2 * i)
            bits = u16(rom, ITEM_RECORDS + 16 * item + 2)
            if bits & 0x80:
                choices.append(item)
            if bits & 0x40:
                choices.append(item + 0x55)
    return choices[rng.randrange(len(choices))]


def reward(rom, v, rng):
    """080D3A1A/080D3A60: 0xFFFF and 0xFFF1+ draw from 20-entry tables."""
    if v == 0xFFFF:
        return u16(rom, ANY_REWARD + 2 * rng.randrange(20))
    if v > 0xFFF0:
        return u16(rom, CLASS_REWARD + 40 * (v - 0xFFF1) + 2 * rng.randrange(20))
    return v


def build_entry(rom, idx, ram=None, rng=None):
    """The 16-byte entry 080D3704 builds for a freshly posted mission."""
    rng = rng or random.Random(0)
    r, e = record(rom, idx), bytearray(16)
    f = (u16(r, 0x10) >> 6) & 0xFF
    e[0] = idx & 0xFF
    e[1] = ((idx >> 8) & 3) | ((f & 0x3F) << 2)
    e[2] = ((f >> 6) & 3) | (2 << 2)    # state field (bits 2-4) = 2
    if (r[2] & 7) in (4, 5):
        e[2] &= ~0x1C & 0xFF
    days = (u16(r, 0xE) >> 3) & 0xFF
    e[3] = days or 0xFF
    e[6:8] = struct.pack('<H', rng.randrange(310))
    for off, src in ((8, 0x22), (10, 0x24)):
        e[off:off + 2] = struct.pack('<H', reward(rom, u16(r, src), rng))
    for off, src in ((12, 0x26), (14, 0x28)):
        v = u16(r, src)
        if v == 0xFF and ram is not None:
            v = tier_item(rom, ram, rng)
        e[off:off + 2] = struct.pack('<H', v)
    return bytes(e)


def walk(ram):
    node, out = struct.unpack_from('<I', ram, HEAD)[0], []
    while node and len(out) <= SLOTS:
        entry, _, nxt = struct.unpack_from('<III', ram, node - EWRAM)
        out.append(ram[entry - EWRAM: entry - EWRAM + 16])
        node = nxt
    return out


def post(rom, ram, idx, at_head, rng=None):
    ram = bytearray(ram)
    if any(mission_of(e) == idx for e in walk(ram)):
        raise SystemExit(f'mission {idx} is already posted')
    slot = next((i for i in range(SLOTS)
                 if not mission_of(ram[ENTRIES + 16 * i: ENTRIES + 16 * i + 2])), None)
    node = next((i for i in range(SLOTS)
                 if struct.unpack_from('<I', ram, POOL + 12 * i)[0] == 0), None)
    if slot is None or node is None:
        raise SystemExit('board is full (64 entries or nodes)')
    ea, na = EWRAM + ENTRIES + 16 * slot, EWRAM + POOL + 12 * node
    ram[ENTRIES + 16 * slot: ENTRIES + 16 * slot + 16] = build_entry(rom, idx, ram, rng)
    head = struct.unpack_from('<I', ram, HEAD)[0]
    if at_head or not head:             # 080D3C18: bit 0 of +0x41 set
        struct.pack_into('<III', ram, POOL + 12 * node, ea, 0, head)
        if head:
            struct.pack_into('<I', ram, head - EWRAM + 4, na)
        struct.pack_into('<I', ram, HEAD, na)
    else:                               # 080D3F88: ordinary missions
        tail = head
        while (nxt := struct.unpack_from('<I', ram, tail - EWRAM + 8)[0]):
            tail = nxt
        struct.pack_into('<I', ram, tail - EWRAM + 8, na)
        struct.pack_into('<III', ram, POOL + 12 * node, ea, tail, 0)
    return ram


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument('command', choices=('list', 'post'))
    ap.add_argument('rom')
    ap.add_argument('ram')
    ap.add_argument('missions', nargs='?', default='')
    ap.add_argument('--head', action='store_true', help='link at the head, not the tail')
    ap.add_argument('--seed', type=int, default=0, help='seed for the random reward fields')
    a = ap.parse_args()
    rom, ram = open(a.rom, 'rb').read(), open(a.ram, 'rb').read()[:0x3000]
    if a.command == 'list':
        for e in walk(ram):
            m = mission_of(e)
            cleared = ' cleared' if story_flag(ram, CLEARED_BASE + m) else ''
            print(f'{m:3d} state {(e[2] >> 2) & 7} days {e[3]:3d} entry {e.hex()}{cleared}')
        print(f'{len(walk(ram))} nodes')
        return
    new, rng = ram, random.Random(a.seed)
    for m in filter(None, a.missions.split(',')):
        new = post(rom, new, int(m, 0), a.head, rng)
    print(','.join(f'{EWRAM + i:08X}:{new[i]:02x}' for i in range(len(ram)) if ram[i] != new[i]))


if __name__ == '__main__':
    main()
