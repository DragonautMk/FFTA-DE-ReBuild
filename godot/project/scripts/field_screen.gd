extends Control
## A battle of a mission with units of the save. The rules are in `FftaBattle`; this shows them and asks what to do.
##
## The computer plays the enemies, the guests and whoever is not itself: see `_state["computer"]`.

const Look := preload("res://scripts/look.gd")
const NOTE_TIME := 0.9
## How long one sees who is next before the computer moves it.
const THINK_TIME := 0.4
## Repeating a held direction works the same for keys, a D-pad and the left stick.
const INPUT_REPEAT_DELAY := 0.30
const INPUT_REPEAT_INTERVAL := 0.12
## Pixels from the feet of a unit to what is written above it.
const NOTE_HEIGHT := 38
const NOWHERE := Vector2i(-1, -1)
const HEAL := Color("#7be08a")
const BATTLE_SAVE := "user://battle-checkpoint.json"
## The numbers of the rules for where a unit looks.
const FACINGS: Array[Vector2i] = [Vector2i(0, 1), Vector2i(-1, 0), Vector2i(0, -1), Vector2i(1, 0)]
## The space of the original, see "Space" in docs/battle_rules.md: the width of a cell and the height of a step.
const CELL := 32
const LEVEL := 16
## Where its origin falls on the picture of a map: 32 squares of 8 pixels from both edges (`0801BAF0`).
const ORIGIN := Vector2i(32, 32) * 8
## Actions whose pictures already have a shadow, and characters without one (`0809B61C`).
const OWN_SHADOW := [UnitSprite.STANDING, UnitSprite.WEAK, "04", UnitSprite.GUARDING]
const NO_SHADOW := [31, 64, 65, 66, 67, 68, 69, 70]
## Who has the small shadow (`0809D80C`): people, by race, and these characters.
const PEOPLE := ["human", "bangaa", "nu_mou", "viera", "moogle", "runeseeker", "biskmatar", "judge"]
const SMALL := [6, 14, 18, 23, 30, 57, 58, 59, 60, 61, 62, 63, 75]
## Left halves in `graphics/interface/field_marks.png`: two shadows and the ring of the active unit.
const SMALL_SHADOW := Rect2(0, 0, 8, 8)
const LARGE_SHADOW := Rect2(8, 0, 16, 8)
const RING := Rect2(32, 0, 16, 16)
## The gem above the active unit (`08026490`): how far it is, for two pictures each (`08394E0C`).
const GEM := Rect2(104, 0, 8, 16)
const GEM_SIDE := 5
## A quarter of a colored cell in `graphics/interface/en/unit_panel.png`, the same in all languages (`0801E080`).
const BLUE_CELL := Rect2(0, 0, 16, 8)
const RED_CELL := Rect2(64, 0, 16, 8)
## Their colors as the GBA writes them, from the second: at `0840F718` in another order. Every 8 pictures the blue
## ones go one place back and the red ones one place on.
const BLUES := [0x7DC1, 0x7E42, 0x7EC3, 0x7DC1, 0x7860, 0x78C0, 0x7941]
const REDS := [0x3A3F, 0x001F, 0x0C9F, 0x1D1F, 0x29BF, 0x3A3F, 0x4ABF]
const COLOR_TIME := 8
const GEM_RISE := [40, 40, 40, 40, 40, 40, 41, 41, 42, 42, 43, 43, 44, 44, 44, 45, 45, 46, 46, 46, 43]

var main: Node
var save: Dictionary
var path := ""
var mission := "0058"
## 0 shows the result of everything at once, for tests.
var pace := 1.0
## For whom the computer decides: `others`, as in the game, `everybody` or `nobody`.
var computer := "others"

var _battle: FftaBattle
var _state := {}
var _choices := {}
## What a click on the map means: nothing, `move`, `fight`, `cast` or `wait`. With `abilities` their list is open.
var _mode := ""
## The one of `_choices` that `cast` is about.
var _ability := {}
## The cells that it would cover where the first click was.
var _area: Array[Vector2i] = []
var _list: PanelContainer
var _aim := NOWHERE
var _busy := false
var _notes: Array[Dictionary] = []
var _given := {}
var _entry := ""
var _chosen: Array[int] = []
var _heights := {}
var _units: Array[Dictionary] = []
var _range := {}
var _hover := NOWHERE
var _held_step := Vector2i.ZERO
var _repeat_in := 0.0
var _time := 0.0
var _canvas: Node2D
## What draws on it, one after the other: they change where the material does.
var _pens: Array[RID] = []
var _pens_used := 0
var _pen_material: Material
var _marks := ShaderMaterial.new()
## The same, only where the front layer of the map is.
var _front_marks := ShaderMaterial.new()
var _glow := ShaderMaterial.new()
var _back: Texture2D
var _front: Texture2D
var _pieces: Array[Dictionary] = []
var _piece_at := {}
var _dragging := false
var _title: Label
var _commands: HBoxContainer
var _facts: Label
var _people: PanelContainer
var _confirmation: PanelContainer


func _ready() -> void:
	_glow.shader = preload("res://scripts/glow.gdshader")
	for material: ShaderMaterial in [_marks, _front_marks]:
		material.shader = preload("res://scripts/marks.gdshader")
	_front_marks.set_shader_parameter("masked", true)
	_canvas = Node2D.new()
	_canvas.draw.connect(_draw_field)
	add_child(_canvas)
	var bar := HBoxContainer.new()
	bar.set_anchors_and_offsets_preset(PRESET_TOP_WIDE, PRESET_MODE_MINSIZE, 8)
	bar.mouse_filter = MOUSE_FILTER_IGNORE
	add_child(bar)
	_title = Look.label("", 13, Look.GOLD)
	_title.size_flags_horizontal = SIZE_EXPAND_FILL
	bar.add_child(_title)
	bar.add_child(Look.button("<", change_mission.bind(-1)))
	bar.add_child(Look.button(">", change_mission.bind(1)))
	bar.add_child(Look.button("Clan", _open_clan))
	var foot := VBoxContainer.new()
	foot.set_anchors_and_offsets_preset(PRESET_BOTTOM_WIDE, PRESET_MODE_MINSIZE, 6)
	foot.grow_vertical = GROW_DIRECTION_BEGIN
	foot.mouse_filter = MOUSE_FILTER_IGNORE
	add_child(foot)
	_facts = Look.label("", 11)
	foot.add_child(_facts)
	_commands = HBoxContainer.new()
	_commands.mouse_filter = MOUSE_FILTER_IGNORE
	foot.add_child(_commands)
	foot.add_child(Look.label("Drag / wheel: view · Arrows / D-pad: cursor · Enter / A: confirm · Esc / B: back", 9, Look.DIM))
	load_mission(mission)


func _open_clan() -> void:
	var screen: Control = load("res://scripts/clan_screen.gd").new()
	screen.save = save
	screen.path = path
	main.go(screen)


## The missions that have a battle, in order.
func missions() -> Array:
	var all := Assets.table("data/missions.json", "missions")
	var keys := all.keys().filter(func(key: String) -> bool: return _battle_entry(all[key]) > 0)
	keys.sort()
	return keys


func _battle_entry(record: Dictionary) -> int:
	return int(Assets.entry("data/scenes.json", "scenes", int(record.get("scene", 0))).get("battle", 0))


func change_mission(step: int) -> void:
	if _busy or _by_computer():
		return
	var all := missions()
	load_mission(all[posmod(all.find(mission) + step, all.size())])


func load_mission(key: String) -> void:
	var record: Dictionary = Assets.table("data/missions.json", "missions").get(key, {})
	var battle := Assets.entry("data/battles.json", "battles", _battle_entry(record))
	if battle.is_empty():
		return
	mission = key
	_given = battle
	_entry = "%04d" % _battle_entry(record)
	_title.text = record.get("name", key)
	var number := int(battle.get("map", 0))
	var map := Assets.entry("data/maps.json", "maps", number)
	_heights.clear()
	for row: String in map["heights"]:
		var cells: PackedStringArray = map["heights"][row].split(" ", false)
		for x in cells.size():
			if cells[x] != "-":
				_heights[Vector2i(x, int(row))] = int(cells[x])
	_back = Assets.texture("maps/%04d_back.png" % number)
	_front = Assets.texture("maps/%04d_front.png" % number)
	_front_marks.set_shader_parameter("mask", _front)
	_read_pieces(map.get("front", {}))
	var ready: Array = _clan().map(func(unit: Dictionary) -> int: return int(unit["place"]))
	_chosen.assign(ready.slice(0, _room()))
	deploy()
	_canvas.scale = Vector2(2, 2)
	var middle := Vector2.ZERO
	for cell: Vector2i in _heights:
		middle += _place(cell)
	_canvas.position = (Vector2(320, 190) - middle / maxi(_heights.size(), 1) * _canvas.scale).round()


## Pieces of the front layer: each can hide the units behind its cell. See `_hides`.
func _read_pieces(front: Dictionary) -> void:
	_pieces.clear()
	_piece_at.clear()
	for corner: String in front:
		var at := corner.split(",")
		var value: String = front[corner]
		if value == "never":
			continue
		# Farther and higher than any cell.
		var piece := {"rect": Rect2(int(at[0]), int(at[1]), 16, 8), "cell": Vector2i(31, 31), "height": 31}
		if value != "always":
			var parts := value.split(",")
			piece["cell"] = Vector2i(int(parts[0]), int(parts[1]))
			piece["height"] = int(parts[2]) if parts.size() > 2 else _heights.get(piece["cell"], 0)
		_pieces.append(piece)
		_piece_at[piece["rect"].position] = piece


## The units of the save that can take part.
func _clan() -> Array:
	return save["units"].filter(func(unit: Dictionary) -> bool: return not unit["away"])


## How many of them this battle takes.
func _room() -> int:
	var places := str(_given.get("player_places", "")).split(" ", false).size()
	return mini(places, int(_given.get("player_units", 0)))


## Sets up the battle with the chosen units. Nothing has happened yet: the player can still choose others.
func deploy(focus_place := -1) -> void:
	_battle = FftaBattle.new()
	_notes.clear()
	_units.clear()
	# A project opened directly in the editor can still have an extension from an older checkout.
	if not _battle.has_method("think") or not _battle.has_method("preview") or not _battle.has_method("restore_checkpoint") or not _battle.has_method("cancel_move"):
		_outdated_bridge()
		return
	var places := PackedInt32Array(_chosen)
	var answer := _read(_battle.start(Assets.folder, _entry, JSON.stringify(save), places, randi()))
	if answer.is_empty():
		_clear_deployment()
		return
	var state: Dictionary = answer.get("state", {})
	var units: Array = state.get("units", [])
	if not state.has("computer") or not state.has("can_undo_move") or not units.all(func(unit: Dictionary) -> bool: return unit.has("gone")):
		_outdated_bridge()
		return
	for unit: Dictionary in units:
		_add_unit(unit)
	_apply(answer)
	_set_mode("")
	_commands.visible = not answer.is_empty()
	_show_people(focus_place)


func _clear_deployment() -> void:
	_state = {}
	_choices = {}
	_mode = ""
	_commands.visible = false
	if _people:
		_people.queue_free()
		_people = null


func _outdated_bridge() -> void:
	_clear_deployment()
	_facts.text = "Godot extension is outdated. Close Godot and run:\nbash godot/run.sh --build"


func _show_people(focus_place := -1) -> void:
	if _people:
		_people.queue_free()
	_people = PanelContainer.new()
	_people.set_anchors_and_offsets_preset(PRESET_CENTER_LEFT, PRESET_MODE_MINSIZE, 8)
	_people.grow_vertical = GROW_DIRECTION_BOTH
	add_child(_people)
	var list := VBoxContainer.new()
	_people.add_child(list)
	list.add_child(Look.label("Units: %d of %d" % [_chosen.size(), _room()], 11, Look.GOLD))
	var grid := GridContainer.new()
	grid.columns = 2
	list.add_child(grid)
	var focus_button: Button
	for unit in _clan():
		var place := int(unit["place"])
		var button := Look.button("%s  Lv %d" % [unit["name"], int(unit["level"])], _choose.bind(place))
		button.toggle_mode = true
		button.button_pressed = place in _chosen
		button.disabled = not button.button_pressed and _chosen.size() >= _room()
		grid.add_child(button)
		if place == focus_place and not button.disabled:
			focus_button = button
	var start := Look.button("Start", begin)
	start.disabled = _room() > 0 and _chosen.is_empty()
	list.add_child(start)
	if focus_button:
		focus_button.call_deferred("grab_focus")
	else:
		Look.focus_first(_people)


func _choose(place: int) -> void:
	if place in _chosen:
		_chosen.erase(place)
	else:
		_chosen.append(place)
	deploy(place)


func begin() -> void:
	if _people:
		_people.queue_free()
		_people = null
	await next_turn(0)


## Ends the turn, and plays those of the computer until somebody asks for a command.
func next_turn(facing: int) -> void:
	await _do(_battle.next_turn(facing))
	while _by_computer():
		await _do(_battle.next_turn(await _play()))


func _by_computer() -> bool:
	if turn() < 0 or _state.get("won") != null:
		return false
	return computer == "everybody" or computer == "others" and _state["computer"]


## What the computer does with the active unit. Answers where the unit looks at the end.
func _play() -> int:
	var unit := turn()
	var facing := FACINGS.find(_units[unit]["sprite"].facing)
	await _pause(THINK_TIME)
	# It thinks a second time when it did something without moving.
	for thought in 2:
		if _units[unit]["fallen"] or _state.get("won") != null:
			break
		var plan := _read(_battle.think())
		if plan.is_empty():
			break
		facing = int(plan["facing"])
		var to := _cell(plan["to"])
		if to != _units[unit]["cell"]:
			await move_to(to)
		if plan["ability"] != null:
			await _do(_battle.carry_out())
		if not plan["again"]:
			break
	return facing


## The answer of the rules. An error goes on the screen and leaves nothing.
func _read(json: String) -> Dictionary:
	var answer: Dictionary = JSON.parse_string(json)
	if answer.has("error"):
		_facts.text = answer["error"]
		return {}
	return answer


## Shows what an answer says that happened, then what is true after it.
func _do(json: String) -> void:
	var answer := _read(json)
	if answer.is_empty():
		return
	_busy = true
	_set_mode("")
	for event: Dictionary in answer["events"]:
		await _show_event(event)
	_apply(answer)
	_busy = false
	_after_action()


## When both actions are done, the original asks where the unit will face.
func _after_action() -> void:
	var complete: bool = _state.get("moved", false) and _state.get("acted", false) and _state.get("won") == null
	_set_mode("wait" if complete else "")


## Save only when events and animations have finished.
func save_battle() -> void:
	if _busy or _people or turn() < 0 or _by_computer():
		return
	var result := _read(_battle.checkpoint())
	if result.is_empty():
		return
	var temporary := BATTLE_SAVE + ".new"
	var file := FileAccess.open(temporary, FileAccess.WRITE)
	if not file:
		_facts.text = "Could not write the battle save."
		return
	file.store_string(JSON.stringify({"mission": mission, "battle": result}))
	file.flush()
	var error := file.get_error()
	file.close()
	if error != OK:
		_facts.text = "Could not finish writing the battle save."
		return
	var destination := ProjectSettings.globalize_path(BATTLE_SAVE)
	if FileAccess.file_exists(BATTLE_SAVE):
		error = DirAccess.copy_absolute(destination, destination + ".bak")
		if error != OK:
			_facts.text = "Could not back up the previous battle save."
			return
	error = DirAccess.rename_absolute(ProjectSettings.globalize_path(temporary), destination)
	_facts.text = "Battle saved." if error == OK else "Could not replace the battle save."


## The selected mission must match the one in the saved battle.
func load_battle() -> void:
	if _busy or _people or _by_computer():
		return
	var file := FileAccess.open(BATTLE_SAVE, FileAccess.READ)
	if not file:
		_facts.text = "No battle save is available."
		return
	var saved: Variant = JSON.parse_string(file.get_as_text())
	if not saved is Dictionary or saved.get("mission") != mission or not saved.get("battle") is Dictionary:
		_facts.text = "The battle save is invalid or belongs to another mission."
		return
	var answer := _read(_battle.restore_checkpoint(JSON.stringify(saved["battle"])))
	if answer.is_empty():
		return
	_units.clear()
	_notes.clear()
	for unit: Dictionary in answer["state"]["units"]:
		_add_unit(unit)
	_apply(answer)
	_after_action()
	_facts.text = "Battle restored."
	if _by_computer():
		await next_turn(await _play())


func _apply(answer: Dictionary) -> void:
	_state = answer.get("state", {})
	var units: Array = _state.get("units", [])
	for i in mini(units.size(), _units.size()):
		var unit := _units[i]
		unit["info"] = units[i]
		unit["cell"] = Vector2i(int(units[i]["cell"][0]), int(units[i]["cell"][1]))
		unit["fallen"] = units[i]["hp"] <= 0
		unit["gone"] = units[i]["gone"]
		unit["walk"] = []
		unit["spot"] = units[i]["spot"]
		unit["sprite"].look(FACINGS[int(units[i]["facing"])])
	_choices = _read(_battle.choices())


func _add_unit(info: Dictionary) -> void:
	var look := Assets.look(int(info["character"]), int(info["job"]), info["enemy"])
	var sprite := UnitSprite.new()
	sprite.palette = look["palette"]
	sprite.sprite = look["sprite"]
	sprite.facing = FACINGS[int(info["facing"])]
	sprite.never_turns = Assets.entry("data/jobs.json", "jobs", int(info["job"])).get("never_turns", false)
	_units.append({"info": info, "cell": NOWHERE, "look": look, "sprite": sprite, "spot": info["spot"], "walk": [], "since": 0.0, "fallen": false, "gone": info["gone"], "busy": false, "held": null})


## The unit whose turn it is, or -1.
func turn() -> int:
	var now: Variant = _state.get("turn")
	return -1 if now == null else int(now)


func _name(unit: int) -> String:
	return _units[unit]["info"]["name"]


func _set_mode(mode: String) -> void:
	_close_confirmation()
	_mode = mode
	_held_step = Vector2i.ZERO
	_aim = NOWHERE
	_range.clear()
	_area.clear()
	if _list:
		_list.queue_free()
		_list = null
	for child in _commands.get_children():
		child.queue_free()
	if _state.get("won") != null:
		_facts.text = "Mission complete!" if _state["won"] else "Mission failed."
		_commands.add_child(Look.button("Again", load_mission.bind(mission)))
		_commands.add_child(Look.button("Clan", _open_clan))
		Look.focus_first(_commands)
		return
	if turn() < 0 or _busy:
		return
	if _by_computer():
		_facts.text = _describe(_units[turn()]["info"])
		return
	var moves: Dictionary = _choices.get("moves", {})
	if mode == "move":
		for cell: String in moves:
			_range[_cell(cell.split(","))] = true
	elif mode == "fight":
		for aim: Dictionary in _choices.get("aims", []):
			_range[_cell(aim["cell"])] = true
	elif mode == "cast":
		for cell: Array in _ability["cells"]:
			_range[_cell(cell)] = true
	elif mode == "abilities":
		_show_abilities()
	elif mode == "wait":
		for step: Vector2i in FACINGS:
			_range[_units[turn()]["cell"] + step] = true
	var one := _units[turn()]["info"] as Dictionary
	var hint: String = {"move": "Where to?", "fight": "Whom?", "wait": "Where to look?"}.get(mode, "")
	if mode == "cast":
		hint = "%s: where?" % _ability["name"]
	_facts.text = "%s  %s" % [_describe(one), hint]
	var commands := [["Move", "move", moves.is_empty()], ["Fight", "fight", _choices.get("aims", []).is_empty()],
		["Abilities", "abilities", _choices.get("abilities", []).is_empty()], ["Wait", "wait", false]]
	for command: Array in commands:
		var button := Look.button(command[0], _set_mode.bind(command[1]))
		button.disabled = command[2]
		button.toggle_mode = true
		button.button_pressed = mode == command[1] or mode == "cast" and command[1] == "abilities"
		_commands.add_child(button)
	_commands.add_child(Look.button("Save battle", save_battle))
	_commands.add_child(Look.button("Load battle", load_battle))
	if mode == "abilities":
		if not Look.focus_first(_list):
			Look.focus_first(_commands)
	elif mode in ["move", "fight", "cast", "wait"]:
		_hover = _units[turn()]["cell"]
		_follow_cursor()
		var focus := get_viewport().gui_get_focus_owner()
		if focus:
			focus.release_focus()
	else:
		Look.focus_first(_commands)


## The abilities of the active unit. Those that it cannot use now are there too, as in the original.
func _show_abilities() -> void:
	_list = PanelContainer.new()
	_list.set_anchors_and_offsets_preset(PRESET_CENTER_LEFT, PRESET_MODE_MINSIZE, 8)
	_list.grow_vertical = GROW_DIRECTION_BOTH
	add_child(_list)
	var scroll := ScrollContainer.new()
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	scroll.follow_focus = true
	_list.add_child(scroll)
	var rows := VBoxContainer.new()
	scroll.add_child(rows)
	for second: bool in [false, true]:
		var some: Array = _choices["abilities"].filter(func(one: Dictionary) -> bool: return one["second"] == second)
		if some.is_empty():
			continue
		if second:
			rows.add_child(Look.label("Second job", 11, Look.GOLD))
		for ability: Dictionary in some:
			var cost := int(ability["cost"])
			var text: String = ability["name"] + ("   %d MP" % cost if cost > 0 else "")
			if ability.get("count") != null:
				text += "   x%d" % int(ability["count"])
			var button := Look.button(text, _aim_ability.bind(ability))
			button.alignment = HORIZONTAL_ALIGNMENT_LEFT
			button.disabled = not ability["usable"] or ability["cells"].is_empty()
			rows.add_child(button)
	scroll.custom_minimum_size = rows.get_combined_minimum_size().min(Vector2(INF, 200)) + Vector2(10, 0)


func _aim_ability(ability: Dictionary) -> void:
	_ability = ability
	_set_mode("cast")


func _cell(at: Variant) -> Vector2i:
	return Vector2i(int(at[0]), int(at[1]))


func _describe(info: Dictionary) -> String:
	var job: String = Assets.entry("data/jobs.json", "jobs", int(info["job"])).get("name", "")
	var statuses := ", ".join(info["statuses"].map(func(name: String) -> String: return name.replace("_", " ")))
	return "%s  %s Lv %d   HP %d/%d   MP %d/%d   %s" % [info["name"], job, int(info["level"]), int(info["hp"]),
		int(info["max_hp"]), int(info["mp"]), int(info["max_mp"]), statuses]


func _pause(seconds: float) -> void:
	if pace > 0.0 and seconds > 0.0:
		await get_tree().create_timer(seconds * pace).timeout


func _note(unit: int, text: String, color := Color.WHITE) -> void:
	if pace > 0.0:
		_notes.append({"unit": unit, "text": text, "color": color, "since": _time})


func _act(unit: int, action: String) -> void:
	_units[unit]["busy"] = true
	_units[unit]["sprite"].play(action, _time)


func _rest(unit: int) -> void:
	_units[unit]["busy"] = false
	_units[unit]["held"] = null


func _show_event(event: Dictionary) -> void:
	var unit := int(event["unit"])
	match event["event"]:
		"strike":
			await _show_strike(event)
		"cast":
			_look_at(unit, _cell(event["to"]))
			var ability := Assets.entry("data/abilities.json", "abilities", int(event["ability"]))
			_note(unit, ability.get("name", "") if event["cause"] == "command" else event["cause"].capitalize(), Look.GOLD)
			await _pause(NOTE_TIME)
		"affect":
			await _show_affect(event)
		"absorb_mp":
			_note(unit, "%d MP" % int(event["mp"]), HEAL)
			await _pause(NOTE_TIME)
		"knocked_out":
			_units[unit]["fallen"] = true
			_note(unit, "KO", Look.GOLD)
			await _pause(0.4)
		"revived":
			_units[unit]["fallen"] = false
			_note(unit, str(int(event["hp"])), HEAL)
			await _pause(NOTE_TIME)
		"reaction":
			var target: Variant = event["target"]
			_note(unit if target == null else int(target), "No effect" if target == null else event["status"].capitalize())
			await _pause(NOTE_TIME)
		"ended":
			_note(unit, "%s ends" % event["status"].capitalize(), Look.DIM)
			await _pause(NOTE_TIME)
		"regen":
			_note(unit, str(int(event["hp"])), HEAL)
			await _pause(NOTE_TIME)
		"poison":
			_note(unit, str(int(event["hp"])))
			await _pause(NOTE_TIME)
		"experience":
			if not _units[unit]["info"]["enemy"]:
				_note(unit, "EXP %d" % int(event["points"]), Look.GOLD)
				await _pause(NOTE_TIME)
		"level_up":
			_note(unit, "Level up!", Look.GOLD)
			await _pause(NOTE_TIME)


func _look_at(unit: int, to: Vector2i) -> void:
	var way: Vector2i = to - _units[unit]["cell"]
	if way != Vector2i.ZERO:
		_units[unit]["sprite"].look(Vector2i(signi(way.x), 0) if absi(way.x) >= absi(way.y) else Vector2i(0, signi(way.y)))


## Starts to show a push. Answers how many seconds it takes.
func _push(target: int, event: Dictionary) -> float:
	var there := _cell(event["pushed"])
	var facing := FACINGS.find(_units[target]["sprite"].facing)
	var way_there := _read(_battle.pushed(target, _units[target]["cell"], there, facing, event["fall"] > 0))
	_units[target]["cell"] = there
	return _walk(target, way_there.get("walk", []))


## What an ability did to one target. How the unit moves and what flies around it are not known yet.
func _show_affect(event: Dictionary) -> void:
	var target := int(event["target"])
	var hp := int(event["hp"])
	var mp := int(event["mp"])
	var left := NOTE_TIME
	var texts: Array[String] = []
	if event["outcome"] != "hit":
		_note(target, event["outcome"].capitalize(), Look.DIM)
	else:
		if hp != 0:
			texts.append(str(absi(hp)))
		if mp != 0:
			texts.append("%d MP" % absi(mp))
		for status: String in event["given"]:
			texts.append(status.capitalize())
		for status: String in event["ended"]:
			texts.append("%s ends" % status.capitalize())
		for item: float in event["lost"]:
			texts.append("loses %s" % Assets.entry("data/items.json", "items", int(item)).get("name", ""))
		if int(event["gil"]) != 0:
			texts.append("%d gil" % absi(int(event["gil"])))
		if int(event["jp"]) != 0:
			texts.append("%d JP" % absi(int(event["jp"])))
		if event["left"]:
			texts.append("leaves")
		_note(target, ", ".join(texts) if texts else "No effect", HEAL if hp < 0 or hp == 0 and mp < 0 else Color.WHITE)
		if hp > 0:
			_act(target, UnitSprite.HIT)
		if event["pushed"] != null:
			left = maxf(left, _push(target, event))
	await _pause(left)
	_rest(target)
	_units[target]["gone"] = _units[target]["gone"] or event["left"]


func _show_strike(event: Dictionary) -> void:
	var unit := int(event["unit"])
	var target := int(event["target"])
	var sprite: UnitSprite = _units[unit]["sprite"]
	_look_at(unit, _units[target]["cell"])
	var weapon: Dictionary = Assets.entry("data/items.json", "items", int(event["weapon"])) if event["weapon"] > 0 else {}
	var rise := _level(target) - _level(unit)
	var action := sprite.attack(weapon.get("type", ""), rise)
	if event["reason"] != "fight":
		_note(unit, event["reason"].capitalize(), Look.GOLD)
	_act(unit, action)
	if int(weapon.get("attack_sprite", 0)) > 0:
		var held := UnitSprite.new()
		held.sprite = int(weapon["attack_sprite"])
		held.palette = weapon.get("attack_palette", "blue")
		held.facing = sprite.facing
		held.play("%02d" % (1 - signi(rise)), _time)
		_units[unit]["held"] = held
	var blow := sprite.moment(action, UnitSprite.BLOW)
	await _pause(blow)
	var left := maxf(sprite.moment(action) - blow, NOTE_TIME * 0.7)
	if event["outcome"] == "hit":
		var damage := int(event["damage"])
		_act(target, UnitSprite.HIT)
		var text := str(absi(damage)) + (" MP" if event["to_mp"] else "") + ("!" if event["critical"] else "")
		_note(target, text, HEAL if damage < 0 else Color.WHITE)
		if event["pushed"] != null:
			left = maxf(left, _push(target, event))
	else:
		_note(target, event["outcome"].capitalize(), Look.DIM)
	await _pause(left)
	_rest(unit)
	_rest(target)


func _unit_at(cell: Vector2i) -> int:
	for i in _units.size():
		if _units[i]["cell"] == cell and not _units[i]["gone"]:
			return i
	return -1


## How high a unit stands.
func _level(unit: int) -> int:
	return int(_units[unit]["spot"]["at"][1]) / LEVEL


## Where a place of the original's space is on the picture of the map (`0801DA88`).
func _project(x: int, y: int, z: int) -> Vector2:
	return Vector2(ORIGIN + Vector2i((x - z) >> 1, ((x + z) >> 2) - (y >> 1)))


## The middle of a cell.
func _place(cell: Vector2i) -> Vector2:
	return _project(cell.x * CELL + CELL / 2, _heights.get(cell, 0) * LEVEL, cell.y * CELL + CELL / 2)


## Starts to show the pictures of a move or a push. Answers how many seconds it takes.
func _walk(unit: int, pictures: Array) -> float:
	if pace > 0.0:
		_units[unit]["walk"] = pictures
		_units[unit]["since"] = _time
	return pictures.size() / UnitSprite.RATE


## The active unit walks to a blue cell.
func move_to(to: Vector2i) -> void:
	var unit := turn()
	if _choices["moves"].get("%d,%d" % [to.x, to.y], []).is_empty():
		return
	var answer := _read(_battle.go(to, _units[unit]["sprite"].step_now(_time)))
	if answer.is_empty():
		return
	_busy = true
	_set_mode("")
	_units[unit]["cell"] = to
	await _pause(_walk(unit, answer["walk"]))
	_show_walk(_units[unit], true)
	_apply(answer)
	_busy = false
	_after_action()


## Return to the cell and facing from before the move, keeping any earlier action.
func undo_move() -> void:
	if _busy or _people or turn() < 0 or _by_computer() or not _state.get("can_undo_move", false):
		return
	var answer := _read(_battle.cancel_move())
	if answer.is_empty():
		return
	_apply(answer)
	_set_mode("move")


func click(cell: Vector2i) -> void:
	if _busy or _people or _confirmation or _by_computer():
		return
	if not _range.has(cell):
		_set_mode("")
		return
	match _mode:
		"move":
			await move_to(cell)
		"wait":
			await next_turn(FACINGS.find(cell - _units[turn()]["cell"]))
		"cast":
			await _click_ability(cell)
		"fight":
			# The first click shows the forecast, the second asks whether to proceed.
			if pace == 0.0:
				await _do(_battle.fight(cell))
				return
			if _aim == cell:
				_show_confirmation(cell)
				return
			_aim = cell
			for aim: Dictionary in _choices["aims"]:
				if _cell(aim["cell"]) == cell:
					var damage := int(aim["damage"])
					_facts.text = "%s:  %d%%   %s %d.  Confirm for options." % [_describe(_units[int(aim["target"])]["info"]),
						int(aim["chance"]), "heals" if damage < 0 else "damage", absi(damage)]


## The first click shows what to expect, the second uses the ability.
func _click_ability(cell: Vector2i) -> void:
	var id := int(_ability["id"])
	if _aim == cell:
		if pace == 0.0:
			await _do(_battle.cast(id, int(_ability.get("item", 0)), cell))
		else:
			_show_confirmation(cell)
		return
	var known := _read(_battle.preview(id, int(_ability.get("item", 0)), cell))
	if known.is_empty():
		return
	_area.assign(known["cells"].map(_cell))
	var targets: Array = known["targets"]
	_aim = NOWHERE if targets.is_empty() else cell
	var told: Array[String] = []
	for target: Dictionary in targets:
		var amount := int(target["amount"])
		var what := ""
		if target["pool"] != "none" and amount != 0:
			var pool := " MP" if target["pool"] == "mp" else ""
			what = "  %s %d%s" % ["gives" if amount < 0 else "damage", absi(amount), pool]
		told.append("%s %d%%%s" % [_name(int(target["target"])), int(target["chance"]), what])
	_facts.text = "%s:  %s" % [_ability["name"], "nobody there." if told.is_empty() else ",  ".join(told) + ".  Confirm for options."]


## The original shows a Do it / Cancel choice after the attack or ability preview.
func _show_confirmation(cell: Vector2i) -> void:
	if _confirmation:
		return
	_confirmation = PanelContainer.new()
	_confirmation.set_anchors_and_offsets_preset(PRESET_CENTER, PRESET_MODE_MINSIZE)
	add_child(_confirmation)
	var options := VBoxContainer.new()
	_confirmation.add_child(options)
	var accept := Look.button("Do it", _confirm_action.bind(cell))
	var cancel := Look.button("Cancel", _close_confirmation)
	options.add_child(accept)
	options.add_child(cancel)
	accept.focus_neighbor_top = accept.get_path_to(cancel)
	accept.focus_neighbor_bottom = accept.get_path_to(cancel)
	cancel.focus_neighbor_top = cancel.get_path_to(accept)
	cancel.focus_neighbor_bottom = cancel.get_path_to(accept)
	for button: Button in [accept, cancel]:
		button.focus_neighbor_left = NodePath(".")
		button.focus_neighbor_right = NodePath(".")
	accept.call_deferred("grab_focus")


func _close_confirmation() -> void:
	if _confirmation:
		_confirmation.queue_free()
		_confirmation = null


func _confirm_action(cell: Vector2i) -> void:
	_close_confirmation()
	if _mode == "fight":
		await _do(_battle.fight(cell))
	elif _mode == "cast":
		await _do(_battle.cast(int(_ability["id"]), int(_ability.get("item", 0)), cell))


## While aiming, the same actions move a visible map cursor instead of the menu focus.
func _targeting() -> bool:
	return _mode in ["move", "fight", "cast", "wait"] and not _busy and not _people and not _confirmation and turn() >= 0 and not _by_computer()


## Cancel one layer at a time: preview, target or list, then an uncommitted move.
func _cancel() -> bool:
	if _busy or _people or turn() < 0 or _by_computer():
		return false
	if _confirmation:
		_close_confirmation()
		return true
	if _mode == "wait" and _state.get("moved", false) and _state.get("acted", false):
		if _state.get("can_undo_move", false):
			undo_move()
		return true
	if _targeting() or _mode == "abilities":
		if _mode in ["fight", "cast"] and (_aim != NOWHERE or not _area.is_empty()):
			var previous_hover := _hover
			_set_mode(_mode)
			_hover = previous_hover
			_follow_cursor()
		else:
			_set_mode("abilities" if _mode == "cast" else "")
		return true
	if _state.get("can_undo_move", false):
		undo_move()
		return true
	return false


func _input(event: InputEvent) -> void:
	if _busy or _people or turn() < 0 or _by_computer():
		return
	if event.is_action_pressed("ui_cancel") and not event.is_echo():
		if _cancel():
			get_viewport().set_input_as_handled()
		return
	if event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_RIGHT:
		if _cancel():
			get_viewport().set_input_as_handled()
		return
	if _confirmation:
		return
	if not _targeting():
		return
	for action in ["ui_left", "ui_right", "ui_up", "ui_down"]:
		if event.is_action(action):
			get_viewport().set_input_as_handled()
			_update_step(_input_step())
			return
	if event.is_action("ui_accept") or event.is_action("ui_cancel"):
		get_viewport().set_input_as_handled()
	if event.is_action_pressed("ui_accept") and not event.is_echo() and _range.has(_hover):
		click(_hover)


func _input_step() -> Vector2i:
	var direction := Input.get_vector("ui_left", "ui_right", "ui_up", "ui_down")
	if direction == Vector2.ZERO:
		return Vector2i.ZERO
	if absf(direction.x) > absf(direction.y):
		return Vector2i(1, 0) if direction.x > 0 else Vector2i(-1, 0)
	return Vector2i(0, 1) if direction.y > 0 else Vector2i(0, -1)


func _update_step(step: Vector2i) -> void:
	if step == _held_step:
		return
	_held_step = step
	_repeat_in = INPUT_REPEAT_DELAY
	if step != Vector2i.ZERO:
		_move_cursor(step)


func _move_cursor(step: Vector2i) -> void:
	# Facing is chosen around the unit, including a direction beyond the edge of the map.
	var next: Vector2i = _units[turn()]["cell"] + step if _mode == "wait" else _hover + step
	if not _heights.has(next) and not (_mode == "wait" and _range.has(next)):
		return
	_hover = next
	_aim = NOWHERE
	_area.clear()
	_follow_cursor()


## Keep the selected cell inside the visible field as the user moves around the map.
func _follow_cursor() -> void:
	if size.x < 140 or size.y < 140:
		return
	var shape := _rhombus(_hover)
	var point := _canvas.transform * ((shape[0] + shape[2]) / 2.0)
	var area := Rect2(Vector2(50, 50), size - Vector2(100, 120))
	var visible := Vector2(clampf(point.x, area.position.x, area.end.x), clampf(point.y, area.position.y, area.end.y))
	_canvas.position += visible - point


func _process(delta: float) -> void:
	if _targeting():
		var step := _input_step()
		if step != _held_step:
			_update_step(step)
		elif step != Vector2i.ZERO:
			_repeat_in -= delta
			if _repeat_in <= 0.0:
				_move_cursor(step)
				_repeat_in = INPUT_REPEAT_INTERVAL
	else:
		_held_step = Vector2i.ZERO
	_time += delta
	for unit in _units:
		_show_walk(unit)
	_notes = _notes.filter(func(note: Dictionary) -> bool: return _time - note["since"] < NOTE_TIME)
	_canvas.queue_redraw()


func _cell_at(point: Vector2) -> Vector2i:
	var best := NOWHERE
	for cell: Vector2i in _heights:
		var nearer := best == NOWHERE or cell.x + cell.y > best.x + best.y
		if nearer and Geometry2D.is_point_in_polygon(point, _rhombus(cell)):
			best = cell
	return best


func _gui_input(event: InputEvent) -> void:
	if event is InputEventMouseMotion:
		if _dragging:
			_canvas.position += event.relative
		var now := _cell_at(_canvas.transform.affine_inverse() * event.position)
		if now != _hover:
			_hover = now
			var there := _unit_at(now)
			if there >= 0 and _aim == NOWHERE and not _busy:
				_facts.text = _describe(_units[there]["info"])
	elif event is InputEventMouseButton:
		if event.button_index in [MOUSE_BUTTON_WHEEL_UP, MOUSE_BUTTON_WHEEL_DOWN] and event.pressed:
			var old := _canvas.scale
			var new := clampf(old.x + (1.0 if event.button_index == MOUSE_BUTTON_WHEEL_UP else -1.0), 1.0, 6.0)
			_canvas.scale = Vector2(new, new)
			_canvas.position = event.position - (event.position - _canvas.position) / old * new
		elif event.button_index == MOUSE_BUTTON_LEFT:
			_dragging = event.pressed
			if event.pressed:
				click(_cell_at(_canvas.transform.affine_inverse() * event.position))


## The four corners of a cell on its ground, above any water.
func _rhombus(cell: Vector2i) -> PackedVector2Array:
	var fallback: int = _heights.get(_units[turn()]["cell"], 0) if _mode == "wait" and turn() >= 0 else 0
	var y: int = _heights.get(cell, fallback) * LEVEL
	var shape := PackedVector2Array()
	for corner: Vector2i in [Vector2i(0, 0), Vector2i(1, 0), Vector2i(1, 1), Vector2i(0, 1)]:
		shape.append(_project((cell.x + corner.x) * CELL, y, (cell.y + corner.y) * CELL))
	return shape


func _notification(what: int) -> void:
	if what == NOTIFICATION_PREDELETE:
		for pen in _pens:
			RenderingServer.free_rid(pen)


## The canvas item for what comes next, over all that was drawn before.
func _pen(material: Material = null) -> RID:
	if _pens_used == 0 or material != _pen_material:
		if _pens_used == _pens.size():
			_pens.append(RenderingServer.canvas_item_create())
			RenderingServer.canvas_item_set_parent(_pens[-1], _canvas.get_canvas_item())
			RenderingServer.canvas_item_set_draw_index(_pens[-1], _pens_used)
		_pens_used += 1
		_pen_material = material
		RenderingServer.canvas_item_set_material(_pens[_pens_used - 1], material.get_rid() if material else RID())
	return _pens[_pens_used - 1]


func _turn_colors() -> void:
	var turned := int(_time * UnitSprite.RATE / COLOR_TIME)
	var colors := PackedVector3Array()
	colors.resize(16)
	for i in BLUES.size():
		colors[2 + i] = _color(BLUES[(i + turned) % BLUES.size()])
		colors[9 + i] = _color(REDS[posmod(i - turned, REDS.size())])
	_marks.set_shader_parameter("colors", colors)
	_front_marks.set_shader_parameter("colors", colors)


func _color(gba: int) -> Vector3:
	return Vector3(gba & 31, gba >> 5 & 31, gba >> 10 & 31) / 31.0


## Colors the quarters of a cell that go under the front layer of the map, or those over it. With `part`, only what is
## in that piece of the map, which was drawn again: it is as large as a quarter and lies on the same grid.
func _fill(cell: Vector2i, quarter: Rect2, under: bool, part := Rect2()) -> void:
	var sheet := Assets.texture("interface/en/unit_panel.png")
	if not sheet or not _heights.has(cell):
		return
	var shape := _rhombus(cell)
	var order := _order([cell.x * CELL + CELL / 2, 0, cell.y * CELL + CELL / 2])
	for side: Vector2 in [Vector2(1, 1), Vector2(-1, 1), Vector2(1, -1), Vector2(-1, -1)]:
		var at := Rect2(Vector2(shape[3].x if side.x > 0 else shape[0].x, shape[0].y if side.y > 0 else shape[1].y), quarter.size)
		if part.has_area() and at != part:
			continue
		# `0801E7A0`: a piece hides a cell that is not nearer and is lower.
		var piece: Dictionary = _piece_at.get(at.position, {})
		var hidden: bool = piece and _piece_order(piece) >= order and piece["height"] > _heights[cell]
		if hidden == under:
			# A negative size mirrors the picture.
			RenderingServer.canvas_item_add_texture_rect_region(_pen(_front_marks if part.has_area() else _marks),
				Rect2(at.position, at.size * side), sheet.get_rid(), quarter)


## Draws the edge of a cell, or the part of it inside a piece of the map that was drawn again.
func _mark(mark: Dictionary, part := Rect2()) -> void:
	if mark.has("quarter"):
		_fill(mark["cell"], mark["quarter"], false, part)
		return
	var shape := _rhombus(mark["cell"])
	shape.append(shape[0])
	var edges: Array[PackedVector2Array] = [shape]
	if part.has_area():
		var box := PackedVector2Array([part.position, Vector2(part.end.x, part.position.y), part.end, Vector2(part.position.x, part.end.y)])
		edges = Geometry2D.intersect_polyline_with_polygon(shape, box)
	for one in edges:
		RenderingServer.canvas_item_add_polyline(_pen(), one, [mark["edge"]], 1.0)


func _draw_field() -> void:
	for pen in _pens:
		RenderingServer.canvas_item_clear(pen)
	_pens_used = 0
	if not _back:
		return
	_turn_colors()
	var marks: Array[Dictionary] = []
	for cell: Vector2i in _range:
		marks.append({"cell": cell, "quarter": RED_CELL if _mode in ["fight", "cast"] else BLUE_CELL})
	RenderingServer.canvas_item_add_texture_rect(_pen(), Rect2(Vector2.ZERO, _back.get_size()), _back.get_rid())
	for mark in marks:
		_fill(mark["cell"], mark["quarter"], true)
	if _front:
		RenderingServer.canvas_item_add_texture_rect(_pen(), Rect2(Vector2.ZERO, _front.get_size()), _front.get_rid())
	for cell in _area:
		marks.append({"cell": cell, "edge": Color.WHITE})
	if _heights.has(_hover) or _mode == "wait" and _range.has(_hover):
		marks.append({"cell": _hover, "edge": Look.GOLD})
	for mark in marks:
		_mark(mark)
	var active: Array = _units[turn()]["spot"]["at"] if turn() >= 0 and not _busy else []
	if active:
		_draw_mirrored(RING, active, marks)
	var shown := _units.duplicate()
	shown.sort_custom(func(a: Dictionary, b: Dictionary) -> bool: return _order(a["spot"]["at"]) < _order(b["spot"]["at"]))
	for unit: Dictionary in shown:
		var spot: Dictionary = unit["spot"]
		var sprite: UnitSprite = unit["sprite"]
		sprite.sprite = unit["look"]["wet_sprite" if spot["wet"] else "sprite"]
		if unit["gone"] or spot.get("light", {}).get("hidden", false):
			continue
		if _has_shadow(unit):
			_draw_shadow(unit, marks)
		var at: Array = spot["at"]
		var taken := sprite.draw(_pen(), _project(int(at[0]), int(at[1]), int(at[2])), _time, unit["held"])
		_cover(taken, at, marks)
	for unit: Dictionary in shown:
		if unit["spot"].has("light"):
			_draw_light(unit)
	if active:
		var place := _project(int(active[0]), int(active[1]), int(active[2]))
		var rise: int = GEM_RISE[int(_time * UnitSprite.RATE / 2.0) % GEM_RISE.size()]
		_draw_mark(Rect2(place - Vector2(GEM_SIDE, rise), GEM.size), GEM)
	var font := ThemeDB.fallback_font
	for note in _notes:
		var age: float = (_time - note["since"]) / NOTE_TIME
		var width := font.get_string_size(note["text"], HORIZONTAL_ALIGNMENT_LEFT, -1, 10).x
		var at: Vector2 = _note_place(_units[note["unit"]]) + Vector2(-width / 2.0, -10.0 * age)
		font.draw_string_outline(_pen(), at, note["text"], HORIZONTAL_ALIGNMENT_LEFT, -1, 10, 3, Color(0.05, 0.08, 0.14))
		font.draw_string(_pen(), at, note["text"], HORIZONTAL_ALIGNMENT_LEFT, -1, 10, note["color"])


## The shards of a teleport and, over everything, the light of the unit (`080E6E98`).
func _draw_light(unit: Dictionary) -> void:
	var light: Dictionary = unit["spot"]["light"]
	var at: Array = unit["spot"]["at"]
	var place := _project(int(at[0]), int(at[1]), int(at[2]))
	var effect: Dictionary = Assets.table("data/visual_effects.json", "effects").get("teleport", {})
	var sheet := Assets.texture("effects/teleport.png")
	if light["shards"] != null and sheet:
		var animation: Dictionary = effect["animations"][int(light["shards"][0])]
		var time := int(light["shards"][1])
		var size := Vector2(effect["frame_size"][0], effect["frame_size"][1])
		for step: Dictionary in animation["steps"]:
			time -= int(step["time"])
			if time < 0:
				var corner := place + Vector2(animation["at"][0], animation["at"][1]) - Vector2(effect["origin"][0], effect["origin"][1])
				var frame := int(step["frame"])
				_draw_part(Rect2(corner, size), sheet, Rect2(Vector2(frame % 16, frame / 16) * size, size))
				break
	_glow.set_shader_parameter("share", Vector2(light["glow"][0], light["glow"][1]) / 16.0)
	unit["sprite"].draw(_pen(_glow), place, _time, unit["held"])


func _note_place(unit: Dictionary) -> Vector2:
	var at: Array = unit["spot"]["at"]
	return _project(int(at[0]), int(at[1]), int(at[2])) - Vector2(0, NOTE_HEIGHT)


## What is nearer is drawn later (`0801DA88`).
func _order(at: Array) -> int:
	return int(at[0]) + int(at[2])


func _piece_order(piece: Dictionary) -> int:
	return (piece["cell"].x + piece["cell"].y) * CELL + CELL


func _has_shadow(unit: Dictionary) -> bool:
	return unit["sprite"].action not in OWN_SHADOW and int(unit["info"]["character"]) not in NO_SHADOW


func _draw_shadow(unit: Dictionary, marks: Array[Dictionary]) -> void:
	var info: Dictionary = unit["info"]
	var race: String = Assets.entry("data/ability_lists.json", "jobs", int(info["job"])).get("race", "")
	var half := SMALL_SHADOW if race in PEOPLE or int(info["character"]) in SMALL else LARGE_SHADOW
	var at: Array = unit["spot"]["at"]
	_draw_mirrored(half, [at[0], unit["spot"]["ground"], at[2]], marks)


func _draw_mark(place: Rect2, part: Rect2) -> void:
	var sheet := Assets.texture("interface/field_marks.png")
	if sheet:
		_draw_part(place, sheet, part)


func _draw_part(place: Rect2, sheet: Texture2D, part: Rect2) -> void:
	RenderingServer.canvas_item_add_texture_rect_region(_pen(), place, sheet.get_rid(), part)


## Draws a left half and its mirror around a place of the map.
func _draw_mirrored(half: Rect2, at: Array, marks: Array[Dictionary]) -> void:
	var place := _project(int(at[0]), int(at[1]), int(at[2]))
	var left := Rect2(place - Vector2(half.size.x, half.size.y / 2.0), half.size)
	_draw_mark(left, half)
	# A negative width mirrors the picture.
	_draw_mark(Rect2(Vector2(place.x, left.position.y), half.size * Vector2(-1, 1)), half)
	_cover(Rect2(left.position, half.size * Vector2(2, 1)), at, marks)


## Draws again the pieces of the map that hide what stands at `at` and took this part of the canvas.
func _cover(taken: Rect2, at: Array, marks: Array[Dictionary]) -> void:
	if not _front:
		return
	for piece in _pieces:
		if taken.intersects(piece["rect"]) and _hides(piece, at):
			RenderingServer.canvas_item_add_texture_rect_region(_pen(), piece["rect"], _front.get_rid(), piece["rect"])
			for mark in marks:
				_mark(mark, piece["rect"])


## Whether a piece of the front layer is before a unit (`0801FAC4`, `0801F880`). The original decides for each part of
## a sprite with the first piece that it meets, here each piece decides for itself.
func _hides(piece: Dictionary, at: Array) -> bool:
	var of: Vector2i = piece["cell"]
	var order := _piece_order(piece)
	if order < _order(at) or int(at[1]) / LEVEL >= piece["height"]:
		return false
	var cell := Vector2i(int(at[0]) / CELL, int(at[2]) / CELL)
	var ground: int = _heights.get(cell, 0)
	var behind := [cell - Vector2i(1, 0), cell - Vector2i(0, 1)].filter(func(near: Vector2i) -> bool: return _heights.has(near))
	if order == _order(at) and of != cell:
		for near: Vector2i in behind:
			if absi(near.x - of.x) + absi(near.y - of.y) <= 1 and _heights[near] >= ground:
				return false
	# The original also looks at the cell after both, but takes the height of the second again.
	for near: Vector2i in [cell + Vector2i(1, 0), cell + Vector2i(0, 1)]:
		if _heights.get(near, 0) > ground:
			return true
	return not (of in behind and _heights[of] > ground)


## Goes on with the pictures of a move. The last one stays.
func _show_walk(unit: Dictionary, ended := false) -> void:
	var walk: Array = unit["walk"]
	var sprite: UnitSprite = unit["sprite"]
	if walk.is_empty():
		if not unit["busy"]:
			sprite.rest(_rest_action(unit), _time)
		return
	var now := int((_time - unit["since"]) / maxf(pace, 0.01) * UnitSprite.RATE)
	ended = ended or now >= walk.size()
	var picture: Dictionary = walk[-1 if ended else now]
	unit["spot"] = picture
	var step := -1 if picture["step"] == null else int(picture["step"])
	sprite.pose(picture["action"], FACINGS[int(picture["facing"])], step, int(picture["time"]), _time)
	if not ended:
		return
	unit["walk"] = []
	if picture["action"] == UnitSprite.STANDING:
		# The feet go on from where they are.
		sprite.rest(UnitSprite.STANDING, _time, maxi(step, 0))
		unit["busy"] = false


## How a unit stands when it does nothing.
func _rest_action(unit: Dictionary) -> String:
	if unit["fallen"]:
		return UnitSprite.FALLEN
	var has := func(names: Array) -> bool:
		return names.any(func(name: String) -> bool: return name in unit["info"]["statuses"])
	if has.call(["morph"]) and unit["sprite"].has(UnitSprite.MORPHED):
		return UnitSprite.MORPHED
	if has.call(["defend", "boost", "expert_guard"]) and unit["sprite"].has(UnitSprite.GUARDING):
		return UnitSprite.GUARDING
	return UnitSprite.WEAK if unit["info"]["condition"] == 2 else UnitSprite.STANDING
