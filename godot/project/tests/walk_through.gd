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
	var walker: int = field._units.find_custom(func(unit: Dictionary) -> bool: return not unit["enemy"])
	var start: Vector2i = field._units[walker]["cell"]
	field.click(start)
	_check(field._range.size() > 1, "the unit can move")
	await _shot("range")
	var far: Vector2i = start
	for cell: Vector2i in field._range:
		if (cell - start).length_squared() > (far - start).length_squared():
			far = cell
	field.click(far)
	_check(field._units[walker]["cell"] == far and field._units[walker]["way"].size() > 1, "and walks there")
	for i in 30:
		await process_frame
	await _shot("walk")
	var maps := 0
	for mission: String in field.missions():
		field.load_mission(mission)
		maps += 1 if field._back and field._units.size() > 0 else 0
		await process_frame
	_check(maps == field.missions().size(), "%d battle maps with units" % maps)
	DirAccess.remove_absolute(field.path)
	quit(1 if _failed else 0)
