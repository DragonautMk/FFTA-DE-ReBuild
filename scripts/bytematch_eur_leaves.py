"""Find a conservative sample of original EUR Thumb leaf routines."""

from bisect import bisect_right
from collections import defaultdict
import hashlib
import json
import struct


ROM_BASE = 0x08000000
SEEDS_SOURCE = 'docs/development/rom-coverage/code-seeds.json'
MAX_BLOCK_BYTES = 256
PILOT_CALLS = (0x0806C6B4, 0x0806CADC)


def load_seeds(data, rom_sha256, rom_size):
    metadata = json.loads(data)
    if metadata['schema'] != 1 or metadata['rom_sha256'] != rom_sha256:
        raise ValueError('Thumb seed metadata describes a different ROM or schema')
    keys = [int(value, 16) for value in metadata['entries']]
    if (not keys or keys != sorted(set(keys))
            or any(not ROM_BASE <= (key & ~1) < ROM_BASE + rom_size for key in keys)):
        raise ValueError('Invalid retained instruction addresses')
    canonical = ''.join(f'{key:08x}\n' for key in keys).encode('ascii')
    if hashlib.sha256(canonical).hexdigest() != metadata['seeds_sha256']:
        raise ValueError('Retained instruction address checksum mismatch')
    return keys


def halfword(rom, offset):
    return struct.unpack_from('<H', rom, offset)[0]


def direct_call(rom, offset):
    """Return the target offset of a Thumb-1 BL pair."""
    high, low = struct.unpack_from('<HH', rom, offset)
    if high & 0xF800 != 0xF000 or low & 0xF800 != 0xF800:
        return None
    displacement = high & 0x07FF
    if displacement & 0x0400:
        displacement -= 0x0800
    return offset + 4 + (displacement << 12) + ((low & 0x07FF) << 1)


def falls_through(word, *, caller=False):
    # Thumb-1 ALU, loads/stores, address formation and immediate SP adjustment.
    if word < 0x4400 or 0x4800 <= word < 0xB100:
        return True
    if 0x4400 <= word < 0x4700:
        destination = (word & 7) | ((word >> 4) & 8)
        operand = (word >> 3) & 15
        compare = word & 0xFF00 == 0x4500
        # Leaf bodies may not change SP or LR through a high-register op.
        upper = 15 if caller or compare else 13
        return destination < upper and operand != 15
    if 0xC000 <= word < 0xD000:  # STMIA/LDMIA with nonempty register list
        return bool(word & 0xFF)
    if caller:
        push = word & 0xFE00 == 0xB400 and word & 0x1FF
        pop = word & 0xFF00 == 0xBC00 and word & 0xFF  # excludes PC
        return bool(push or pop)
    return False


def callee_calls(rom, starts, thumb_entries):
    calls = defaultdict(list)
    # BL ends an analyzed block, so its fallthrough has a retained entry.
    for following in sorted(thumb_entries):
        site = following - 4
        if site < 0:
            continue
        target = direct_call(rom, site)
        if target not in thumb_entries or target == site:
            continue
        block_index = bisect_right(starts, site) - 1
        if block_index < 0:
            continue
        entry = starts[block_index]
        if (entry not in thumb_entries or site - entry > MAX_BLOCK_BYTES
                or starts[block_index + 1] != following):
            continue
        if all(falls_through(halfword(rom, pc), caller=True)
               for pc in range(entry, site, 2)):
            calls[target].append(site)
    return calls


def leaf_end(rom, entry, stop):
    """Check one single-block routine through a conventional Thumb return."""
    first = halfword(rom, entry)
    saved = first & 0x1FF if first & 0xFE00 == 0xB400 else 0
    registers = saved & 0xFF
    saved_lr = bool(saved & 0x100)
    local_bytes = 0
    literal_addresses = []
    for pc in range(entry + (2 if saved else 0), stop, 2):
        word = halfword(rom, pc)
        if word & 0xF800 == 0x4800:
            literal_addresses.append(((pc + 4) & ~3) + 4 * (word & 0xFF))
        if word & 0xFF00 == 0xB000:
            adjustment = (word & 0x7F) * 4
            local_bytes += adjustment if word & 0x80 else -adjustment
            if local_bytes < 0:
                return None
        if local_bytes == 0:
            end = return_end(rom, pc, stop, word, registers, saved_lr)
            if end is not None:
                # Literal pools are data and cannot overlap this routine.
                if all(address + 4 <= entry or end <= address for address in literal_addresses):
                    return end
                return None
        if not falls_through(word):
            break
    return None


def return_end(rom, pc, stop, word, registers, saved_lr):
    bx_lr = 0x4770
    if not saved_lr:
        if not registers and word == bx_lr:
            return pc + 2
        if registers and word == (0xBC00 | registers) and pc + 4 <= stop:
            if halfword(rom, pc + 2) == bx_lr:
                return pc + 4
        return None
    if word == (0xBD00 | registers):  # pop saved registers and PC
        return pc + 2
    if registers and word != (0xBC00 | registers):
        return None
    pop_pc = pc + 2 if registers else pc
    if pop_pc + 4 <= stop:
        pop = halfword(rom, pop_pc)
        low_registers = pop & 0xFF
        if pop & 0xFF00 == 0xBC00 and low_registers.bit_count() == 1:
            register = low_registers.bit_length() - 1
            if halfword(rom, pop_pc + 2) == (0x4700 | (register << 3)):
                return pop_pc + 4  # pop a temporary, then branch to it
    return None


def inventory(rom, seed_keys, pilot_offset, pilot_size):
    starts = sorted({(key & ~1) - ROM_BASE for key in seed_keys})
    arm_entries = {key - ROM_BASE for key in seed_keys if not key & 1}
    thumb_entries = {key - 1 - ROM_BASE for key in seed_keys if key & 1} - arm_entries
    calls_by_entry = callee_calls(rom, starts, thumb_entries)
    routines = {}
    for entry, calls in sorted(calls_by_entry.items()):
        if len(calls) < 2:
            continue
        index = bisect_right(starts, entry)
        next_entry = starts[index] if index < len(starts) else len(rom)
        stop = min(next_entry, entry + MAX_BLOCK_BYTES)
        if entry <= pilot_offset < stop:
            stop = pilot_offset
        if pilot_offset <= entry < pilot_offset + pilot_size or stop <= entry:
            continue
        end = leaf_end(rom, entry, stop)
        if end is not None:
            routines[entry] = (end - entry, calls)

    pilot_sites = [address - ROM_BASE for address in PILOT_CALLS]
    if (any(direct_call(rom, site) != pilot_offset for site in pilot_sites)
            or leaf_end(rom, pilot_offset, pilot_offset + pilot_size) != pilot_offset + pilot_size):
        raise ValueError('The documented EUR pilot boundaries did not verify')
    if not routines:
        raise ValueError('No additional EUR Thumb leaf routines verified')
    routines[pilot_offset] = (pilot_size, pilot_sites)
    return dict(sorted(routines.items()))
