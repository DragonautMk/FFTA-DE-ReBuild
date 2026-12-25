#!/usr/bin/env python3
"""Exercise cross-mod animation references with a local extracted dataset.

Run in an empty disposable directory, passing an absolute recomp executable,
its extracted dataset and the directory of original graphics/sprites PNGs.
Requires Pillow. This writes synthetic mod folders and asset packs in the
working directory; it never edits the input dataset or sprite fixtures.
"""
import json,subprocess,sys
from pathlib import Path
from PIL import Image
binary,dataset,fixture=map(Path,sys.argv[1:]);root=Path('mods')
def mod(name,extra=''):
 p=root/name;p.mkdir(parents=True,exist_ok=True)
 (p/'mod.toml').write_text(f'id = "{name}"\napi = 4\nname = "{name}"\nversion = "1"\ndescription = "Synthetic frame reference"\n{extra}')
 return p
def sprite(name,sheet,frame=44,dx=0):
 p=root/name/'graphics/sprites'/f'{sheet:04}.png';p.parent.mkdir(parents=True,exist_ok=True)
 im=Image.open(fixture/f'{sheet:04}.png').convert('RGBA')
 color=next(v for v in im.crop((0,0,24,40)).getdata() if v[3] and v[:3]!=(96,0,96))
 im.putpixel(((frame%16)*24+dx,(frame//16)*40),color);im.save(p);return p
def animation(name,actions):
 p=root/name/'data/animations/0000.json';p.parent.mkdir(parents=True,exist_ok=True)
 p.write_text(json.dumps({'schema':'ffta-animations-1','actions':actions}));return p
def enabled(*ids,extra=''):
 (root/'mods.toml').write_text('enabled = '+json.dumps(ids)+'\n'+extra)
def run(action,ok,*args):
 p=subprocess.run([binary,'assets',action,dataset,root,*map(str,args)],capture_output=True,text=True)
 out=p.stdout+p.stderr;print(action,p.returncode,out,flush=True)
 assert (p.returncode==0)==ok,out
 return out
step=lambda frame,**more: {'frame':frame,'time':10,**more}
mod('base');base=sprite('base',0)
mod('middle','requires = ["base"]\n')
mod('user','requires = ["middle"]\n');animation('user',{'00':{'front':[step(44)]}})
enabled('base','middle','user')
out=run('check',True);assert 'Mod skipped:' not in out
run('build',True,'one.ffpack');run('build',True,'two.ffpack');assert Path('one.ffpack').read_bytes()==Path('two.ffpack').read_bytes()
# Ordering alone does not let an animation use another mod's frame.
mod('user','after = ["base"]\n');out=run('check',False);assert 'Mod skipped: user' in out and 'frame 44' in out
mod('user','requires = ["base"]\n')
# A winner can remove the original sheet even though the pre-winner check passed.
mod('other');sprite('other',0,0,1)
enabled('base','other','user',extra='[winners]\n"graphics/sprites/0000.png" = "other"\n')
out=run('check',False);assert 'Mod skipped: user' in out and 'frame 0044' in out and 'missing from the selected sheets' in out
# A complete directly required replacement still supplies the original identity.
mod('other','requires = ["base"]\n');sprite('other',0,44,1)
out=run('check',True);assert 'Mod skipped:' not in out
# Cross-sheet references use the frame owner of that sheet.
(root/'other/graphics/sprites/0000.png').unlink();mod('other');sprite('other',1)
animation('user',{'00':{'front':[step(44,sheet='0001')]}})
enabled('base','other','user');out=run('check',False);assert 'Mod skipped: user' in out
mod('user','requires = ["other"]\n');out=run('check',True);assert 'Mod skipped:' not in out
# Repeating a modded action is itself a reference to its selected frame.
(root/'other/graphics/sprites/0001.png').unlink()
animation('base',{'00':{'front':[step(44)]}})
animation('user',{'01':{'same_as':'00'}})
mod('user','after = ["base"]\n');enabled('base','user')
out=run('check',False);assert 'Mod skipped: user' in out and 'does not require' in out and 'frame 0044' in out
mod('user','requires = ["base"]\n');out=run('check',True);assert 'Mod skipped:' not in out
Path('animation-result.json').write_text(json.dumps({'status':'PASS','cases':['transitive frame dependency','deterministic pack','ordering alone rejected','selected original removal','authorized replacement','cross-sheet ownership','same_as reference dependency']}))
