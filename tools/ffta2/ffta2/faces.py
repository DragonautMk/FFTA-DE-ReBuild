"""Portraits: menu/face_rom/face.pak, one face per file.

A face is a packed texture with a table that puts its pieces together, and 256 colours. Piece positions
count up from the bottom of the face.
"""
import struct

from .units import bgr555

FACE = ('menu/face_rom/face_rom.idx', 'menu/face_rom/face.pak')


class Face:
    def __init__(self, data):
        self.x00, self.x01, self.width, self.height, self.x06, count = struct.unpack_from('<BBHHBB', data, 0)
        p = 8
        sources = [struct.unpack_from('<4h', data, p + 8 * k) for k in range(count)]
        p += 8 * count
        targets = [struct.unpack_from('<4h', data, p + 8 * k) for k in range(count)]
        p += 8 * count
        self.pieces = [{'source': list(s), 'target': list(t)} for s, t in zip(sources, targets)]
        self.texture = data[p:p + self.width * self.height]
        p += self.width * self.height
        self.palette = [bgr555(c) for c in struct.unpack_from('<256H', data, p)]
        self.rest = data[p + 0x200:]

    def image(self):
        """(width, height, pixels) of the assembled face. The bottom-left corner is the origin."""
        width = max(t[0] + t[2] for t in (p['target'] for p in self.pieces))
        height = max(t[1] for t in (p['target'] for p in self.pieces))
        out = bytearray(width * height)
        for piece in self.pieces:
            sx, sy, w, h = piece['source']
            tx, ty = piece['target'][:2]
            for row in range(h):
                src = (sy + row) * self.width + sx
                dst = (height - ty + row) * width + tx
                out[dst:dst + w] = self.texture[src:src + w]
        return width, height, bytes(out)

    def info(self, width, height, pixels):
        used = sorted(set(pixels) - {0})
        value = {'size': [width, height], 'texture_size': [self.width, self.height],
                 'colors_used': len(used), 'pieces': self.pieces}
        if (self.x00, self.x01, self.x06) != (0, 2, 2):
            value['header'] = [self.x00, self.x01, self.x06]
        if self.rest:
            value['rest'] = self.rest.hex()
        return value
