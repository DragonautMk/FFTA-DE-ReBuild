extends SceneTree
## Exercises the actual menu and battle input with synthetic saves and simulated keys and gamepad events.

var failed := false


func check(condition: bool, message: String) -> void:
	print("%s %s" % ["ok" if condition else "FAIL", message])
	failed = failed or not condition


func _initialize() -> void:
	create_timer(45.0).timeout.connect(quit.bind(1))
	run.call_deferred()


func key(code: Key) -> void:
	var event := InputEventKey.new()
	event.keycode = code
	event.pressed = true
	Input.parse_input_event(event)
	await process_frame
	event = InputEventKey.new()
	event.keycode = code
	event.pressed = false
	Input.parse_input_event(event)
	await process_frame


func quick_key(code: Key) -> void:
	var event := InputEventKey.new()
	event.keycode = code
	event.pressed = true
	Input.parse_input_event(event)
	event = InputEventKey.new()
	event.keycode = code
	event.pressed = false
	Input.parse_input_event(event)
	await process_frame


func button(code: JoyButton, device := 0) -> void:
	var event := InputEventJoypadButton.new()
	event.device = device
	event.button_index = code
	event.pressed = true
	Input.parse_input_event(event)
	await process_frame
	event = InputEventJoypadButton.new()
	event.device = device
	event.button_index = code
	event.pressed = false
	Input.parse_input_event(event)
	await process_frame


func find_button(node: Node, title: String) -> Button:
	if node.is_queued_for_deletion():
		return null
	if node is Button and node.text == title:
		return node
	for child in node.get_children():
		var found := find_button(child, title)
		if found:
			return found
	return null


func run() -> void:
	var main: Control = load("res://main.tscn").instantiate()
	root.add_child(main)
	await process_frame
	await process_frame
	var title: Control = main.get_child(-1)
	var original_focus := root.gui_get_focus_owner()
	check(original_focus != null, "title gives menus an initial focus")
	await key(KEY_TAB)
	check(root.gui_get_focus_owner() != null and root.gui_get_focus_owner() != original_focus, "keyboard changes menu focus")
	var save: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(OS.get_environment("CHECKPOINT_SAVE")))
	title._open(save, "")
	await process_frame
	await process_frame
	var clan: Control = main.get_child(-1)
	var maps := find_button(clan, "Battle maps")
	check(maps != null and root.gui_get_focus_owner() == find_button(clan, "Items"), "clan starts on a focusable menu item")
	await button(JOY_BUTTON_DPAD_RIGHT)
	check(root.gui_get_focus_owner() == maps, "D-pad navigates the clan menu")
	if failed:
		quit(1)
		return
	await button(JOY_BUTTON_A, 1)
	var field: Control = main.get_child(-1)
	check(field != clan and field.has_method("deploy"), "a second gamepad confirms a menu button")
	if failed:
		quit(1)
		return
	field.pace = 0.0
	field.computer = "nobody"
	await process_frame
	check(field._people != null and root.gui_get_focus_owner() != null, "deployment gives the unit list focus")
	await button(JOY_BUTTON_A)
	check(field._chosen.is_empty() and root.gui_get_focus_owner() != null, "unit selection keeps focus after rebuilding the list")
	await button(JOY_BUTTON_A)
	var start := find_button(field._people, "Start")
	check(field._chosen.size() == 1 and start != null and not start.disabled, "unit can be selected again")
	await button(JOY_BUTTON_DPAD_DOWN)
	check(root.gui_get_focus_owner() == start, "D-pad reaches the start button")
	if failed:
		quit(1)
		return
	await button(JOY_BUTTON_A)
	await process_frame
	check(field.turn() >= 0 and field._mode == "" and not field._state["moved"], "confirm starts battle without also choosing a map action")
	var move := find_button(field._commands, "Move")
	check(move != null and not move.disabled, "move command is available")
	if failed:
		quit(1)
		return
	check(root.gui_get_focus_owner() == move, "battle commands receive focus")
	await key(KEY_ENTER)
	check(field._mode == "move", "keyboard confirms the move command")
	var origin: Vector2i = field._hover
	var goal := origin
	var direction: Key = KEY_NONE
	for candidate in [[Vector2i(1, 0), KEY_RIGHT], [Vector2i(-1, 0), KEY_LEFT], [Vector2i(0, 1), KEY_DOWN], [Vector2i(0, -1), KEY_UP]]:
		var cell: Vector2i = origin + candidate[0]
		if not field._choices["moves"].get("%d,%d" % [cell.x, cell.y], []).is_empty():
			goal = cell
			direction = candidate[1]
			break
	check(direction != KEY_NONE, "there is an adjacent valid destination")
	if failed:
		quit(1)
		return
	await key(direction)
	check(field._hover == goal and not field._state["moved"], "arrow moves the cursor without moving the unit")
	await button(JOY_BUTTON_A)
	check(field._state["moved"] and field._units[field.turn()]["cell"] == goal, "gamepad confirms the selected movement")
	field._ability = {"id": 1, "name": "Synthetic ability", "cells": [[0, 0]]}
	field._set_mode("cast")
	await process_frame
	field._hover = Vector2i(1, 0)
	await quick_key(KEY_RIGHT)
	check(field._hover == Vector2i(2, 0), "a quick key tap is not lost between frames")
	field._hover = Vector2i(1, 0)
	await button(JOY_BUTTON_DPAD_RIGHT)
	check(field._hover == Vector2i(2, 0), "D-pad moves the map cursor")
	field._hover = Vector2i(0, 0)
	var axis := InputEventJoypadMotion.new()
	axis.axis = JOY_AXIS_LEFT_X
	axis.axis_value = 1.0
	Input.parse_input_event(axis)
	await create_timer(0.05).timeout
	check(field._hover == Vector2i(1, 0), "left stick moves the map cursor")
	await create_timer(0.30).timeout
	check(field._hover.x >= 2, "holding a direction repeats")
	axis = InputEventJoypadMotion.new()
	axis.axis = JOY_AXIS_LEFT_X
	axis.axis_value = 0.0
	Input.parse_input_event(axis)
	await process_frame
	var released: Vector2i = field._hover
	await create_timer(0.2).timeout
	check(field._hover == released, "releasing the stick stops movement")
	await button(JOY_BUTTON_B)
	check(field._mode == "abilities", "cancel from a target returns to abilities")
	await button(JOY_BUTTON_B)
	check(field._mode == "" and field.turn() >= 0, "gamepad cancels without ending the turn")
	field._set_mode("wait")
	await process_frame
	var facing_origin: Vector2i = field._units[field.turn()]["cell"]
	await button(JOY_BUTTON_DPAD_UP)
	check(field._hover == facing_origin + Vector2i(0, -1) and not field._heights.has(field._hover), "wait chooses a facing beyond the map edge")
	await button(JOY_BUTTON_DPAD_DOWN)
	check(field._hover == facing_origin + Vector2i(0, 1), "wait changes directly to the opposite facing")
	await button(JOY_BUTTON_B)
	field._choices["abilities"] = [{"id": 1, "name": "Synthetic ability", "cost": 0, "usable": true, "cells": [[0, 0]], "second": false}]
	field._set_mode("abilities")
	await process_frame
	await process_frame
	check(root.gui_get_focus_owner() == find_button(field._list, "Synthetic ability"), "ability list receives focus")
	await button(JOY_BUTTON_A)
	check(field._mode == "cast", "gamepad selects an ability")
	await button(JOY_BUTTON_B)
	check(field._mode == "abilities", "cancel from a target returns to abilities")
	await key(KEY_ESCAPE)
	check(field._mode == "", "Escape returns to battle commands")
	field._set_mode("wait")
	await process_frame
	var waiting: int = field.turn()
	await button(JOY_BUTTON_DPAD_UP)
	await button(JOY_BUTTON_A)
	check(int(field._units[waiting]["info"]["facing"]) == 2, "gamepad confirms the outward facing and ends the turn")
	field.deploy()
	await field.begin()
	field._set_mode("move")
	var from: Vector2i = field._units[field.turn()]["cell"]
	var mouse_goal := from
	for candidate in [Vector2i(1, 0), Vector2i(-1, 0), Vector2i(0, 1), Vector2i(0, -1)]:
		var cell: Vector2i = from + candidate
		if not field._choices["moves"].get("%d,%d" % [cell.x, cell.y], []).is_empty():
			mouse_goal = cell
			break
	check(mouse_goal != from, "a mouse destination is available")
	var click := InputEventMouseButton.new()
	click.button_index = MOUSE_BUTTON_LEFT
	click.pressed = true
	click.position = field._canvas.transform * field._place(mouse_goal)
	field._gui_input(click)
	await process_frame
	check(field._units[field.turn()]["cell"] == mouse_goal, "mouse clicks still move a unit")
	quit(1 if failed else 0)
