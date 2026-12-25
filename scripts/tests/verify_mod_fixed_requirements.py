#!/usr/bin/env python3
"""Exercise owner-qualified fixed IDs using a verified local asset export.

Run in an empty disposable directory with absolute paths to recomp, its dataset
and the matching export folder. Requires Pillow. Writes synthetic mods and packs
only under cwd; leaves all inputs unchanged.
"""
import json, shutil, subprocess, sys
from pathlib import Path
from PIL import Image

binary, dataset, export = map(Path, sys.argv[1:])
for kind in ('items', 'dialogue', 'sprite_frames', 'battle_units'):
    work = Path(kind); work.mkdir(); root = work/'mods'
    def mod(name, extra=''):
        p=root/name; p.mkdir(parents=True,exist_ok=True)
        (p/'mod.toml').write_text(f'id = "{name}"\napi = 5\nname = "{name}"\nversion = "1"\ndescription = "Synthetic fixed requirement"\n{extra}')
    def write(name, path, value):
        p=root/name/path; p.parent.mkdir(parents=True,exist_ok=True); p.write_text(json.dumps(value)); return p
    def enabled(*ids, extra=''):
        (root/'mods.toml').write_text('enabled = '+json.dumps(ids)+'\n'+extra)
    def run(action, ok, *args):
        p=subprocess.run([binary,'assets',action,dataset,root,*map(str,args)],capture_output=True,text=True)
        out=p.stdout+p.stderr;print(kind,action,p.returncode,out,flush=True)
        assert (p.returncode==0)==ok,out
        return out
    mod('base'); mod('middle','requires = ["base"]\n'); mod('child','requires = ["user"]\n')
    if kind == 'items':
        path='data/new_items.json'; local='0601'
        asset={'schema':'ffta-new-items-1','items':{'0601':{'like':'0001','name':'Example'}}}
        replacement={'schema':'ffta-new-items-1','items':{'0602':{'like':'0001','name':'Another'}}}
    elif kind == 'dialogue':
        path='text/en/dialogue/bank_01.json'
        original=json.loads((export/path).read_text()); line=len(original['entries']); local=f'01:{line:04}'
        asset={'schema':'ffta-text-1','locale':'en','table':'dialogue/bank_01','entries':{f'{line:04}':'Example{wait}{clear}'}}
        replacement={'schema':'ffta-text-1','locale':'en','table':'dialogue/bank_01','entries':{'0000':original['entries']['0000']}}
    elif kind == 'sprite_frames':
        path='graphics/sprites/0000.png';local='0000:0044'
        p=root/'base'/path;p.parent.mkdir(parents=True,exist_ok=True)
        im=Image.open(export/path).convert('RGBA'); color=next(v for v in im.crop((0,0,24,40)).getdata() if v[3] and v[:3]!=(96,0,96))
        im.putpixel(((44%16)*24,(44//16)*40),color);im.save(p)
    else:
        path='data/battles.json'; local='0003:03'
        battle=json.loads((export/path).read_text())['battles']['0003']; assert len(battle['units'])==2
        unit=next(iter(battle['units'].values())); unit={key:unit[key] for key in ('job','x','y')}
        asset={'schema':'ffta-battles-1','battles':{'0003':{'units':{'03':unit}}}}
        replacement={'schema':'ffta-battles-1','battles':{'0003':{'units':{'01':{'level':2}}}}}
    if kind != 'sprite_frames': write('base',path,asset)
    original=(root/'base'/path).read_bytes()
    reference=f'base:{local}'
    def user(relation='requires = ["middle"]'):
        mod('user',relation+f'\n[requires_assets]\n{kind} = ["{reference}"]\n')
    user(); enabled('base','middle','user','child')
    out=run('check',True);assert 'Mod skipped:' not in out
    run('build',True,work/'one.ffpack');run('build',True,work/'two.ffpack')
    assert (work/'one.ffpack').read_bytes()==(work/'two.ffpack').read_bytes()
    # The required mod may update without the asset. A dependent is skipped,
    # including when no active mod currently owns this number.
    (root/'base'/path).unlink();out=run('check',False)
    assert 'Mod skipped: user' in out and 'Mod skipped: child' in out and 'is not supplied by "base"' in out
    # An unrelated mod taking the same number does not satisfy the identity.
    mod('replacement');p=root/'replacement'/path;p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes(original)
    enabled('base','middle','replacement','user','child');out=run('check',False)
    assert 'is owned by "replacement", not "base"' in out and 'Mod skipped: child' in out
    shutil.rmtree(root/'replacement');p=root/'base'/path;p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes(original)
    # Ordering alone cannot establish the dependency.
    user('after = ["base"]');enabled('base','user','child');out=run('check',False)
    assert 'not a required dependency' in out and 'Mod skipped: child' in out
    user('requires = ["base"]');mod('other')
    if kind=='sprite_frames':
        p=root/'other'/path;p.parent.mkdir(parents=True,exist_ok=True);shutil.copyfile(export/path,p)
    else: write('other',path,replacement)
    # A chosen whole-file winner may remove a complete required asset.
    enabled('base','other','user','child',extra=f'[winners]\n"{path}" = "other"\n')
    out=run('check',False)
    assert 'missing from the selected files' in out and 'Mod skipped: user' in out and 'Mod skipped: child' in out
    # Missing mod is handled by the existing dependency sorter.
    enabled('user','child');out=run('check',False)
    assert 'needs the mod "base"' in out and 'Mod skipped: child' in out
Path('fixed-requirements-result.json').write_text(json.dumps({'status':'PASS','cases':['transitive owner','deterministic packs','removed asset','reassigned number','ordering without dependency','selected winner removes asset','missing mod','items','dialogue','sprite frames','battle units']}))
