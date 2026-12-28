"""Unit sprites: UnitSst (frame layouts, palettes, animations) and UnitCg (pixels)."""
import struct

from .rom import lz10

# Low byte of an animation key: which picture of the action it is. Same names as ffta-animations-1.
VIEWS = {0x00: 'front', 0x01: 'front_2', 0x02: 'front_3', 0x10: 'back', 0x11: 'back_2', 0x12: 'back_3'}
FRAMES_KEY, PALETTES_KEY = 0xFF, 0xF0
NO_COLOR = (255, 0, 255)


def bgr555(value):
    return ((value & 31) * 255 // 31, (value >> 5 & 31) * 255 // 31, (value >> 10 & 31) * 255 // 31)


def hex_color(rgb):
    return '#%02x%02x%02x' % rgb


class UnitSprite:
    def __init__(self, sst, cg):
        self.sst, self.cg = sst, cg
        self.nodes = {}
        pending = [0]
        while pending:
            i = pending.pop()
            key, offset, left, right = struct.unpack_from('<hHhh', sst, 8 * i)
            self.nodes[key & 0xFFFF] = offset * 0x10
            pending += [child for child in (left, right) if child != -1]

        layouts = lz10(sst, self.nodes[FRAMES_KEY] + 4)[0]
        self.frames = []
        for i in range(struct.unpack_from('<H', layouts, 0)[0] >> 3):
            pieces_at, value, pixels_at = struct.unpack_from('<HHI', layouts, 8 * i)
            count = struct.unpack_from('<I', layouts, pieces_at)[0]
            pieces = [struct.unpack_from('<4h', layouts, pieces_at + 4 + 8 * k) for k in range(count)]
            self.frames.append({'pieces': pieces, 'pixels_at': pixels_at, 'value': value})

        colors = lz10(sst, self.nodes[PALETTES_KEY] + 4)[0]
        # As in the editor: 128 colours if the first frame uses an index outside the 32 of 224..255.
        first = self.pixels(0)
        self.colors = 32
        if len(colors) % 0x100 == 0 and any(c and c not in (126, 191) and c < 224 for c in first):
            self.colors = 128
        self.first_index = 224 if self.colors == 32 else 0
        size = 2 * self.colors
        self.palettes = [[bgr555(c) for c in struct.unpack_from('<%dH' % self.colors, colors, size * k)]
                         for k in range(len(colors) // size)]

    def pixels(self, i):
        return lz10(self.cg, self.frames[i]['pixels_at'])[0]

    def bounds(self):
        """(left, top, right, bottom) of all frames, relative to the unit's place."""
        pieces = [p for f in self.frames for p in f['pieces']]
        return (min(p[0] for p in pieces), min(p[1] for p in pieces),
                max(p[0] + p[2] for p in pieces), max(p[1] + p[3] for p in pieces))

    def sheet(self, per_row=16):
        """Every frame in a cell of the same size, per_row in a row. Returns (width, height, pixels, info)."""
        left, top, right, bottom = self.bounds()
        cw, ch = right - left, bottom - top
        rows = (len(self.frames) + per_row - 1) // per_row
        width, height = cw * per_row, ch * rows
        out = bytearray(width * height)
        boxes = []
        for i, frame in enumerate(self.frames):
            cx, cy = i % per_row * cw - left, i // per_row * ch - top
            data = self.pixels(i)
            q = 0
            for x, y, w, h in frame['pieces']:
                for row in range(h):
                    start = (cy + y + row) * width + cx + x
                    out[start:start + w] = data[q:q + w]
                    q += w
            fx = min(p[0] for p in frame['pieces'])
            fy = min(p[1] for p in frame['pieces'])
            boxes.append([fx - left, fy - top,
                          max(p[0] + p[2] for p in frame['pieces']) - fx,
                          max(p[1] + p[3] for p in frame['pieces']) - fy])
        info = {'frames': len(self.frames), 'frame_size': [cw, ch], 'origin': [-left, -top],
                'colors': self.colors, 'first_index': self.first_index,
                'palettes': [[hex_color(c) for c in p] for p in self.palettes],
                'boxes': boxes, 'pieces': [[list(p) for p in f['pieces']] for f in self.frames]}
        if any(f['value'] for f in self.frames):
            info['frame_values'] = [f['value'] for f in self.frames]
        return width, height, bytes(out), info

    def png_palette(self, k=0):
        full = [NO_COLOR] * 256
        for i, c in enumerate(self.palettes[k]):
            full[self.first_index + i] = c
        return full

    def animations(self):
        """Actions in the shape of ffta-animations-1.

        Fields whose meaning is unknown are named after their offset in the 16-byte step; a missing one is 0.
        """
        actions = {}
        for key in sorted(self.nodes):
            if key in (FRAMES_KEY, PALETTES_KEY):
                continue
            offset = self.nodes[key]
            data = lz10(self.sst, offset + 4)[0]
            count, alpha, texture = struct.unpack_from('<HBB', data, 0)
            steps = []
            for k in range(count):
                op, palette, time, depth, flags, frame, event, x, y, x0e = struct.unpack_from('<BBhhBBhhhh', data,
                                                                                            4 + 16 * k)
                step = {'frame': frame, 'time': time}
                flip = ('x' if flags & 2 else '') + ('y' if flags & 4 else '')
                if flip:
                    step['flip'] = flip
                step.update({'op': op, 'flags': flags})
                if x or y:
                    step['at'] = [x, y]
                step.update({k: v for k, v in (('palette', palette), ('depth', depth), ('event', event), ('x0e', x0e))
                             if v})
                steps.append(step)
            action = actions.setdefault('%02d' % (key >> 8), {})
            view = VIEWS.get(key & 0xFF, 'view_%02x' % (key & 0xFF))
            action[view] = steps
            header = self.sst[offset + 2:offset + 4].hex()
            if alpha or texture or header != '0300':
                action.setdefault('values', {})[view] = {'alpha': alpha, 'texture': texture, 'header': header}
        return actions
