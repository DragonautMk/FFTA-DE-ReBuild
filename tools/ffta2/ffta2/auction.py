"""FFTA2 auctions: the clan auctions of sysdata files 27 to 34.

An area is a region (strings/04, 1 to 19; the world map's table 8 gives the places of each); the auction
houses (file 32) put up the areas of their `lots`. Per area (file 27): the chips each bidder starts with, the
clan that holds it at first (`champion`), the length of a round in frames and its `ticks` (when, in percent of
the round, and which rank gets a free 5-point chip), and (file 33) the eight items one of which, drawn at random,
comes with the area. Bidders (file 28) are clans named by strings/13 and described by strings/54 (32 is the
player's clan): when they join a house, how much they want each area, and the job whose sprite they show.
Milestones (file 29) reward the player's auction counts (labels strings/07 128 + N); `holding_bonus` (file 30)
raises join and claim chances by the number of areas held; `chip_shop` (file 31) sells chips for clan points;
file 34 lists the prize of each house for winning all its lots.

The layout follows itsporkchopper's FFTA2 decompilation (ffta2-decomp-public, CC0): AuctionGroupRecord,
AuctionBidderData, AuctionByteRow, AuctionActionChoiceData, AuctionAssignmentGroupData, AuctionRewardTable.
"""
import struct

from ffta2 import abilities

SYSDATA = abilities.SYSDATA
AREA_FILE, BIDDER_FILE, MILESTONE_FILE, HOLDING_FILE, CHIP_FILE, HOUSE_FILE, LOT_FILE, PRIZE_FILE = range(27, 35)
AREA_NAMES, BIDDER_NAMES, BIDDER_DESCRIPTIONS = 4, 13, 54
MILESTONE_LABELS = (7, 128)       # strings/07, entry 128 + N
PLAYER = 32
HOUSE_AREAS = [2, 5, 9, 10, 17]   # the areas of the five houses, in the order of a bidder's join chances
CHIPS = [5, 3, 2, 1]
REWARD_KINDS = {2: 'token_emporium', 3: 'region_master', 4: 'chip_1', 5: 'chip_2', 6: 'chip_3', 7: 'chip_5',
                8: 'item', 9: 'gil', 10: 'clan_points'}
ITEMS = 8


def _zeros(out, key, values):
    """Keep bytes that are 0 in the ROM only when they are not."""
    if any(values):
        out[key] = list(values)


def _kind(value):
    return REWARD_KINDS.get(value, value)


def _unkind(value):
    return next((k for k, v in REWARD_KINDS.items() if v == value), value)


def _items(data, k):
    values = struct.unpack_from('<16H', data, k * 32)
    out = {'items': list(values[0::2])}
    _zeros(out, 'flags', values[1::2])
    return out


def _pack_items(entry):
    flags = entry.get('flags', [0] * ITEMS)
    return struct.pack('<16H', *(v for pair in zip(entry['items'], flags) for v in pair))


def read_auction(sysdata):
    files = [sysdata[n] for n in range(AREA_FILE, PRIZE_FILE + 1)]
    area_data, bidder_data, milestone_data, holding_data, chip_data, house_data, lot_data, prize_data = files
    areas = {}
    for k in range(len(area_data) // 28):
        (x00, c5, c3, c2, c1, champion, x07, frames), percents, ranks, x1a = (
            struct.unpack_from('<HBBBBBBH', area_data, k * 28), area_data[k * 28 + 10:k * 28 + 18],
            area_data[k * 28 + 18:k * 28 + 26], area_data[k * 28 + 26:k * 28 + 28])
        ticks = [{'percent': p, 'bonus_rank': r} for p, r in zip(percents, ranks)]
        while ticks and ticks[-1] == {'percent': 0, 'bonus_rank': 0}:
            ticks.pop()
        area = {'chips': dict(zip(map(str, CHIPS), (c5, c3, c2, c1))), 'champion': champion,
                'round_frames': frames, 'ticks': ticks}
        if x00:
            area['x00'] = x00
        if x07:
            area['x07'] = x07
        _zeros(area, 'x1a', x1a)
        if k < len(lot_data) // 32:
            area['lot'] = _items(lot_data, k)
        areas[k] = area
    bidders = {}
    for k in range(len(bidder_data) // 48):
        b = bidder_data[k * 48:(k + 1) * 48]
        progress, mission, home = struct.unpack_from('<HHB', b)
        exclude, number, job, reveal, x2f = struct.unpack_from('<HBBBB', b, 0x2a)
        bidder = {'progress': progress, 'required_mission': mission, 'home_area': home,
                  'join_chance': dict(zip(map(str, HOUSE_AREAS), b[5:10])), 'claim_weight': list(b[0x0d:0x21]),
                  'exclude_flag': exclude, 'number': number, 'job': job, 'reveal_delay': reveal}
        _zeros(bidder, 'x0a', b[0x0a:0x0d])
        _zeros(bidder, 'x21', b[0x21:0x2a])
        if x2f:
            bidder['x2f'] = x2f
        bidders[k] = bidder
    milestones = {}
    for k in range(len(milestone_data) // 4):
        threshold, kind, value = struct.unpack_from('<BBH', milestone_data, k * 4)
        milestones[k] = {'threshold': threshold, 'reward': _kind(kind), 'value': value}
    holding = {}
    for k in range(len(holding_data) // 4):
        join, claim, x02, x03 = holding_data[k * 4:k * 4 + 4]
        holding[k] = {'join_bonus': join, 'claim_bonus': claim}
        _zeros(holding[k], 'x02', (x02, x03))
    chips = {}
    for k in range(len(chip_data) // 4):
        points, most, price = struct.unpack_from('<BBH', chip_data, k * 4)
        chips[k] = {'points': points, 'max_owned': most, 'price_cp': price}
    houses = {}
    for k in range(len(house_data) // 16):
        area, required, progress, fee, target, limit = struct.unpack_from('<BBHHBB', house_data, k * 16)
        h = house_data[k * 16:(k + 1) * 16]
        houses[k] = {'area': area, 'required_area': required, 'progress': progress, 'entry_fee_cp': fee,
                     'bidders': target, 'bidder_limit': limit, 'lots': list(h[8:13]), 'related': list(h[13:15])}
        if h[15]:
            houses[k]['x0f'] = h[15]
        if k < len(prize_data) // 32:
            houses[k]['prize'] = _items(prize_data, k)
    return {'areas': areas, 'bidders': bidders, 'milestones': milestones, 'holding_bonus': holding,
            'chip_shop': chips, 'houses': houses}


def pack_auction(found):
    """The bytes of files 27 to 34."""
    areas, bidders, houses = found['areas'], found['bidders'], found['houses']
    area_data = lot_data = b''
    for k in sorted(areas):
        a = areas[k]
        ticks = list(a['ticks']) + [{'percent': 0, 'bonus_rank': 0}] * (8 - len(a['ticks']))
        area_data += struct.pack('<HBBBBBBH', a.get('x00', 0), *(a['chips'][str(c)] for c in CHIPS), a['champion'],
                                 a.get('x07', 0), a['round_frames'])
        area_data += bytes(t['percent'] for t in ticks) + bytes(t['bonus_rank'] for t in ticks) + bytes(a.get('x1a', [0, 0]))
        if 'lot' in a:
            lot_data += _pack_items(a['lot'])
    bidder_data = b''
    for k in sorted(bidders):
        b = bidders[k]
        bidder_data += struct.pack('<HHB', b['progress'], b['required_mission'], b['home_area'])
        bidder_data += bytes(b['join_chance'][str(a)] for a in HOUSE_AREAS) + bytes(b.get('x0a', [0] * 3))
        bidder_data += bytes(b['claim_weight']) + bytes(b.get('x21', [0] * 9))
        bidder_data += struct.pack('<HBBBB', b['exclude_flag'], b['number'], b['job'], b['reveal_delay'], b.get('x2f', 0))
    milestone_data = b''.join(struct.pack('<BBH', m['threshold'], _unkind(m['reward']), m['value'])
                              for _, m in sorted(found['milestones'].items()))
    holding_data = b''.join(bytes([h['join_bonus'], h['claim_bonus'], *h.get('x02', [0, 0])])
                            for _, h in sorted(found['holding_bonus'].items()))
    chip_data = b''.join(struct.pack('<BBH', c['points'], c['max_owned'], c['price_cp'])
                         for _, c in sorted(found['chip_shop'].items()))
    house_data = prize_data = b''
    for k in sorted(houses):
        h = houses[k]
        house_data += struct.pack('<BBHHBB', h['area'], h['required_area'], h['progress'], h['entry_fee_cp'],
                                  h['bidders'], h['bidder_limit']) + bytes(h['lots']) + bytes(h['related']) + bytes([h.get('x0f', 0)])
        if 'prize' in h:
            prize_data += _pack_items(h['prize'])
    return [area_data, bidder_data, milestone_data, holding_data, chip_data, house_data, lot_data, prize_data]
