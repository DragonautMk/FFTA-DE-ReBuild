extends Control
## The clan of a save: units, equipment, abilities and items.

const Look := preload("res://scripts/look.gd")
const Title := preload("res://scripts/title_screen.gd")

var main: Node
var save: Dictionary
var path := ""
var _details: VBoxContainer


## A unit that stands in a menu.
class Figure:
	extends Control
	var unit := UnitSprite.new()
	var _time := 0.0

	func _init(look: Dictionary) -> void:
		unit.sprite = look["sprite"]
		unit.palette = look["palette"]
		custom_minimum_size = Vector2(32, 40)
		mouse_filter = MOUSE_FILTER_IGNORE

	func _process(delta: float) -> void:
		_time += delta
		queue_redraw()

	func _draw() -> void:
		unit.draw(get_canvas_item(), Vector2(16, 30), _time)


func _ready() -> void:
	var column := VBoxContainer.new()
	column.set_anchors_and_offsets_preset(PRESET_FULL_RECT, PRESET_MODE_MINSIZE, 8)
	add_child(column)
	var head := HBoxContainer.new()
	head.add_theme_constant_override("separation", 10)
	column.add_child(head)
	var clan: Dictionary = save["clan"]
	head.add_child(Look.label("Clan %s" % clan["name"], 16, Look.GOLD))
	var facts := Look.label("Level %d · %s gil · Month %d, day %d" % [
		int(clan["level"]["level"]), Title.grouped(int(clan["gil"])), int(save["calendar"]["month"]),
		int(save["calendar"]["day"])], 11, Look.DIM)
	facts.size_flags_horizontal = SIZE_EXPAND_FILL
	head.add_child(facts)
	head.add_child(Look.button("Items", show_items))
	head.add_child(Look.button("Battle maps", open_field))
	head.add_child(Look.button("Saves", func() -> void: main.go(Title.new())))
	var body := HBoxContainer.new()
	body.size_flags_vertical = SIZE_EXPAND_FILL
	column.add_child(body)
	var scroll := ScrollContainer.new()
	scroll.custom_minimum_size.x = 190
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	scroll.follow_focus = true
	body.add_child(scroll)
	var list := VBoxContainer.new()
	list.size_flags_horizontal = SIZE_EXPAND_FILL
	list.add_theme_constant_override("separation", 2)
	scroll.add_child(list)
	for unit: Dictionary in save["units"]:
		list.add_child(_unit_button(unit))
	var panel := PanelContainer.new()
	panel.size_flags_horizontal = SIZE_EXPAND_FILL
	body.add_child(panel)
	var inner := ScrollContainer.new()
	inner.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	panel.add_child(inner)
	_details = VBoxContainer.new()
	_details.size_flags_horizontal = SIZE_EXPAND_FILL
	inner.add_child(_details)
	if save["units"].size() > 0:
		show_unit(save["units"][0])
	Look.focus_first(self)


func _look(unit: Dictionary) -> Dictionary:
	return Assets.look(int(unit["character"]), int(unit["job"]["id"]))


func _unit_button(unit: Dictionary) -> Button:
	var button := Button.new()
	button.custom_minimum_size.y = 42
	button.pressed.connect(show_unit.bind(unit))
	var line := HBoxContainer.new()
	line.set_anchors_preset(PRESET_FULL_RECT)
	line.mouse_filter = MOUSE_FILTER_IGNORE
	line.add_child(Figure.new(_look(unit)))
	var words := Look.label("%s\n%s  Lv %d%s" % [unit["name"], unit["job"].get("name", "?"), int(unit["level"]),
		"  (away)" if unit["away"] else ""])
	words.size_flags_vertical = SIZE_SHRINK_CENTER
	line.add_child(words)
	button.add_child(line)
	return button


func _clear() -> void:
	for child in _details.get_children():
		_details.remove_child(child)
		child.queue_free()


func _section(title: String) -> void:
	_details.add_child(Look.label(title, 12, Look.GOLD))


func _item_line(item: Dictionary, after := "") -> HBoxContainer:
	var line := HBoxContainer.new()
	var icon := TextureRect.new()
	icon.texture = Assets.item_icon(int(item["id"]))
	icon.stretch_mode = TextureRect.STRETCH_KEEP_CENTERED
	icon.custom_minimum_size = Vector2(16, 16)
	line.add_child(icon)
	line.add_child(Look.label(str(item.get("name", "Item %d" % int(item["id"]))) + after))
	return line


func show_unit(unit: Dictionary) -> void:
	_clear()
	var top := HBoxContainer.new()
	top.add_theme_constant_override("separation", 12)
	_details.add_child(top)
	var face := TextureRect.new()
	face.texture = Assets.portrait(_look(unit)["portrait"])
	face.stretch_mode = TextureRect.STRETCH_KEEP
	top.add_child(face)
	var words := VBoxContainer.new()
	top.add_child(words)
	words.add_child(Look.label(unit["name"], 16))
	var second: String = unit["second_job"].get("name", "")
	words.add_child(Look.label("%s%s · Level %d · Exp %d" % [unit["job"].get("name", "?"),
		" / " + second if second != "" else "", int(unit["level"]), int(unit["experience"])], 11, Look.DIM))
	var grid := GridContainer.new()
	grid.columns = 4
	grid.add_theme_constant_override("h_separation", 14)
	for pair: Array in [["HP", "%d/%d" % [int(unit["hp"]), int(unit["max_hp"])]],
			["MP", "%d/%d" % [int(unit["mp"]), int(unit["max_mp"])]],
			["Attack", str(int(unit["attack"]))], ["Defense", str(int(unit["defense"]))],
			["Magic power", str(int(unit["magic_power"]))], ["Magic resistance", str(int(unit["magic_resistance"]))],
			["Speed", str(int(unit["speed"]))], ["Judge points", str(int(unit["judge_points"]))]]:
		grid.add_child(Look.label(pair[0], 11, Look.DIM))
		grid.add_child(Look.label(pair[1]))
	words.add_child(grid)
	words.add_child(Look.label("Without the effects of the equipment", 9, Look.DIM))
	_section("Equipment")
	for item: Dictionary in unit["equipment"]:
		_details.add_child(_item_line(item))
	_section("Abilities")
	for slot: Array in [["Reaction", "reaction"], ["Support", "support"], ["Combo", "combo"]]:
		var chosen: String = unit[slot[1]].get("name", "")
		if chosen != "":
			_details.add_child(Look.label("%s: %s" % [slot[0], chosen]))
	var mastered := PackedStringArray()
	var learning := PackedStringArray()
	for ability: Dictionary in unit["abilities"]:
		var ability_name: String = ability.get("name", "?")
		if ability["mastered"]:
			mastered.append(ability_name)
		else:
			learning.append("%s (%d AP)" % [ability_name, int(ability["ap"])])
	for part: Array in [["Mastered", mastered], ["Learning", learning]]:
		if part[1].size() > 0:
			var text := Look.label("%s: %s" % [part[0], ", ".join(part[1])], 11, Look.DIM)
			text.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
			_details.add_child(text)


func show_items() -> void:
	_clear()
	_section("Items of the clan")
	var grid := GridContainer.new()
	grid.columns = 2
	grid.add_theme_constant_override("h_separation", 18)
	for stock: Dictionary in save["items"]:
		var worn := int(stock["equipped"])
		grid.add_child(_item_line(stock["item"], "  ×%d%s" % [int(stock["count"]), "  (%d equipped)" % worn if worn > 0 else ""]))
	_details.add_child(grid)


func open_field() -> void:
	var screen: Control = load("res://scripts/field_screen.gd").new()
	screen.save = save
	screen.path = path
	main.go(screen)
