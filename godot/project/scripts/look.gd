extends RefCounted
## Colors and fonts of the screens. All original: nothing here comes from the game.

const GOLD := Color("#f2c14e")
const DIM := Color("#9fb0c8")


static func _box(color: Color, border: Color, width := 1) -> StyleBoxFlat:
	var box := StyleBoxFlat.new()
	box.bg_color = color
	box.border_color = border
	box.set_border_width_all(width)
	box.set_corner_radius_all(3)
	box.content_margin_left = 8
	box.content_margin_right = 8
	box.content_margin_top = 4
	box.content_margin_bottom = 4
	return box


static func make() -> Theme:
	var theme := Theme.new()
	theme.default_font_size = 11
	theme.set_stylebox("panel", "PanelContainer", _box(Color("#1f2b40"), Color("#3b4d6b")))
	theme.set_stylebox("normal", "Button", _box(Color("#2a3953"), Color("#465a7c")))
	theme.set_stylebox("hover", "Button", _box(Color("#34476a"), Color("#6f88b3")))
	theme.set_stylebox("pressed", "Button", _box(Color("#40567f"), GOLD))
	theme.set_stylebox("disabled", "Button", _box(Color("#1b2434"), Color("#2b384e")))
	var focus := _box(Color.TRANSPARENT, GOLD)
	focus.draw_center = false
	theme.set_stylebox("focus", "Button", focus)
	return theme


static func label(text: String, size := 11, color := Color.WHITE) -> Label:
	var made := Label.new()
	made.text = text
	made.add_theme_font_size_override("font_size", size)
	made.add_theme_color_override("font_color", color)
	# Keeps the text readable over a map.
	made.add_theme_color_override("font_outline_color", Color(0.05, 0.08, 0.14, 0.9))
	made.add_theme_constant_override("outline_size", 4)
	return made


static func button(text: String, action: Callable) -> Button:
	var made := Button.new()
	made.text = text
	made.pressed.connect(action)
	return made


## Give keyboard and controller navigation a starting point, skipping disabled or disappearing controls.
static func focus_first(node: Node) -> bool:
	if node.is_queued_for_deletion():
		return false
	if node is BaseButton and not node.disabled and node.is_visible_in_tree():
		node.call_deferred("grab_focus")
		return true
	for child in node.get_children():
		if focus_first(child):
			return true
	return false
