"""Battle maps: map/rom/MapData (pieces, panels), TexData (pixels), PlttData (colours) and MapCtrl.bin.

A map file is a list of sections, each a 4-letter name and its size. PRTS holds the pieces that put the picture
together from the texture, PANL the grid of panels. The others are kept as they are.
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


class Part:
    def __init__(self, data, p):
        corners = [struct.unpack_from('<hhxxhhxx', data, p + 12 * k) for k in range(4)]
        self.target = [list(c[:2]) for c in corners]
        self.source = [list(c[2:]) for c in corners]
        self.extra = data[p + 48:p + 60]
        self.primary = data[p + 51]
        self.fx_index = data[p + 55]
        self.fx = bool(struct.unpack_from('<H', data, p + 56)[0] & 1)

    def rects(self):
        (tx0, ty0), (tx1, ty1) = self.target[0], self.target[2]
        (sx0, sy0), (sx1, sy1) = self.source[0], self.source[2]
        return (tx0, ty0, tx1 - tx0, ty1 - ty0), (sx0, sy0, sx1 - sx0, sy1 - sy0)

    def info(self):
        target, source = self.rects()
        value = {'target': list(target), 'source': list(source), 'primary': self.primary}
        if self.fx:
            value['fx'] = self.fx_index
        if [self.target[1], self.target[3]] != [[target[0] + target[2], target[1]], [target[0], target[1] + target[3]]]:
            value['target_corners'] = self.target
        if [self.source[1], self.source[3]] != [[source[0] + source[2], source[1]], [source[0], source[1] + source[3]]]:
            value['source_corners'] = self.source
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

    def drawn_parts(self):
        """Parts in drawing order, as the FFTA2 Editor: the later one covers the earlier. FX parts are left out."""
        return sorted((p for p in self.parts if not p.fx), key=lambda p: p.primary, reverse=True)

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
