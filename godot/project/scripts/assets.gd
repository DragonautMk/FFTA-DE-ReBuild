extends Node
## The exported game files, read from a folder of the player and never from the project.
##
## The folder is the output of `recomp assets export`, the same one that mods start from.

const SETTINGS := "user://settings.cfg"
const LOCALES: Array[String] = ["en", "de", "es", "fr", "it"]
## Marks the parts of a sprite sheet that the game does not use.
const UNUSED := Color8(96, 0, 96)

var folder := ""
var _tables := {}
var _images := {}
var _textures := {}


func _ready() -> void:
	var settings := ConfigFile.new()
	settings.load(SETTINGS)
	for candidate: String in [OS.get_environment("FFTA_ASSETS"), settings.get_value("assets", "folder", "")]:
		if candidate != "" and use_folder(candidate) == "":
			return


## Returns what is wrong with the folder, or nothing.
func use_folder(path: String) -> String:
	var file := FileAccess.open(path.path_join("assets.json"), FileAccess.READ)
	var head: Variant = JSON.parse_string(file.get_as_text()) if file else null
	if not (head is Dictionary and head.get("schema") == "ffta-assets-1"):
		return "This folder has no exported game assets."
	folder = path
	_tables.clear()
	_images.clear()
	_textures.clear()
	return ""


func remember_folder() -> void:
	var settings := ConfigFile.new()
	settings.load(SETTINGS)
	settings.set_value("assets", "folder", folder)
	settings.save(SETTINGS)


## Language of the names that come from the game. English is the fallback.
func locale() -> String:
	var language := OS.get_locale_language()
	return language if language in LOCALES else "en"


## A part of a file, such as `table("data/jobs.json", "jobs")`. Empty if it is missing.
func table(file: String, part: String) -> Dictionary:
	if not _tables.has(file):
		var opened := FileAccess.open(folder.path_join(file), FileAccess.READ)
		var value: Variant = JSON.parse_string(opened.get_as_text()) if opened else null
		_tables[file] = value if value is Dictionary else {}
	return _tables[file].get(part, {})


func entry(file: String, part: String, number: int) -> Dictionary:
	return table(file, part).get("%04d" % number, {})


func image(file: String) -> Image:
	if not _images.has(file):
		var path := folder.path_join("graphics").path_join(file)
		var loaded: Image = Image.load_from_file(path) if FileAccess.file_exists(path) else null
		if loaded:
			loaded.convert(Image.FORMAT_RGBA8)
		_images[file] = loaded
	return _images[file]


func texture(file: String) -> Texture2D:
	if not _textures.has(file):
		var loaded := image(file)
		_textures[file] = ImageTexture.create_from_image(loaded) if loaded else null
	return _textures[file]


func portrait(number: int) -> Texture2D:
	return texture("portraits/%04d.png" % number)


func item_icon(number: int) -> Texture2D:
	return texture("item_icons/%04d.png" % number)


## A sheet with another unit palette: `blue` is the clan, `red` the enemies.
func unit_sheet(sprite: int, palette: String) -> Texture2D:
	var key := "%d/%s" % [sprite, palette]
	if _textures.has(key):
		return _textures[key]
	var sheet := image("sprites/%04d.png" % sprite)
	if not sheet:
		return null
	var palettes := table("data/palettes.json", "palettes")
	var drawn: Array = palettes.get(entry("data/sprites.json", "sprites", sprite).get("palette", ""), {}).get("lcd_a", [])
	var wanted: Array = palettes.get("units/" + palette, {}).get("lcd_a", [])
	var colors := {UNUSED.to_rgba32(): 0}
	for i in range(1, mini(drawn.size(), wanted.size())):
		colors[Color(str(drawn[i])).to_rgba32()] = Color(str(wanted[i])).to_rgba32()
	var bytes := sheet.get_data()
	for at in range(0, bytes.size(), 4):
		var old := bytes[at] << 24 | bytes[at + 1] << 16 | bytes[at + 2] << 8 | bytes[at + 3]
		if colors.has(old):
			var new: int = colors[old]
			bytes[at] = new >> 24 & 255
			bytes[at + 1] = new >> 16 & 255
			bytes[at + 2] = new >> 8 & 255
			bytes[at + 3] = new & 255
	_textures[key] = ImageTexture.create_from_image(
		Image.create_from_data(sheet.get_width(), sheet.get_height(), false, Image.FORMAT_RGBA8, bytes))
	return _textures[key]


## `sprite`, `wet_sprite`, `palette` and `portrait` of a unit. People of the story keep their own look in every job.
func look(character: int, job: int, enemy := false) -> Dictionary:
	var record := entry("data/characters.json", "characters", character) if character > 1 else {}
	if record.is_empty():
		record = entry("data/jobs.json", "jobs", job)
	var palette := str(record.get("enemy_palette" if enemy else "clan_palette", "blue"))
	var wet := int(record.get("alternate_sprite", 65535))
	return {
		"sprite": int(record.get("sprite", 0)),
		"wet_sprite": wet if wet != 65535 else int(record.get("sprite", 0)),
		"palette": palette if palette in ["blue", "red", "green"] else "blue",
		"portrait": int(record.get("portrait", 0)),
	}
