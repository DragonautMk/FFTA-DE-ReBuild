"""Battle maps: map/rom/MapData (pieces, panels), TexData (pixels), PlttData (colours) and MapCtrl.bin.

A map file is a list of sections, each a 4-letter name and its size. PRTS holds the pieces that put the picture
together from the texture, PANL the grid of panels, ANIM the groups of pieces that are animated or switched.
The others are kept as they are.
"""
import struct

from .units import bgr555

MAP_DATA = ('map/rom/MapData.idx', 'map/rom/MapData.dat')
TEX_DATA = ('map/rom/TexData.idx', 'map/rom/TexData.dat')
PLTT_DATA = ('map/rom/PlttData.idx', 'map/rom/PlttData.dat')
MAP_CTRL = 'map/rom/MapCtrl.bin'
TEXTURE_WIDTH = 256
PART_SIZE = 60
PANEL_SIZE = 12


def sections(data):
    """{name: bytes after the name and size} of a MapData file."""
    out = {}
    p = 32
    while p + 8 <= len(data):
        name = data[p:p + 4].decode('ascii', 'replace')
        size = struct.unpack_from('<I', data, p + 4)[0]
        if size < 8 or not name.strip().isalnum():
            p += 4
            continue
        out[name.strip()] = data[p + 8:p + size]
        p += size
    return out


def control(data):
    """Entries of MapCtrl.bin, one per map: number, textures, palettes and the rest of the 20 bytes."""
    count = (len(data) - 20) // 20
    entries = []
    for i in range(count):
        entry = data[20 + 20 * i:40 + 20 * i]
        number, textures, palettes = struct.unpack_from('<HBB', entry, 0)
        entries.append({'number': number, 'textures': textures, 'palettes': palettes, 'rest': entry[4:].hex()})
    return entries


def animations(data):
    """Entries of the ANIM section: the groups of pieces that the game animates or switches.

    The section is a count and one offset per entry. 8 bytes before each offset: u8 group, u8 frames,
    u16 ticks per frame, u16 b04 (on map 3017 it differs between neighbouring spectators, likely a start
    offset), u16 number of pieces. At the offset: u32 size of a piece record, u32 kind (3: loops by itself,
    1: played by events, such as doors), u32 20. Then one record per piece: u32 piece, frames x (u16 x, u16 y)
    of the texture. The first frame is the piece's own source.
    """
    if len(data) < 4:
        return []
    count = struct.unpack_from('<I', data, 0)[0]
    out = []
    for offset in struct.unpack_from('<%dI' % count, data, 4):
        group, frames, ticks, b04, pieces = struct.unpack_from('<BBHHH', data, offset - 8)
        size, kind, start = struct.unpack_from('<III', data, offset)
        if size != 4 + 4 * frames or start != 20:
            raise ValueError('ANIM entry at %d: record size %d for %d frames' % (offset, size, frames))
        entry = {'group': group, 'kind': kind, 'frames': frames, 'ticks': ticks}
        if b04:
            entry['b04'] = b04
        entry['parts'] = []
        for k in range(pieces):
            p = offset + 12 + size * k
            xy = struct.unpack_from('<%dH' % (2 * frames), data, p + 4)
            entry['parts'].append([struct.unpack_from('<I', data, p)[0]] + [list(xy[2 * f:2 * f + 2]) for f in range(frames)])
        out.append(entry)
    return out


def animation_bytes(entries):
    """The ANIM section of the entries given by animations()."""
    head = struct.pack('<I', len(entries))
    bodies, offset = [], 4 + 4 * len(entries)
    offsets = []
    for e in entries:
        frames = e['frames']
        body = struct.pack('<BBHHH', e['group'], frames, e['ticks'], e.get('b04', 0), len(e['parts']))
        body += struct.pack('<III', 4 + 4 * frames, e['kind'], 20)
        for part in e['parts']:
            body += struct.pack('<I', part[0]) + b''.join(struct.pack('<HH', *xy) for xy in part[1:])
        offsets.append(offset + 8)
        offset += len(body)
        bodies.append(body)
    return head + struct.pack('<%dI' % len(offsets), *offsets) + b''.join(bodies)


class Part:
    def __init__(self, data, p):
        corners = [struct.unpack_from('<hhxxhhxx', data, p + 12 * k) for k in range(4)]
        self.target = [list(c[:2]) for c in corners]
        self.source = [list(c[2:]) for c in corners]
        self.extra = data[p + 48:p + 60]
        self.primary = data[p + 51]
        self.fx_index = data[p + 55]
        self.fx = bool(struct.unpack_from('<H', data, p + 56)[0] & 1)
        # Bytes 48-49: panel column in bits 0-3, row in bits 10-15; bits 4-7 unknown.
        self.panel = (self.extra[0] & 15, self.extra[1] >> 2)
        self.order = self.extra[2]
        self.group = self.extra[6]
        self.alpha = self.extra[4]

    def rects(self):
        (tx0, ty0), (tx1, ty1) = self.target[0], self.target[2]
        (sx0, sy0), (sx1, sy1) = self.source[0], self.source[2]
        return (tx0, ty0, tx1 - tx0, ty1 - ty0), (sx0, sy0, sx1 - sx0, sy1 - sy0)

    def info(self):
        target, source = self.rects()
        value = {'target': list(target), 'source': list(source), 'panel': list(self.panel), 'order': self.order,
                 'group': self.group}
        if self.alpha != 31:
            value['alpha'] = self.alpha
        if self.fx:
            value['fx'] = self.fx_index
        # Corners are stored top left, bottom left, bottom right, top right; kept only if they are not that.
        for name, corners, (x, y, w, h) in (('target_corners', self.target, target), ('source_corners', self.source, source)):
            if corners != [[x, y], [x, y + h], [x + w, y + h], [x + w, y]]:
                value[name] = corners
        value['extra'] = self.extra.hex()
        return value


class Map:
    def __init__(self, data, texture, palettes):
        self.header = data[8:32]
        self.sections = sections(data)
        prts = self.sections.get('PRTS', b'')
        count = struct.unpack_from('<I', prts, 0)[0] if len(prts) >= 4 else 0
        self.parts = [Part(prts, 4 + PART_SIZE * i) for i in range(count)]
        self.texture = texture
        self.palettes = [[bgr555(c) for c in struct.unpack_from('<256H', p, 0)] for p in palettes]
        panl = self.sections.get('PANL', b'')
        self.panel_size = (panl[0], panl[1]) if len(panl) >= 4 else (0, 0)
        self.panel_head = panl[:4]
        w, h = self.panel_size
        self.panels = [panl[4 + PANEL_SIZE * i:4 + PANEL_SIZE * (i + 1)] for i in range(w * h)]
        try:
            self.animations = animations(self.sections.get('ANIM', b''))
        except (ValueError, struct.error):
            self.animations = []  # not understood: the reader keeps the section as it is

    def alternatives(self):
        """Pairs of groups that cover exactly the same rectangles: the game shows one of them at a time.

        Returns [[shown, hidden], ...]. The one listed later in the panels (higher order) is shown, as on
        Adventurer's Rest, where stone wells stand on the spots of boulders.
        """
        rects, orders = {}, {}
        for p in self.parts:
            rects.setdefault(p.group, set()).add(tuple(p.rects()[0]))
            orders[p.group] = max(orders.get(p.group, 0), p.order)
        pairs = []
        groups = sorted(rects)
        for i, a in enumerate(groups):
            for b in groups[i + 1:]:
                if rects[a] == rects[b]:
                    shown, hidden = (b, a) if (orders[b], b) > (orders[a], a) else (a, b)
                    pairs.append([shown, hidden])
        return pairs

    def drawn_parts(self):
        """Parts from back to front, so that the later one covers the earlier. FX parts and the hidden one of
        each pair of alternatives are left out.

        The file lists the panels from front to back (depth x + y goes down) and the parts of one panel from
        bottom to top, so the panels are reversed and the parts inside a panel keep their order."""
        panels = {}
        hidden = {pair[1] for pair in self.alternatives()}
        for p in self.parts:
            if not p.fx and p.group not in hidden:
                panels.setdefault(p.panel, []).append(p)
        return [p for key in reversed(list(panels)) for p in panels[key]]

    def bounds(self):
        rects = [p.rects()[0] for p in self.parts if not p.fx] or [(0, 0, 0, 0)]
        return (min(r[0] for r in rects), min(r[1] for r in rects),
                max(r[0] + r[2] for r in rects), max(r[1] + r[3] for r in rects))

    def picture(self):
        """(width, height, pixels, (left, top)) of the map put together; 0 is transparent."""
        left, top, right, bottom = self.bounds()
        width, height = right - left, bottom - top
        out = bytearray(width * height)
        tex = self.texture
        for part in self.drawn_parts():
            (tx, ty, tw, th), (sx, sy, sw, sh) = part.rects()
            for row in range(min(th, sh)):
                src = (sy + row) * TEXTURE_WIDTH + sx
                dst = (ty - top + row) * width + tx - left
                line = tex[src:src + min(tw, sw)]
                for k, value in enumerate(line):
                    if value:
                        out[dst + k] = value
        return width, height, bytes(out), (left, top)

    def heights(self):
        """Byte 0 of each panel, written like `heights` of ffta-maps-1: one row per line, - where there is no panel."""
        return rows(self.panel_grids().get('b00', []))

    def panel_grids(self):
        """One grid per byte of the 12-byte panels, as rows of numbers; bytes that are 0 everywhere are left out."""
        w, h = self.panel_size
        grids = {}
        for b in range(PANEL_SIZE):
            values = [panel[b] for panel in self.panels]
            if any(values):
                grids['b%02d' % b] = [values[y * w:(y + 1) * w] for y in range(h)]
        return grids


def rows(grid):
    """{"00": " 4  4  -", ...} as in ffta-maps-1."""
    width = max([len(str(v)) for row in grid for v in row] + [2])
    return {'%02d' % y: ' '.join(('-' if v == 0 else str(v)).rjust(width) for v in row) for y, row in enumerate(grid)}
