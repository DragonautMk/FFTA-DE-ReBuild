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
from ffta2 import abilities
from ffta2.records import Layout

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
