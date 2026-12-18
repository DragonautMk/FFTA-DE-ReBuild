extends SceneTree
## Exercises cancel using isolated synthetic battles, saves and keyboard/gamepad/mouse events.

var failed := false


func check(condition: bool, message: String) -> void:
	print("%s %s" % ["ok" if condition else "FAIL", message])
	failed = failed or not condition


func _initialize() -> void:
	create_timer(45.0).timeout.connect(quit.bind(1))
	run.call_deferred()


func button(code: JoyButton) -> void:
	var event := InputEventJoypadButton.new()
	event.button_index = code
	event.pressed = true
	Input.parse_input_event(event)
	await process_frame
	event = InputEventJoypadButton.new()
	event.button_index = code
	event.pressed = false
	Input.parse_input_event(event)
	await process_frame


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


func right_click() -> void:
	var event := InputEventMouseButton.new()
	event.button_index = MOUSE_BUTTON_RIGHT
	event.pressed = true
	Input.parse_input_event(event)
	await process_frame
	event = InputEventMouseButton.new()
	event.button_index = MOUSE_BUTTON_RIGHT
	event.pressed = false
	Input.parse_input_event(event)
	await process_frame


func current_checkpoint(field: Control) -> Dictionary:
	return JSON.parse_string(field._battle.checkpoint())


func run() -> void:
	var main := Control.new()
	root.add_child(main)
	var field: Control = load("res://scripts/field_screen.gd").new()
	field.main = main
	field.pace = 0.0
	field.computer = "nobody"
	field.save = JSON.parse_string(FileAccess.get_file_as_string(OS.get_environment("CHECKPOINT_SAVE")))
	main.add_child(field)
	await process_frame
	await field.begin()
	var actor: int = field.turn()
	var other := 1 - actor
	var opponent: Vector2i = field._units[other]["cell"]
	var before := current_checkpoint(field)
	var before_choices: Dictionary = field._choices.duplicate(true)
	var refused: Dictionary = JSON.parse_string(field._battle.cancel_move())
	check(refused.has("error") and current_checkpoint(field) == before, "undo without a move leaves the battle unchanged")
	var destination := Vector2i(-1, -1)
	for key: String in field._choices["moves"]:
		var cell: Vector2i = field._cell(key.split(","))
		if not field._choices["moves"][key].is_empty() and absi(cell.x - opponent.x) + absi(cell.y - opponent.y) == 1:
			destination = cell
			break
	check(destination != Vector2i(-1, -1), "a reachable cell is adjacent to the opponent")
	if failed:
		quit(1)
		return
	await field.move_to(destination)
	check(field._state["moved"] and field._state["can_undo_move"], "the new position can be undone")
	field.pace = 0.01
	field._set_mode("fight")
	field._hover = opponent
	await button(JOY_BUTTON_A)
	check(field._aim == opponent and not field._state["acted"], "first confirm previews the attack")
	await button(JOY_BUTTON_A)
	await process_frame
	check(field._confirmation != null and not field._state["acted"], "second confirm opens Do it / Cancel without attacking")
	await button(JOY_BUTTON_DPAD_DOWN)
	await button(JOY_BUTTON_A)
	check(field._confirmation == null and field._aim == opponent and not field._state["acted"], "Cancel option returns to the preview without attacking")
	field._ability = {"id": 1, "name": "Synthetic ability", "cells": [[opponent.x, opponent.y]]}
	field._set_mode("cast")
	field._hover = opponent
	field._aim = opponent
	await button(JOY_BUTTON_A)
	await process_frame
	check(field._confirmation != null and not field._state["acted"], "ability preview opens the same confirmation")
	await button(JOY_BUTTON_B)
	check(field._confirmation == null and field._mode == "cast" and field._aim == opponent, "cancel returns from ability confirmation to preview")
	field._set_mode("fight")
	field._hover = opponent
	await button(JOY_BUTTON_A)
	await button(JOY_BUTTON_B)
	check(field._mode == "fight" and field._aim == field.NOWHERE and field._hover == opponent, "cancel closes only the attack preview")
	await button(JOY_BUTTON_B)
	check(field._mode == "" and field._state["moved"], "cancel leaves targeting and keeps the move")
	await button(JOY_BUTTON_B)
	check(not field._state["moved"] and not field._state["can_undo_move"] and field._mode == "move", "cancel returns to movement targeting")
	check(current_checkpoint(field) == before and field._choices == before_choices, "undo restores position, facing, choices and random state")
	await field.move_to(destination)
	field._set_mode("fight")
	field._hover = opponent
	await button(JOY_BUTTON_A)
	await button(JOY_BUTTON_A)
	await process_frame
	await button(JOY_BUTTON_A)
	await create_timer(0.25).timeout
	check(field._state["acted"] and not field._state["can_undo_move"] and field._mode == "wait", "confirmed action after moving commits it and asks for facing")
	var committed := current_checkpoint(field)
	await key(KEY_ESCAPE)
	check(current_checkpoint(field) == committed and field._mode == "wait", "cancel cannot undo a completed action from facing")

	# Put the opponent next to the active unit in a synthetic checkpoint, attack, then move.
	field.pace = 0.0
	field.deploy()
	await field.begin()
	actor = field.turn()
	other = 1 - actor
	var origin: Vector2i = field._units[actor]["cell"]
	var beside := origin + Vector2i(1, 0) if origin.x == 0 else origin + Vector2i(-1, 0)
	var close := current_checkpoint(field)
	close["checkpoint"]["units"][other]["cell"] = [beside.x, beside.y]
	var restored: Dictionary = JSON.parse_string(field._battle.restore_checkpoint(JSON.stringify(close)))
	check(not restored.has("error"), "synthetic adjacent battle loads")
	if failed:
		quit(1)
		return
	field._apply(restored)
	field._set_mode("fight")
	await field.click(beside)
	check(field._state["acted"], "the unit attacks before moving")
	var after_attack := current_checkpoint(field)
	var later := Vector2i(-1, -1)
	for key: String in field._choices["moves"]:
		if not field._choices["moves"][key].is_empty():
			later = field._cell(key.split(","))
			break
	check(later != Vector2i(-1, -1), "a move remains after the action")
	if failed:
		quit(1)
		return
	await field.move_to(later)
	check(field._state["can_undo_move"] and field._mode == "wait", "moving after an action automatically asks for facing")
	field.save_battle()
	field.load_battle()
	check(field._state["can_undo_move"] and field._mode == "wait", "loading the checkpoint restores facing selection")
	await right_click()
	check(current_checkpoint(field) == after_attack and field._state["acted"] and field._mode == "move", "cancel from facing restores the move and retains the action")
	quit(1 if failed else 0)
