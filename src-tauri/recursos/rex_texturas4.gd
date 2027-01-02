# REX: texturas mejoradas para juegos de Godot 4. Lo carga override.cfg; no se toca el .pck. CAZU
# Con REX_TEXTURAS_LEER=1 saca las imágenes del juego a rex_hd/originales/ y se cierra.
# Jugando, cada imagen mejorada ocupa el lugar de la original y dice medir lo mismo.
extends Node

var base := OS.get_executable_path().get_base_dir().path_join("rex_hd")

func _init() -> void:
	if OS.get_environment("REX_TEXTURAS_LEER") != "":
		return
	var lista = _lista()
	if lista.is_empty() or not _se_nota():
		return
	var cargador := Cargador.new()
	cargador.base = base
	cargador.lista = lista
	# Lo que se pida desde ahora sale mejorado, y solo ocupa memoria cuando se usa.
	ResourceLoader.add_resource_format_loader(cargador, true)
	# Lo que ya estuviera cargado (otros autoload) no vuelve a pedirse: se cambia aquí.
	for ruta in lista:
		if ResourceLoader.has_cached(ruta):
			var t = cargador.mejorada(ruta)
			if t != null:
				t.take_over_path(ruta)
				cargador.guardadas[ruta] = t

func _ready() -> void:
	if OS.get_environment("REX_TEXTURAS_LEER") != "":
		_leer("res://")
		# Los mosaicos de un TileSet se recortan por puntos de la imagen: esos se quedan.
		for ruta in mosaicos:
			hallado.erase(ruta)
		var f := FileAccess.open(base.path_join("lista.json"), FileAccess.WRITE)
		if f != null:
			f.store_string(JSON.stringify(hallado))
			f.close()
		OS.kill(OS.get_process_id())

# Si el juego dibuja a su tamaño (modo «viewport») o la pantalla no es más grande, no hay qué ganar.
func _se_nota() -> bool:
	# Imágenes traducidas por REX: se ven con cualquier pantalla.
	if FileAccess.file_exists(base.path_join("rex_img.txt")):
		return true
	if ProjectSettings.get_setting("display/window/stretch/mode", "disabled") == "viewport":
		return false
	var alto: float = ProjectSettings.get_setting("display/window/size/viewport_height", 648)
	return DisplayServer.get_name() == "headless" or DisplayServer.screen_get_size().y > alto * 1.2

func _lista() -> Dictionary:
	var ruta := base.path_join("lista.json")
	if not FileAccess.file_exists(ruta):
		return {}
	var d = JSON.parse_string(FileAccess.get_file_as_string(ruta))
	return d if d is Dictionary else {}

var hallado := {}
var mosaicos := {}

func _tileset(ts: TileSet) -> void:
	for i in ts.get_source_count():
		var s := ts.get_source(ts.get_source_id(i)) as TileSetAtlasSource
		if s != null and s.texture != null:
			mosaicos[s.texture.resource_path] = true
			if s.texture is AtlasTexture and s.texture.atlas != null:
				mosaicos[s.texture.atlas.resource_path] = true

func _mirar_recurso(ruta: String) -> void:
	var r = load(ruta)
	if r is TileSet:
		_tileset(r)
	elif r is PackedScene:
		var e: SceneState = r.get_state()
		for i in e.get_node_count():
			for j in e.get_node_property_count(i):
				var v = e.get_node_property_value(i, j)
				if v is TileSet:
					_tileset(v)

func _leer(carpeta: String) -> void:
	var d := DirAccess.open(carpeta)
	if d == null:
		return
	for sub in d.get_directories():
		if not sub.begins_with(".") and sub != "rex_hd" and sub != "addons":
			_leer(carpeta.path_join(sub))
	for n in d.get_files():
		var suelto := n.trim_suffix(".remap")
		if suelto.get_extension() in ["tscn", "scn", "tres", "res"]:
			_mirar_recurso(carpeta.path_join(suelto))
		if not n.ends_with(".import"):
			continue
		var ruta := carpeta.path_join(n.trim_suffix(".import"))
		var t = load(ruta) as CompressedTexture2D
		if t == null:
			continue
		var im: Image = t.get_image()
		# Las comprimidas para la gráfica son de modelos 3D: se dejan.
		if im == null or im.is_compressed():
			continue
		var destino := base.path_join("originales").path_join(ruta.trim_prefix("res://") + ".png")
		DirAccess.make_dir_recursive_absolute(destino.get_base_dir())
		if im.save_png(destino) == OK:
			hallado[ruta] = {"w": t.get_width(), "h": t.get_height(), "mip": im.has_mipmaps()}

class Cargador extends ResourceFormatLoader:
	var base := ""
	var lista := {}
	var guardadas := {}

	func mejorada(ruta: String) -> ImageTexture:
		var d = lista.get(ruta)
		var archivo := base.path_join(ruta.trim_prefix("res://") + ".webp")
		if d == null or not FileAccess.file_exists(archivo):
			return null
		var im := Image.load_from_file(archivo)
		# Si la original cambió (el juego se actualizó), no se usa.
		if im == null or im.get_width() != int(d.w) * 2 or im.get_height() != int(d.h) * 2:
			return null
		if d.mip:
			im.generate_mipmaps()
		var t := ImageTexture.create_from_image(im)
		t.set_size_override(Vector2i(int(d.w), int(d.h)))
		return t

	func _get_recognized_extensions() -> PackedStringArray:
		return PackedStringArray(["png", "jpg", "jpeg", "webp", "bmp", "svg", "tga"])

	func _recognize_path(ruta: String, _tipo: StringName) -> bool:
		return lista.has(ruta) and FileAccess.file_exists(base.path_join(ruta.trim_prefix("res://") + ".webp"))

	func _handles_type(tipo: StringName) -> bool:
		return tipo == &"Texture2D" or tipo == &"Texture" or tipo == &"CompressedTexture2D"

	func _get_resource_type(ruta: String) -> String:
		return "Texture2D" if lista.has(ruta) else ""

	func _exists(ruta: String) -> bool:
		return lista.has(ruta)

	func _load(ruta: String, _original: String, _hilos: bool, _cache: int) -> Variant:
		var t = mejorada(ruta)
		return t if t != null else ERR_FILE_CORRUPT
