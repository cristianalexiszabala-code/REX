# REX: traductor para juegos de Godot 4. Lo carga override.cfg; «Deshacer» en REX lo quita. CAZU
# Las etiquetas y botones de Godot ya pasan su texto por tr(): REX añade un idioma con la traducción
# y no toca la lógica del juego. Lo que falte se anota en rex_textos.json y, con REX abierto, se
# traduce en el momento.
extends Node

const POR_CUADRO := 40
const TOPE := 1500
var base := OS.get_executable_path().get_base_dir()
var destino := "es"
var origen := "en"
var url := ""
var textos := {}
var claves := {}
var nuevos := {}
var sucio := false
var idioma := Translation.new()
var numeros := {}
var patrones := []
var nodos := []
var cursor := 0
var previo := {}
var pedidos := {}
var cola := []
var libres := []
var digitos := RegEx.create_from_string("\\d+")
var reloj := 0.0

func _ready() -> void:
	process_mode = Node.PROCESS_MODE_ALWAYS
	process_priority = 1000
	var d = _json(base.path_join("rex_traduccion.json"))
	if d is Dictionary:
		destino = str(d.get("destino", destino))
		origen = str(d.get("origen", origen))
		url = str(d.get("url", ""))
		textos = d.get("textos", {})
		claves = d.get("claves", {})
	var antes = _json(base.path_join("rex_textos.json"))
	if antes is Dictionary:
		for t in antes.get("textos", []):
			nuevos[t] = true
		for k in antes.get("claves", {}):
			if not claves.has(k):
				claves[k] = antes["claves"][k]
	if OS.get_environment("REX_LEER") != "":
		_leer_todo()
		OS.kill(OS.get_process_id())
		return
	idioma.locale = destino
	for o in textos:
		_poner(o, textos[o])
	for k in claves:
		if textos.has(claves[k]):
			idioma.add_message(k, textos[claves[k]])
	TranslationServer.add_translation(idioma)
	TranslationServer.set_locale(destino)
	get_tree().node_added.connect(_nodo)
	_recorrer(get_tree().root)
	if url != "":
		for i in 3:
			var h := HTTPRequest.new()
			h.timeout = 40.0
			add_child(h)
			libres.append(h)

func _json(ruta: String):
	if not FileAccess.file_exists(ruta):
		return null
	return JSON.parse_string(FileAccess.get_file_as_string(ruta))

func _poner(o: String, t: String) -> void:
	idioma.add_message(o, t)
	if digitos.search(o) != null:
		numeros[digitos.sub(o, "#", true)] = t
	if ("%s" in o or "%d" in o or "{" in o) and patrones.size() < 800:
		patrones.append([o, t, null])

func _nodo(n: Node) -> void:
	if (n is Label or n is RichTextLabel or n is Button or n is Label3D or n is LinkButton) and not is_ancestor_of(n):
		nodos.append(n)

func _recorrer(n: Node) -> void:
	_nodo(n)
	for h in n.get_children(true):
		_recorrer(h)

func _process(dt: float) -> void:
	reloj += dt
	if reloj > 3.0:
		reloj = 0.0
		if TranslationServer.get_locale() != destino:
			TranslationServer.set_locale(destino)
		_guardar()
	for i in mini(POR_CUADRO, nodos.size()):
		if nodos.is_empty():
			break
		cursor = (cursor + 1) % nodos.size()
		var n = nodos[cursor]
		if not is_instance_valid(n):
			nodos[cursor] = nodos[-1]
			nodos.pop_back()
			continue
		if n.is_inside_tree() and n.is_visible_in_tree():
			_mirar(n)
	while not cola.is_empty() and not libres.is_empty():
		_pedir(libres.pop_back(), cola.pop_front())

func _mirar(n) -> void:
	var t: String = n.text
	# RichTextLabel escrito con append_text: «text» queda vacío.
	var suelto: bool = t == "" and n is RichTextLabel
	if suelto:
		t = n.get_parsed_text()
	if t.strip_edges() == "" or t.length() > TOPE:
		return
	var id: int = n.get_instance_id()
	var p = previo.get(id)
	if p == null or p[0] != t:
		previo[id] = [t, Time.get_ticks_msec(), false]
		return
	if p[2]:
		if "visible_characters" in n and n.visible_characters >= p[3]:
			n.visible_characters = -1
		return
	# Un texto que se va escribiendo letra a letra cambia seguido: se espera a que esté quieto.
	if Time.get_ticks_msec() - p[1] < 500:
		return
	p[2] = true
	p.append(n.get_parsed_text().length() if n is RichTextLabel else t.length())
	var o := _original(t)
	if not textos.has(o) and not _aproximar(o):
		_falta(o)
	if textos.has(o):
		if suelto:
			n.text = textos[o]
			previo[id] = [textos[o], 0, true, 1 << 30]
		elif o != t and idioma.get_message(t) == &"":
			idioma.add_message(t, textos[o])
			n.notification(NOTIFICATION_TRANSLATION_CHANGED)

# Si el juego usa claves («MENU_START»), el texto de verdad está en su propia traducción.
func _original(t: String) -> String:
	if textos.has(t):
		return t
	if claves.has(t):
		return claves[t]
	var mejor := ""
	for l in TranslationServer.get_loaded_locales():
		var x: Translation = TranslationServer.get_translation_object(l)
		if x == null or x == idioma or l.begins_with(destino):
			continue
		var m := str(x.get_message(t))
		if m != "" and (mejor == "" or l.begins_with(origen)):
			mejor = m
	if mejor == "":
		return t
	claves[t] = mejor
	sucio = true
	return mejor

# «HP: 35» sirve para «HP: 12», y «Found %s!» para «Found Sword!».
func _aproximar(o: String) -> bool:
	var plantilla = numeros.get(digitos.sub(o, "#", true))
	if plantilla != null:
		var ns := digitos.search_all(o)
		var hay := digitos.search_all(plantilla)
		if ns.size() == hay.size():
			var r: String = plantilla
			for i in range(hay.size() - 1, -1, -1):
				r = r.substr(0, hay[i].get_start()) + ns[i].get_string() + r.substr(hay[i].get_end())
			_llega(o, r, false)
			return true
	for p in patrones:
		if p[2] == null:
			p[2] = _patron(p[0])
		var m: RegExMatch = p[2].search(o)
		if m != null:
			var r := ""
			var i := 1
			var resto: String = p[1]
			var hueco := RegEx.create_from_string("%[sd]|\\{[^}]*\\}")
			var h := hueco.search(resto)
			while h != null:
				var v := m.get_string(i) if i <= m.get_group_count() else ""
				r += resto.substr(0, h.get_start()) + str(textos.get(v, v))
				resto = resto.substr(h.get_end())
				i += 1
				h = hueco.search(resto)
			_llega(o, r + resto, false)
			return true
	return false

func _patron(o: String) -> RegEx:
	var s := RegEx.create_from_string("([\\\\^$.|?*+()\\[\\]{}])").sub(o, "\\$1", true)
	s = RegEx.create_from_string("%[sd]|\\\\\\{.*?\\\\\\}").sub(s, "(.+?)", true)
	return RegEx.create_from_string("^" + s + "$")

func _falta(o: String) -> void:
	var letras := false
	for c in o:
		if c.to_lower() != c.to_upper() or c.unicode_at(0) > 0x2E7F:
			letras = true
			break
	if not letras:
		return
	if not nuevos.has(o):
		nuevos[o] = true
		sucio = true
	if url != "" and not pedidos.has(o) and cola.size() < 60:
		pedidos[o] = true
		cola.append(o)

func _pedir(h: HTTPRequest, o: String) -> void:
	if h.request(url + o.uri_encode()) == OK:
		var r = await h.request_completed
		if r[0] == HTTPRequest.RESULT_SUCCESS and r[1] == 200:
			_llega(o, r[3].get_string_from_utf8(), true)
	libres.append(h)

func _llega(o: String, t: String, nueva: bool) -> void:
	if t == "" or t == o:
		return
	textos[o] = t
	idioma.add_message(o, t)
	if nueva and digitos.search(o) != null:
		numeros[digitos.sub(o, "#", true)] = t
	for k in claves:
		if claves[k] == o:
			idioma.add_message(k, t)
	for n in nodos:
		if is_instance_valid(n) and n.is_inside_tree():
			if n.text == o or claves.get(n.text) == o:
				n.notification(NOTIFICATION_TRANSLATION_CHANGED)
			elif n is RichTextLabel and n.text == "":
				previo.erase(n.get_instance_id())

func _guardar() -> void:
	if not sucio:
		return
	sucio = false
	var f := FileAccess.open(base.path_join("rex_textos.json"), FileAccess.WRITE)
	if f != null:
		f.store_string(JSON.stringify({"textos": nuevos.keys(), "claves": claves}))

func _notification(q: int) -> void:
	if q == NOTIFICATION_WM_CLOSE_REQUEST or q == NOTIFICATION_EXIT_TREE:
		_guardar()

# ---- Leer el juego entero sin jugarlo (REX lo abre sin ventana con REX_LEER) ----

const CAMPOS := ["text", "bbcode_text", "placeholder_text", "tooltip_text", "hint_tooltip", "title", "dialog_text", "ok_button_text", "cancel_button_text"]
var clave_texto := RegEx.create_from_string("(?i)text|name|title|desc|dialog|line|message|label|caption|quest|hint|tooltip|option|choice|answer|lore")

func _leer_todo() -> void:
	var rutas := []
	_listar("res://", rutas)
	for l in TranslationServer.get_loaded_locales():
		var x: Translation = TranslationServer.get_translation_object(l)
		if x != null and l.begins_with(origen):
			_de_idioma(x)
	var hechos := 0
	for r in rutas:
		# Se va guardando: si un archivo raro cierra el juego, lo leído hasta ahí sirve.
		hechos += 1
		if hechos % 100 == 0:
			sucio = true
			_guardar()
		match r.get_extension().to_lower():
			"tscn", "scn":
				_de_escena(ResourceLoader.load(r, "", ResourceLoader.CACHE_MODE_IGNORE))
			"tres", "res":
				_de_recurso(ResourceLoader.load(r, "", ResourceLoader.CACHE_MODE_IGNORE), 0)
			"gd":
				_de_guion(FileAccess.get_file_as_string(r))
			"gdc":
				_de_compilado(FileAccess.get_file_as_bytes(r))
			"json":
				_de_valor(JSON.parse_string(FileAccess.get_file_as_string(r)), "", 0)
			"dtl", "dialogue", "txt", "ink", "yarn":
				for l in FileAccess.get_file_as_string(r).split("\n"):
					_anotar(l, true)
	sucio = true
	_guardar()

func _listar(dir: String, v: Array) -> void:
	for a in DirAccess.get_files_at(dir):
		# En el juego exportado los nombres llevan .remap; load() entiende el nombre original.
		var n := a.trim_suffix(".remap")
		if not v.has(dir.path_join(n)):
			v.append(dir.path_join(n))
	for d in DirAccess.get_directories_at(dir):
		if d != "REX_original" and d != ".godot":
			_listar(dir.path_join(d), v)

func _anotar(t, frase := false) -> void:
	var s := str(t)
	if s.strip_edges() == "" or s.length() > TOPE or (frase and not " " in s.strip_edges() and s.to_ascii_buffer().size() == s.to_utf8_buffer().size()):
		return
	var o := _original(s)
	if o.to_lower() != o.to_upper() or o.to_utf8_buffer().size() > o.length():
		nuevos[o] = true

func _de_idioma(x: Translation) -> void:
	# Las traducciones comprimidas del juego no guardan las claves, solo los textos.
	if x is OptimizedTranslation and x.has_method("get_translated_message_list"):
		for m in x.get_translated_message_list():
			if str(m) != "":
				nuevos[str(m)] = true
	for k in x.get_message_list():
		var m := str(x.get_message(k))
		if m != "":
			claves[str(k)] = m
			nuevos[m] = true

func _de_escena(e) -> void:
	if not e is PackedScene:
		return
	var s: SceneState = e.get_state()
	for i in s.get_node_count():
		for j in s.get_node_property_count(i):
			var n := str(s.get_node_property_name(i, j))
			var v = s.get_node_property_value(i, j)
			if v is String and (n in CAMPOS or n.ends_with("/text") or n.ends_with("/title")):
				_anotar(v)
			elif v is Array or v is PackedStringArray or v is Dictionary or v is String:
				_de_valor(v, n, 0)

func _de_recurso(r, nivel: int) -> void:
	if not r is Resource or nivel > 4 or r is Script or r is Texture or r is Mesh or r is Theme or r is Font or r is AudioStream or r is Animation:
		return
	if r is PackedScene:
		return _de_escena(r)
	if r is Translation:
		if r.locale.begins_with(origen):
			_de_idioma(r)
		return
	for p in r.get_property_list():
		if p.usage & PROPERTY_USAGE_STORAGE and not p.name in ["resource_name", "resource_path", "script"]:
			_de_valor(r.get(p.name), p.name, nivel + 1)

func _de_valor(v, nombre: String, nivel: int) -> void:
	if nivel > 8:
		return
	if v is String:
		if clave_texto.search(nombre) != null:
			_anotar(v, not nombre.to_lower() in ["text", "name", "title", "display_name", "label"])
	elif v is Array or v is PackedStringArray:
		for x in v:
			_de_valor(x, nombre, nivel + 1)
	elif v is Dictionary:
		for k in v:
			_de_valor(v[k], str(k), nivel + 1)
	elif v is Resource:
		_de_recurso(v, nivel + 1)

func _literal(s: String) -> void:
	if " " in s.strip_edges() or s.to_utf8_buffer().size() > s.length():
		if not s.begins_with("res://") and not s.begins_with("user://"):
			_anotar(s)

func _de_guion(t: String) -> void:
	for m in RegEx.create_from_string("\"\"\"([\\s\\S]*?)\"\"\"|\"((?:[^\"\\\\\\n]|\\\\.)*)\"|'((?:[^'\\\\\\n]|\\\\.)*)'").search_all(t):
		_literal((m.get_string(1) + m.get_string(2) + m.get_string(3)).c_unescape())

func _tras_nombres(c: PackedByteArray, p: int) -> int:
	for i in c.decode_u32(0):
		if p + 8 > c.size():
			return -1
		var largo := c.decode_u32(p)
		if largo == 0 or largo > 400 or p + 4 + largo * 4 > c.size():
			return -1
		# Cada letra va en 4 bytes disimulados con 0xB6.
		if c[p + 7] != 0xB6:
			return -1
		p += 4 + largo * 4
	return p

# Guion compilado (.gdc): los textos están en su tabla de constantes.
func _de_compilado(b: PackedByteArray) -> void:
	if b.size() < 16 or b.slice(0, 4).get_string_from_ascii() != "GDSC":
		return
	var tam := b.decode_u32(8)
	var c := b.slice(12)
	if tam > 0:
		c = c.decompress(tam, FileAccess.COMPRESSION_ZSTD)
	if c.size() < 20:
		return
	# La cabecera mide 20 bytes en Godot 4.3 y 16 desde la 4.4.
	var p := _tras_nombres(c, 16)
	if p < 0:
		p = _tras_nombres(c, 20)
	if p < 0:
		return
	var n := c.decode_u32(4)
	for i in n:
		if p + 8 > c.size():
			return
		var v = bytes_to_var(c.slice(p))
		if v is String:
			_literal(v)
		var t := var_to_bytes(v).size()
		if t <= 0:
			return
		p += t
