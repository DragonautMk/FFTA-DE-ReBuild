"""Fixed-size records described by a list of fields, read to dicts and packed back.

A layout is a list of (name, format) in the order of the bytes, little-endian, without padding. Fields named by
offset (x2a) are not understood: they are left out of the dict when 0 and packed as 0 when missing, as are the
`optional` fields of a layout.
"""
import re
import struct

UNKNOWN = re.compile(r'x[0-9a-f]{2}$')


class Layout:
    def __init__(self, fields, optional=()):
        self.fields = fields
        self.optional = set(optional)
        self.format = '<' + ''.join(f for _, f in fields)
        self.size = struct.calcsize(self.format)
        assert all(struct.calcsize('<' + f) and f[-1] in 'bBhHiI' for _, f in fields)

    def read(self, data, offset=0):
        values = struct.unpack_from(self.format, data, offset)
        return {name: v for (name, _), v in zip(self.fields, values) if v or not (UNKNOWN.match(name) or name in self.optional)}

    def pack(self, record):
        return struct.pack(self.format, *(record.get(name, 0) for name, _ in self.fields))


def unknown(start, end, fmt='B'):
    """Fields named by offset for the bytes start to end (inclusive), one per byte."""
    return [('x%02x' % o, fmt) for o in range(start, end + 1)]


def trimmed(values, empty=0):
    """A list without its trailing empty values."""
    values = list(values)
    while values and values[-1] == empty:
        values.pop()
    return values


def padded(values, count, empty=0):
    return list(values) + [empty] * (count - len(values))
