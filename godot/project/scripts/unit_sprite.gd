class_name UnitSprite
extends RefCounted
## Draws a unit of the map with the sheets and the steps of `data/animations`.

const STANDING := "00"
const HIT := "02"
const WEAK := "03"
const FALLEN := "05"
const GUARDING := "32"
const MORPHED := "35"
## The first of the three attacks of each kind of weapon: at a higher target, at the same height, at a lower one.
const ATTACKS := {"rapier": 23, "spear": 23, "bow": 26, "greatbow": 26, "gun": 28, "staff": 29, "rod": 29, "mace": 29,
	"instrument": 29, "knuckles": 12, "soul": 12, "": 12}
const SWORDS := 20
## Pictures of the GBA in a second: its clock and the cycles of one picture.
const RATE := 16777216.0 / 280896.0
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
## When the action began, in seconds.
var began := 0.0
var loops := true
## The step that stays on the screen, or -1 when the action runs.
var step := -1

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


## Does an action once, from now.
func play(what: String, time: float) -> void:
	action = what
	began = time
	loops = false
	step = -1


## Does an action again and again. `from` is the step that is on the screen already.
func rest(what: String, time: float, from := 0) -> void:
	if loops and step < 0 and action == what and from == 0:
		return
	play(what, time)
	loops = true
	for one: Dictionary in _steps().slice(0, from):
		began -= int(one.get("time", 1)) / RATE


## Shows a picture that the rules made, `pictures` after its action began.
func pose(what: String, way: Vector2i, held_step: int, pictures: int, time: float) -> void:
	look(way)
	# In the middle of the picture, so no rounding can turn it into another.
	play(what, time - (pictures + 0.5) / RATE)
	step = held_step


## The step that is on the screen.
func step_now(time: float) -> int:
	return step if step >= 0 else _step_at(_steps(), time)


## Seconds from the start of an action to one of its signals, or to its end.
func moment(what: String, signal_number := -1) -> float:
	var before := action
	action = what
	var length := 0
	for one: Dictionary in _steps():
		if int(one.get("signal", -1)) == signal_number and signal_number >= 0:
			break
		length += int(one.get("time", 1))
	action = before
	return length / RATE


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


## Draws the unit on a canvas item with its place at `place`, `time` in seconds. Answers the part that it took.
func draw(canvas: RID, place: Vector2, time: float, held: UnitSprite = null) -> Rect2:
	var taken := Rect2()
	var pictures := _pictures(time)
	if held:
		pictures.append_array(held._pictures(time))
	for behind: bool in [true, false]:
		for picture in pictures:
			if (picture["layer"] < 0) == behind:
				var part := _draw_picture(canvas, place, picture)
				taken = taken.merge(part) if taken.has_area() else part
	RenderingServer.canvas_item_add_set_transform(canvas, Transform2D.IDENTITY)
	return taken


func _step_at(steps: Array, time: float) -> int:
	if step >= 0:
		return mini(step, steps.size() - 1)
	var length := 0
	for one: Dictionary in steps:
		length += int(one.get("time", 1))
	var now := int((time - began) * RATE)
	now = posmod(now, maxi(length, 1)) if loops else now
	for i in steps.size():
		now -= int(steps[i].get("time", 1))
		if now < 0:
			return i
	return steps.size() - 1


## What the action shows now.
func _pictures(time: float) -> Array[Dictionary]:
	var found: Array[Dictionary] = []
	for picture: String in ["", "_2", "_3"]:
		var steps := _steps(picture)
		if steps.is_empty():
			continue
		var shown := {"frame": -1, "at": Vector2.ZERO, "sheet": sprite, "flip": Vector2.ONE, "layer": 0}
		for one: Dictionary in steps.slice(0, _step_at(steps, time) + 1):
			if one.has("frame"):
				var flip: String = one.get("flip", "")
				shown = {"frame": int(one["frame"]), "at": Vector2.ZERO, "sheet": int(one.get("sheet", sprite)),
					"flip": Vector2(-1 if "x" in flip else 1, -1 if "y" in flip else 1), "layer": int(one.get("layer", 0))}
			if one.has("at"):
				shown["at"] = Vector2(one["at"][0], one["at"][1])
			if one.has("turn"):
				shown["flip"] *= Vector2(-1, 1) if one["turn"] == "x" else Vector2(1, -1)
			if one.get("hide", false):
				shown["frame"] = -1
		if shown["frame"] >= 0:
			shown["palette"] = palette
			found.append(shown)
	return found


func _draw_picture(canvas: RID, place: Vector2, picture: Dictionary) -> Rect2:
	var sheet := Assets.unit_sheet(picture["sheet"], picture["palette"])
	var record := Assets.entry("data/sprites.json", "sprites", picture["sheet"])
	if not sheet or record.is_empty():
		return Rect2()
	var size := Vector2(record["frame_size"][0], record["frame_size"][1])
	var origin := Vector2(record["origin"][0], record["origin"][1])
	var frame: int = picture["frame"]
	var source := Rect2(Vector2(frame % 16, frame / 16) * size, size)
	var side := Vector2(-1.0 if facing in [DOWN_RIGHT, UP_RIGHT] else 1.0, 1.0)
	var transform := Transform2D(0.0, side * picture["flip"], 0.0, place + picture["at"] * side)
	RenderingServer.canvas_item_add_set_transform(canvas, transform)
	RenderingServer.canvas_item_add_texture_rect_region(canvas, Rect2(-origin, size), sheet.get_rid(), source)
	return transform * Rect2(-origin, size)
