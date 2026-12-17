class_name UnitSprite
extends RefCounted
## Draws a unit of the map with the sheets and the steps of `data/animations`.

const STANDING := "00"
const WALKING := "01"
## The sheets show a unit that goes down or up, to the left. The other two directions are mirrored.
const DOWN_LEFT := Vector2i(0, 1)
const DOWN_RIGHT := Vector2i(1, 0)
const UP_LEFT := Vector2i(-1, 0)
const UP_RIGHT := Vector2i(0, -1)

var sprite := 0
var palette := "blue"
var facing := DOWN_LEFT
var action := STANDING

const _NAMES := {"down_left": DOWN_LEFT, "down_right": DOWN_RIGHT, "up_left": UP_LEFT, "up_right": UP_RIGHT}


static func direction(name: String) -> Vector2i:
	return _NAMES.get(name, DOWN_LEFT)


func _steps() -> Array:
	var actions: Dictionary = Assets.table("data/animations/%04d.json" % sprite, "actions")
	var found: Dictionary = actions.get(action, {})
	while found.has("same_as"):
		found = actions.get(found["same_as"], {})
	return found.get("back" if facing in [UP_LEFT, UP_RIGHT] else "front", [])


## `place` is the unit's place on the canvas, `time` in seconds.
func draw(canvas: CanvasItem, place: Vector2, time: float, tint := Color.WHITE) -> void:
	var steps := _steps()
	var sheet := Assets.unit_sheet(sprite, palette)
	var record := Assets.entry("data/sprites.json", "sprites", sprite)
	if steps.is_empty() or not sheet or record.is_empty():
		return
	var length := 0
	for step: Dictionary in steps:
		length += int(step.get("time", 1))
	var now := int(time * 60.0) % maxi(length, 1)
	var frame := 0
	var at := Vector2.ZERO
	for step: Dictionary in steps:
		frame = int(step.get("frame", frame))
		if step.has("at"):
			at = Vector2(step["at"][0], step["at"][1])
		now -= int(step.get("time", 1))
		if now < 0:
			break
	var size := Vector2(record["frame_size"][0], record["frame_size"][1])
	var origin := Vector2(record["origin"][0], record["origin"][1])
	var source := Rect2(Vector2(frame % 16, frame / 16) * size, size)
	var mirrored := facing in [DOWN_RIGHT, UP_RIGHT]
	canvas.draw_set_transform(place, 0.0, Vector2(-1.0 if mirrored else 1.0, 1.0))
	canvas.draw_texture_rect_region(sheet, Rect2(at - origin, size), source, tint)
	canvas.draw_set_transform(Vector2.ZERO)
