extends SceneTree
## Runs in two isolated Godot processes with generated game data and an isolated user directory.

var failed := false

func check(condition: bool, message: String) -> void:
	print("%s %s" % ["ok" if condition else "FAIL", message])
	failed = failed or not condition

func _initialize() -> void:
	create_timer(45.0).timeout.connect(quit.bind(1))
	run.call_deferred()

func run() -> void:
	var main := Control.new()
	root.add_child(main)
	var field: Control = load("res://scripts/field_screen.gd").new()
	field.main = main
	field.pace = 0.0
	field.save = JSON.parse_string(FileAccess.get_file_as_string(OS.get_environment("CHECKPOINT_SAVE")))
	main.add_child(field)
	await process_frame
	if OS.get_environment("CHECKPOINT_PHASE") == "stale":
		check(field._units.is_empty(), "outdated extension did not deploy units")
		check(not field._commands.visible and field._people == null, "battle controls disabled")
		check("Godot extension is outdated" in field._facts.text, "rebuild instructions shown")
		quit(1 if failed else 0)
		return
	check(field._units.size() == 2, "synthetic units deployed")
	if failed:
		quit(1)
		return
	await field.begin()
	check(field.turn() >= 0, "battle turn started")
	if failed:
		quit(1)
		return
	var reference := OS.get_environment("CHECKPOINT_REFERENCE")
	if OS.get_environment("CHECKPOINT_PHASE") == "write":
		var moves: Dictionary = field._choices["moves"]
		var destinations := moves.keys().filter(func(key: String) -> bool: return not moves[key].is_empty())
		check(not destinations.is_empty(), "a movement is available")
		if failed:
			quit(1)
			return
		var before_move: Dictionary = JSON.parse_string(field._battle.checkpoint())
		await field.move_to(field._cell(str(destinations[0]).split(",")))
		check(field._state["moved"] and field._state["can_undo_move"], "movement can be undone before saving")
		var old: Dictionary = field._state.duplicate(true)
		field.save_battle()
		check(field._facts.text == "Battle saved.", "save through field screen")
		field.save_battle()
		check(FileAccess.file_exists(field.BATTLE_SAVE + ".bak"), "previous checkpoint backed up")
		var saved: Variant = JSON.parse_string(FileAccess.get_file_as_string(field.BATTLE_SAVE))
		check(saved is Dictionary and saved.get("mission") == "0058", "checkpoint belongs to mission")
		var next: Dictionary = JSON.parse_string(field._battle.next_turn(0))
		var next_checkpoint: Dictionary = JSON.parse_string(field._battle.checkpoint())
		var file := FileAccess.open(reference, FileAccess.WRITE)
		file.store_string(JSON.stringify({"state": old, "next": next, "checkpoint": next_checkpoint, "before_move": before_move}))
		file.close()
	else:
		var baseline: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(reference))
		field.load_battle()
		if field._facts.text != "Battle restored.":
			print("Load error: ", field._facts.text)
		check(field._facts.text == "Battle restored.", "load through field screen in fresh process")
		check(field._state == baseline["state"], "restored visible state matches")
		var next: Dictionary = JSON.parse_string(field._battle.next_turn(0))
		check(next == baseline["next"], "following turn matches")
		check(JSON.parse_string(field._battle.checkpoint()) == baseline["checkpoint"], "following checkpoint and RNG match")
		var original_state: Dictionary = field._state.duplicate(true)
		var original_checkpoint: Dictionary = JSON.parse_string(field._battle.checkpoint())
		var invalid := original_checkpoint.duplicate(true)
		invalid["checkpoint"]["content"] = "wrong"
		var rejected: Dictionary = JSON.parse_string(field._battle.restore_checkpoint(JSON.stringify(invalid)))
		check(rejected.has("error"), "changed content rejected")
		check(JSON.parse_string(field._battle.checkpoint()) == original_checkpoint, "rejected load preserves battle")
		check(field._state == original_state, "rejected load preserves screen state")
		field.load_battle()
		check(field._state.get("can_undo_move", false), "move can be undone after loading in a fresh process")
		var moved: Dictionary = JSON.parse_string(field._battle.checkpoint())
		var bad_undo := moved.duplicate(true)
		bad_undo["move_undo"]["from"] = [999, 999]
		var bad_answer: Dictionary = JSON.parse_string(field._battle.restore_checkpoint(JSON.stringify(bad_undo)))
		check(bad_answer.has("error") and JSON.parse_string(field._battle.checkpoint()) == moved, "invalid undo data cannot change the battle")
		var legacy := moved.duplicate(true)
		legacy.erase("move_undo")
		var legacy_answer: Dictionary = JSON.parse_string(field._battle.restore_checkpoint(JSON.stringify(legacy)))
		check(not legacy_answer.has("error") and not legacy_answer["state"]["can_undo_move"], "older checkpoints still load without undo data")
		var moved_answer: Dictionary = JSON.parse_string(field._battle.restore_checkpoint(JSON.stringify(moved)))
		field._apply(moved_answer)
		field.undo_move()
		var after_undo: Dictionary = JSON.parse_string(field._battle.checkpoint())
		check(after_undo == baseline["before_move"], "undo after loading restores the exact earlier state and RNG")
	quit(1 if failed else 0)
