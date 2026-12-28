"""What each FFTA2 mission needs, and which missions provide it, from the missions and the event scripts.

A mission is offered when the story point reaches its story_progress, its flag is set and its counter
(requirement_index) reaches requirement_value (missions.py). These are provided by:

- done: finishing mission A sets flag 736 + A;
- on_success: mission A's on_success_1/_2 set a flag or change a counter;
- event: an event of mission A writes the flag (WriteSaveFlag) or sets the story point (SetSavedEventState).
  The events of a mission are its event_before and event_after, and events no mission lists belong to the
  missions they name (events.summary 'quests'). A story point counts from the lowest one set at or above it.

Links found this way agree with 347 of the 421 prerequisites Devin Morgan's FAQ lists; the rest come from story
scenes that no mission names.
"""
from collections import defaultdict

DONE_FLAG = 736


def event_missions(missions, summaries):
    owners = defaultdict(list)
    for n, m in sorted(missions.items()):
        for key in ('event_before', 'event_after'):
            if m.get(key) and n not in owners[m[key]]:
                owners[m[key]].append(n)
    for e, s in summaries.items():
        if not owners.get(e):
            owners[e] = list(s['quests'])
    return owners


def quest_links(missions, summaries):
    """{mission: [{'mission': A, 'by': ..., ...}]} for the missions that need something another provides."""
    flags, counters, story = defaultdict(list), defaultdict(list), defaultdict(list)
    for a, m in sorted(missions.items()):
        for when in ('on_success_1', 'on_success_2'):
            if m.get(when + '_flag'):
                flags[m[when + '_flag']].append({'mission': a, 'by': 'on_success'})
            if m.get(when):
                counters[m[when]].append({'mission': a, 'by': 'on_success'})
    for e, owners in sorted(event_missions(missions, summaries).items()):
        s = summaries.get(e)
        if not s:
            continue
        for a in owners:
            for flag in sorted({f for f, value in s['writes_flags'] if value}):
                flags[flag].append({'mission': a, 'by': 'event', 'event': e})
            for point in sorted(set(s['story_points'])):
                story[point].append({'mission': a, 'by': 'event', 'event': e})
    out = {}
    for b, m in sorted(missions.items()):
        needs = []
        flag = m.get('flag')
        if flag:
            if DONE_FLAG < flag < DONE_FLAG + len(missions):
                needs.append({'mission': flag - DONE_FLAG, 'by': 'done', 'flag': flag})
            needs += [dict(x, flag=flag) for x in flags.get(flag, [])]
        if m.get('requirement_index'):
            needs += [dict(x, counter=m['requirement_index']) for x in counters.get(m['requirement_index'], [])]
        if m.get('story_progress'):
            points = [p for p in story if p >= m['story_progress']]
            if points:
                needs += [dict(x, story_point=min(points)) for x in story[min(points)]]
        needs = [x for x in needs if x['mission'] != b]
        if needs:
            out[b] = needs
    return out
