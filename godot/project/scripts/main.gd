extends Control
## Shows one screen at a time. Screens ask for another one with `go`.

signal shown(screen: Control)

const SAVES := "user://saves"


func _ready() -> void:
	RenderingServer.set_default_clear_color(Color("#141c2b"))
	theme = preload("res://scripts/look.gd").make()
	go(preload("res://scripts/title_screen.gd").new())


func go(screen: Control) -> void:
	for old in get_children():
		old.queue_free()
	screen.set("main", self)
	screen.set_anchors_preset(Control.PRESET_FULL_RECT)
	add_child(screen)
	shown.emit(screen)
