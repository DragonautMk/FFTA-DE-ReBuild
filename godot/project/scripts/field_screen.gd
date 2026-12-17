extends Control
## A battle of a mission with units of the save. The rules are in `FftaBattle`; this shows them and asks what to do.
##
## The computer does not play yet, so whoever sits here also moves the enemies.

const Look := preload("res://scripts/look.gd")
const STEP_TIME := 0.22
const NOTE_TIME := 0.9
const NOWHERE := Vector2i(-1, -1)
const HEAL := Color("#7be08a")
## The numbers of the rules for where a unit looks.
const FACINGS: Array[Vector2i] = [Vector2i(0, 1), Vector2i(-1, 0), Vector2i(0, -1), Vector2i(1, 0)]

var main: Node
var save: Dictionary
var path := ""
var mission := "0058"
## 0 shows the result of everything at once, for tests.
var pace := 1.0

var _battle: FftaBattle
var _state := {}
var _choices := {}
## What a click on the map means: nothing, `move`, `fight` or `wait`.
var _mode := ""
var _aim := NOWHERE
var _busy := false
var _notes: Array[Dictionary] = []
var _given := {}
var _entry := ""
var _chosen: Array[int] = []
var _heights := {}
var _wet := {}
var _units: Array[Dictionary] = []
var _range := {}
var _hover := NOWHERE
var _time := 0.0
var _canvas: Node2D
var _back: Texture2D
var _front: Texture2D
## The same shape in white.
var _front_shape: Texture2D
var _pieces: Array[Dictionary] = []
var _dragging := false
var _title: Label
var _commands: HBoxContainer
var _facts: Label
var _people: PanelContainer


func _ready() -> void:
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
	foot.add_child(Look.label("The computer does not play yet: you move the enemies too. Drag to move the view, wheel to zoom.", 9, Look.DIM))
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
	if _busy:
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
	_wet.clear()
	for row: String in map["heights"]:
		var cells: PackedStringArray = map["heights"][row].split(" ", false)
		for x in cells.size():
			if cells[x] != "-":
				_heights[Vector2i(x, int(row))] = int(cells[x])
				_wet[Vector2i(x, int(row))] = map["ground"][row][x] in ["~", "%"]
	_back = Assets.texture("maps/%04d_back.png" % number)
	_front = Assets.texture("maps/%04d_front.png" % number)
	_front_shape = null
	if _front:
		var shape := _front.get_image()
		for y in shape.get_height():
			for x in shape.get_width():
				shape.set_pixel(x, y, Color(1, 1, 1, shape.get_pixel(x, y).a))
		_front_shape = ImageTexture.create_from_image(shape)
	_read_pieces(map.get("front", {}))
	var ready: Array = _clan().map(func(unit: Dictionary) -> int: return int(unit["place"]))
	_chosen.assign(ready.slice(0, _room()))
	deploy()
	_canvas.scale = Vector2(2, 2)
	var middle := Vector2.ZERO
	for cell: Vector2i in _heights:
		middle += _place(cell)
	_canvas.position = (Vector2(320, 190) - middle / maxi(_heights.size(), 1) * _canvas.scale).round()


## Pieces of the front layer: each can hide the units behind its cell.
func _read_pieces(front: Dictionary) -> void:
	_pieces.clear()
	for corner: String in front:
		var at := corner.split(",")
		var value: String = front[corner]
		if value == "never":
			continue
		var piece := {"rect": Rect2(int(at[0]), int(at[1]), 16, 8), "depth": 1000, "height": 1000}
		if value != "always":
			var parts := value.split(",")
			var cell := Vector2i(int(parts[0]), int(parts[1]))
			piece["depth"] = cell.x + cell.y
			piece["height"] = int(parts[2]) if parts.size() > 2 else _heights.get(cell, 0)
		_pieces.append(piece)


## The units of the save that can take part.
func _clan() -> Array:
	return save["units"].filter(func(unit: Dictionary) -> bool: return not unit["away"])


## How many of them this battle takes.
func _room() -> int:
	var places := str(_given.get("player_places", "")).split(" ", false).size()
	return mini(places, int(_given.get("player_units", 0)))


## Sets up the battle with the chosen units. Nothing has happened yet: the player can still choose others.
func deploy() -> void:
	_battle = FftaBattle.new()
	_notes.clear()
	_units.clear()
	var places := PackedInt32Array(_chosen)
	var answer := _read(_battle.start(Assets.folder, _entry, JSON.stringify(save), places, randi()))
	for unit: Dictionary in answer.get("state", {}).get("units", []):
		_add_unit(unit)
	_apply(answer)
	_set_mode("")
	_commands.visible = not answer.is_empty()
	_show_people()


func _show_people() -> void:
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
	for unit in _clan():
		var place := int(unit["place"])
		var button := Look.button("%s  Lv %d" % [unit["name"], int(unit["level"])], _choose.bind(place))
		button.toggle_mode = true
		button.button_pressed = place in _chosen
		button.disabled = not button.button_pressed and _chosen.size() >= _room()
		grid.add_child(button)
	var start := Look.button("Start", begin)
	start.disabled = _room() > 0 and _chosen.is_empty()
	list.add_child(start)


func _choose(place: int) -> void:
	if place in _chosen:
		_chosen.erase(place)
	else:
		_chosen.append(place)
	deploy()


func begin() -> void:
	if _people:
		_people.queue_free()
		_people = null
	await _do(_battle.next_turn(0))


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
	_set_mode("")


func _apply(answer: Dictionary) -> void:
	_state = answer.get("state", {})
	var units: Array = _state.get("units", [])
	for i in mini(units.size(), _units.size()):
		var unit := _units[i]
		unit["info"] = units[i]
		unit["cell"] = Vector2i(int(units[i]["cell"][0]), int(units[i]["cell"][1]))
		unit["fallen"] = units[i]["hp"] <= 0
		if unit["way"].is_empty():
			unit["sprite"].look(FACINGS[int(units[i]["facing"])])
	_choices = _read(_battle.choices())


func _add_unit(info: Dictionary) -> void:
	var look := Assets.look(int(info["character"]), int(info["job"]), info["enemy"])
	var sprite := UnitSprite.new()
	sprite.palette = look["palette"]
	sprite.sprite = look["sprite"]
	sprite.facing = FACINGS[int(info["facing"])]
	sprite.never_turns = Assets.entry("data/jobs.json", "jobs", int(info["job"])).get("never_turns", false)
	_units.append({"info": info, "cell": NOWHERE, "look": look, "sprite": sprite, "way": [], "moved": 0.0, "fallen": false, "busy": false, "held": null})


## The unit whose turn it is, or -1.
func turn() -> int:
	var now: Variant = _state.get("turn")
	return -1 if now == null else int(now)


func _name(unit: int) -> String:
	return _units[unit]["info"]["name"]


func _set_mode(mode: String) -> void:
	_mode = mode
	_aim = NOWHERE
	_range.clear()
	for child in _commands.get_children():
		child.queue_free()
	if _state.get("won") != null:
		_facts.text = "Mission complete!" if _state["won"] else "Mission failed."
		_commands.add_child(Look.button("Again", load_mission.bind(mission)))
		_commands.add_child(Look.button("Clan", _open_clan))
		return
	if turn() < 0 or _busy:
		return
	var moves: Dictionary = _choices.get("moves", {})
	if mode == "move":
		for cell: String in moves:
			_range[_cell(cell.split(","))] = true
	elif mode == "fight":
		for aim: Dictionary in _choices.get("aims", []):
			_range[_cell(aim["cell"])] = true
	elif mode == "wait":
		for step: Vector2i in FACINGS:
			_range[_units[turn()]["cell"] + step] = true
	var one := _units[turn()]["info"] as Dictionary
	var hint: String = {"move": "Where to?", "fight": "Whom?", "wait": "Where to look?"}.get(mode, "")
	_facts.text = "%s  %s" % [_describe(one), hint]
	for command: Array in [["Move", "move", moves.is_empty()], ["Fight", "fight", _choices.get("aims", []).is_empty()], ["Wait", "wait", false]]:
		var button := Look.button(command[0], _set_mode.bind(command[1]))
		button.disabled = command[2]
		button.toggle_mode = true
		button.button_pressed = mode == command[1]
		_commands.add_child(button)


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


func _show_strike(event: Dictionary) -> void:
	var unit := int(event["unit"])
	var target := int(event["target"])
	var from: Vector2i = _units[unit]["cell"]
	var to: Vector2i = _units[target]["cell"]
	var sprite: UnitSprite = _units[unit]["sprite"]
	var way := to - from
	if way != Vector2i.ZERO:
		sprite.look(Vector2i(signi(way.x), 0) if absi(way.x) >= absi(way.y) else Vector2i(0, signi(way.y)))
	var weapon: Dictionary = Assets.entry("data/items.json", "items", int(event["weapon"])) if event["weapon"] > 0 else {}
	var action := sprite.attack(weapon.get("type", ""), _level(to) - _level(from))
	if event["reason"] != "fight":
		_note(unit, event["reason"].capitalize(), Look.GOLD)
	_act(unit, action)
	if int(weapon.get("attack_sprite", 0)) > 0:
		var held := UnitSprite.new()
		held.sprite = int(weapon["attack_sprite"])
		held.palette = weapon.get("attack_palette", "blue")
		held.facing = sprite.facing
		held.play("%02d" % (1 - signi(_level(to) - _level(from))), _time)
		_units[unit]["held"] = held
	var blow := sprite.moment(action, UnitSprite.BLOW)
	await _pause(blow)
	if event["outcome"] == "hit":
		var damage := int(event["damage"])
		_act(target, UnitSprite.HIT)
		var text := str(absi(damage)) + (" MP" if event["to_mp"] else "") + ("!" if event["critical"] else "")
		_note(target, text, HEAL if damage < 0 else Color.WHITE)
		if event["pushed"] != null:
			_units[target]["cell"] = _cell(event["pushed"])
	else:
		_note(target, event["outcome"].capitalize(), Look.DIM)
	await _pause(maxf(sprite.moment(action) - blow, NOTE_TIME * 0.7))
	_rest(unit)
	_rest(target)


func _unit_at(cell: Vector2i) -> int:
	for i in _units.size():
		if _units[i]["cell"] == cell:
			return i
	return -1


func _level(cell: Vector2i) -> int:
	return _heights.get(cell, 0) - (1 if _wet.get(cell, false) else 0)


## Where a unit on this cell is drawn: the top corner of the cell's rhombus.
func _place(cell: Vector2i) -> Vector2:
	return Vector2(256 + 16 * (cell.x - cell.y), 256 - 8 * _level(cell) + 8 * (cell.x + cell.y))


## The active unit walks to a blue cell.
func move_to(to: Vector2i) -> void:
	var unit := _units[turn()]
	var way: Array = _choices["moves"]["%d,%d" % [to.x, to.y]]
	if way.is_empty():
		return
	var start: Vector2i = unit["cell"]
	var answer := _read(_battle.go(to))
	if answer.is_empty():
		return
	_busy = true
	_set_mode("")
	if pace > 0.0:
		unit["way"] = [start] + way.map(func(cell: Array) -> Vector2i: return _cell(cell))
		unit["moved"] = 0.0
		await _pause(STEP_TIME * way.size())
		unit["way"] = []
	_apply(answer)
	_busy = false
	_set_mode("")


func click(cell: Vector2i) -> void:
	if _busy or _people:
		return
	if not _range.has(cell):
		_set_mode("")
		return
	match _mode:
		"move":
			await move_to(cell)
		"wait":
			await _do(_battle.next_turn(FACINGS.find(cell - _units[turn()]["cell"])))
		"fight":
			# The first click shows what to expect, the second strikes.
			if _aim == cell or pace == 0.0:
				await _do(_battle.fight(cell))
				return
			_aim = cell
			for aim: Dictionary in _choices["aims"]:
				if _cell(aim["cell"]) == cell:
					var damage := int(aim["damage"])
					_facts.text = "%s:  %d%%   %s %d.  Click again to strike." % [_describe(_units[int(aim["target"])]["info"]),
						int(aim["chance"]), "heals" if damage < 0 else "damage", absi(damage)]


func _process(delta: float) -> void:
	_time += delta
	for unit in _units:
		if unit["way"].size() > 1:
			unit["moved"] += delta / STEP_TIME / maxf(pace, 0.01)
	_notes = _notes.filter(func(note: Dictionary) -> bool: return _time - note["since"] < NOTE_TIME)
	_canvas.queue_redraw()


func _cell_at(point: Vector2) -> Vector2i:
	var best := NOWHERE
	for cell: Vector2i in _heights:
		var off := (point - _place(cell) - Vector2(0, 8)).abs()
		if off.x / 16.0 + off.y / 8.0 <= 1.0 and (best == NOWHERE or cell.x + cell.y > best.x + best.y):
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


func _rhombus(cell: Vector2i) -> PackedVector2Array:
	var top := _place(cell)
	return [top, top + Vector2(16, 8), top + Vector2(0, 16), top + Vector2(-16, 8)]


## Colors a cell, all of it or the part inside a piece of the map that was drawn again.
func _mark(mark: Dictionary, part := Rect2()) -> void:
	var shape := _rhombus(mark["cell"])
	var edge := shape.duplicate()
	edge.append(edge[0])
	var shapes: Array[PackedVector2Array] = [shape]
	var edges: Array[PackedVector2Array] = [edge]
	if part.has_area():
		if not part.intersects(Rect2(shape[0] - Vector2(16, 0), Vector2(32, 16))):
			return
		var box := PackedVector2Array([part.position, Vector2(part.end.x, part.position.y), part.end, Vector2(part.position.x, part.end.y)])
		shapes = Geometry2D.intersect_polygons(shape, box)
		edges = Geometry2D.intersect_polyline_with_polygon(edge, box)
	if mark.has("fill"):
		for one in shapes:
			if part.has_area():
				# Only where the piece hides what is below it: the rest still has its color.
				var at := PackedVector2Array()
				for point in one:
					at.append(point / _front_shape.get_size())
				_canvas.draw_polygon(one, [mark["fill"]], at, _front_shape)
			else:
				_canvas.draw_colored_polygon(one, mark["fill"])
	for one in edges:
		_canvas.draw_polyline(one, mark["edge"], 1.0)


func _draw_field() -> void:
	if not _back:
		return
	_canvas.draw_texture(_back, Vector2.ZERO)
	if _front:
		_canvas.draw_texture(_front, Vector2.ZERO)
	var color := Color(1.0, 0.25, 0.2) if _mode == "fight" else Color(0.15, 0.45, 1.0)
	var edge := Color(color.lerp(Color.WHITE, 0.6), 0.9)
	var marks: Array[Dictionary] = []
	for cell: Vector2i in _range:
		marks.append({"cell": cell, "fill": Color(color, 0.55), "edge": edge})
	if turn() >= 0 and not _busy:
		marks.append({"cell": _units[turn()]["cell"], "edge": Color.WHITE})
	if _heights.has(_hover):
		marks.append({"cell": _hover, "edge": Look.GOLD})
	for mark in marks:
		_mark(mark)
	var shown: Array[Dictionary] = []
	for unit in _units:
		shown.append(_where(unit))
	shown.sort_custom(func(a: Dictionary, b: Dictionary) -> bool: return a["depth"] < b["depth"])
	for one in shown:
		var sprite: UnitSprite = one["unit"]["sprite"]
		sprite.sprite = one["unit"]["look"]["wet_sprite" if one["wet"] else "sprite"]
		sprite.draw(_canvas, one["place"], _time, one["unit"]["held"])
		if not _front:
			continue
		var body := Rect2(one["place"] + Vector2(-16, -32), Vector2(32, 48))
		for piece in _pieces:
			if piece["depth"] >= one["depth"] and piece["height"] > one["height"] and body.intersects(piece["rect"]):
				_canvas.draw_texture_rect_region(_front, piece["rect"], piece["rect"])
				for mark in marks:
					_mark(mark, piece["rect"])
	var font := ThemeDB.fallback_font
	for note in _notes:
		var age: float = (_time - note["since"]) / NOTE_TIME
		var width := font.get_string_size(note["text"], HORIZONTAL_ALIGNMENT_LEFT, -1, 10).x
		var at: Vector2 = _where(_units[note["unit"]])["place"] + Vector2(-width / 2.0, -30.0 - 10.0 * age)
		_canvas.draw_string_outline(font, at, note["text"], HORIZONTAL_ALIGNMENT_LEFT, -1, 10, 3, Color(0.05, 0.08, 0.14))
		_canvas.draw_string(font, at, note["text"], HORIZONTAL_ALIGNMENT_LEFT, -1, 10, note["color"])


## Place, depth and height of a unit now, also between two cells.
func _where(unit: Dictionary) -> Dictionary:
	var cell: Vector2i = unit["cell"]
	var way: Array = unit["way"]
	if way.size() < 2:
		if not unit["busy"]:
			unit["sprite"].play(_rest_action(unit), -1.0)
		return {"unit": unit, "place": _place(cell), "depth": float(cell.x + cell.y), "height": _level(cell), "wet": _wet.get(cell, false)}
	var step := mini(int(unit["moved"]), way.size() - 2)
	var part: float = clampf(unit["moved"] - step, 0.0, 1.0)
	var from: Vector2i = way[step]
	var to: Vector2i = way[step + 1]
	# A leap goes on two cells at once.
	unit["sprite"].look((to - from).sign())
	unit["sprite"].play(UnitSprite.WALKING, -1.0)
	var place := _place(from).lerp(_place(to), part)
	if _level(from) != _level(to) or (to - from).length_squared() > 1:
		place.y -= sin(part * PI) * 8.0
	var now := to if part > 0.5 else from
	return {"unit": unit, "place": place, "depth": lerpf(from.x + from.y, to.x + to.y, part),
		"height": maxi(_level(from), _level(to)), "wet": _wet.get(now, false)}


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
