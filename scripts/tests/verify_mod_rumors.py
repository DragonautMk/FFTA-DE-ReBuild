#!/usr/bin/env python3
"""Exercise rumor IDs using a verified dataset and matching exported text.

Run in an empty disposable directory with absolute paths to recomp, its dataset
and the matching export folder. Writes synthetic mods and packs under cwd.
"""
import json, shutil, struct, subprocess, sys, zlib
from pathlib import Path
binary, dataset, export = map(Path, sys.argv[1:]); root = Path('mods')
def mod(name, extra='', claims=()):
    p = root / name; p.mkdir(parents=True, exist_ok=True)
    text = f'id = "{name}"\napi = {5 if claims or "[requires_assets]" in extra else 4}\nname = "{name}"\nversion = "1"\ndescription = "Synthetic rumor test"\n{extra}'
    if claims: text += '[claims]\nrumors = [' + ', '.join(map(str, claims)) + ']\n'
    (p / 'mod.toml').write_text(text)
    return p
def write(name, path, value):
    p = root / name / path; p.parent.mkdir(parents=True, exist_ok=True)
    p.write_text(json.dumps(value))
def body(name, locale, number, value):
    write(name, f'text/{locale}/archives/archive_13.json', {'schema':'ffta-text-1','locale':locale,'table':'archives/archive_13','entries':{f'{number:04}':value}})
def title(name, locale, number, value):
    write(name, f'text/{locale}/strings/misc_labels.json', {'schema':'ffta-text-1','locale':locale,'table':'strings/misc_labels','entries':{f'{number + 1:04}':value}})
def rumor(name, rows):
    write(name, 'data/rumors.json', {'schema':'ffta-rumors-1','rumors':rows})
def mission(name, row):
    write(name, 'data/missions.json', {'schema':'ffta-missions-1','missions':{'0001':row}})
def event(name, number, row):
    write(name, f'data/events/{number:04}.json', {'schema':'ffta-events-1','event':row})
def enabled(*ids, extra=''):
    (root / 'mods.toml').write_text('enabled = '+json.dumps(ids)+'\n'+extra)
def run(action, ok, *args):
    p = subprocess.run([binary,'assets',action,dataset,root,*map(str,args)],capture_output=True,text=True)
    out = p.stdout + p.stderr; print(action,p.returncode,out,flush=True)
    assert (p.returncode == 0) == ok, out
    return out

def clean(name): shutil.rmtree(root / name)
mod('base'); mod('other'); mod('child','requires = ["other"]\n')
body('base','en',10,'News{wait}{clear}'); rumor('other', {'0010':{'told':True}})
enabled('base','other','child'); out = run('check',False)
assert 'rumor 0010' in out and 'both claim this new rumor ID' in out and 'Mod skipped: child' in out
# Choice of a winner or load order does not authorize an independent claim.
mod('other','after = ["base"]\n'); enabled('base','other','child',extra='[winners]\n"data/rumors.json rumors 0010" = "other"\n')
out = run('check',False); assert 'both claim this new rumor ID' in out
# Text in another original locale still identifies the same rumor.
(root / 'other/data/rumors.json').unlink(); body('other','fr',10,'Nouveau{wait}{clear}')
enabled('base','other','child'); out = run('check',False); assert 'both claim this new rumor ID' in out
mod('other','requires = ["base"]\n'); out = run('check',True); assert 'Mod skipped:' not in out
run('build',True,'one.ffpack'); run('build',True,'two.ffpack'); assert Path('one.ffpack').read_bytes() == Path('two.ffpack').read_bytes()
# Whole unchanged exports and a normal shared-title edit do not declare a rumor.
clean('other'); clean('child'); mod('full')
for table in ['archives/archive_13.json','strings/misc_labels.json']:
    dest = root / 'full' / 'text/en' / table; dest.parent.mkdir(parents=True,exist_ok=True)
    shutil.copyfile(export / 'text/en' / table, dest)
enabled('full','base'); out = run('check',True); assert 'Mod skipped:' not in out
clean('full'); mod('other'); title('other','en',10,'Other')
enabled('base','other'); out = run('check',True); assert 'Mod skipped:' not in out
# API 5 makes a title-only definition explicit and rejects independent claims.
mod('other',claims=[10]); out = run('check',False); assert 'both claim this new rumor ID' in out
mod('other','requires = ["base"]\n',claims=[10]); out = run('check',True); assert 'Mod skipped:' not in out
# A newly introduced mission flag needs the active owner; ordinary generic
# flags remain usable when no mod claims the corresponding rumor.
clean('other'); mod('middle','requires = ["base"]\n'); mod('user'); mod('child','requires = ["user"]\n')
mission('user', {'condition_1':1291,'condition_1_value':1})
enabled('base','user','child'); out = run('check',False)
assert 'Mod skipped: user' in out and 'does not require' in out and 'Mod skipped: child' in out
mod('user','requires = ["middle"]\n'); enabled('base','middle','user','child')
out = run('check',True); assert 'Mod skipped:' not in out
# A qualified requirement survives a compatible mod update and checks the
# original owner even if the numeric slot is later taken by somebody else.
mod('user','requires = ["middle"]\n[requires_assets]\nrumors = ["base:0010"]\n')
out = run('check',True); assert 'Mod skipped:' not in out
(root/'base/text/en/archives/archive_13.json').unlink()
out = run('check',False); assert 'Mod skipped: user' in out and 'is not supplied by "base"' in out and 'Mod skipped: child' in out
mod('replacement'); body('replacement','en',10,'Replacement{wait}{clear}')
enabled('base','middle','replacement','user','child')
out = run('check',False); assert 'Mod skipped: user' in out and 'is owned by "replacement", not "base"' in out
body('base','en',10,'News{wait}{clear}'); clean('replacement')
mod('user','after = ["base"]\n[requires_assets]\nrumors = ["base:0010"]\n'); enabled('base','user','child')
out = run('check',False); assert 'not a required dependency' in out and 'Mod skipped: child' in out
mod('user','requires = ["base"]\n'); enabled('base','user','child')
enabled('user','child'); mod('user'); out = run('check',True); assert 'Mod skipped:' not in out
# A new rumor can depend on the first rumor's read flag.
(root / 'user/data/missions.json').unlink(); rumor('user',{'0014':{'told':True,'told_from':1291,'told_from_value':1}})
enabled('base','user'); out = run('check',False); assert 'Mod skipped: user' in out and 'flag 1291' in out
mod('user','requires = ["base"]\n'); out = run('check',True); assert 'Mod skipped:' not in out
# A selected winner may remove the original body while leaving the base mod.
(root / 'user/data/rumors.json').unlink(); mission('user',{'condition_1':1291,'condition_1_value':1})
mod('other'); body('other','en',10,'dummy{wait}{clear}')
enabled('base','other','user','child',extra='[winners]\n"text/en/archives/archive_13.json entries 0010" = "other"\n')
out = run('check',False); assert 'Mod skipped: user' in out and 'missing from the selected files' in out and 'Mod skipped: child' in out
# Event commands and same_as are checked using their actual selected author.
clean('other'); (root / 'user/data/missions.json').unlink()
mod('user','requires = ["base"]\n'); event('user',7,{'commands':[{'do':'set_flag','flag':1291,'value':1},{'do':'end'}]})
mod('repeat','after = ["user"]\n'); event('repeat',3,{'same_as':'0007'})
enabled('base','user','repeat'); out = run('check',False); assert 'Mod skipped: repeat' in out and 'flag 1291' in out
mod('repeat','requires = ["user"]\n'); out = run('check',True); assert 'Mod skipped:' not in out
# New languages inherit their declared base before comparing unused text.
clean('user'); clean('repeat'); mod('custom')
write('custom','text/pt/language.json',{'schema':'ffta-language-1','name':'Portuguese','like':'en'})
def chunk(kind,data): return struct.pack('>I',len(data))+kind+data+struct.pack('>I',zlib.crc32(kind+data)&0xffffffff)
blank=b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',struct.pack('>IIBBBBB',48,32,8,6,0,0,0))+chunk(b'IDAT',zlib.compress((b'\0'+b'\0'*48*4)*32))+chunk(b'IEND',b'')
(root / 'custom/text/pt/language.png').write_bytes(blank)
body('custom','pt',10,'dummy{wait}{clear}'); enabled('base','custom')
out = run('check',True); assert 'Mod skipped:' not in out
# A separate translation root can make an otherwise unchanged entry hide the
# base mod's new rumor. The explicit dependent may intentionally do this.
write('custom','text/pt/archives/archive_13.json',{'schema':'ffta-text-1','locale':'pt','table':'archives/archive_13','entries':{'0010':'dummy{wait}{clear}','0014':'Nova{wait}{clear}'}})
out = run('check',False); assert 'Mod skipped: custom' in out and 'hides selected rumor 0010' in out
mod('custom','requires = ["base"]\n'); out = run('check',True); assert 'Mod skipped:' not in out
# If another mod changes the selected base language, reclassify the original
# custom entry against that actual base before checking collisions.
mod('custom'); body('custom','pt',10,'dummy{wait}{clear}'); mod('switch')
write('switch','text/pt/language.json',{'schema':'ffta-language-1','name':'Portuguese','like':'fr'})
shutil.copyfile(root/'custom/text/pt/language.png',root/'switch/text/pt/language.png')
enabled('base','custom','switch'); out = run('check',False)
assert 'Mod skipped: custom' in out and 'after selecting the language base' in out
mod('custom','requires = ["base"]\n'); out = run('check',True); assert 'Mod skipped:' not in out
clean('switch'); mod('custom'); enabled('base','custom')
body('custom','pt',10,'Nova{wait}{clear}'); out = run('check',False); assert 'both claim this new rumor ID' in out
mod('custom','requires = ["base"]\n'); out = run('check',True); assert 'Mod skipped:' not in out
# An explicit title-only definition can satisfy a required reference.
clean('custom'); clean('base'); mod('base',claims=[10]); title('base','en',10,'Title')
mod('user','requires = ["base"]\n'); mission('user',{'condition_1':1291,'condition_1_value':1})
enabled('base','user'); out = run('check',True); assert 'Mod skipped:' not in out
# Alternate choices are checked separately; selecting a conflicting one skips
# its mod and dependents without preventing a build of the default choice.
clean('base'); clean('user'); mod('base'); body('base','en',10,'News{wait}{clear}')
mod('other','[[options]]\nid = "variant"\nname = "Variant"\nchoices = [{id="normal",name="Normal"},{id="alternate",name="Alternate"}]\n')
write('other','options/variant/alternate/data/rumors.json',{'schema':'ffta-rumors-1','rumors':{'0010':{'told':True}}})
mod('child','requires = ["other"]\n'); enabled('base','other','child')
out = run('check',False); assert 'variant = alternate' in out and 'both claim this new rumor ID' in out
run('build',True,'default.ffpack')
enabled('base','other','child',extra='[options.other]\nvariant = "alternate"\n')
out = run('check',False); assert 'Mod skipped: other' in out and 'Mod skipped: child' in out
Path('rumor-result.json').write_text(json.dumps({'status':'PASS','cases':['record and body collisions','winner and ordering','cross-language required patch','unchanged exports and shared titles','explicit title claim','mission and rumor read flags','qualified dependency missing or reassigned','missing selected content','event same_as','custom language roots and selected base','deterministic packs','selected and alternate options']}))
