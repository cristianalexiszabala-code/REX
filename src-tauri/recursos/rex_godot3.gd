# REX: traductor para juegos de Godot 3. Lo carga override.cfg; «Deshacer» en REX lo quita. CAZU
# Es el mismo trabajo que rex_godot4.gd con las funciones de Godot 3. Aquí RichTextLabel no pasa
# su texto por tr(), así que se cambia directo.
extends Node

const POR_CUADRO = 40
const TOPE = 1500
var base = OS.get_executable_path().get_base_dir()
var destino = "es"
var origen = "en"
var url = ""
var textos = {}
var claves = {}
var nuevos = {}
var sucio = false
var idioma = Translation.new()
var idiomas = []
var numeros = {}
var patrones = []
var nodos = []
var cursor = 0
var previo = {}
var pedidos = {}
var cola = []
var libres = []
var digitos = _regex("\\d+")
var hueco = _regex("%[sd]|\\{[^}]*\\}")
var reloj = 0.0

func _regex(p):
	var r = RegEx.new()
	r.compile(p)
	return r

func _ready():
	pause_mode = Node.PAUSE_MODE_PROCESS
	process_priority = 1000
	var d = _json(base.plus_file("rex_traduccion.json"))
	if d is Dictionary:
		destino = str(d.get("destino", destino))
		origen = str(d.get("origen", origen))
		url = str(d.get("url", ""))
		textos = d.get("textos", {})
		claves = d.get("claves", {})
	if ProjectSettings.has_setting("locale/translations"):
		for r in ProjectSettings.get_setting("locale/translations"):
			var x = load(r)
			if x is Translation and not x.locale.begins_with(destino):
				if x.locale.begins_with(origen):
					idiomas.push_front(x)
				else:
					idiomas.append(x)
	var antes = _json(base.plus_file("rex_textos.json"))
	if antes is Dictionary:
		for t in antes.get("textos", []):
			nuevos[t] = true
		var c = antes.get("claves", {})
		for k in c:
			if not claves.has(k):
				claves[k] = c[k]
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
	get_tree().connect("node_added", self, "_nodo")
	_recorrer(get_tree().root)
	if url != "":
		for i in range(3):
			var h = HTTPRequest.new()
			h.timeout = 40
			add_child(h)
			libres.append(h)

func _leer(ruta):
	var f = File.new()
	if f.open(ruta, File.READ) != OK:
		return PoolByteArray()
	var b = f.get_buffer(f.get_len())
	f.close()
	return b

func _json(ruta):
	return parse_json(_texto(ruta)) if File.new().file_exists(ruta) else null

func _texto(ruta):
	return _leer(ruta).get_string_from_utf8()

func _poner(o, t):
	idioma.add_message(o, t)
	if digitos.search(o) != null:
		numeros[digitos.sub(o, "#", true)] = t
	if ("%s" in o or "%d" in o or "{" in o) and patrones.size() < 800:
		patrones.append([o, t, null])

func _nodo(n):
	if (n is Label or n is RichTextLabel or n is Button or n is LinkButton) and not is_a_parent_of(n):
		nodos.append(n)

func _recorrer(n):
	_nodo(n)
	for h in n.get_children():
		_recorrer(h)

func _process(dt):
	reloj += dt
	if reloj > 3.0:
		reloj = 0.0
		if TranslationServer.get_locale() != destino:
			TranslationServer.set_locale(destino)
		_guardar()
	for _i in range(min(POR_CUADRO, nodos.size())):
		if nodos.empty():
			break
		cursor = (cursor + 1) % nodos.size()
		var n = nodos[cursor]
		if not is_instance_valid(n):
			nodos[cursor] = nodos.back()
			nodos.pop_back()
			continue
		if n.is_inside_tree() and n.is_visible_in_tree():
			_mirar(n)
	while not cola.empty() and not libres.empty():
		_pedir(libres.pop_back(), cola.pop_front())

func _campo(n):
	return "bbcode_text" if n is RichTextLabel and n.bbcode_enabled and n.bbcode_text != "" else "text"

func _mirar(n):
	var campo = _campo(n)
	var t = n.get(campo)
	if t.strip_edges() == "" or t.length() > TOPE:
		return
	var id = n.get_instance_id()
	var p = previo.get(id)
	if p == null or p[0] != t:
		previo[id] = [t, OS.get_ticks_msec(), false, 0]
		return
	if p[2]:
		if "visible_characters" in n and n.visible_characters >= p[3]:
			n.visible_characters = -1
		return
	# Un texto que se va escribiendo letra a letra cambia seguido: se espera a que esté quieto.
	if OS.get_ticks_msec() - p[1] < 500:
		return
	p[2] = true
	p[3] = n.text.length()
	var o = _original(t)
	if not textos.has(o) and not _aproximar(o):
		_falta(o)
	if textos.has(o):
		_cambiar(n, campo, t, textos[o])

func _cambiar(n, campo, t, r):
	if n is RichTextLabel:
		if t != r:
			n.set(campo, r)
			previo[n.get_instance_id()] = [n.get(campo), 0, true, 1 << 30]
			textos[n.get(campo)] = n.get(campo)
	else:
		if str(idioma.get_message(t)) == "":
			idioma.add_message(t, r)
		n.notification(NOTIFICATION_TRANSLATION_CHANGED)

# Si el juego usa claves («MENU_START»), el texto de verdad está en su propia traducción.
func _original(t):
	if textos.has(t):
		return t
	if claves.has(t):
		return claves[t]
	for x in idiomas:
		var m = str(x.get_message(t))
		if m != "":
			claves[t] = m
			sucio = true
			return m
	return t

# «HP: 35» sirve para «HP: 12», y «Found %s!» para «Found Sword!».
func _aproximar(o):
	var plantilla = numeros.get(digitos.sub(o, "#", true))
	if plantilla != null:
		var ns = digitos.search_all(o)
		var hay = digitos.search_all(plantilla)
		if ns.size() == hay.size():
			var r = plantilla
			for i in range(hay.size() - 1, -1, -1):
				r = r.substr(0, hay[i].get_start()) + ns[i].get_string() + r.substr(hay[i].get_end())
			_llega(o, r, false)
			return true
	for p in patrones:
		if p[2] == null:
			p[2] = _patron(p[0])
		var m = p[2].search(o)
		if m != null:
			var r = ""
			var i = 1
			var resto = p[1]
			var h = hueco.search(resto)
			while h != null:
				var v = m.get_string(i) if i <= m.get_group_count() else ""
				r += resto.substr(0, h.get_start()) + str(textos.get(v, v))
				resto = resto.substr(h.get_end())
				i += 1
				h = hueco.search(resto)
			_llega(o, r + resto, false)
			return true
	return false

func _patron(o):
	var s = _regex("([\\\\^$.|?*+()\\[\\]{}])").sub(o, "\\$1", true)
	return _regex("^" + _regex("%[sd]|\\\\\\{.*?\\\\\\}").sub(s, "(.+?)", true) + "$")

func _letras(o):
	for c in o:
		if c.to_lower() != c.to_upper() or c.to_utf8().size() > 2:
			return true
	return false

func _falta(o):
	if not _letras(o):
		return
	if not nuevos.has(o):
		nuevos[o] = true
		sucio = true
	if url != "" and not pedidos.has(o) and cola.size() < 60:
		pedidos[o] = true
		cola.append(o)

func _pedir(h, o):
	if h.request(url + o.percent_encode()) == OK:
		var r = yield(h, "request_completed")
		if r[0] == HTTPRequest.RESULT_SUCCESS and r[1] == 200:
			_llega(o, r[3].get_string_from_utf8(), true)
	libres.append(h)

func _llega(o, t, nueva):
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
			var campo = _campo(n)
			var v = n.get(campo)
			if v == o or claves.get(v) == o:
				_cambiar(n, campo, v, t)

func _guardar():
	if not sucio:
		return
	sucio = false
	var f = File.new()
	if f.open(base.plus_file("rex_textos.json"), File.WRITE) == OK:
		f.store_string(to_json({"textos": nuevos.keys(), "claves": claves}))
		f.close()

func _notification(q):
	if q == MainLoop.NOTIFICATION_WM_QUIT_REQUEST or q == NOTIFICATION_EXIT_TREE:
		_guardar()

# ---- Leer el juego entero sin jugarlo (REX lo abre sin ventana con REX_LEER) ----

const CAMPOS = ["text", "bbcode_text", "placeholder_text", "tooltip_text", "hint_tooltip", "window_title", "dialog_text"]
var clave_texto = _regex("(?i)text|name|title|desc|dialog|line|message|label|caption|quest|hint|tooltip|option|choice|answer|lore")
var literales = _regex("\"\"\"([\\s\\S]*?)\"\"\"|\"((?:[^\"\\\\\\n]|\\\\.)*)\"|'((?:[^'\\\\\\n]|\\\\.)*)'")

func _leer_todo():
	var rutas = []
	_listar("res://", rutas)
	for x in idiomas:
		if x.locale.begins_with(origen):
			for k in x.get_message_list():
				var m = str(x.get_message(k))
				if m != "":
					claves[str(k)] = m
					nuevos[m] = true
	var hechos = 0
	for r in rutas:
		# Se va guardando: si un archivo raro cierra el juego, lo leído hasta ahí sirve.
		hechos += 1
		if hechos % 100 == 0:
			sucio = true
			_guardar()
		match r.get_extension().to_lower():
			"tscn", "scn":
				_de_escena(ResourceLoader.load(r, "", true))
			"tres", "res":
				_de_recurso(ResourceLoader.load(r, "", true), 0)
			"gd":
				_de_guion(_texto(r))
			"gdc":
				_de_compilado(_leer(r))
			"json":
				_de_valor(parse_json(_texto(r)), "", 0)
			"dtl", "dialogue", "txt", "ink", "yarn":
				for l in _texto(r).split("\n"):
					_anotar(l, true)
	sucio = true
	_guardar()

func _listar(dir, v):
	var d = Directory.new()
	if d.open(dir) != OK:
		return
	d.list_dir_begin(true, false)
	var a = d.get_next()
	while a != "":
		var ruta = dir.plus_file(a)
		if d.current_is_dir():
			if a != "REX_original" and a != ".import":
				_listar(ruta, v)
		else:
			# En el juego exportado los nombres llevan .remap; load() entiende el nombre original.
			ruta = ruta.trim_suffix(".remap")
			if not v.has(ruta):
				v.append(ruta)
		a = d.get_next()

func _anotar(t, frase = false):
	var s = str(t)
	if s.strip_edges() == "" or s.length() > TOPE or (frase and not " " in s.strip_edges() and s.to_utf8().size() == s.length()):
		return
	var o = _original(s)
	if _letras(o):
		nuevos[o] = true

func _de_escena(e):
	if not e is PackedScene:
		return
	var s = e.get_state()
	for i in range(s.get_node_count()):
		for j in range(s.get_node_property_count(i)):
			var n = str(s.get_node_property_name(i, j))
			var v = s.get_node_property_value(i, j)
			if v is String and (n in CAMPOS or n.ends_with("/text") or n.ends_with("/title")):
				_anotar(v)
			elif v is Array or v is PoolStringArray or v is Dictionary or v is String:
				_de_valor(v, n, 0)

func _de_recurso(r, nivel):
	if not r is Resource or nivel > 4 or r is Script or r is Texture or r is Mesh or r is Theme or r is Font or r is AudioStream or r is Animation or r is Translation:
		return
	if r is PackedScene:
		_de_escena(r)
		return
	for p in r.get_property_list():
		if p.usage & PROPERTY_USAGE_STORAGE and not p.name in ["resource_name", "resource_path", "script"]:
			_de_valor(r.get(p.name), p.name, nivel + 1)

func _de_valor(v, nombre, nivel):
	if nivel > 8:
		return
	if v is String:
		if clave_texto.search(nombre) != null:
			_anotar(v, not nombre.to_lower() in ["text", "name", "title", "display_name", "label"])
	elif v is Array or v is PoolStringArray:
		for x in v:
			_de_valor(x, nombre, nivel + 1)
	elif v is Dictionary:
		for k in v:
			_de_valor(v[k], str(k), nivel + 1)
	elif v is Resource:
		_de_recurso(v, nivel + 1)

func _literal(s):
	if (" " in s.strip_edges() or s.to_utf8().size() > s.length()) and not s.begins_with("res://") and not s.begins_with("user://"):
		_anotar(s)

func _de_guion(t):
	for m in literales.search_all(t):
		_literal((m.get_string(1) + m.get_string(2) + m.get_string(3)).c_unescape())

func _u32(b, p):
	return b[p] | b[p + 1] << 8 | b[p + 2] << 16 | b[p + 3] << 24

# Guion compilado (.gdc): los textos están en su tabla de constantes.
func _de_compilado(b):
	if b.size() < 28 or b.subarray(0, 3).get_string_from_ascii() != "GDSC":
		return
	var ids = _u32(b, 8)
	var n = _u32(b, 12)
	var p = 24
	for _i in range(ids):
		if p + 4 > b.size():
			return
		p += 4 + _u32(b, p)
	for _i in range(n):
		if p + 8 > b.size():
			return
		var v = bytes2var(b.subarray(p, b.size() - 1))
		if v is String:
			_literal(v)
		p += var2bytes(v).size()
