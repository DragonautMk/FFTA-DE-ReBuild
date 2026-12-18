import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
root = Path(sys.argv[1])
work = Path.cwd()
target = Path(os.environ.get("CARGO_TARGET_DIR", root / "stage/godot/target"))
env = os.environ.copy()
env.update(CARGO_TARGET_DIR=str(target), RUSTUP_HOME=str(Path.home()/".rustup"), CARGO_HOME=str(Path.home()/".cargo"), HOME=str(work/"home"), XDG_DATA_HOME=str(work/"xdg-data"), XDG_CONFIG_HOME=str(work/"xdg-config"), XDG_CACHE_HOME=str(work/"xdg-cache"))
Path(env["HOME"]).mkdir()
def run(args): return subprocess.run(args, env=env)
bridge = os.environ.get("FFTA_TEST_BRIDGE")
if not bridge:
    result=run(["cargo","build","--offline","--locked","--manifest-path",str(root/"godot/Cargo.toml"),"-p","ffta-bridge"])
    if result.returncode: sys.exit(result.returncode)
    bridge = target/"debug/libffta_bridge.so"
project=work/"project"
shutil.copytree(root/"godot/project",project,ignore=shutil.ignore_patterns(".godot","bin"))
(project/"bin").mkdir()
shutil.copy2(bridge,project/"bin/libffta_bridge.so")
assets=work/"assets"
data=assets/"data"
data.mkdir(parents=True)
def write(path,obj): path.write_text(json.dumps(obj))
write(assets/"assets.json",{"schema":"ffta-assets-1"})
write(data/"missions.json",{"missions":{"0058":{"scene":1,"name":"Synthetic"}}})
write(data/"scenes.json",{"scenes":{"0001":{"battle":1}}})
write(data/"maps.json",{"maps":{"0001":{"heights":{"00":"0 0 0 0","01":"0 0 0 0"},"ground":{"00":"....","01":"...."}}}})
write(data/"battles.json",{"battles":{"0001":{"map":1,"player_places":"0,0","player_units":1,"objective":"defeat_all","units":{"01":{"character":1,"job":1,"enemy":True,"name":"Enemy","x":3,"y":0,"level":1}}}}})
write(data/"characters.json",{"characters":{}})
write(data/"ability_lists.json",{"lists":{"human":{}},"jobs":{}})
write(data/"abilities.json",{"abilities":{}})
write(data/"effects.json",{"effects":{}})
write(data/"items.json",{"items":{}})
write(data/"jobs.json",{"jobs":{"0001":{"name":"Test","move":3,"jump":2,"movement_mode":"walk","movement_class":"dry","base_hp":40,"base_mp":10,"base_speed":10,"base_attack":10,"base_defense":10,"base_magic_power":10,"base_magic_resistance":10}}})
reactions="last_quicken last_haste last_berserk catch reflex block_arrows strikeback counter return_fire bonecrusher return_magic dragonheart damage_to_mp auto_regen absorb_mp".split()
write(data/"status_rules.json",{"actions":{},"reactions":{k:{"stopped_by":[],"removes":[]} for k in reactions}})
unit={"place":0,"name":"Synthetic","name_kind":"player","name_entry":0,"character":1,"job":{"id":1},"base_job":{"id":1},"second_job":{"id":0},"race":"human","level":1,"experience":0,"hp":40,"max_hp":40,"mp":10,"max_mp":10,"attack":10,"defense":10,"magic_power":10,"magic_resistance":10,"speed":10,"judge_points":0,"away":False,"equipment":[],"reaction":{"id":0},"support":{"id":0},"combo":{"id":0},"abilities":[],"defeated":0,"defeats":0}
save={"schema":"ffta-godot-save-1","imported_from":{"file":"synthetic","slot":"0","save_number":0},"clan":{"name":"Test","leader":"Synthetic","gil":0,"battles":0,"level":{"level":1,"points":0},"skills":{},"title":0},"calendar":{"month":0,"day":1},"play_time":{"hours":0,"minutes":0,"seconds":0},"units":[unit],"items":[],"mission_items":[],"law_cards":[],"missions":{"cleared":[],"board":[]},"original":""}
savefile=work/"save.json"
write(savefile,save)
env.update(FFTA_ASSETS=str(assets),CHECKPOINT_SAVE=str(savefile),CHECKPOINT_REFERENCE=str(work/"reference.json"))
godot=os.environ.get("GODOT", str(root/"stage/godot/Godot_v4.8-stable_linux.x86_64"))
imp=run([godot,"--headless","--path",str(project),"--import"])
if imp.returncode: imp=run([godot,"--headless","--path",str(project),"--import"])
if imp.returncode: sys.exit(imp.returncode)
stale = env.get("FFTA_TEST_STALE_BRIDGE") == "1"
controls = env.get("FFTA_TEST_CONTROLS") == "1"
cancel = env.get("FFTA_TEST_CANCEL") == "1"
script = "res://tests/cancel_controls.gd" if cancel else ("res://tests/input_controls.gd" if controls else "res://tests/battle_checkpoint.gd")
phases = ("cancel",) if cancel else (("controls",) if controls else (("stale",) if stale else ("write", "read")))
for phase in phases:
    env["CHECKPOINT_PHASE"]=phase
    test=subprocess.run([godot,"--headless","--path",str(project),"-s",script], env=env, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    print(test.stdout, end="")
    if test.returncode or "SCRIPT ERROR:" in test.stdout: sys.exit(test.returncode or 1)
shutil.copyfile(__file__, "driver.py")
scope = "movement cancellation" if cancel else ("keyboard and gamepad controls" if controls else ("outdated bridge warning" if stale else "fresh-process UI checkpoint"))
Path("result.json").write_text(json.dumps({"status":"PASS","scope":scope+" with entirely synthetic assets and save"}))
