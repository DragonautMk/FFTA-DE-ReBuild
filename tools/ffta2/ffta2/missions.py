"""FFTA2 missions (quests) from system/rom/sysdata.pak.

Mission N is named by entry N of strings/06 and described by strings/35. Sysdata file 10 holds 8 bytes per
mission: its battle (an entry of entrydata, see battles.py) and the events before and after it. File 11 holds
100 bytes per mission: kind, rank, regions, what must be done or owned to take it, fee, days, dispatch stats,
the map it is fought on, what it sets when done, and the rewards. `location` is an entry of strings/05; `map` the
number of a map of maps.json (`number`). An item reward is 16 bits: item in the low 10, count in the high 6.

File 15 holds 4 bytes per mission: its place in the Quest Report and the lines drawn from it. `report` is 1 to 400
on the report's grid of 20 by 20, row by row (0 for missions not listed there); `report_lines` names the neighbours
a line goes to. `report_order` (file 11) is the order of the missions, which is their place for all but four.

What a mission needs to be offered: story point `story_progress` (set by events), `flag`, byte counter
`requirement_index` at least `requirement_value`, `month`, `day`, `required_ability`. Finishing mission N sets flag
736 + N, and `on_success_1`/`_2`: each sets its `_flag` and changes the counter it names (`_change` set, add or
subtract `_value`). Otherwise `on_failure_1`/`_2` are applied; `on_failure_2_flag` is cleared rather than set.

In the game the fee is information_fee x 100 gil and the AP reward_ap x 10. `quest_type` is named by entry
35 + quest_type of strings/17 (Battle, Headhunt, Item Recovery, ..., Defeat Mark). The notice of mission N is
entry N of the text table quests; the first line of the text of its event_before is the victory condition.
These were checked against Devin Morgan's FFTA2 FAQ (GameFAQs, 2011): rank, fee, days, AP, clan points, gil,
items, the four clan talents rewarded and needed, and the quest types agree for nearly all 300 quests.

The layout and the names follow Rurusachi's ffta2-editor (MIT License, Copyright (c) 2025 Rurusachi); FFTA's
names are used where they mean the same (information_fee, reward_gil, required_item_1, dispatch_favored_job,
on_success_1). File 15, the save operations and the conditions are read as itsporkchopper's FFTA2 decompilation
(ffta2-decomp-public, CC0) documents them (EntryGridCellRecord, MenuEntryDefinition).
"""
from ffta2 import abilities
from ffta2.records import Layout

SYSDATA = abilities.SYSDATA
INFO_FILE, DATA_FILE, GRID_FILE = 10, 11, 15
NAME_TABLE, DESCRIPTION_TABLE, LOCATION_TABLE, REGION_TABLE = 6, 35, 5, 4

INFO = Layout([('battle', 'H'), ('battle_script', 'H'), ('event_before', 'H'), ('event_after', 'H')])
DATA = Layout([
    ('type', 'B'), ('group', 'B'), ('rank', 'B'), ('region_bits', 'B'), ('story_progress', 'H'), ('flag', 'H'),
    ('requirement_index', 'H'), ('requirement_value', 'B'), ('month', 'B'), ('day', 'B'), ('listing_days', 'B'),
    ('required_ability', 'H'), ('days', 'B'), ('retry_delay_days', 'B'), ('repeat_delay_days', 'B'),
    ('information_fee', 'B'), ('required_item_1', 'H'), ('required_item_1_count', 'B'), ('x17', 'B'),
    ('required_item_2', 'H'), ('required_item_2_count', 'B'), ('x1b', 'B'),
    ('negotiation', 'B'), ('aptitude', 'B'), ('teamwork', 'B'), ('adaptability', 'B'), ('map_marker', 'B'),
    ('location', 'B'), ('map', 'H'), ('palette_variant', 'B'), ('map_effect', 'B'), ('map_effect_sequence', 'B'),
    ('stream', 'B'), ('music', 'B'), ('unit_slots', 'B'), ('dispatch', 'B'), ('result_message', 'B'),
    ('result_unlock', 'B'), ('quest_type', 'B'), ('dispatch_scale', 'B'),
    ('dispatch_favored_job', 'B'), ('dispatch_favored_job_2', 'B'), ('dispatch_second_job', 'B'),
    ('dispatch_second_job_2', 'B'), ('x33', 'B'),
    *[(f'{when}{suffix}', fmt) for when in ('on_success_1', 'on_success_2', 'on_failure_1', 'on_failure_2')
      for suffix, fmt in (('_flag', 'H'), ('', 'H'), ('_change', 'B'), ('_value', 'B'))],
    ('reward_gil', 'H'), ('reward_ap', 'B'), ('reward_cp', 'B'),
    ('reward_1', 'H'), ('reward_2', 'H'), ('reward_3', 'H'), ('reward_4', 'H'), ('result_flag', 'H'),
    ('reward_negotiation', 'B'), ('reward_aptitude', 'B'), ('reward_teamwork', 'B'), ('reward_adaptability', 'B'),
    ('reward_exp', 'B'), ('x5f', 'B'), ('report_order', 'H'), ('listed_as_one', 'B'), ('dispatch_days', 'B')],
    optional=('palette_variant', 'map_effect', 'map_effect_sequence', 'stream', 'music', 'unit_slots',
              'result_message', 'dispatch_scale', 'dispatch_favored_job_2', 'dispatch_second_job',
              'dispatch_second_job_2', 'listed_as_one', 'dispatch_days'))
GRID = Layout([('column', 'B'), ('row', 'B'), ('line_bits', 'B'), ('x03', 'B')])
assert INFO.size == 8 and DATA.size == 100 and GRID.size == 4
SAVE_OPERATIONS = ('on_success_1', 'on_success_2', 'on_failure_1', 'on_failure_2')
CHANGES = ['set', 'add', 'subtract', 'change_3']
# Bit N of a report place: a line to this neighbour.
LINES = ['east', 'northeast', 'north', 'northwest', 'west', 'southwest', 'south', 'southeast']
GRID_SIZE = 20

REGIONS = ['in_report', 'targ', 'camoa', 'graszton', 'moorabella', 'fluorgis', 'goug', 'retry_on_defeat?']
MONTHS = ['none', 'blackfrost', 'skyfrost', 'greenfire', 'bloodfire', 'rosefire', 'coppersun', 'goldsun',
          'silversun', 'ashleaf', 'mistleaf', 'emberleaf', 'plumfrost']


def mission(info, data, n, names=(), grid=b''):
    out = {'name': names[n] if n < len(names) else ''}
    out.update(INFO.read(info, n * INFO.size))
    d = DATA.read(data, n * DATA.size)
    for when in SAVE_OPERATIONS:
        keys = [when + s for s in ('_flag', '', '_change', '_value')]
        if not any(d[k] for k in keys):
            for k in keys:
                del d[k]
        else:
            d[when + '_change'] = CHANGES[d[when + '_change']]
    bits = d.pop('region_bits')
    d['regions'] = [REGIONS[b] for b in range(8) if bits >> b & 1]
    d['month'] = MONTHS[d['month']] if d['month'] < len(MONTHS) else d['month']
    d['rewards'] = [{'item': v & 0x3ff, 'count': v >> 10} for v in (d.pop('reward_%d' % k) for k in range(1, 5))]
    while d['rewards'] and d['rewards'][-1] == {'item': 0, 'count': 0}:
        d['rewards'].pop()
    out.update(d)
    if grid:
        g = GRID.read(grid, n * GRID.size)
        placed = (g['column'], g['row']) != (255, 255)
        out['report'] = g['row'] * GRID_SIZE + g['column'] + 1 if placed else 0
        out['report_lines'] = [LINES[b] for b in range(8) if g['line_bits'] >> b & 1]
        if 'x03' in g:
            out['report_x03'] = g['x03']
    return out


def pack_mission(item):
    d = dict(item)
    for when in SAVE_OPERATIONS:
        if when + '_change' in d:
            d[when + '_change'] = CHANGES.index(d[when + '_change'])
    d['region_bits'] = sum(1 << REGIONS.index(r) for r in item['regions'])
    d['month'] = MONTHS.index(item['month']) if isinstance(item['month'], str) else item['month']
    for k, reward in enumerate(item['rewards'], 1):
        d['reward_%d' % k] = reward['item'] | reward['count'] << 10
    return INFO.pack(d), DATA.pack(d)


def read_missions(sysdata, names=()):
    info, data = sysdata[INFO_FILE], sysdata[DATA_FILE]
    grid = sysdata[GRID_FILE] if len(sysdata) > GRID_FILE else b''
    return {n: mission(info, data, n, names, grid) for n in range(len(info) // INFO.size)}


def pack_report(item):
    place = item['report']
    column, row = ((place - 1) % GRID_SIZE, (place - 1) // GRID_SIZE) if place else (255, 255)
    return GRID.pack({'column': column, 'row': row, 'x03': item.get('report_x03', 0),
                      'line_bits': sum(1 << LINES.index(d) for d in item['report_lines'])})


def pack_report_grid(found):
    """Bytes of file 15."""
    return b''.join(pack_report(found[n]) for n in sorted(found))


def pack_missions(found):
    """Bytes of files 10 and 11, for checking that reading loses nothing."""
    packed = [pack_mission(found[n]) for n in sorted(found)]
    return b''.join(i for i, _ in packed), b''.join(d for _, d in packed)
