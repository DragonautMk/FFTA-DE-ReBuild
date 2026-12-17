class_name UnitSprite
extends RefCounted
## Draws a unit of the map with the sheets and the steps of `data/animations`.

const STANDING := "00"
const WALKING := "01"
const HIT := "02"
const WEAK := "03"
const FALLEN := "05"
const GUARDING := "32"
const MORPHED := "35"
## The first of the three attacks of each kind of weapon: at a higher target, at the same height, at a lower one.
const ATTACKS := {"rapier": 23, "spear": 23, "bow": 26, "greatbow": 26, "gun": 28, "staff": 29, "rod": 29, "mace": 29,
	"instrument": 29, "knuckles": 12, "soul": 12, "": 12}
const SWORDS := 20
## Moment of an attack when the blow arrives.
const BLOW := 0
## The sheets show a unit that goes down or up, to the left. The other two directions are mirrored.
const DOWN_LEFT := Vector2i(0, 1)
const DOWN_RIGHT := Vector2i(1, 0)
const UP_LEFT := Vector2i(-1, 0)
const UP_RIGHT := Vector2i(0, -1)

var sprite := 0
var palette := "blue"
var facing := DOWN_LEFT
## A thing, such as a box, always shows the side that it had at the start.
var never_turns := false
var action := STANDING
## When the action began, for one that does not repeat. Negative for one that does.
var began := -1.0

const _NAMES := {"down_left": DOWN_LEFT, "down_right": DOWN_RIGHT, "up_left": UP_LEFT, "up_right": UP_RIGHT}


static func direction(name: String) -> Vector2i:
	return _NAMES.get(name, DOWN_LEFT)


## The action for an attack with a kind of weapon, or with bare hands. `rise` is how much higher the target is.
func attack(weapon: String, rise: int) -> String:
	var first: int = ATTACKS.get(weapon, SWORDS)
	var wanted := "%02d" % (first + (0 if weapon == "gun" else 1 - signi(rise)))
	return wanted if has(wanted) else "13" if has("13") else STANDING


func look(way: Vector2i) -> void:
	if not never_turns:
		facing = way


func play(what: String, time: float) -> void:
	action = what
	began = time


## Seconds from the start of an action to one of its signals, or to its end.
func moment(what: String, signal_number := -1) -> float:
	var before := action
	action = what
	var length := 0
	for step: Dictionary in _steps():
		if int(step.get("signal", -1)) == signal_number and signal_number >= 0:
			break
		length += int(step.get("time", 1))
	action = before
	return length / 60.0


## Whether the sprite can do this.
func has(what: String) -> bool:
	return Assets.table("data/animations/%04d.json" % sprite, "actions").has(what)


## The steps of one of the up to three pictures of the action.
func _steps(picture := "") -> Array:
	var actions: Dictionary = Assets.table("data/animations/%04d.json" % sprite, "actions")
	var found: Dictionary = actions.get(action, {})
	while found.has("same_as"):
		found = actions.get(found["same_as"], {})
	return found.get(("back" if facing in [UP_LEFT, UP_RIGHT] else "front") + picture, [])


## `place` is the unit's place on the canvas, `time` in seconds.
func draw(canvas: CanvasItem, place: Vector2, time: float, held: UnitSprite = null) -> void:
	var pictures := _pictures(time)
	if held:
		pictures.append_array(held._pictures(time))
	for behind: bool in [true, false]:
		for picture in pictures:
			if (picture["layer"] < 0) == behind:
				_draw_picture(canvas, place, picture)
	canvas.draw_set_transform(Vector2.ZERO)


## What the action shows now.
func _pictures(time: float) -> Array[Dictionary]:
	var found: Array[Dictionary] = []
	for picture: String in ["", "_2", "_3"]:
		var steps := _steps(picture)
		if steps.is_empty():
			continue
		var length := 0
		for step: Dictionary in steps:
			length += int(step.get("time", 1))
		var now := int(time * 60.0) % maxi(length, 1)
		if began >= 0.0:
			now = mini(int((time - began) * 60.0), length - 1)
		var shown := {"frame": -1, "at": Vector2.ZERO, "sheet": sprite, "flip": Vector2.ONE, "layer": 0}
		for step: Dictionary in steps:
			if step.has("frame"):
				var flip: String = step.get("flip", "")
				shown = {"frame": int(step["frame"]), "at": Vector2.ZERO, "sheet": int(step.get("sheet", sprite)),
					"flip": Vector2(-1 if "x" in flip else 1, -1 if "y" in flip else 1), "layer": int(step.get("layer", 0))}
			if step.has("at"):
				shown["at"] = Vector2(step["at"][0], step["at"][1])
			if step.has("turn"):
				shown["flip"] *= Vector2(-1, 1) if step["turn"] == "x" else Vector2(1, -1)
			if step.get("hide", false):
				shown["frame"] = -1
			now -= int(step.get("time", 1))
			if now < 0:
				break
		if shown["frame"] >= 0:
			shown["palette"] = palette
			found.append(shown)
	return found


func _draw_picture(canvas: CanvasItem, place: Vector2, picture: Dictionary) -> void:
	var sheet := Assets.unit_sheet(picture["sheet"], picture["palette"])
	var record := Assets.entry("data/sprites.json", "sprites", picture["sheet"])
	if not sheet or record.is_empty():
		return
	var size := Vector2(record["frame_size"][0], record["frame_size"][1])
	var origin := Vector2(record["origin"][0], record["origin"][1])
	var frame: int = picture["frame"]
	var source := Rect2(Vector2(frame % 16, frame / 16) * size, size)
	var side := Vector2(-1.0 if facing in [DOWN_RIGHT, UP_RIGHT] else 1.0, 1.0)
	canvas.draw_set_transform(place + picture["at"] * side, 0.0, side * picture["flip"])
	canvas.draw_texture_rect_region(sheet, Rect2(-origin, size), source)
