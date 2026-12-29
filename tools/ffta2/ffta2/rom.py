"""Containers of a Final Fantasy Tactics A2 ROM: NitroFS, LZ10, the pc.idx/pc.bin archive and .idx/.pak pairs.

The archive layouts follow Rurusachi's FFTA2 Editor (MIT): https://github.com/Rurusachi/ffta2-editor
"""
import struct


def lz10(data, pos=0):
    """Decode Nintendo LZ10 at data[pos:]. Returns (decoded bytes, compressed size)."""
    head = struct.unpack_from('<I', data, pos)[0]
    if head & 0xF0 != 0x10:
        raise ValueError('no LZ10 data at %#x' % pos)
    size = head >> 8
    out = bytearray()
    p = pos + 4
    while len(out) < size:
        flags = data[p]
        p += 1
        for bit in range(7, -1, -1):
            if len(out) >= size:
                break
            if flags >> bit & 1:
                hi, lo = data[p], data[p + 1]
                p += 2
                back = ((hi & 0xF) << 8 | lo) + 1
                if back > len(out):
                    raise ValueError('LZ10 reference before the start at %#x' % pos)
                for _ in range((hi >> 4) + 3):
                    out.append(out[-back])
            else:
                out.append(data[p])
                p += 1
    return bytes(out), p - pos


class Nds:
    """The NitroFS file system of a .nds image."""

    def __init__(self, data):
        self.data = data
        self.title = data[0:12].rstrip(b'\0').decode('ascii', 'replace')
        self.game_code = data[12:16].decode('ascii', 'replace')
        fnt, _, fat, fat_size = struct.unpack_from('<4I', data, 0x40)
        self.fat = [struct.unpack_from('<2I', data, fat + 8 * i) for i in range(fat_size // 8)]
        self.files = {}
        self._directory(fnt, 0xF000, '')

    def _directory(self, fnt, dir_id, prefix):
        sub, file_id = struct.unpack_from('<IH', self.data, fnt + (dir_id & 0xFFF) * 8)
        p = fnt + sub
        while self.data[p]:
            kind = self.data[p]
            n = kind & 0x7F
            name = self.data[p + 1:p + 1 + n].decode('latin-1')
            if kind & 0x80:
                child = struct.unpack_from('<H', self.data, p + 1 + n)[0]
                self._directory(fnt, child, prefix + name + '/')
                p += 3 + n
            else:
                self.files[prefix + name] = file_id
                file_id += 1
                p += 1 + n

    def file(self, name):
        start, end = self.fat[self.files[name]]
        return self.data[start:end]


def name_hash(name):
    """Slot of a name in pc.idx."""
    raw = name.encode('ascii')
    h = raw[0]
    for c in raw[1:]:
        h = (h * 0x25 + c) & 0xFFFFFFFF
    return h & 0x3FF


class Archive:
    """master/pc.idx + master/pc.bin: files found by the hash of their name.

    A slot holds one file, or a list whose entries are told apart by one character of the name at a given position.
    """

    def __init__(self, idx, binary):
        self.idx, self.bin = idx, binary
        count = struct.unpack_from('<I', idx, 0)[0]
        self.slots = []
        for i in range(count):
            a, b = struct.unpack_from('<II', idx, 8 + 9 * i)
            if a == 0 and b == 0:
                self.slots.append(None)
                continue
            offset = (a & 0x3FFFFFF) * 2
            size = ((a >> 26) + (b & 0xFFFF) * 64) * 4
            self.slots.append(('list' if a & 1 else 'file', offset, size))

    def _entries(self, pos, size):
        count = self.idx[pos]
        pos += 1
        for k in range(count):
            offset = struct.unpack_from('<I', self.idx, pos)[0] * 4
            pos += 4
            length = size
            if k:
                length = struct.unpack_from('<I', self.idx, pos)[0] * 4
                pos += 8
            yield self.idx[pos], self.idx[pos + 1], offset, length
            pos += 3

    def get(self, name):
        slot = self.slots[name_hash(name)]
        if slot is None:
            raise KeyError(name)
        kind, offset, size = slot
        if kind == 'file':
            return self.bin[offset:offset + size]
        for char, position, start, length in self._entries(offset // 4, size):
            if position < len(name) and ord(name[position]) == char:
                return self.bin[start:start + length]
        raise KeyError(name)


def idx_pak(idx, pak):
    """Files of an .idx/.pak pair, None for empty numbers."""
    count = (len(idx) - 4) // 6
    words = [struct.unpack_from('<I', idx, 4 + 6 * i)[0] for i in range(count)]
    files = []
    for i, word in enumerate(words[:-1]):
        if word & 7:
            files.append(None)
            continue
        start = ((word << 5) & 0xFFFFFFFF) >> 8
        end = ((words[i + 1] << 5) & 0xFFFFFFFF) >> 8
        files.append(pak[start * 4:end * 4])
    return files


class Rom:
    UNIT_SST = ('char/rom/rom_idx/UnitSst.rom_idx', 'char/rom/pak/UnitSst.pak')
    UNIT_CG = ('char/rom/rom_idx/UnitCg.rom_idx', 'char/rom/pak/UnitCg.pak')

    def __init__(self, data):
        self.nds = Nds(data)
        self.archive = Archive(self.nds.file('master/pc.idx'), self.nds.file('master/pc.bin'))

    def pak(self, pair):
        return idx_pak(self.archive.get(pair[0]), self.archive.get(pair[1]))
