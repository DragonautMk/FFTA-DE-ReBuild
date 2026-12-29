#!/usr/bin/env python3
"""Read Final Fantasy Tactics A2 data from your own ROM into files that DE-ReBuild tools can read.

    python3 tools/ffta2/read.py path/to/ffta2.nds [--out tools/ffta2/raw]

The output keeps the original sizes and colours of FFTA2 and is laid out like `recomp assets export`:

    raw/rom.json                     which ROM was read, and what is in the folder
    raw/data/sprites.json            schema ffta2-sprites-1: frame size, origin, palettes of each sheet
    raw/data/animations/NNNN.json    schema ffta2-animations-1: steps of each action
    raw/graphics/sprites/NNNN.png    every frame of a unit, 16 in a row
    raw/data/portraits.json          schema ffta2-portraits-1: size, colours and pieces of each face
    raw/graphics/portraits/NNNN.png  each face, with its 256 colours
    raw/data/maps.json               schema ffta2-maps-1: size, heights and panels of each battle map
    raw/data/maps/NNNN.json          schema ffta2-map-1: pieces, animations, palettes and other sections of a map
    raw/graphics/maps/NNNN.png       each map put together; NNNN_texture.png the texture it is cut from
    raw/data/texts.json              schema ffta2-texts-1: languages, and title, size and first words of each table
    raw/data/items.json              schema ffta2-items-1: equipment, consumables and loot; item tables, job groups
    raw/data/item_icons.json         schema ffta2-item-icons-1: palette of each icon, the three palettes
    raw/graphics/item_icons/NNNN.png the 16x16 icon of item NNNN
    raw/data/abilities.json          schema ffta2-abilities-1: actives with effects and animation, reactions, passives;
                                     unit_actions: which abilities and ability sets play each unit action
    raw/data/ability_lists.json      schema ffta2-ability-lists-1: the ability sets with races, cast animation and AP
    raw/data/jobs.json               schema ffta2-jobs-1: stats, growth, movement, elements, equipment, sprites of each
                                     job; races with their jobs
    raw/data/job_requirements.json   schema ffta2-job-requirements-1: what unlocks a job
    raw/data/characters.json         schema ffta2-characters-1: name, default job, gender, voice, portraits and
                                     sprites of each named unit
    raw/data/missions.json           schema ffta2-missions-1: what each mission needs, where it is fought, its
                                     battle, events and rewards
    raw/data/battles.json            schema ffta2-battles-1: the units of each battle (character, job, levels,
                                     place, abilities, items, loot) and where the clan starts
    raw/data/events.json             schema ffta2-events-1: what each event script writes and tests (save flags,
                                     story points) and which missions and battles it names
    raw/data/events/NNNN.json        schema ffta2-event-1: the commands of event NNNN, and its other bytes
    raw/data/quest_links.json        schema ffta2-quest-links-1: what each mission needs and which missions provide it
    raw/data/laws.json               schema ffta2-laws-1: the laws with the battles that have them; the items for
                                     keeping them
    raw/data/bazaar.json             schema ffta2-bazaar-1: the recipes of the bazaar and its groups of recipes
    raw/data/auction.json            schema ffta2-auction-1: areas, houses, bidders, milestones of the auctions
    raw/data/notices.json            schema ffta2-notices-1: when each rumor and notice of the pubs is offered
    raw/data/clan.json               schema ffta2-clan-1: clan privileges and titles, the answers of a new game
    raw/data/worldmap.json           schema ffta2-worldmap-1: the areas and locations of the world map, the routes
                                     between them
    raw/graphics/worldmap/           world.png, area_NN.png (each area's map), location_NNNN.png (a place's picture),
                                     hidden_NNNN.png (put into the area's map when a hidden place is shown)
    raw/data/statuses.json           schema ffta2-statuses-1: statuses; which statuses effects and reactions work with
    raw/data/fields.json             schema ffta2-fields-1: a copy of ffta2/fields.json, what is known and guessed
                                     about the fields whose meaning is not sure
    raw/text/<lang>/                 schema ffta2-text-1: strings/NN.json (names, descriptions, menus),
                                     quests.json, rumors.json, notices.json, events/NNNN.json (dialogue)

It is not a mod: FFTA cannot show it as it is. Nothing of the ROM goes into the repository (see .gitignore).
Only the Python standard library is needed.
"""
import argparse
import hashlib
import json
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from ffta2 import (abilities, auction, battles, bazaar, characters, clan, events, faces, items, jobs, laws, maps,  # noqa: E402
                   missions, notices, png, quest_links, statuses, text, worldmap)
from ffta2.rom import Rom, idx_pak  # noqa: E402
from ffta2.units import UnitSprite  # noqa: E402

READER_VERSION = 1


def _flat(value):
    if isinstance(value, dict):
        if len(value) > 2 and all(isinstance(v, str) for v in value.values()):
            return False  # rows of a grid, one per line
        return all(not isinstance(v, (dict, list)) or (isinstance(v, list) and _flat(v)) for v in value.values())
    if isinstance(value, list):
        return all(not isinstance(v, (dict, list)) for v in value)
    return True


def dumps(value, indent=''):
    """JSON with one line per step, palette or frame, like the files of `recomp assets export`."""
    if _flat(value):
        return json.dumps(value, ensure_ascii=False, separators=(', ', ': '))
    inner = indent + '  '
    if isinstance(value, dict):
        items = ['%s%s: %s' % (inner, json.dumps(str(k)), dumps(v, inner)) for k, v in value.items()]
        return '{\n' + ',\n'.join(items) + '\n' + indent + '}'
    return '[\n' + ',\n'.join(inner + dumps(v, inner) for v in value) + '\n' + indent + ']'


def write_json(path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(dumps(value) + '\n', encoding='utf-8')


def read_sprites(rom, out, log):
    ssts, cgs = rom.pak(Rom.UNIT_SST), rom.pak(Rom.UNIT_CG)
    sheets, failed = {}, {}
    for number, (sst, cg) in enumerate(zip(ssts, cgs)):
        name = '%04d' % number
        if sst is None or cg is None:
            continue
        try:
            unit = UnitSprite(sst, cg)
            width, height, pixels, info = unit.sheet()
            animations = unit.animations()
        except (ValueError, IndexError, KeyError) as error:
            failed[name] = str(error)
            continue
        path = out / 'graphics' / 'sprites' / (name + '.png')
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(png.indexed(width, height, pixels, unit.png_palette()))
        write_json(out / 'data' / 'animations' / (name + '.json'),
                   {'schema': 'ffta2-animations-1', 'actions': animations})
        sheets[name] = info
    write_json(out / 'data' / 'sprites.json', {'schema': 'ffta2-sprites-1', 'sprites': sheets})
    log('sprites: %d sheets%s' % (len(sheets), ', %d failed' % len(failed) if failed else ''))
    return {'sprites': len(sheets), 'failed': failed}


def read_portraits(rom, out, log):
    entries, failed = {}, {}
    for number, data in enumerate(rom.pak(faces.FACE)):
        name = '%04d' % number
        if not data:
            continue
        try:
            face = faces.Face(data)
            width, height, pixels = face.image()
        except (ValueError, IndexError, struct.error) as error:
            failed[name] = str(error)
            continue
        path = out / 'graphics' / 'portraits' / (name + '.png')
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(png.indexed(width, height, pixels, face.palette))
        entries[name] = face.info(width, height, pixels)
    write_json(out / 'data' / 'portraits.json', {'schema': 'ffta2-portraits-1', 'portraits': entries})
    log('portraits: %d faces%s' % (len(entries), ', %d failed' % len(failed) if failed else ''))
    return {'portraits': len(entries), 'failed': failed}


def read_maps(rom, out, log):
    files, textures = rom.pak(maps.MAP_DATA), rom.pak(maps.TEX_DATA)
    palettes, control = rom.pak(maps.PLTT_DATA), maps.control(rom.archive.get(maps.MAP_CTRL))
    entries, failed, next_palette = {}, {}, 0
    for number, (data, texture, ctrl) in enumerate(zip(files, textures, control)):
        name = '%04d' % number
        own = palettes[next_palette:next_palette + ctrl['palettes']]
        next_palette += ctrl['palettes']
        if not data or not texture:
            continue
        try:
            game_map = maps.Map(data, texture, own)
            width, height, pixels, origin = game_map.picture()
        except (ValueError, IndexError, struct.error) as error:
            failed[name] = str(error)
            continue
        colors = game_map.palettes[0] if game_map.palettes else [(0, 0, 0)] * 256
        folder = out / 'graphics' / 'maps'
        folder.mkdir(parents=True, exist_ok=True)
        (folder / (name + '.png')).write_bytes(png.indexed(width, height, pixels, colors))
        tex_height = len(texture) // maps.TEXTURE_WIDTH
        (folder / (name + '_texture.png')).write_bytes(
            png.indexed(maps.TEXTURE_WIDTH, tex_height, texture[:maps.TEXTURE_WIDTH * tex_height], colors))
        grids = game_map.panel_grids()
        decoded = {'PRTS', 'PANL'}
        if maps.animation_bytes(game_map.animations) == game_map.sections.get('ANIM'):
            decoded.add('ANIM')
        entries[name] = {'number': ctrl['number'], 'size': [width, height], 'position': list(origin),
                         'panels': list(game_map.panel_size), 'heights': game_map.heights(), 'terrain': game_map.terrain(),
                         'panel_bytes': {k: maps.rows(v) for k, v in grids.items() if k != 'b00'}}
        write_json(out / 'data' / 'maps' / (name + '.json'), {
            'schema': 'ffta2-map-1', 'number': ctrl['number'], 'control': ctrl, 'header': game_map.header.hex(),
            'texture_size': [maps.TEXTURE_WIDTH, tex_height],
            'palettes': [['#%02x%02x%02x' % c for c in p] for p in game_map.palettes],
            'panel_head': game_map.panel_head.hex(),
            'alternatives': game_map.alternatives(),
            'parts': [p.info() for p in game_map.parts],
            'animations': game_map.animations,
            'sections': {k: v.hex() for k, v in game_map.sections.items() if k not in decoded},
        })
    write_json(out / 'data' / 'maps.json', {'schema': 'ffta2-maps-1', 'maps': entries})
    log('maps: %d maps%s' % (len(entries), ', %d failed' % len(failed) if failed else ''))
    return {'maps': len(entries), 'failed': failed}


def read_texts(rom, out, log):
    counts, failed, index = {}, {}, {}
    sizes = {}
    for number, locale in enumerate(text.LOCALES):
        files = {}
        for kind, (idx, pak) in text.PACKS.items():
            try:
                found = idx_pak(rom.archive.get(idx % number), rom.archive.get(pak % number))
            except (KeyError, ValueError, struct.error):
                found = None
            # A name that is not in the ROM can land on another file's place: the count must match English.
            if found is None or sizes.setdefault(kind, len(found)) != len(found):
                continue
            files[kind] = found
        if not files:
            continue
        folder = out / 'text' / locale
        n = 0
        first = number == 0
        for kind, found in files.items():
            single = {}
            for k, data in enumerate(found):
                if not data:
                    continue
                try:
                    if kind in text.SINGLE:
                        t, lines, head = text.read_single(data)
                        single['%04d' % k] = (t, lines, head)
                        n += 1
                        continue
                    items = text.read_table(data)
                except (ValueError, IndexError, struct.error) as error:
                    failed['%s/%s/%d' % (locale, kind, k)] = str(error)
                    continue
                name = '%02d' % k if kind == 'strings' else '%04d' % k
                title = text.STRING_TABLES[k] if kind == 'strings' and k < len(text.STRING_TABLES) else ''
                write_json(folder / kind / (name + '.json'), text.table_json(locale, '%s/%s' % (kind, name), title, items))
                n += len(items)
                if first:
                    index['%s/%s' % (kind, name)] = text.index_entry(title, [t for t, _ in items])
            if single:
                value = text.table_json(locale, kind, '', [(t, lines) for t, lines, _ in single.values()])
                value['entries'] = {k: t for k, (t, _, _) in single.items()}
                odd = {k: lines for k, (t, lines, _) in single.items() if lines != max(1, text.lines_of(t))}
                value.pop('lines', None)
                if odd:
                    value['lines'] = odd
                heads = {k: head for k, (_, _, head) in single.items() if head != [0, 1, 12]}
                if heads:
                    value['heads'] = heads
                write_json(folder / (kind + '.json'), value)
                if first:
                    index[kind] = text.index_entry(kind.capitalize(), list(value['entries'].values()))
        counts[locale] = n
    write_json(out / 'data' / 'texts.json', {'schema': 'ffta2-texts-1', 'locales': list(counts),
                                                  'markup': text.OPCODES, 'tables': index})
    log('texts: %s' % ', '.join('%s %d' % kv for kv in counts.items()))
    return {'texts': counts, 'failed': failed}


def read_items(rom, out, log):
    sysdata = rom.pak(items.SYSDATA)
    english = rom.pak((text.PACKS['strings'][0] % 0, text.PACKS['strings'][1] % 0))
    names, effects = ([t for t, _ in text.read_table(english[n])] for n in (items.NAME_TABLE, items.EFFECT_TABLE))
    found, tables, job_groups = items.read_items(sysdata, names, effects)
    packed = items.pack_items(found)
    lossless = packed == tuple(sysdata[n] for n in (items.EQUIPMENT_FILE, items.CONSUMABLE_FILE, items.LOOT_FILE))
    write_json(out / 'data' / 'items.json', {
        'schema': 'ffta2-items-1', 'names': 'text/<lang>/strings/11.json',
        'descriptions': 'text/<lang>/strings/39.json',
        'items': {'%04d' % n: item for n, item in found.items()},
        'tables': {'%03d' % k: t for k, t in enumerate(tables)},
        'job_groups': {'%02d' % k: g for k, g in enumerate(job_groups)}})

    heads = [rom.archive.get(name) for name in items.ICON_HEADS]
    paks = [rom.archive.get(name) for name in items.ICON_PAKS]
    icons = items.read_icons(paks, heads)
    palettes = items.icon_palettes(rom.archive.get(items.ICON_PALETTES))
    # The slots after the last icon are filled with colour 1: they are kept as a note, not as pictures.
    used = len(icons)
    while used and len(set(icons[used - 1][0])) == 1:
        used -= 1
    filler = {'first': used, 'color': icons[used][0][0], 'palettes': [p for _, p in icons[used:]]} if used < len(icons) else None
    lossless = lossless and b''.join(items.pack_icons(icons)) == b''.join(paks)
    icons = icons[:used]
    folder = out / 'graphics' / 'item_icons'
    folder.mkdir(parents=True, exist_ok=True)
    entries = {}
    for n, (pixels, palette) in enumerate(icons):
        name = '%04d' % n
        colors = palettes[palette] if palette < len(palettes) else palettes[0]
        (folder / (name + '.png')).write_bytes(png.indexed(items.ICON_SIZE, items.ICON_SIZE, pixels, colors))
        entries[name] = {'name': names[n] if n < len(names) else '', 'palette': palette}
    write_json(out / 'data' / 'item_icons.json', {
        'schema': 'ffta2-item-icons-1', 'heads': [h[:4].hex() for h in heads],
        'palettes': [['#%02x%02x%02x' % c for c in p] for p in palettes], 'icons': entries,
        **({'unused': filler} if filler else {})})
    log('items: %d items, %d icons%s' % (len(found), len(icons), '' if lossless else ', NOT LOSSLESS'))
    return {'items': len(found), 'icons': len(icons), 'lossless': lossless}


def read_abilities(rom, out, log):
    sysdata = rom.pak(abilities.SYSDATA)
    english = rom.pak((text.PACKS['strings'][0] % 0, text.PACKS['strings'][1] % 0))
    names, set_names = ([t for t, _ in text.read_table(english[n])]
                        for n in (abilities.NAME_TABLE, abilities.SET_NAME_TABLE))
    found = abilities.read_abilities(sysdata, names)
    sets = abilities.read_sets(sysdata, set_names)
    spare = abilities.unlisted(sysdata, sets)
    lossless = (abilities.pack_abilities(found) == tuple(sysdata[n] for n in (
        abilities.ACTIVE_FILE, abilities.ANIMATION_FILE, abilities.REACTION_FILE, abilities.PASSIVE_FILE))
        and abilities.pack_sets(sets, spare) == (sysdata[abilities.SET_FILE], sysdata[abilities.SET_ABILITY_FILE]))
    actions = abilities.unit_actions(found, sets)
    write_json(out / 'data' / 'abilities.json', {
        'schema': 'ffta2-abilities-1', 'names': 'text/<lang>/strings/03.json',
        'descriptions': 'text/<lang>/strings/31.json', 'help': 'text/<lang>/strings/47.json',
        'terms': abilities.TERMS,
        'abilities': {'%04d' % n: a for n, a in found.items()},
        'unit_actions': {'%02d' % k: v for k, v in actions.items()}})
    write_json(out / 'data' / 'ability_lists.json', {
        'schema': 'ffta2-ability-lists-1', 'names': 'text/<lang>/strings/02.json',
        'descriptions': 'text/<lang>/strings/30.json',
        'sets': {'%02d' % n: v for n, v in sets.items()}, 'unlisted': {'%03d' % k: v for k, v in spare.items()}})
    log('abilities: %d abilities, %d sets, %d unit actions named%s'
        % (len(found), len(sets), len(actions), '' if lossless else ', NOT LOSSLESS'))
    return {'abilities': len(found), 'sets': len(sets), 'lossless': lossless}


def read_jobs(rom, out, log):
    sysdata = rom.pak(jobs.SYSDATA)
    english = rom.pak((text.PACKS['strings'][0] % 0, text.PACKS['strings'][1] % 0))
    names, menu = ([t for t, _ in text.read_table(english[n])] for n in (jobs.NAME_TABLE, jobs.RACE_NAME_TABLE))
    found, requirements, races = jobs.read_jobs(sysdata, names, menu)
    lossless = jobs.pack_jobs(found, requirements) == (sysdata[jobs.JOB_FILE], sysdata[jobs.REQUIREMENT_FILE])
    write_json(out / 'data' / 'jobs.json', {
        'schema': 'ffta2-jobs-1', 'names': 'text/<lang>/strings/01.json', 'descriptions': 'text/<lang>/strings/38.json',
        'jobs': {'%04d' % n: j for n, j in found.items()}, 'races': {'%02d' % k: r for k, r in races.items()}})
    write_json(out / 'data' / 'job_requirements.json', {
        'schema': 'ffta2-job-requirements-1', 'requirements': {'%02d' % k: r for k, r in requirements.items()}})
    log('jobs: %d jobs, %d requirements, %d races%s' % (len(found), len(requirements), len(races),
                                                        '' if lossless else ', NOT LOSSLESS'))
    return {'jobs': len(found), 'requirements': len(requirements), 'races': len(races), 'lossless': lossless}


def read_characters(rom, out, log):
    sysdata = rom.pak(characters.SYSDATA)
    english = rom.pak((text.PACKS['strings'][0] % 0, text.PACKS['strings'][1] % 0))
    names = [t for t, _ in text.read_table(english[characters.NAME_TABLE])]
    found = characters.read_characters(sysdata, names)
    lossless = characters.pack_characters(found) == sysdata[characters.CHARACTER_FILE]
    write_json(out / 'data' / 'characters.json', {
        'schema': 'ffta2-characters-1', 'names': 'text/<lang>/strings/00.json',
        'job_names': 'text/<lang>/strings/01.json', 'job_descriptions': 'text/<lang>/strings/38.json',
        'characters': {'%04d' % n: c for n, c in found.items()}})
    log('characters: %d characters%s' % (len(found), '' if lossless else ', NOT LOSSLESS'))
    return {'characters': len(found), 'lossless': lossless}


def read_missions(rom, out, log):
    sysdata, entrydata = rom.pak(missions.SYSDATA), rom.pak(battles.ENTRYDATA)
    english = rom.pak((text.PACKS['strings'][0] % 0, text.PACKS['strings'][1] % 0))
    names, unit_names = ([t for t, _ in text.read_table(english[n])] for n in (missions.NAME_TABLE, battles.NAME_TABLE))
    found = missions.read_missions(sysdata, names)
    fights = battles.read_battles(entrydata, unit_names)
    lossless = (missions.pack_missions(found) == (sysdata[missions.INFO_FILE], sysdata[missions.DATA_FILE])
                and missions.pack_report_grid(found) == sysdata[missions.GRID_FILE]
                and battles.pack_battles(fights) == list(entrydata))
    used = {}
    for n, m in found.items():
        if m['battle']:
            used.setdefault(m['battle'], []).append(n)
    write_json(out / 'data' / 'missions.json', {
        'schema': 'ffta2-missions-1', 'names': 'text/<lang>/strings/06.json',
        'descriptions': 'text/<lang>/strings/35.json', 'locations': 'text/<lang>/strings/05.json',
        'regions': 'text/<lang>/strings/04.json', 'missions': {'%04d' % n: m for n, m in found.items()}})
    write_json(out / 'data' / 'battles.json', {
        'schema': 'ffta2-battles-1', 'unit_names': 'text/<lang>/strings/00.json',
        'battles': {'%04d' % n: dict(b, missions=used.get(n, [])) for n, b in fights.items()}})
    units = sum(len(b['units']) for b in fights.values())
    log('missions: %d missions, %d battles with %d units%s' % (len(found), len(fights), units,
                                                               '' if lossless else ', NOT LOSSLESS'))
    return {'missions': len(found), 'battles': len(fights), 'units': units, 'lossless': lossless}


def read_events(rom, out, log):
    files = rom.pak(events.ARCHIVE)
    found = events.read_events(files)
    lossless = all(events.pack_event(e) == files[n] for n, e in found.items())
    for n, e in found.items():
        write_json(out / 'data' / 'events' / ('%04d.json' % n), dict({'schema': 'ffta2-event-1'}, **e))
    summaries = {n: events.summary(e) for n, e in found.items()}
    sysdata = rom.pak(missions.SYSDATA)
    found_missions = missions.read_missions(sysdata)
    owners = quest_links.event_missions(found_missions, summaries)
    write_json(out / 'data' / 'events.json', {
        'schema': 'ffta2-events-1', 'opcodes': 'ffta2/event_opcodes.json (copied to data/event_opcodes.json)',
        'dialogue': 'text/<lang>/events/NNNN.json', 'command_uses': events.command_uses(found),
        'events': {'%04d' % n: dict(s, missions=owners.get(n, [])) for n, s in summaries.items()}})
    write_json(out / 'data' / 'event_opcodes.json', json.loads((Path(__file__).resolve().parent / 'ffta2' / 'event_opcodes.json').read_text()))
    links = quest_links.quest_links(found_missions, summaries)
    write_json(out / 'data' / 'quest_links.json', {
        'schema': 'ffta2-quest-links-1', 'done_flag': 'finishing mission N sets flag %d + N' % quest_links.DONE_FLAG,
        'missions': {'%04d' % n: {'needs': needs} for n, needs in links.items()}})
    commands = sum(len(e['commands']) for e in found.values())
    log('events: %d scripts, %d commands, %d missions linked%s' % (len(found), commands, len(links),
                                                                  '' if lossless else ', NOT LOSSLESS'))
    return {'events': len(found), 'commands': commands, 'linked_missions': len(links), 'lossless': lossless}


def read_others(rom, out, log):
    """Laws, bazaar, auctions, rumors and notices, clan privileges and titles, world map, statuses."""
    sysdata, entrydata = rom.pak(abilities.SYSDATA), rom.pak(battles.ENTRYDATA)
    english = rom.pak((text.PACKS['strings'][0] % 0, text.PACKS['strings'][1] % 0))
    table = lambda n: [t for t, _ in text.read_table(english[n])]  # noqa: E731
    item_names = table(items.NAME_TABLE)

    fights = battles.read_battles(entrydata, table(battles.NAME_TABLE))
    found_laws, bonus = laws.read_laws(table(laws.NAME_TABLE), fights), laws.read_bonus_items(sysdata[laws.BONUS_FILE])
    lossless = laws.pack_bonus_items(bonus) == sysdata[laws.BONUS_FILE]
    write_json(out / 'data' / 'laws.json', {
        'schema': 'ffta2-laws-1', 'names': 'text/<lang>/strings/14.json', 'descriptions': 'text/<lang>/strings/42.json',
        'rules': {'program': laws.LOW_PROGRAM, 'read_from_sha1': laws.LOW_PROGRAM_SHA1,
                  'same_program_in_this_rom': laws.rules_match(rom.archive.get(laws.LOW_PROGRAM))},
        'laws': {'%04d' % n: v for n, v in found_laws.items()},
        'bonus_items': {'%02d' % n: v for n, v in bonus.items()}})

    groups = bazaar.read_groups(sysdata[bazaar.GROUP_FILE], table(bazaar.NAME_TABLE), item_names)
    recipes = bazaar.read_recipes(sysdata[bazaar.RECIPE_FILE], item_names)
    lossless = lossless and bazaar.pack_groups(groups) == sysdata[bazaar.GROUP_FILE] and bazaar.pack_recipes(
        recipes, len(sysdata[bazaar.RECIPE_FILE]) // bazaar.RECIPE_SIZE) == sysdata[bazaar.RECIPE_FILE]
    for g, group in groups.items():
        for r in group['recipes']:
            if r['item'] in recipes:
                recipes[r['item']].update(group=g, grade=r['grade'])
    write_json(out / 'data' / 'bazaar.json', {
        'schema': 'ffta2-bazaar-1', 'names': 'text/<lang>/strings/24.json', 'descriptions': 'text/<lang>/strings/53.json',
        'groups': {'%04d' % n: v for n, v in groups.items()}, 'recipes': {'%04d' % n: v for n, v in recipes.items()}})

    auctions = auction.read_auction(sysdata)
    bidder_names = table(auction.BIDDER_NAMES)
    for n, b in auctions['bidders'].items():
        auctions['bidders'][n] = dict({'name': bidder_names[n] if n < len(bidder_names) else ''}, **b)
    lossless = lossless and auction.pack_auction(auctions) == [sysdata[n] for n in range(auction.AREA_FILE, auction.PRIZE_FILE + 1)]
    write_json(out / 'data' / 'auction.json', dict({
        'schema': 'ffta2-auction-1', 'areas_named': 'text/<lang>/strings/04.json', 'bidders_named': 'text/<lang>/strings/13.json',
        'bidder_descriptions': 'text/<lang>/strings/54.json', 'milestones_named': 'text/<lang>/strings/07.json (128 + N)'},
        **{key: {'%04d' % n: v for n, v in value.items()} for key, value in auctions.items()}))

    rumors = notices.read_rumors(sysdata[notices.RUMOR_FILE], table(notices.RUMOR_TITLES))
    found_notices = notices.read_notices(sysdata[notices.NOTICE_FILE], table(notices.NOTICE_TITLES))
    lossless = lossless and notices.pack_rumors(rumors) == sysdata[notices.RUMOR_FILE] and notices.pack_notices(
        found_notices) == sysdata[notices.NOTICE_FILE]
    unlocked = {}
    for n, m in missions.read_missions(sysdata).items():
        if m.get('result_unlock', 255) != 255:
            unlocked.setdefault(m['result_unlock'], []).append(n)
    write_json(out / 'data' / 'notices.json', {
        'schema': 'ffta2-notices-1', 'rumor_titles': 'text/<lang>/strings/08.json', 'rumor_texts': 'text/<lang>/rumors.json',
        'notice_titles': 'text/<lang>/strings/10.json', 'notice_texts': 'text/<lang>/notices.json',
        'rumors': {'%04d' % n: v for n, v in rumors.items()},
        'notices': {'%04d' % n: dict(v, missions=unlocked.get(n, [])) for n, v in found_notices.items()}})

    privileges = clan.read_privileges(sysdata[clan.PRIVILEGE_FILE], table(clan.PRIVILEGE_NAMES))
    titles = clan.read_titles(sysdata[clan.TITLE_FILE], table(clan.TITLE_NAMES))
    answers = clan.read_answers(sysdata[clan.ANSWER_FILE])
    lossless = lossless and clan.pack_privileges(privileges) == sysdata[clan.PRIVILEGE_FILE] and clan.pack_titles(
        titles) == sysdata[clan.TITLE_FILE] and clan.pack_answers(answers) == sysdata[clan.ANSWER_FILE]
    write_json(out / 'data' / 'clan.json', {
        'schema': 'ffta2-clan-1', 'privilege_names': 'text/<lang>/strings/15.json',
        'privilege_descriptions': 'text/<lang>/strings/43.json', 'title_names': 'text/<lang>/strings/07.json',
        'privileges': {'%04d' % n: v for n, v in privileges.items()}, 'titles': {'%04d' % n: v for n, v in titles.items()},
        'new_game_answers': {'%02d' % n: v for n, v in answers.items()}})

    areas = worldmap.read_areas(sysdata[worldmap.AREA_FILE], table(worldmap.AREA_NAMES))
    locations = worldmap.read_locations(sysdata[worldmap.LOCATION_FILE], table(worldmap.LOCATION_NAMES), areas)
    lossless = lossless and worldmap.pack_areas(areas) == sysdata[worldmap.AREA_FILE] and worldmap.pack_locations(
        locations) == sysdata[worldmap.LOCATION_FILE]
    at, fought_on = {}, {}
    for n, m in missions.read_missions(sysdata).items():
        if m['type']:
            at.setdefault(m['location'], []).append(n)
            if m['map']:
                fought_on.setdefault(m['location'], set()).add(m['map'])
    archive, pictures = rom.archive, out / 'graphics' / 'worldmap'
    pictures.mkdir(parents=True, exist_ok=True)
    width, height, rgba = worldmap.world_picture(archive)
    (pictures / 'world.png').write_bytes(png.rgba(width, height, rgba))
    world, ship = (worldmap.read_routes(archive.get(f)) for f in (worldmap.WORLD_ROUTES, worldmap.SHIP_LINE))
    lossless = lossless and worldmap.pack_routes(world) == archive.get(worldmap.WORLD_ROUTES) and worldmap.pack_routes(
        ship) == archive.get(worldmap.SHIP_LINE)
    for i, point in enumerate(world['points']):
        areas[i + 1]['world_position'] = point
    links = {n: [] for n in locations}
    for a in range(1, len(worldmap.AREA_FILES)):
        data = archive.get(worldmap.area_routes_file(a))
        routes = worldmap.read_routes(data)
        lossless = lossless and worldmap.pack_routes(routes) == data
        first = areas[a]['first_node']
        areas[a]['routes'] = routes
        for i, point in enumerate(routes['points']):
            locations[first + i]['position'] = point
        for r in routes['routes']:
            x, y = (first + e for e in r['ends'])
            links[x].append(y)
            links[y].append(x)
        width, height, pixels, colors = worldmap.read_area_picture(archive.get(worldmap.area_picture_file(a)))
        (pictures / ('area_%02d.png' % a)).write_bytes(png.indexed(width, height, pixels, colors))
        used = [i for i, v in enumerate(pixels) if v]
        areas[a]['map_size'] = [max(i % width for i in used) + 1, max(i // width for i in used) + 1]
    hidden = 0
    for n, v in locations.items():
        piece = worldmap.read_hidden_picture(archive.get(worldmap.hidden_picture_file(n))) if v['hidden'] else None
        if piece:
            x, y, width, height, pixels = piece
            v['hidden_picture'] = [x, y, width, height]
            colors = worldmap.read_area_picture(archive.get(worldmap.area_picture_file(v['area'])))[3]
            (pictures / ('hidden_%04d.png' % n)).write_bytes(png.indexed(width, height, pixels, colors))
            hidden += 1
    node_pictures = worldmap.read_node_pictures(archive.get(worldmap.NODE_PICTURES))
    for n, (width, height, pixels, colors) in enumerate(node_pictures):
        (pictures / ('location_%04d.png' % n)).write_bytes(png.indexed(width, height, pixels, colors))
    write_json(out / 'data' / 'worldmap.json', {
        'schema': 'ffta2-worldmap-1', 'area_names': 'text/<lang>/strings/04.json', 'location_names': 'text/<lang>/strings/05.json',
        'world_map': 'graphics/worldmap/world.png', 'area_maps': 'graphics/worldmap/area_NN.png',
        'location_pictures': 'graphics/worldmap/location_NNNN.png', 'hidden_pictures': 'graphics/worldmap/hidden_NNNN.png',
        'world_routes': world['routes'], 'ship_line': ship,
        'areas': {'%04d' % n: v for n, v in areas.items()},
        'locations': {'%04d' % n: dict(v, missions=at.get(n, []), maps=sorted(fought_on.get(n, ())), connects_to=sorted(links[n])) for n, v in locations.items()}})

    found_statuses = statuses.read_statuses(sysdata[statuses.STATUS_FILE], table(statuses.NAME_TABLE))
    effects, reactions = statuses.read_bits(sysdata[statuses.BITS_FILE])
    lossless = lossless and statuses.pack_statuses(found_statuses) == sysdata[statuses.STATUS_FILE] and statuses.pack_bits(
        effects, reactions) == sysdata[statuses.BITS_FILE]
    write_json(out / 'data' / 'statuses.json', {
        'schema': 'ffta2-statuses-1', 'names': 'text/<lang>/strings/12.json',
        'statuses': {'%04d' % n: v for n, v in found_statuses.items()},
        'effects': {'%04d' % n: dict(v, harmful=statuses.HARMFUL in v['works_on']) for n, v in effects.items()}, 'reactions': {'%04d' % n: v for n, v in reactions.items()}})
    counts = {'laws': len(found_laws), 'recipes': len(recipes), 'bazaar_groups': len(groups),
              'auction_houses': sum(1 for h in auctions['houses'].values() if h['area']),
              'rumors': len(rumors), 'notices': len(found_notices), 'privileges': len(privileges), 'titles': len(titles),
              'areas': len(areas), 'locations': len(locations), 'map_pictures': 1 + 20 + hidden + len(node_pictures),
              'statuses': len(found_statuses)}
    log('others: %s%s' % (', '.join('%d %s' % (v, k.replace('_', ' ')) for k, v in counts.items()),
                          '' if lossless else ', NOT LOSSLESS'))
    return dict(counts, lossless=lossless)


def write_fields(out):
    """Copy ffta2/fields.json, the notes on unsure fields, for the viewer."""
    write_json(out / 'data' / 'fields.json', json.loads((Path(__file__).resolve().parent / 'ffta2' / 'fields.json').read_text()))


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('rom', type=Path, help='your FFTA2 ROM (.nds)')
    parser.add_argument('--out', type=Path, default=Path(__file__).resolve().parent / 'raw',
                        help='output folder (default: tools/ffta2/raw)')
    args = parser.parse_args(argv)

    data = args.rom.read_bytes()
    rom = Rom(data)
    print('%s (%s), sha1 %s' % (rom.nds.title, rom.nds.game_code, hashlib.sha1(data).hexdigest()))
    contents = {'sprites': read_sprites(rom, args.out, print), 'portraits': read_portraits(rom, args.out, print),
                'maps': read_maps(rom, args.out, print), 'texts': read_texts(rom, args.out, print),
                'items': read_items(rom, args.out, print), 'abilities': read_abilities(rom, args.out, print),
                'jobs': read_jobs(rom, args.out, print), 'characters': read_characters(rom, args.out, print),
                'missions': read_missions(rom, args.out, print), 'events': read_events(rom, args.out, print),
                'others': read_others(rom, args.out, print)}
    write_fields(args.out)
    write_json(args.out / 'rom.json', {
        'schema': 'ffta2-raw-1', 'reader': READER_VERSION,
        'rom': {'title': rom.nds.title, 'game_code': rom.nds.game_code, 'sha1': hashlib.sha1(data).hexdigest()},
        'contents': contents,
    })
    print('written to', args.out)


if __name__ == '__main__':
    main()
