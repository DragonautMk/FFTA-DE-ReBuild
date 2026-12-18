extends Control
## First screen: the folder of the game files, the saves of this version and the import of a cartridge save.

const Look := preload("res://scripts/look.gd")

var main: Node
var _list: VBoxContainer
var _note: Label
var _dialog: FileDialog


func _ready() -> void:
	var margin := MarginContainer.new()
	margin.set_anchors_preset(PRESET_FULL_RECT)
	for side: String in ["left", "right", "top", "bottom"]:
		margin.add_theme_constant_override("margin_" + side, 18)
	add_child(margin)
	var column := VBoxContainer.new()
	column.add_theme_constant_override("separation", 8)
	margin.add_child(column)
	column.add_child(Look.label("FFTA Godot preview", 22, Look.GOLD))
	column.add_child(Look.label("Optional and unfinished. Your cartridge saves are only read, never changed.", 11, Look.DIM))
	var buttons := HBoxContainer.new()
	column.add_child(buttons)
	var import_button := Look.button("Import a cartridge save…", _choose_save)
	import_button.disabled = Assets.folder == ""
	buttons.add_child(import_button)
	buttons.add_child(Look.button("Game files…", _choose_assets))
	_note = Look.label("", 11, Look.GOLD)
	_note.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	column.add_child(_note)
	var scroll := ScrollContainer.new()
	scroll.size_flags_vertical = SIZE_EXPAND_FILL
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	scroll.follow_focus = true
	column.add_child(scroll)
	_list = VBoxContainer.new()
	_list.size_flags_horizontal = SIZE_EXPAND_FILL
	scroll.add_child(_list)
	if Assets.folder == "":
		_note.text = "Choose the folder written by \"recomp assets export\". It holds the pictures and the data of your own copy of the game."
	else:
		_show_saves()
	Look.focus_first(self)


func _clear() -> void:
	for row in _list.get_children():
		_list.remove_child(row)
		row.queue_free()


func _row(title: String, details: String, action_name: String, action: Callable) -> void:
	var panel := PanelContainer.new()
	var line := HBoxContainer.new()
	panel.add_child(line)
	var words := VBoxContainer.new()
	words.size_flags_horizontal = SIZE_EXPAND_FILL
	words.add_child(Look.label(title, 13))
	words.add_child(Look.label(details, 10, Look.DIM))
	line.add_child(words)
	if action_name != "":
		line.add_child(Look.button(action_name, action))
	_list.add_child(panel)


static func summary(save: Dictionary) -> String:
	var leader: Dictionary = save["units"][0] if save["units"].size() > 0 else {}
	return "%s, level %d · %d units · %s gil · %d:%02d played" % [
		save["clan"]["leader"], int(leader.get("level", 0)), save["units"].size(),
		grouped(int(save["clan"]["gil"])), int(save["play_time"]["hours"]), int(save["play_time"]["minutes"])]


static func grouped(number: int) -> String:
	var digits := str(number)
	var out := ""
	for i in digits.length():
		if i > 0 and (digits.length() - i) % 3 == 0:
			out += ","
		out += digits[i]
	return out


func _show_saves() -> void:
	_clear()
	var files := PackedStringArray()
	if DirAccess.dir_exists_absolute(main.SAVES):
		files = DirAccess.get_files_at(main.SAVES)
	for file in files:
		if not file.ends_with(".json"):
			continue
		var path: String = main.SAVES.path_join(file)
		var answer: Dictionary = JSON.parse_string(FftaSaves.load(ProjectSettings.globalize_path(path)))
		if answer.has("error"):
			_row(file, answer["error"], "", Callable())
			continue
		var save: Dictionary = answer["save"]
		_row("Clan %s · %s" % [save["clan"]["name"], file.get_basename()], summary(save), "Open", _open.bind(save, path))
	if _list.get_child_count() == 0:
		_note.text = "No saves yet. Import the .sav file of the normal game, such as Data/saves/ffta.sav."


func _open(save: Dictionary, path: String) -> void:
	var screen: Control = load("res://scripts/clan_screen.gd").new()
	screen.save = save
	screen.path = path
	main.go(screen)


func _choose(mode: FileDialog.FileMode, filters: PackedStringArray, done: Callable) -> void:
	if _dialog:
		_dialog.queue_free()
	_dialog = FileDialog.new()
	_dialog.access = FileDialog.ACCESS_FILESYSTEM
	_dialog.use_native_dialog = true
	_dialog.file_mode = mode
	_dialog.filters = filters
	var chosen := _dialog.file_selected if mode == FileDialog.FILE_MODE_OPEN_FILE else _dialog.dir_selected
	chosen.connect(done)
	add_child(_dialog)
	_dialog.popup_centered_ratio(0.8)


func _choose_assets() -> void:
	_choose(FileDialog.FILE_MODE_OPEN_DIR, [], func(folder: String) -> void:
		var problem := Assets.use_folder(folder)
		if problem != "":
			_note.text = problem
			return
		Assets.remember_folder()
		main.go(load("res://scripts/title_screen.gd").new()))


func _choose_save() -> void:
	_choose(FileDialog.FILE_MODE_OPEN_FILE, ["*.sav;Cartridge saves"], read_cartridge)


## Lists what a cartridge file holds.
func read_cartridge(file: String) -> void:
	var answer: Dictionary = JSON.parse_string(FftaSaves.read_cartridge(file, Assets.folder, Assets.locale()))
	if answer.has("error"):
		_note.text = answer["error"]
		return
	_clear()
	_note.text = "Saves in %s:" % file.get_file()
	var slots := {"file_1": "File 1", "file_2": "File 2", "battle": "Saved during a battle: the clan only"}
	for save: Dictionary in answer["saves"]:
		_row("Clan %s · %s" % [save["clan"]["name"], slots[save["imported_from"]["slot"]]], summary(save), "Import", import_save.bind(save))
	Look.focus_first(_list)


## Stores a converted save under a new name and opens it.
func import_save(save: Dictionary) -> void:
	var source: Dictionary = save["imported_from"]
	var base: String = main.SAVES.path_join("%s-%s" % [str(source["file"]).get_basename().validate_filename(), source["slot"]])
	var path := base + ".json"
	var number := 2
	while FileAccess.file_exists(path):
		path = "%s-%d.json" % [base, number]
		number += 1
	var answer: Dictionary = JSON.parse_string(FftaSaves.store(JSON.stringify(save), ProjectSettings.globalize_path(path)))
	if answer.has("error"):
		_note.text = answer["error"]
		return
	_open(save, path)
