"""Indexed PNG writing with the standard library."""
import struct
import zlib


def _chunk(kind, body):
    return struct.pack('>I', len(body)) + kind + body + struct.pack('>I', zlib.crc32(kind + body) & 0xFFFFFFFF)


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
