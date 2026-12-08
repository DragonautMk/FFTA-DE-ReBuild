#!/usr/bin/env python3
"""Read and extend the EUR pub mission board in a RAM dump.

The board layout and the entry builder follow the EUR code at 080D3704
(see docs/rom_data_gameplay.md, "Pub mission board (EUR)"). The input is an
EWRAM dump starting at 0x02000000, as written by
`ffta_unit_probe --save-ram` (EWRAM first). Nothing is written back to a save:
`post` prints a `--ram-poke` list for scratch experiments with the probe.

  mission_board.py list ROM RAM
  mission_board.py post ROM RAM MISSION[,MISSION...] [--head]

Random rewards (record value 0xFFFF, above 0xFFF0 or 0xFF) and the random
halfword at +6 are left at 0; the game draws them from its RNG.
"""
import argparse
import struct

TABLE, STRIDE = 0x713B3C, 70          # EUR mission records
EWRAM = 0x02000000
ENTRIES, POOL, HEAD = 0x21C8, 0x25C8, 0x28C8
SLOTS = 64


def u16(b, o):
    return b[o] | b[o + 1] << 8


def record(rom, idx):
    return rom[TABLE + STRIDE * idx: TABLE + STRIDE * (idx + 1)]


def mission_of(entry):
    return entry[0] | (entry[1] & 3) << 8


def build_entry(rom, idx):
    """The 16-byte entry 080D3704 builds for a freshly posted mission."""
    r, e = record(rom, idx), bytearray(16)
    f = (u16(r, 0x10) >> 6) & 0xFF
    e[0] = idx & 0xFF
    e[1] = ((idx >> 8) & 3) | ((f & 0x3F) << 2)
    e[2] = ((f >> 6) & 3) | (2 << 2)    # state field (bits 2-4) = 2
    if (r[2] & 7) in (4, 5):
        e[2] &= ~0x1C & 0xFF
    days = (u16(r, 0xE) >> 3) & 0xFF
    e[3] = days or 0xFF
    for off, src in ((8, 0x22), (10, 0x24)):
        v = u16(r, src)
        e[off:off + 2] = struct.pack('<H', 0 if v == 0xFFFF or v > 0xFFF0 else v)
    for off, src in ((12, 0x26), (14, 0x28)):
        v = u16(r, src)
        e[off:off + 2] = struct.pack('<H', 0 if v == 0xFF else v)
    return bytes(e)


def walk(ram):
    node, out = struct.unpack_from('<I', ram, HEAD)[0], []
    while node and len(out) <= SLOTS:
        entry, _, nxt = struct.unpack_from('<III', ram, node - EWRAM)
        out.append(ram[entry - EWRAM: entry - EWRAM + 16])
        node = nxt
    return out


def post(rom, ram, idx, at_head):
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
    ram[ENTRIES + 16 * slot: ENTRIES + 16 * slot + 16] = build_entry(rom, idx)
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
    a = ap.parse_args()
    rom, ram = open(a.rom, 'rb').read(), open(a.ram, 'rb').read()[:0x3000]
    if a.command == 'list':
        for e in walk(ram):
            print(f'{mission_of(e):3d} state {(e[2] >> 2) & 7} days {e[3]:3d} entry {e.hex()}')
        print(f'{len(walk(ram))} nodes')
        return
    new = ram
    for m in filter(None, a.missions.split(',')):
        new = post(rom, new, int(m, 0), a.head)
    print(','.join(f'{EWRAM + i:08X}:{new[i]:02x}' for i in range(len(ram)) if ram[i] != new[i]))


if __name__ == '__main__':
    main()
