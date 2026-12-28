"""FFTA2 missions (quests) from system/rom/sysdata.pak.

Mission N is named by entry N of strings/06 and described by strings/35. Sysdata file 10 holds 8 bytes per
mission: its battle (an entry of entrydata, see battles.py) and the events before and after it. File 11 holds
100 bytes per mission: kind, rank, regions, what must be done or owned to take it, fee, days, dispatch stats,
the map it is fought on, the rewards, and its place in the Quest Report (`report`: 1 to 400 on its grid of
20 by 20, row by row; 0 for missions not listed there). `location` is an entry of strings/05; `map` the number of a map of
maps.json (`number`). An item reward is 16 bits: item in the low 10, count in the high 6.

In the game the fee is information_fee x 100 gil and the AP reward_ap x 10. `quest_type` is named by entry
35 + quest_type of strings/17 (Battle, Headhunt, Item Recovery, ..., Defeat Mark). The notice of mission N is
entry N of the text table quests; the first line of the text of its event_before is the victory condition.
These were checked against Devin Morgan's FFTA2 FAQ (GameFAQs, 2011): rank, fee, days, AP, clan points, gil,
items, the four clan talents rewarded and needed, and the quest types agree for nearly all 300 quests.

The layout and the names follow Rurusachi's ffta2-editor (MIT License, Copyright (c) 2025 Rurusachi); FFTA's
names are used where they mean the same (information_fee, reward_gil, required_item_1, dispatch_favored_job).
"""
from ffta2 import abilities
from ffta2.records import Layout, unknown

SYSDATA = abilities.SYSDATA
INFO_FILE, DATA_FILE = 10, 11
NAME_TABLE, DESCRIPTION_TABLE, LOCATION_TABLE, REGION_TABLE = 6, 35, 5, 4

INFO = Layout([('battle', 'H'), ('info_x02', 'H'), ('event_before', 'H'), ('event_after', 'H')])
DATA = Layout([
    ('type', 'B'), ('group', 'B'), ('rank', 'B'), ('region_bits', 'B'), ('story_progress', 'H'), ('flag', 'H'),
    ('requirement_index', 'H'), ('requirement_value', 'B'), ('month', 'B'), ('day', 'B'), ('x0d', 'B'),
    ('required_ability', 'H'), ('days', 'B'), ('retry_delay_days', 'B'), ('repeat_delay_days', 'B'),
    ('information_fee', 'B'), ('required_item_1', 'H'), ('required_item_1_count', 'B'), ('x17', 'B'),
    ('required_item_2', 'H'), ('required_item_2_count', 'B'), ('x1b', 'B'),
    ('negotiation', 'B'), ('aptitude', 'B'), ('teamwork', 'B'), ('adaptability', 'B'), ('x20', 'B'),
    ('location', 'B'), ('map', 'H'), *unknown(0x24, 0x29), ('dispatch', 'B'), *unknown(0x2b, 0x2c),
    ('quest_type', 'B'), ('x2e', 'B'),
    ('dispatch_favored_job', 'B'), *unknown(0x30, 0x4b),
    ('reward_gil', 'H'), ('reward_ap', 'B'), ('reward_cp', 'B'),
    ('reward_1', 'H'), ('reward_2', 'H'), ('reward_3', 'H'), ('reward_4', 'H'), ('reward_4_flag', 'H'),
    ('reward_negotiation', 'B'), ('reward_aptitude', 'B'), ('reward_teamwork', 'B'), ('reward_adaptability', 'B'),
    ('reward_exp', 'B'), ('x5f', 'B'), ('report', 'H'), *unknown(0x62, 0x63)])
assert INFO.size == 8 and DATA.size == 100

REGIONS = ['bit_0', 'targ', 'camoa', 'graszton', 'moorabella', 'fluorgis', 'goug', 'story?']
MONTHS = ['none', 'blackfrost', 'skyfrost', 'greenfire', 'bloodfire', 'rosefire', 'coppersun', 'goldsun',
          'silversun', 'ashleaf', 'mistleaf', 'emberleaf', 'plumfrost']


def mission(info, data, n, names=()):
    out = {'name': names[n] if n < len(names) else ''}
    out.update(INFO.read(info, n * INFO.size))
    d = DATA.read(data, n * DATA.size)
    bits = d.pop('region_bits')
    d['regions'] = [REGIONS[b] for b in range(8) if bits >> b & 1]
    d['month'] = MONTHS[d['month']] if d['month'] < len(MONTHS) else d['month']
    d['rewards'] = [{'item': v & 0x3ff, 'count': v >> 10} for v in (d.pop('reward_%d' % k) for k in range(1, 5))]
    while d['rewards'] and d['rewards'][-1] == {'item': 0, 'count': 0}:
        d['rewards'].pop()
    out.update(d)
    return out


def pack_mission(item):
    d = dict(item)
    d['region_bits'] = sum(1 << REGIONS.index(r) for r in item['regions'])
    d['month'] = MONTHS.index(item['month']) if isinstance(item['month'], str) else item['month']
    for k, reward in enumerate(item['rewards'], 1):
        d['reward_%d' % k] = reward['item'] | reward['count'] << 10
    return INFO.pack(d), DATA.pack(d)


def read_missions(sysdata, names=()):
    info, data = sysdata[INFO_FILE], sysdata[DATA_FILE]
    return {n: mission(info, data, n, names) for n in range(len(info) // INFO.size)}


def pack_missions(found):
    """Bytes of files 10 and 11, for checking that reading loses nothing."""
    packed = [pack_mission(found[n]) for n in sorted(found)]
    return b''.join(i for i, _ in packed), b''.join(d for _, d in packed)
