extends SceneTree
## Goes through every screen without a player. Needs the exported assets and a cartridge save:
##
##     FFTA_ASSETS=... FFTA_TEST_SAVE=file.sav godot --path godot/project -s res://tests/walk_through.gd [-- PICTURES]
##
## With a folder it also writes a picture of each screen, which needs a display. The result is the exit code.

var _failed := false


func _initialize() -> void:
	# An error in a script stops the walk without ending the program.
	create_timer(90.0).timeout.connect(quit.bind(1))
	_run.call_deferred()


func _check(good: bool, what: String) -> void:
	print("%s %s" % ["ok  " if good else "FAIL", what])
	_failed = _failed or not good


func _shot(name: String) -> void:
	for i in 3:
		await process_frame
	var folder := OS.get_cmdline_user_args()
	if folder.size() > 0 and DisplayServer.get_name() != "headless":
		root.get_texture().get_image().save_png(folder[0].path_join(name + ".png"))


func _nearest(field: Control) -> Vector2i:
	var own: Dictionary = field._units[field.turn()]
	var best: Vector2i = own["cell"]
	var far := 10000
	for other: Dictionary in field._units:
		var info: Dictionary = other["info"]
		var away: int = (other["cell"] - own["cell"]).length_squared()
		if info["enemy"] != own["info"]["enemy"] and not info["neutral"] and not other["fallen"] and away < far:
			far = away
			best = other["cell"]
	return best


func _run() -> void:
	var main: Control = load("res://main.tscn").instantiate()
	root.add_child(main)
	await process_frame
	var assets: Node = root.get_node("Assets")
	_check(assets.folder != "", "exported assets found")
	await _shot("title")
	var title: Control = main.get_child(-1)
	title.read_cartridge("/nowhere.sav")
	_check(title._note.text.contains("nowhere"), "a missing file is explained")
	title.read_cartridge(OS.get_environment("FFTA_TEST_SAVE"))
	await _shot("import")
	var answer: Dictionary = JSON.parse_string(
		FftaSaves.read_cartridge(OS.get_environment("FFTA_TEST_SAVE"), assets.folder, "en"))
	_check(answer.has("saves"), "the cartridge save is read")
	var save: Dictionary = answer["saves"][0]
	var before := DirAccess.get_files_at(main.SAVES).size() if DirAccess.dir_exists_absolute(main.SAVES) else 0
	title.import_save(save)
	await process_frame
	_check(DirAccess.get_files_at(main.SAVES).size() == before + 1, "the converted save is stored")
	var clan: Control = main.get_child(-1)
	var again: Dictionary = JSON.parse_string(FftaSaves.load(ProjectSettings.globalize_path(clan.path)))
	_check(again.get("save", {}).get("units", []).size() == save["units"].size(), "and read again")
	await _shot("clan")
	for unit: Dictionary in save["units"]:
		clan.show_unit(unit)
	clan.show_items()
	await _shot("items")
	clan.open_field()
	await process_frame
	var field: Control = main.get_child(-1)
	_check(field._units.size() > 2, "units stand on the map")
	await _shot("units")
	# One battle to its end: everybody goes to the nearest of the others and strikes.
	field.pace = 0.0
	field.computer = "nobody"
	seed(1)
	field.deploy()
	await field.begin()
	_check(field.turn() >= 0, "somebody has the first turn")
	field._set_mode("move")
	_check(field._range.size() > 1, "and can move")
	await _shot("range")
	field._set_mode("wait")
	await _shot("wait")
	# A list, because a lambda has its own copy of a number.
	var blows := [0]
	var casts := {}
	var refused := {}
	for i in 2000:
		if field.turn() < 0:
			break
		var target := _nearest(field)
		var strikes := func() -> bool:
			for aim: Dictionary in field._choices["aims"]:
				if field._units[int(aim["target"])]["info"]["enemy"] != field._units[field.turn()]["info"]["enemy"]:
					field._set_mode("fight")
					if blows[0] == 0:
						await _shot("fight")
					blows[0] += 1
					await field.click(field._cell(aim["cell"]))
					return true
			return false
		# Every ability that reaches an enemy, or a friend when it gives, once before it goes back to blows.
		var tries := func() -> void:
			for ability: Dictionary in field._choices["abilities"]:
				if casts.has(ability["name"]) or not ability["usable"]:
					continue
				for at: Array in ability["cells"]:
					var known: Dictionary = JSON.parse_string(field._battle.preview(int(ability["id"]), int(ability["item"]), field._cell(at)))
					if known.get("targets", []).is_empty():
						continue
					field._set_mode("abilities")
					await _shot("abilities_%d" % casts.size())
					field._aim_ability(ability)
					await field.click(field._cell(at))
					await _shot("cast_%d" % casts.size())
					await field.click(field._cell(at))
					casts[ability["name"]] = true
					if field._state["acted"] != true and field._state.get("won") == null:
						refused[ability["name"]] = field._facts.text
					return
		await tries.call()
		if field.turn() >= 0 and not field._state["acted"] and not await strikes.call():
			var best: Vector2i = field._units[field.turn()]["cell"]
			for cell: String in field._choices["moves"]:
				var at: Vector2i = field._cell(cell.split(","))
				if (at - target).length_squared() < (best - target).length_squared():
					best = at
			if best != field._units[field.turn()]["cell"]:
				await field.move_to(best)
				await strikes.call()
		if field.turn() >= 0:
			field._set_mode("wait")
			await field.click(field._units[field.turn()]["cell"] + Vector2i(0, 1))
	_check(casts.size() > 0 and refused.is_empty(), "abilities used: %s, refused: %s" % [casts.keys(), refused])
	_check(field._state.get("won") != null, "the battle ends after %d blows, won: %s" % [blows[0], field._state.get("won")])
	await _shot("end")
	# The computer plays some battles against itself.
	field.computer = "everybody"
	var won := []
	for i in 5:
		field.deploy()
		await field.begin()
		won.append(field._state.get("won"))
	_check(null not in won, "the computer plays both sides to the end, won: %s" % [won])
	# Here it has only its own turns, and the player waits.
	field.computer = "others"
	field.deploy()
	await field.begin()
	var health := func() -> int:
		return field._units.filter(func(unit: Dictionary) -> bool: return not unit["info"]["enemy"]).reduce(
			func(sum: int, unit: Dictionary) -> int: return sum + int(unit["info"]["hp"]), 0)
	var whole: int = health.call()
	var asked := true
	for i in 60:
		if field.turn() < 0 or field._state.get("won") != null:
			break
		asked = asked and not field._state["computer"]
		field._set_mode("wait")
		await field.click(field._units[field.turn()]["cell"] + Vector2i(0, 1))
	await _shot("computer")
	_check(asked and health.call() < whole, "only the player is asked, and the enemies strike: HP %d of %d" % [health.call(), whole])
	field.computer = "nobody"
	# The same battle at its real pace, for the longest way and one blow.
	field.deploy()
	await field.begin()
	var places := {}
	var walker := {}
	var lights := 0
	var ended := true
	# Who teleports has only two places, so then the next one tries.
	for i in field._units.size():
		walker = field._units[field.turn()]
		places.clear()
		var moves: Dictionary = field._choices["moves"]
		var far: String = moves.keys().reduce(func(a: String, b: String) -> String: return a if moves[a].size() >= moves[b].size() else b)
		field.pace = 1.0
		field.move_to(field._cell(far.split(",")))
		while field._busy:
			if places.size() % 30 == 0:
				await _shot("walk_%d" % (places.size() / 30))
			places[walker["spot"]["at"]] = true
			if walker["spot"].has("light"):
				lights += 1
				if lights % 20 == 0 and lights <= 200:
					await _shot("teleport_%d" % (lights / 20))
			await process_frame
		field.pace = 0.0
		ended = ended and walker["spot"]["at"] == walker["info"]["spot"]["at"] and walker["walk"].is_empty() and not walker["spot"].has("light")
		if places.size() > 2:
			break
		field._set_mode("wait")
		await field.click(walker["cell"] + Vector2i(0, 1))
	field.pace = 1.0
	_check(places.size() > 8 and ended, "a unit walks through %d places, after %d pictures of teleports" % [places.size(), lights])
	field.deploy()
	field._show_strike({"event": "strike", "unit": field._units.size() - 1, "target": 0, "weapon": 1, "reason": "fight",
		"outcome": "hit", "damage": 12, "to_mp": false, "critical": true, "pushed": null, "fall": 0, "drained": 0})
	field._people.hide()
	for i in 8:
		await create_timer(0.12).timeout
		await _shot("blow_%d" % i)
	await create_timer(1.0).timeout
	var maps := 0
	for mission: String in field.missions():
		field.load_mission(mission)
		maps += 1 if field._back and field._units.size() > 0 else 0
		await process_frame
	_check(maps == field.missions().size(), "%d battle maps with units" % maps)
	DirAccess.remove_absolute(field.path)
	quit(1 if _failed else 0)
