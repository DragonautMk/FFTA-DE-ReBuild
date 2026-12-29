"""Indexed PNG reading and writing with the standard library."""
import struct
import zlib


def _chunk(kind, body):
    return struct.pack('>I', len(body)) + kind + body + struct.pack('>I', zlib.crc32(kind + body) & 0xFFFFFFFF)


def read(data):
    """(width, height, pixels, palette) of an indexed PNG (colour type 3, 1 to 8 bits, not interlaced): one byte
    per pixel, rows top to bottom, and the palette as RGB tuples."""
    if data[:8] != b'\x89PNG\r\n\x1a\n':
        raise ValueError('not a PNG')
    p, idat, palette = 8, b'', []
    while p < len(data):
        size, kind = struct.unpack_from('>I4s', data, p)
        body = data[p + 8:p + 8 + size]
        if kind == b'IHDR':
            width, height, depth, colour, _, _, interlace = struct.unpack('>IIBBBBB', body)
            if colour != 3 or interlace:
                raise ValueError('only indexed PNGs without interlace are read')
        elif kind == b'PLTE':
            palette = [tuple(body[i:i + 3]) for i in range(0, len(body), 3)]
        elif kind == b'IDAT':
            idat += body
        p += 12 + size
    raw = zlib.decompress(idat)
    stride = (width * depth + 7) // 8
    bpp = 1
    rows, prev, q = [], bytearray(stride), 0
    for _ in range(height):
        kind, line = raw[q], bytearray(raw[q + 1:q + 1 + stride])
        q += 1 + stride
        for i in range(stride):
            a = line[i - bpp] if i >= bpp else 0
            b = prev[i]
            c = prev[i - bpp] if i >= bpp else 0
            if kind == 1:
                line[i] = (line[i] + a) & 255
            elif kind == 2:
                line[i] = (line[i] + b) & 255
            elif kind == 3:
                line[i] = (line[i] + (a + b) // 2) & 255
            elif kind == 4:
                pa, pb, pc = abs(b - c), abs(a - c), abs(a + b - 2 * c)
                line[i] = (line[i] + (a if pa <= pb and pa <= pc else b if pb <= pc else c)) & 255
        rows.append(line)
        prev = line
    if depth == 8:
        pixels = b''.join(bytes(r[:width]) for r in rows)
    else:
        per, mask = 8 // depth, (1 << depth) - 1
        pixels = bytes((r[x // per] >> ((per - 1 - x % per) * depth)) & mask for r in rows for x in range(width))
    return width, height, pixels, palette


def indexed(width, height, pixels, palette, transparent=0):
    """PNG bytes of 8-bit pixels (one byte each, rows top to bottom) with up to 256 RGB colours."""
    rows = b''.join(b'\0' + bytes(pixels[y * width:(y + 1) * width]) for y in range(height))
    plte = b''.join(bytes(c) for c in palette)
    alpha = bytes(255 if i != transparent else 0 for i in range(transparent + 1))
    return (b'\x89PNG\r\n\x1a\n'
            + _chunk(b'IHDR', struct.pack('>IIBBBBB', width, height, 8, 3, 0, 0, 0))
            + _chunk(b'PLTE', plte)
            + _chunk(b'tRNS', alpha)
            + _chunk(b'IDAT', zlib.compress(rows, 9))
            + _chunk(b'IEND', b''))


def rgba(width, height, pixels):
    """PNG bytes of RGBA pixels (four bytes each, rows top to bottom)."""
    rows = b''.join(b'\0' + bytes(pixels[y * width * 4:(y + 1) * width * 4]) for y in range(height))
    return (b'\x89PNG\r\n\x1a\n'
            + _chunk(b'IHDR', struct.pack('>IIBBBBB', width, height, 8, 6, 0, 0, 0))
            + _chunk(b'IDAT', zlib.compress(rows, 9))
            + _chunk(b'IEND', b''))
