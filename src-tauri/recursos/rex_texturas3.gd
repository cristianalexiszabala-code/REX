# REX: texturas mejoradas para juegos de Godot 3. Lo carga override.cfg; no se toca el .pck. CAZU
# Con REX_TEXTURAS_LEER=1 saca las imágenes del juego a rex_hd/originales/ y se cierra.
# Jugando, cada imagen mejorada ocupa el lugar de la original y dice medir lo mismo.
extends Node

# Godot 3 no deja cargarlas solo cuando hagan falta: se ponen todas al abrir, hasta este tope
# de puntos (unos 500 MB de memoria gráfica). Las demás se quedan como estaban.
const TOPE := 128 * 1024 * 1024

var base := OS.get_executable_path().get_base_dir().plus_file("rex_hd")
var guardadas := []
var hallado := {}
var mosaicos := {}

func _init() -> void:
	if OS.get_environment("REX_TEXTURAS_LEER") != "" or not _se_nota():
		return
	var lista = _lista()
	var puntos := 0
	for ruta in lista:
		var d = lista[ruta]
		var archivo: String = base.plus_file(ruta.trim_prefix("res://") + ".webp")
		if not ResourceLoader.exists(ruta) or not File.new().file_exists(archivo):
			continue
		if puntos + int(d.w) * int(d.h) * 4 > TOPE:
			continue
		var im := Image.new()
		# Si la original cambió (el juego se actualizó), no se usa.
		if im.load(archivo) != OK or im.get_width() != int(d.w) * 2 or im.get_height() != int(d.h) * 2:
			continue
		if d.mip:
			im.generate_mipmaps()
		var t := ImageTexture.new()
		t.create_from_image(im, int(d.banderas))
		t.set_size_override(Vector2(d.w, d.h))
		t.take_over_path(ruta)
		guardadas.append(t)
		puntos += im.get_width() * im.get_height()

# Si el juego dibuja a su tamaño (modo «viewport») o la pantalla no es más grande, no hay qué ganar.
func _se_nota() -> bool:
	# Imágenes traducidas por REX: se ven con cualquier pantalla.
	if File.new().file_exists(base.plus_file("rex_img.txt")):
		return true
	if ProjectSettings.get_setting("display/window/stretch/mode") == "viewport":
		return false
	return OS.get_name() == "Server" or OS.get_screen_size().y > float(ProjectSettings.get_setting("display/window/size/height")) * 1.2

func _ready() -> void:
	if OS.get_environment("REX_TEXTURAS_LEER") == "":
		return
	_leer("res://")
	# Los mosaicos de un TileSet se recortan por puntos de la imagen: esos se quedan.
	for ruta in mosaicos:
		hallado.erase(ruta)
	var f := File.new()
	if f.open(base.plus_file("lista.json"), File.WRITE) == OK:
		f.store_string(to_json(hallado))
		f.close()
	OS.kill(OS.get_process_id())

func _lista() -> Dictionary:
	var f := File.new()
	if f.open(base.plus_file("lista.json"), File.READ) != OK:
		return {}
	var d = parse_json(f.get_as_text())
	f.close()
	return d if d is Dictionary else {}

func _tileset(ts: TileSet) -> void:
	for id in ts.get_tiles_ids():
		var t = ts.tile_get_texture(id)
		if t != null:
			mosaicos[t.resource_path] = true
			if t is AtlasTexture and t.atlas != null:
				mosaicos[t.atlas.resource_path] = true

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
	var d := Directory.new()
	if d.open(carpeta) != OK:
		return
	d.list_dir_begin(true, true)
	var n := d.get_next()
	while n != "":
		var ruta := carpeta.plus_file(n)
		if d.current_is_dir():
			if n != "rex_hd" and n != "addons":
				_leer(ruta)
		else:
			var suelto := n.trim_suffix(".remap").get_extension()
			if suelto in ["tscn", "scn", "tres", "res"]:
				_mirar_recurso(ruta.trim_suffix(".remap"))
			elif n.ends_with(".import"):
				_sacar(ruta.trim_suffix(".import"))
		n = d.get_next()

func _sacar(ruta: String) -> void:
	var t = load(ruta) as StreamTexture
	if t == null:
		return
	var im: Image = t.get_data()
	# Las comprimidas para la gráfica son de modelos 3D: se dejan.
	if im == null or im.is_compressed():
		return
	var destino := base.plus_file("originales").plus_file(ruta.trim_prefix("res://") + ".png")
	Directory.new().make_dir_recursive(destino.get_base_dir())
	if im.save_png(destino) == OK:
		hallado[ruta] = {"w": t.get_width(), "h": t.get_height(), "mip": im.has_mipmaps(), "banderas": t.flags}
