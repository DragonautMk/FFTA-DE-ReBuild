extends Control
## A battle map with the units of the save on it. Units can walk. Turns, attacks and the enemy's moves do not exist yet.

const Look := preload("res://scripts/look.gd")
const STEP_TIME := 0.22
const NOWHERE := Vector2i(-1, -1)

var main: Node
var save: Dictionary
var path := ""
var mission := "0058"

var _field: FftaField
var _heights := {}
var _wet := {}
var _units: Array[Dictionary] = []
var _chosen := -1
var _range := {}
var _hover := NOWHERE
var _time := 0.0
var _canvas: Node2D
var _back: Texture2D
var _front: Texture2D
var _pieces: Array[Dictionary] = []
var _dragging := false
var _title: Label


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
	var help := Look.label("Click a unit, then a blue cell. Drag to move the view, wheel to zoom.", 10, Look.DIM)
	help.set_anchors_and_offsets_preset(PRESET_BOTTOM_LEFT, PRESET_MODE_MINSIZE, 6)
	add_child(help)
	load_mission(mission)


func _open_clan() -> void:
	var screen: Control = load("res://scripts/clan_screen.gd").new()
	screen.save = save
	screen.path = path
	main.go(screen)


## The missions that have a battle, in order.
func missions() -> Array:
	var all := Assets.table("data/missions.json", "missions")
	var keys := all.keys().filter(func(key: String) -> bool: return _battle(all[key]) > 0)
	keys.sort()
	return keys


func _battle(record: Dictionary) -> int:
	return int(Assets.entry("data/scenes.json", "scenes", int(record.get("scene", 0))).get("battle", 0))


func change_mission(step: int) -> void:
	var all := missions()
	load_mission(all[posmod(all.find(mission) + step, all.size())])


func load_mission(key: String) -> void:
	var record: Dictionary = Assets.table("data/missions.json", "missions").get(key, {})
	var battle := Assets.entry("data/battles.json", "battles", _battle(record))
	if battle.is_empty():
		return
	mission = key
	_title.text = record.get("name", key)
	var number := int(battle.get("map", 0))
	var map := Assets.entry("data/maps.json", "maps", number)
	_field = FftaField.new()
	var problem := _field.read_map(JSON.stringify(map))
	if problem != "":
		_title.text = problem
		return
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
	_read_pieces(map.get("front", {}))
	_place_units(battle)
	_choose(-1)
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


func _place_units(battle: Dictionary) -> void:
	_units.clear()
	var facing := UnitSprite.direction(battle.get("player_facing", "down_left"))
	var places: PackedStringArray = str(battle.get("player_places", "")).split(" ", false)
	var clan: Array = save["units"].filter(func(unit: Dictionary) -> bool: return not unit["away"])
	for enemy: Dictionary in battle.get("units", {}).values():
		_add_unit(enemy.get("name", ""), int(enemy.get("character", 1)), int(enemy["job"]),
			Vector2i(int(enemy["x"]), int(enemy["y"])), UnitSprite.direction(enemy.get("facing", "down_left")), enemy.get("enemy", false),
			range(1, 6).map(func(i: int) -> int: return int(enemy.get("item_%d" % i, 0))))
	for i in mini(mini(places.size(), clan.size()), int(battle.get("player_units", 6))):
		var at := places[i].split(",")
		_add_unit(clan[i]["name"], int(clan[i]["character"]), int(clan[i]["job"]["id"]), Vector2i(int(at[0]), int(at[1])), facing, false,
			clan[i]["equipment"].map(func(item: Dictionary) -> int: return int(item["id"])))


func _add_unit(unit_name: String, character: int, job: int, cell: Vector2i, facing: Vector2i, enemy: bool, items: Array) -> void:
	if not _heights.has(cell) or _unit_at(cell) >= 0:
		return
	var look := Assets.look(character, job, enemy)
	var sprite := UnitSprite.new()
	sprite.palette = look["palette"]
	sprite.facing = facing
	var record := Assets.entry("data/jobs.json", "jobs", job)
	_units.append({"name": unit_name, "cell": cell, "enemy": enemy, "look": look, "sprite": sprite, "way": [], "moved": 0.0,
		"mover": {"move": int(record.get("move", 4)), "jump": int(record.get("jump", 2)),
			"mode": record.get("movement_mode", "walk"), "class": record.get("movement_class", "wade"),
			"items": items.filter(func(item: int) -> bool: return item > 0).map(
				func(item: int) -> Dictionary: return Assets.entry("data/items.json", "items", item))}})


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


## The other units that let the chosen one through, or those that do not: the other side and who cannot move.
func _others(stopping: bool) -> PackedVector2Array:
	var out := PackedVector2Array()
	for i in _units.size():
		var stops: bool = _units[i]["enemy"] != _units[_chosen]["enemy"] or _units[i]["mover"]["move"] == 0
		if i != _chosen and stops == stopping:
			out.append(Vector2(_units[i]["cell"]))
	return out


func _choose(index: int) -> void:
	_chosen = index
	_range.clear()
	if index < 0:
		return
	var unit := _units[index]
	for cell in _field.reachable(unit["cell"], unit["mover"], _others(false), _others(true)):
		_range[Vector2i(cell)] = true


func move_chosen(to: Vector2i) -> void:
	var unit := _units[_chosen]
	unit["way"] = [unit["cell"]]
	for cell in _field.way(to):
		unit["way"].append(Vector2i(cell))
	unit["moved"] = 0.0
	unit["cell"] = to
	_choose(-1)


func click(cell: Vector2i) -> void:
	var there := _unit_at(cell)
	if _chosen >= 0 and _range.has(cell) and there != _chosen:
		move_chosen(cell)
	else:
		_choose(there if there != _chosen else -1)


func _process(delta: float) -> void:
	_time += delta
	for unit in _units:
		if unit["way"].size() > 1:
			unit["moved"] += delta / STEP_TIME
			if unit["moved"] >= unit["way"].size() - 1:
				unit["way"] = []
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
		_hover = _cell_at(_canvas.transform.affine_inverse() * event.position)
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


func _outline(cell: Vector2i, color: Color) -> void:
	var edge := _rhombus(cell)
	edge.append(edge[0])
	_canvas.draw_polyline(edge, color, 1.0)


func _draw_field() -> void:
	if not _back:
		return
	_canvas.draw_texture(_back, Vector2.ZERO)
	if _front:
		_canvas.draw_texture(_front, Vector2.ZERO)
	for cell: Vector2i in _range:
		_canvas.draw_colored_polygon(_rhombus(cell), Color(0.15, 0.45, 1.0, 0.55))
	for cell: Vector2i in _range:
		_outline(cell, Color(0.75, 0.9, 1.0, 0.9))
	if _heights.has(_hover):
		_outline(_hover, Look.GOLD)
	var shown: Array[Dictionary] = []
	for unit in _units:
		shown.append(_where(unit))
	shown.sort_custom(func(a: Dictionary, b: Dictionary) -> bool: return a["depth"] < b["depth"])
	for one in shown:
		var sprite: UnitSprite = one["unit"]["sprite"]
		sprite.sprite = one["unit"]["look"]["wet_sprite" if one["wet"] else "sprite"]
		sprite.draw(_canvas, one["place"], _time)
		if not _front:
			continue
		var body := Rect2(one["place"] + Vector2(-16, -32), Vector2(32, 48))
		for piece in _pieces:
			if piece["depth"] >= one["depth"] and piece["height"] > one["height"] and body.intersects(piece["rect"]):
				_canvas.draw_texture_rect_region(_front, piece["rect"], piece["rect"])


## Place, depth and height of a unit now, also between two cells.
func _where(unit: Dictionary) -> Dictionary:
	var cell: Vector2i = unit["cell"]
	var way: Array = unit["way"]
	if way.size() < 2:
		unit["sprite"].action = UnitSprite.STANDING
		return {"unit": unit, "place": _place(cell), "depth": float(cell.x + cell.y), "height": _level(cell), "wet": _wet.get(cell, false)}
	var step := mini(int(unit["moved"]), way.size() - 2)
	var part: float = clampf(unit["moved"] - step, 0.0, 1.0)
	var from: Vector2i = way[step]
	var to: Vector2i = way[step + 1]
	# A leap goes on two cells at once.
	unit["sprite"].facing = (to - from).sign()
	unit["sprite"].action = UnitSprite.WALKING
	var place := _place(from).lerp(_place(to), part)
	if _level(from) != _level(to) or (to - from).length_squared() > 1:
		place.y -= sin(part * PI) * 8.0
	var now := to if part > 0.5 else from
	return {"unit": unit, "place": place, "depth": lerpf(from.x + from.y, to.x + to.y, part),
		"height": maxi(_level(from), _level(to)), "wet": _wet.get(now, false)}
