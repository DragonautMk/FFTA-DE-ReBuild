"""FFTA2 world map: areas (sysdata file 8) and locations (file 9).

Area N (21 entries of 8 bytes, named by strings/04) holds the locations `first_node` to `last_node`, its
`weather` (an effect, 0 for none) and the chance in percent of it each day, and `landmass` (bits: 1 the
west, 2 the east, 4 Zellea). Location N (138 entries of 24 bytes, named by strings/05) is a place on the map;
missions' `location` is its number. `exit_to_area` is the area an exit leads to; `marker` is how it is shown
(9 an open exit, 10 and 11 closed ones; settlements, quest pins), changed to `unlock_N_marker` from story point
`unlock_N_story_progress` on or when byte counter `unlock_N_index` equals `unlock_N_value`. A `hidden`
location shows once save flag 106 + N is set; `menu` lists what a settlement offers.

After itsporkchopper's FFTA2 decompilation (ffta2-decomp-public, CC0): WorldMapAreaNodeRange and
WorldMapNodeDefinition.
"""
import struct

from ffta2 import abilities
from ffta2.records import Layout
from ffta2.units import bgr555

SYSDATA = abilities.SYSDATA
AREA_FILE, LOCATION_FILE = 8, 9
AREA_NAMES, LOCATION_NAMES = 4, 5
HIDDEN_FLAG = 0x6a
MENU = ['shop', 'pub', 'auction_house', 'aerodrome', 'bit_4', 'bit_5', 'bit_6', 'bit_7']

AREA = Layout([('x00', 'B'), ('first_node', 'B'), ('last_node', 'B'), ('weather_chance', 'B'), ('weather', 'B'),
               ('landmass', 'B'), ('x06', 'B'), ('x07', 'B')])
UNLOCK = [('unlock_%d_%s' % (k, f), t) for k in (1, 2)
          for f, t in (('story_progress', 'H'), ('index', 'H'), ('value', 'B'), ('marker', 'B'))]
LOCATION = Layout([('x00', 'B'), ('x01', 'B'), ('x02', 'B'), ('exit_to_area', 'B'), ('marker', 'B'), ('x05', 'B'),
                   *UNLOCK, ('hidden', 'B'), ('x13', 'B'), ('x14', 'B'), ('menu', 'B'), ('x16', 'B'), ('x17', 'B')],
                  optional=[name for name, _ in UNLOCK])
assert AREA.size == 8 and LOCATION.size == 24


def _name(names, n):
    return names[n] if n < len(names) else ''


def read_areas(data, names=()):
    return {n: dict({'name': _name(names, n)}, **AREA.read(data, n * AREA.size)) for n in range(len(data) // AREA.size)}


def pack_areas(areas):
    return b''.join(AREA.pack(areas[n]) for n in sorted(areas))


def read_locations(data, names=(), areas=None):
    out = {}
    for n in range(len(data) // LOCATION.size):
        v = LOCATION.read(data, n * LOCATION.size)
        v['menu'] = [MENU[b] for b in range(8) if v['menu'] >> b & 1]
        v['hidden'] = bool(v['hidden']) if v['hidden'] in (0, 1) else v['hidden']
        out[n] = dict({'name': _name(names, n)}, **v)
        for a, area in (areas or {}).items():
            if a and area['first_node'] <= n <= area['last_node']:
                out[n]['area'] = a
    return out


def pack_locations(locations):
    out = b''
    for n in sorted(locations):
        v = dict(locations[n], menu=sum(1 << MENU.index(m) for m in locations[n]['menu']))
        v['hidden'] = int(v['hidden'])
        out += LOCATION.pack(v)
    return out


# The pictures and routes of the map (worldmap/ in pc.bin). World.bin: one point per area (point N is area N + 1)
# and the routes between them; AREA_NN_<name>.bin: one point per location of area NN (first_node + N) and the
# routes between them; ship_line.bin: the ship's route. A route joins points `ends` along `path`, in map pixels.
# NN.tex is the picture of area NN (4 bits a pixel); kakusi/nodeNNN.bin the piece put into it when the hidden
# location NNN is shown; node_gra.bin a 32x48 picture of each location, shown in its info panel.
WORLD_ROUTES, SHIP_LINE = 'worldmap/World.bin', 'worldmap/ship_line.bin'
AREA_FILES = ['NONE', 'TARGO', 'KAMOA', 'BATISTO', 'BISGA', 'GRASS', 'ALDANA', 'SEDRY', 'GARELIA', 'MORLABELLA',
              'FROGIS', 'TRAMEDINO', 'NAZAN', 'AISEN', 'SANDALSA', 'LUPI', 'DELGANTUA', 'GOGUE', 'CUSILI', 'NEZLO',
              'ZELEIA']
NODE_PICTURES, NODE_PICTURE_SIZE = 'worldmap/node_gra.bin', 0x810
WORLD_LAYOUT, WORLD_TEXTURES = 'menu/dsl_bin/us/World_gra_dsl.bin', ['Map_under', 'World_gra']


def area_routes_file(n):
    return 'worldmap/AREA_%02d_%s.bin' % (n, AREA_FILES[n])


def area_picture_file(n):
    return 'worldmap/%02d.tex' % n


def hidden_picture_file(n):
    return 'worldmap/kakusi/node%03d.bin' % n


def read_routes(data):
    count, route_count = struct.unpack_from('<ii', data)
    points = [list(struct.unpack_from('<hh', data, 8 + 4 * i)) for i in range(count)]
    base = 8 + 4 * count
    path_base = base + 8 * route_count
    routes = []
    for i in range(route_count):
        a, b, first, last = struct.unpack_from('<4h', data, base + 8 * i)
        route = {'ends': [a, b], 'path': [list(struct.unpack_from('<hh', data, path_base + 4 * k)) for k in range(first, last + 1)]}
        if first != sum(len(r['path']) for r in routes):
            route['first'] = first
        routes.append(route)
    used = max([r.get('first', 0) + len(r['path']) for r in routes] + [sum(len(r['path']) for r in routes)])
    out = {'points': points, 'routes': routes}
    if len(data) > path_base + 4 * used:
        out['rest'] = data[path_base + 4 * used:].hex()
    return out


def pack_routes(value):
    head, path, at = b'', [], 0
    for r in value['routes']:
        first = r.get('first', at)
        head += struct.pack('<4h', *r['ends'], first, first + len(r['path']) - 1)
        while len(path) < first + len(r['path']):
            path.append(None)
        path[first:first + len(r['path'])] = r['path']
        at = first + len(r['path'])
    return (struct.pack('<ii', len(value['points']), len(value['routes'])) + b''.join(struct.pack('<hh', *p) for p in value['points'])
            + head + b''.join(struct.pack('<hh', *p) for p in path) + bytes.fromhex(value.get('rest', '')))


def read_area_picture(data):
    """(width, height, pixels, palette) of NN.tex: a header (width, height, format, palette size and offset) and
    4-bit pixels."""
    width, height, fmt, _, palette_size, palette_at = struct.unpack_from('<hhbBhi', data)
    assert fmt == 1, fmt
    body = data[16:]
    pixels = bytes(body[i // 2] >> 4 * (i & 1) & 15 for i in range(width * height))
    palette = [bgr555(c) for c in struct.unpack_from('<%dH' % (palette_size // 2), body, palette_at)]
    return width, height, pixels, palette


def read_hidden_picture(data):
    """(x, y, width, height, pixels) of a kakusi piece, in pixels: x and width are stored in bytes (two pixels)."""
    x, y, width, height = struct.unpack_from('<4h', data)
    if len(data) != 8 + width * height:
        return None
    body = data[8:]
    pixels = bytes(body[i // 2] >> 4 * (i & 1) & 15 for i in range(width * 2 * height))
    return 2 * x, y, 2 * width, height, pixels


def read_node_pictures(data):
    """Per location (width, height, pixels, palette): 0x810-byte records of 32x48 8-bit pixels and 256 colours."""
    out = []
    for n in range(len(data) // NODE_PICTURE_SIZE):
        record = data[n * NODE_PICTURE_SIZE:(n + 1) * NODE_PICTURE_SIZE]
        width, height, _, palette_at = struct.unpack_from('<HHII', record)
        body = record[16:]
        out.append((width, height, body[:width * height], [bgr555(c) for c in struct.unpack_from('<256H', body, palette_at)]))
    return out


def _ui_texture(data):
    """A menu texture (menu/dst_bin): RGBA rows and its rectangles. Formats 1 (16 colours, 0 clear) and 4
    (A3I5: 32 colours and 8 levels of alpha, a palette of 32 colours per bank)."""
    palette_size, width, height, fmt, count = struct.unpack_from('<HHHBB', data)
    rects = [struct.unpack_from('<4H', data, 8 + 8 * k) for k in range(count)]
    p = 8 + 8 * count
    size = width * height // (2 if fmt == 1 else 1)
    texels, colors = data[p:p + size], [bgr555(c) for c in struct.unpack_from('<%dH' % (palette_size // 2), data, p + size)]
    return {'width': width, 'height': height, 'format': fmt, 'texels': texels, 'colors': colors, 'rects': rects}


def _texel(t, x, y, bank):
    i = y * t['width'] + x
    if t['format'] == 1:
        v = t['texels'][i // 2] >> 4 * (i & 1) & 15
        return t['colors'][16 * bank + v] + (255,) if v else None
    v = t['texels'][i]
    alpha = (v >> 5) * 255 // 7
    return t['colors'][32 * bank + (v & 31)] + (alpha,) if alpha else None


def world_picture(archive):
    """(width, height, RGBA bytes) of the world map: layout 0 of the World_gra menu layout, the sea and frame of
    Map_under and the 20 areas of World_gra (each in its own colours) put where the layout places them."""
    layout = archive.get(WORLD_LAYOUT)
    textures = [_ui_texture(archive.get('menu/dst_bin/%s_dst.bin' % name)) for name in WORLD_TEXTURES]
    first = struct.unpack_from('<H', layout, 6)[0]
    count, _, _, width, height = struct.unpack_from('<IhhHH', layout, first)
    sizes = {1: 0x14, 2: 0x18, 3: 0x10, 4: 0x18}
    canvas = bytearray(width * height * 4)
    p = first + 12
    for _ in range(count):
        kind = layout[p + 5]
        x, y, w, h = struct.unpack_from('<4h', layout, p + 8)
        if kind == 2:
            texture, rect, bank = layout[p + 20], layout[p + 21], layout[p + 23]
            if texture < len(textures):
                t = textures[texture]
                rx, ry, rw, rh = t['rects'][rect]
                for ty in range(max(0, y), min(height, y + h)):
                    for tx in range(max(0, x), min(width, x + w)):
                        c = _texel(t, rx + (tx - x) * rw // w, ry + (ty - y) * rh // h, bank)
                        if c:
                            q = 4 * (ty * width + tx)
                            a = c[3]
                            for k in range(3):
                                canvas[q + k] = (c[k] * a + canvas[q + k] * (255 - a)) // 255
                            canvas[q + 3] = max(canvas[q + 3], a)
        p += sizes.get(kind, 0)
    return width, height, bytes(canvas)
