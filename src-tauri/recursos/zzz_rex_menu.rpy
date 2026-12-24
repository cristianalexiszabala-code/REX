# Menú de trucos de REX para Ren'Py. Pulsa Insert (o F7) dentro del juego.
# Lo instala y lo quita REX (botón «Quitar menú»). No cambia ningún otro archivo del juego.
# Autor: CAZU · v2 (estable). Funciona en Ren'Py 6.99.12 o más nuevo (Python 2 y 3).
# Reglas para que nunca cierre el juego: todo va dentro de try/except y lo que no
# existe en versiones viejas de Ren'Py se comprueba antes de usarlo.

init -10 python:
    import math as _rex_math
    import json as _rex_json
    import collections as _rex_col

    # Lo elegido en REX, en Ajustes: REX lo escribe aquí al instalar y al cambiarlo.
    try:
        _REX_AJ = _rex_json.loads('{}')
    except Exception:
        _REX_AJ = {}
    _REX_X = {"izq": 0.02, "der": 0.98}.get(_REX_AJ.get("posicion"), 0.5)
    _REX_FONDO = "#151228%02x" % int(255 * _REX_AJ.get("opacidad", 95) / 100)
    _REX_TECLA = str(_REX_AJ.get("tecla", {}).get("n", "Insert"))

    # Palabras para reconocer los valores por su nombre (las pone REX).
    try:
        _REX_PAL = _rex_json.loads('[]')
    except Exception:
        _REX_PAL = []

    def _rex_t(n):
        # Medidas pensadas para 1280x720: se ajustan a la resolución del juego y al tamaño elegido,
        # sin que el menú llegue a ser más grande que la pantalla.
        e = min(config.screen_height / 720.0, config.screen_width / 960.0) * _REX_AJ.get("tamano", 100) / 100.0
        return max(1, int(n * min(e, config.screen_height / 640.0, config.screen_width / 830.0)))

    def _rex_favoritos():
        try:
            return list(persistent._rex_favoritos or [])
        except Exception:
            return []

    def _rex_favorito(k):
        try:
            f = _rex_favoritos()
            if k in f:
                f.remove(k)
            else:
                f.append(k)
            persistent._rex_favoritos = f
        except Exception as e:
            renpy.notify("REX: no se pudo guardar el favorito (%s)" % e)
        _REX_CACHE["clave"] = None
        renpy.restart_interaction()

    _REX_FUERA = set(["main_menu", "_window", "suppress_overlay", "save_name", "default_transition", "mouse_visible", "nvl_variant", "PY2"])
    # Lo del menú va en colecciones que Ren'Py no guarda en la partida ni deshace al retroceder.
    _REX_CACHE = _rex_col.OrderedDict([("clave", None), ("lista", [])])
    _REX_EST = _rex_col.OrderedDict([("cambios", 0), ("pest", "partida"), ("foto", None), ("diff", []), ("elegir", True)])
    _REX_FIJOS = _rex_col.OrderedDict()
    _REX_DESHACER = _rex_col.deque(maxlen=20)
    _REX_LIMITE = 3000

    def _rex_es_numero(v):
        if isinstance(v, bool):
            return True
        try:
            numeros = (int, float, long)  # Python 2
        except NameError:
            numeros = (int, float)  # Python 3
        return isinstance(v, numeros) and not (isinstance(v, float) and (_rex_math.isnan(v) or _rex_math.isinf(v)))

    def _rex_es_texto(v):
        try:
            return isinstance(v, basestring)  # Python 2
        except NameError:
            return isinstance(v, str)

    def _rex_s(v):
        try:
            return u"%s" % (v,)
        except Exception:
            return u"?"

    def _rex_ver(v):
        if v is True:
            return u"Sí"
        if v is False:
            return u"No"
        t = _rex_s(v)
        return t if len(t) <= 24 else t[:23] + u"…"

    def _rex_txt(t):
        # Los nombres del juego pueden traer [ o {, que Ren'Py leería como órdenes.
        return _rex_s(t).replace(u"[", u"[[").replace(u"{", u"{{")

    def _rex_palabras(n):
        t, previa = [], u""
        for c in _rex_s(n):
            if not c.isalnum():
                c = u" "
            elif c.isupper() and (previa.islower() or previa.isdigit()):
                t.append(u" ")
            previa = c
            t.append(c.lower())
        t = u"".join(t)
        for de, a in ((u"áàâãä", u"a"), (u"éèêë", u"e"), (u"íìîï", u"i"), (u"óòôõö", u"o"), (u"úùûü", u"u"), (u"ñ", u"n"), (u"ç", u"c")):
            for c in de:
                t = t.replace(c, a)
        return t.split()

    def _rex_categoria(nombre):
        # (orden, nombre sencillo, es común) o None. «goldCost» no es tu dinero: no es común.
        p = _rex_palabras(nombre)
        junto = u"".join(p)
        ruido = any(c[0] == u"" and any(w in c[3] for w in p) for c in _REX_PAL)
        for i, c in enumerate(_REX_PAL):
            if c[0] and (any(d in junto for d in c[2]) or any(w in c[3] for w in p)):
                return (i, c[1], not ruido)
        return None

    def _rex_del_juego(o):
        try:
            m = type(o).__module__ or ""
            return (m == "store" or m.startswith("store.")) and not callable(o) and not isinstance(o, renpy.Displayable) and hasattr(o, "__dict__")
        except Exception:
            return False

    def _rex_hijos(v):
        try:
            if isinstance(v, dict):
                return [(("d", k), k) for k in sorted(v.keys(), key=_rex_s) if not _rex_s(k).startswith("_")]
            if isinstance(v, list):
                return [(("l", i), i + 1) for i in range(len(v))]
            if _rex_del_juego(v):
                return [(("a", k), k) for k in sorted(v.__dict__.keys()) if not k.startswith("_")]
        except Exception:
            pass
        return []

    def _rex_leer(ruta):
        import renpy.store as s
        v = None
        for tipo, k in ruta:
            if tipo == "v":
                v = getattr(s, k)
            elif tipo == "p":
                v = getattr(persistent, k)
            elif tipo == "a":
                v = getattr(v, k)
            else:
                v = v[k]
        return v

    def _rex_escribir(ruta, valor):
        import renpy.store as s
        tipo, k = ruta[-1]
        if tipo == "v":
            setattr(s, k, valor)
        elif tipo == "p":
            setattr(persistent, k, valor)
            if hasattr(renpy, "save_persistent"):
                renpy.save_persistent()
        else:
            padre = _rex_leer(ruta[:-1])
            if tipo == "a":
                setattr(padre, k, valor)
            else:
                padre[k] = valor
        # Al cargar, Ren'Py vuelve al inicio del último diálogo: sin esto el cambio se perdería.
        if tipo != "p" and hasattr(renpy, "retain_after_load"):
            renpy.retain_after_load()

    def _rex_todo(pest):
        # [(ruta, nombre)] de todos los valores que se pueden cambiar, hasta 3 niveles.
        res, vistos = [], set()

        def mirar(ruta, nombre, v, nivel):
            if len(res) >= _REX_LIMITE:
                return
            if _rex_es_numero(v) or (_rex_es_texto(v) and len(v) <= 40):
                res.append((ruta, nombre))
                return
            if nivel >= 3 or id(v) in vistos:
                return
            vistos.add(id(v))
            for paso, k in _rex_hijos(v):
                try:
                    mirar(ruta + (paso,), nombre + u" › " + _rex_s(k), _rex_leer(ruta + (paso,)), nivel + 1)
                except Exception:
                    pass
            vistos.discard(id(v))

        try:
            import renpy.store as s
            if pest == "siempre":
                for k in sorted(list(persistent.__dict__.keys())):
                    v = persistent.__dict__.get(k)
                    if not k.startswith("_") and _rex_es_numero(v):
                        res.append(((("p", k),), _rex_s(k)))
                return res
            for k in sorted(list(s.__dict__.keys())):
                if k.startswith("_") or k in _REX_FUERA or k.startswith("gui") or k.startswith("config") or k.startswith("rex_"):
                    continue
                try:
                    mirar((("v", k),), _rex_s(k), s.__dict__[k], 0)
                except Exception:
                    continue
        except Exception as e:
            renpy.notify("REX: no pude leer las variables (%s)" % e)
        return res

    def _rex_variables(filtro, pest):
        # Se calcula una vez por apertura o búsqueda: recorrerlo en cada redibujado daba tirones.
        if _REX_CACHE["clave"] == (filtro, pest):
            return _REX_CACHE["lista"]
        f = _rex_s(filtro).strip().lower()
        try:
            numero = float(f)
        except ValueError:
            numero = None
        res = []
        for ruta, nombre in _rex_todo(pest):
            if not f or f in nombre.lower():
                res.append((ruta, nombre))
            elif numero is not None:
                v = _rex_leer(ruta)
                if _rex_es_numero(v) and not isinstance(v, bool) and v == numero:
                    res.append((ruta, nombre))
        fav = _rex_favoritos() if _REX_AJ.get("favoritos", True) else []
        cats = dict((n, _rex_categoria(n)) for r, n in res)

        def orden(x):
            c = cats[x[1]]
            return (x[1] not in fav, c[0] if c and c[2] else 999, x[1])
        res.sort(key=orden)
        res = [(ruta, nombre, (cats[nombre] or (0, u""))[1]) for ruta, nombre in res[:300]]
        _REX_CACHE["clave"] = (filtro, pest)
        _REX_CACHE["lista"] = res
        return res

    def _rex_valor(ruta):
        try:
            return _rex_leer(ruta)
        except Exception:
            return None

    def _rex_cambiar(ruta, nombre, valor, apuntar=True):
        try:
            antes = _rex_leer(ruta)
            if antes == valor:
                return
            _rex_escribir(ruta, valor)
            quedo = _rex_leer(ruta)
            if quedo != valor:
                renpy.notify(u"El juego no lo aceptó: quedó en %s" % _rex_txt(_rex_ver(quedo)))
            if nombre in _REX_FIJOS:
                _REX_FIJOS[nombre] = (ruta, quedo)
            if apuntar:
                _REX_DESHACER.append((ruta, nombre, antes))
                if ruta[0][0] != "p":
                    _REX_EST["cambios"] += 1
        except Exception as e:
            renpy.notify(u"REX: no se pudo cambiar %s (%s)" % (_rex_txt(nombre), _rex_txt(e)))
        renpy.restart_interaction()

    def _rex_sumar(ruta, nombre, n):
        v = _rex_valor(ruta)
        if _rex_es_numero(v) and not isinstance(v, bool):
            _rex_cambiar(ruta, nombre, v + n)

    def _rex_alternar(ruta, nombre):
        _rex_cambiar(ruta, nombre, not _rex_valor(ruta))

    def _rex_poner(ruta, nombre, texto):
        # Respeta el tipo: entero sigue entero, decimal sigue decimal y el texto sigue texto.
        v = _rex_valor(ruta)
        try:
            if not _rex_es_texto(v):
                t = _rex_s(texto).strip().replace(u",", u".")
                n = float(t)
                if _rex_math.isnan(n) or _rex_math.isinf(n):
                    raise ValueError()
                if not isinstance(v, float):
                    n = int(t) if t.lstrip(u"-").isdigit() else int(n)
                texto = n
            _rex_cambiar(ruta, nombre, texto)
        except ValueError:
            renpy.notify("Escribe un número")

    def _rex_deshacer():
        if not _REX_DESHACER:
            renpy.notify("Nada que deshacer")
            return
        ruta, nombre, antes = _REX_DESHACER.pop()
        _rex_cambiar(ruta, nombre, antes, False)
        if ruta[0][0] != "p" and _REX_EST["cambios"]:
            _REX_EST["cambios"] -= 1

    def _rex_fijar(ruta, nombre):
        if nombre in _REX_FIJOS:
            del _REX_FIJOS[nombre]
        else:
            _REX_FIJOS[nombre] = (ruta, _rex_valor(ruta))
        renpy.restart_interaction()

    def _rex_soltar():
        _REX_FIJOS.clear()
        renpy.restart_interaction()

    def _rex_olvidar(*args):
        _REX_FIJOS.clear()
        _REX_DESHACER.clear()
        _REX_EST["cambios"] = 0
        _REX_EST["foto"] = None
        _REX_EST["diff"] = []

    def _rex_en_titulo():
        import renpy.store as s
        return bool(getattr(s, "main_menu", False))

    def _rex_reaplicar(*args):
        try:
            if _rex_en_titulo():
                if _REX_FIJOS or _REX_DESHACER or _REX_EST["foto"] is not None:
                    _rex_olvidar()
                return
            for nombre, (ruta, valor) in list(_REX_FIJOS.items()):
                try:
                    actual = _rex_leer(ruta)
                    if actual != valor:
                        _rex_escribir(ruta, valor)
                except Exception:
                    pass
        except Exception:
            pass

    def _rex_foto():
        f = _rex_col.OrderedDict()
        for ruta, nombre in _rex_todo("partida"):
            f[nombre] = (ruta, _rex_valor(ruta))
        return f

    def _rex_cerrar():
        try:
            if not _rex_en_titulo():
                _REX_EST["foto"] = _rex_foto()
            renpy.hide_screen("rex_menu")
            renpy.restart_interaction()
        except Exception as e:
            renpy.notify("REX: %s" % _rex_txt(e))

    def _rex_abrir():
        antes = _REX_EST["foto"]
        _REX_EST["diff"] = []
        _REX_EST["elegir"] = True
        if antes is not None and not _rex_en_titulo():
            for nombre, (ruta, v) in _rex_foto().items():
                if nombre in antes and antes[nombre][1] != v:
                    _REX_EST["diff"].append((ruta, nombre, antes[nombre][1], v))
            del _REX_EST["diff"][60:]
        _REX_CACHE["clave"] = None
        renpy.show_screen("rex_menu")

    def _rex_pestana(p):
        _REX_EST["pest"] = p
        _REX_CACHE["clave"] = None
        renpy.restart_interaction()

    # La otra mitad del menú es la ventana de REX con las partidas guardadas. Se le avisa con un
    # archivo en la carpeta temporal; REX lo borra cuando lo atiende.
    def _rex_avisar(nombre):
        import os, tempfile, time
        f = os.path.join(tempfile.gettempdir(), nombre)
        with open(f, "w") as h:
            h.write(_rex_json.dumps({"dir": config.gamedir, "t": time.time()}))
        return f

    def _rex_partidas():
        import os, time
        try:
            f = _rex_avisar("rex_menu_abrir.json")
            for i in range(20):
                time.sleep(0.1)
                if not os.path.exists(f):
                    _rex_cerrar()
                    return
            os.remove(f)
            renpy.notify("REX no está abierto. Ábrelo y vuelve a pulsar aquí.")
        except Exception as e:
            renpy.notify("REX: no pude abrir las partidas (%s)" % _rex_txt(e))

    def _rex_elegir(si):
        _REX_EST["elegir"] = si
        renpy.restart_interaction()

    def _rex_abrir_cerrar():
        try:
            if renpy.get_screen("rex_menu"):
                _rex_cerrar()
            else:
                _rex_abrir()
                renpy.restart_interaction()
        except Exception as e:
            renpy.notify("REX: el menú no se pudo abrir (%s)" % e)

init 999 python:
    try:
        config.keymap["rex_menu"] = [str(_REX_AJ.get("tecla", {}).get("py", "K_INSERT")), "K_F7"]
        config.underlay.append(renpy.Keymap(rex_menu=_rex_abrir_cerrar))
        _rex_avisar("rex_menu_vivo.json")
    except Exception:
        pass
    try:
        for _rex_n in ("interact_callbacks", "start_interact_callbacks"):
            if hasattr(config, _rex_n):
                getattr(config, _rex_n).append(_rex_reaplicar)
                break
        if hasattr(config, "after_load_callbacks"):
            config.after_load_callbacks.append(_rex_olvidar)
        # Para saber cuándo el jugador guardó de verdad (el guardado automático no cuenta).
        _rex_guardar_juego = renpy.save

        def _rex_guardar(slot, *args, **kwargs):
            r = _rex_guardar_juego(slot, *args, **kwargs)
            if _REX_EST["cambios"] and not str(slot).startswith(("auto", "_")):
                _REX_EST["cambios"] = 0
                renpy.notify("Partida guardada con tus cambios")
            return r
        renpy.save = _rex_guardar
    except Exception:
        pass

    def rex_pista(*args):
        try:
            renpy.notify("REX: pulsa %s o F7 para abrir el menú de trucos" % _REX_TECLA)
        except Exception:
            pass
    # config.start_callbacks no existe en Ren'Py viejo: antes eso cerraba el juego al arrancar.
    if hasattr(config, "start_callbacks"):
        config.start_callbacks.append(rex_pista)

screen rex_menu():
    modal True
    zorder 1000
    default filtro = ""
    default editar = None
    default nuevo = ""
    key "K_ESCAPE" action Function(_rex_cerrar)
    add Solid("#0a0818b0")
    frame:
        xalign _REX_X yalign 0.5 xmaximum _rex_t(810) ymaximum _rex_t(620)
        background Solid(_REX_FONDO)
        padding (24, 18)
        vbox:
            spacing 6
            hbox:
                spacing 12
                text "REX · Trucos" size _rex_t(26) color "#b9b0ff"
                text "[_REX_TECLA], F7 o Esc para cerrar" size _rex_t(14) color "#ffffff88" yalign 0.5
                textbutton "Cerrar" action Function(_rex_cerrar) text_size _rex_t(16) yalign 0.5
            if _REX_EST["elegir"]:
                # Lo primero: con cuál de los dos menús trabajar.
                key "1" action Function(_rex_elegir, False)
                key "2" action Function(_rex_partidas)
                text "¿Con cuál menú quieres trabajar?" size _rex_t(22) color "#b9b0ff"
                null height _rex_t(8)
                textbutton "1 · En vivo" action Function(_rex_elegir, False) text_size _rex_t(24) text_color "#ffd166" text_hover_color "#ffffff"
                text "Cambias las cosas mientras juegas y las ves al momento: dinero, afecto, días. Al terminar, guarda la partida en el juego para que queden." size _rex_t(17)
                null height _rex_t(14)
                textbutton "2 · Partida guardada" action Function(_rex_partidas) text_size _rex_t(24) text_color "#ffd166" text_hover_color "#ffffff"
                text "Cambias el archivo de tu partida en una ventana de REX, con copia por si acaso. Guarda en el juego, sal a la pantalla de título, cambia lo que quieras y carga la partida." size _rex_t(17)
                null height _rex_t(8)
                text "También puedes pulsar 1 o 2." size _rex_t(14) color "#ffffffaa"
            elif _rex_en_titulo():
                text "Empieza o carga una partida para usar los trucos." size _rex_t(18)
            elif editar:
                text _rex_txt(editar[1]) size _rex_t(20)
                text "Ahora vale " + _rex_txt(_rex_ver(_rex_valor(editar[0]))) size _rex_t(16) color "#ffd166"
                hbox:
                    text "Nuevo valor: " size _rex_t(20) yalign 0.5
                    input value ScreenVariableInputValue("nuevo") length 40 size _rex_t(20) color "#ffffff"
                hbox:
                    spacing 20
                    textbutton "Poner" action [Function(_rex_poner, editar[0], editar[1], nuevo), SetScreenVariable("editar", None)] text_size _rex_t(20)
                    textbutton "Cancelar" action SetScreenVariable("editar", None) text_size _rex_t(20)
                key "K_RETURN" action [Function(_rex_poner, editar[0], editar[1], nuevo), SetScreenVariable("editar", None)]
            else:
                hbox:
                    spacing 14
                    textbutton "Partida" action Function(_rex_pestana, "partida") text_size _rex_t(18) text_color ("#ffd166" if _REX_EST["pest"] == "partida" else "#aaaaaa")
                    textbutton "Siempre" action Function(_rex_pestana, "siempre") text_size _rex_t(18) text_color ("#ffd166" if _REX_EST["pest"] == "siempre" else "#aaaaaa")
                    textbutton "Cambiar de menú" action Function(_rex_elegir, True) text_size _rex_t(18)
                    textbutton "Guardar" action [Function(_rex_cerrar), ShowMenu("save")] text_size _rex_t(18)
                    if _REX_DESHACER:
                        textbutton "↶ Deshacer" action Function(_rex_deshacer) text_size _rex_t(18) text_font "DejaVuSans.ttf"
                    if _REX_FIJOS:
                        textbutton "Soltar todos" action Function(_rex_soltar) text_size _rex_t(18)
                if _REX_EST["cambios"]:
                    text "Cambios sin guardar: " + str(_REX_EST["cambios"]) size _rex_t(15) color "#ffd166"
                else:
                    text "Para que los cambios queden, guarda la partida." size _rex_t(15) color "#ffffffaa"
                hbox:
                    text "Buscar nombre o número: " size _rex_t(18) yalign 0.5
                    input value ScreenVariableInputValue("filtro") length 30 size _rex_t(18) color "#ffffff"
                $ _rex_lista = _rex_variables(filtro, _REX_EST["pest"])
                $ _rex_fav = _rex_favoritos()
                # La barra va aparte: con scrollbars "vertical", en los juegos que no definen su ancho
                # la barra se quedaba con todo el espacio y la lista salía en blanco.
                hbox:
                    viewport id "rex_vp":
                        mousewheel True
                        draggable True
                        xsize _rex_t(735)
                        ysize _rex_t(410)
                        vbox:
                            spacing 4
                            if _REX_EST["pest"] == "partida" and not filtro:
                                if _REX_EST["diff"]:
                                    text "Lo que acaba de cambiar" size _rex_t(18) color "#b9b0ff"
                                    for ruta, nombre, antes, ahora in _REX_EST["diff"]:
                                        hbox:
                                            spacing 8
                                            textbutton "❄" action Function(_rex_fijar, ruta, nombre) text_size _rex_t(18) text_font "DejaVuSans.ttf" text_color ("#66ccff" if nombre in _REX_FIJOS else "#888888")
                                            text _rex_txt(nombre) size _rex_t(16) xmaximum _rex_t(400)
                                            text _rex_txt(_rex_ver(antes) + u" → " + _rex_ver(ahora)) size _rex_t(16) color "#ffd166"
                                    text "Todos los valores" size _rex_t(18) color "#b9b0ff"
                                else:
                                    text "Cierra el menú, gasta dinero o habla con alguien, y vuelve a abrirlo: aquí sale qué cambió." size _rex_t(14) color "#ffffffaa"
                            if not _rex_lista:
                                text "No encontré nada con eso." size _rex_t(16) color "#ffb3b3"
                            for ruta, nombre, tipo in _rex_lista:
                                $ v = _rex_valor(ruta)
                                hbox:
                                    spacing 7
                                    textbutton ("★" if nombre in _rex_fav else "☆") action Function(_rex_favorito, nombre) text_size _rex_t(18) text_font "DejaVuSans.ttf"
                                    textbutton "❄" action Function(_rex_fijar, ruta, nombre) text_size _rex_t(18) text_font "DejaVuSans.ttf" text_color ("#66ccff" if nombre in _REX_FIJOS else "#888888")
                                    vbox:
                                        xsize _rex_t(260)
                                        text _rex_txt(nombre) size _rex_t(16)
                                        if tipo:
                                            text _rex_txt(tipo) size _rex_t(11) color "#b9b0ff"
                                    text _rex_txt(_rex_ver(v)) size _rex_t(16) min_width _rex_t(90) xmaximum _rex_t(90) color "#ffd166"
                                    if isinstance(v, bool):
                                        textbutton ("Sí" if v else "No") action Function(_rex_alternar, ruta, nombre) text_size _rex_t(15)
                                    else:
                                        textbutton "✏" action [SetScreenVariable("nuevo", _rex_s(v)), SetScreenVariable("editar", (ruta, nombre))] text_size _rex_t(16) text_font "DejaVuSans.ttf"
                                        if _rex_es_numero(v):
                                            for n in (-10, -1, 1, 10, 100):
                                                textbutton ("%+d" % n) action Function(_rex_sumar, ruta, nombre, n) text_size _rex_t(15)
                    vbar value YScrollValue("rex_vp") xsize _rex_t(14) ysize _rex_t(410)
