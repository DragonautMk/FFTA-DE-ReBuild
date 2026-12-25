#!/usr/bin/env python3
"""Exercise battle-unit mod ownership using an extracted dataset and export.

Run in an empty disposable directory with absolute paths to the recomp CLI,
its extracted dataset, and an exported data/battles.json. Writes only synthetic
mod folders and packs under the working directory; leaves the inputs untouched.
"""
import json
import subprocess
import sys
from pathlib import Path

binary, dataset, export = map(Path, sys.argv[1:])
original = json.loads(export.read_text())['battles']
candidates = [(key, battle) for key, battle in original.items() if len(battle['units']) == 2]
assert len(candidates) >= 2
(first, first_battle), (second, second_battle) = candidates[:2]
def new_unit(battle):
    unit = next(iter(battle['units'].values()))
    return {key: unit[key] for key in ('job', 'x', 'y')}
root = Path('mods')
def mod(name, extra=''):
    path = root / name
    (path / 'data').mkdir(parents=True, exist_ok=True)
    (path / 'mod.toml').write_text(f'id = "{name}"\napi = 4\nname = "{name}"\nversion = "1"\ndescription = "Synthetic battle units"\n{extra}')
    return path

def units(name, battles):
    (root / name / 'data/battles.json').write_text(json.dumps({'schema': 'ffta-battles-1', 'battles': {battle: {'units': entries} for battle, entries in battles.items()}}))

def enabled(*ids, extra=''):
    (root / 'mods.toml').write_text('enabled = ' + json.dumps(ids) + '\n' + extra)

def run(action, ok, *args):
    p = subprocess.run([binary, 'assets', action, dataset, root, *map(str, args)], capture_output=True, text=True)
    output = p.stdout + p.stderr
    print(action, p.returncode, output, flush=True)
    assert (p.returncode == 0) == ok, output
    return output

base_unit = new_unit(first_battle)
mod('base'); mod('other'); mod('child', 'requires = ["other"]\n')
units('base', {first: {'03': base_unit}}); units('other', {first: {'03': base_unit}})
enabled('base', 'other', 'child')
out = run('check', False)
assert f'battle {first} unit 03' in out and 'both define this new unit ID' in out and 'Mod skipped: child' in out
# Load order and winner choices do not establish ownership.
mod('other', 'after = ["base"]\n')
enabled('base', 'other', 'child', extra=f'[winners]\n"data/battles.json battles {first} units 03" = "base"\n')
out = run('check', False); assert 'both define this new unit ID' in out
# Original units and the same new number in a different battle are independent.
mod('other'); units('other', {first: {'01': {'level': 2}}, second: {'03': new_unit(second_battle)}})
enabled('base', 'other'); out = run('check', True); assert 'Mod skipped:' not in out
# A direct dependent can patch a new unit without repeating the required fields.
mod('other', 'requires = ["base"]\n'); units('other', {first: {'03': {'level': 10}}})
enabled('base', 'other'); out = run('check', True); assert 'Mod skipped:' not in out
run('build', True, 'patch.ffpack')
units('base', {first: {'03': {**base_unit, 'level': 10}}})
(root / 'other/data/battles.json').unlink(); run('build', True, 'expected.ffpack')
assert Path('patch.ffpack').read_bytes() == Path('expected.ffpack').read_bytes()
# New consecutive IDs may be supplied by transitive dependencies.
units('base', {first: {'03': base_unit}})
mod('middle', 'requires = ["base"]\n'); mod('user', 'requires = ["middle"]\n')
units('user', {first: {'04': base_unit}}); enabled('base', 'middle', 'user')
out = run('check', True); assert 'Mod skipped:' not in out
mod('user', 'after = ["base"]\n'); enabled('base', 'user')
out = run('check', False); assert 'Mod skipped: user' in out and 'without gaps' in out
# A winning partial edit cannot survive without the original fields.
mod('other', 'requires = ["base"]\n'); units('other', {first: {'03': {'level': 10}}})
enabled('base', 'other', 'child', extra=f'[winners]\n"data/battles.json battles {first} units 03" = "other"\n')
out = run('check', False); assert 'Mod skipped: other' in out and 'Mod skipped: child' in out and 'missing after the selected winner' in out
# A complete winning replacement remains usable.
units('other', {first: {'03': {**base_unit, 'level': 10}}})
out = run('check', True); assert 'Mod skipped:' not in out
# An empty winning edit removes 03; a dependent 04 must not leave a gap.
units('other', {first: {'03': {}}}); mod('user', 'requires = ["base"]\n'); mod('child', 'requires = ["user"]\n')
enabled('base', 'other', 'user', 'child', extra=f'[winners]\n"data/battles.json battles {first} units 03" = "other"\n')
out = run('check', False); assert 'Mod skipped: user' in out and 'Mod skipped: child' in out and 'preceding new unit 03 is missing' in out
# The check reports collisions in alternate options, while the default pack
# remains valid until the conflicting option is selected.
(root / 'other/data/battles.json').unlink()
mod('other', '[[options]]\nid = "variant"\nname = "Variant"\nchoices = [{id="normal",name="Normal"},{id="alternate",name="Alternate"}]\n')
alternate = root / 'other/options/variant/alternate/data/battles.json'
alternate.parent.mkdir(parents=True, exist_ok=True)
alternate.write_text(json.dumps({'schema': 'ffta-battles-1', 'battles': {first: {'units': {'03': base_unit}}}}))
mod('child', 'requires = ["other"]\n'); enabled('base', 'other', 'child')
out = run('check', False); assert 'variant = alternate' in out and 'both define this new unit ID' in out
run('build', True, 'default.ffpack')
enabled('base', 'other', 'child', extra='[options.other]\nvariant = "alternate"\n')
out = run('check', False); assert 'Mod skipped: other' in out and 'Mod skipped: child' in out
Path('battle-result.json').write_text(json.dumps({'status': 'PASS', 'cases': ['collision and cascade', 'winner does not establish ownership', 'independent battle and base edits', 'partial override and identical pack', 'transitive predecessor', 'missing and complete selected definition', 'missing selected predecessor', 'selected and alternate options']}))
