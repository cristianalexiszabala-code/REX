# Menú de trucos de REX para Ren'Py. Pulsa Insert (o F7) dentro del juego.
# Lo instala y lo quita REX (botón «Quitar menú»). No cambia ningún otro archivo del juego.
# Autor: CAZU · v2 (estable). Funciona en Ren'Py 6.99.12 o más nuevo (Python 2 y 3).
# Reglas para que nunca cierre el juego: todo va dentro de try/except y lo que no
# existe en versiones viejas de Ren'Py se comprueba antes de usarlo.

init -10 python:
    import math as _rex_math
    import json as _rex_json

    # Lo elegido en REX, en Ajustes: REX lo escribe aquí al instalar y al cambiarlo.
    try:
        _REX_AJ = _rex_json.loads('{}')
    except Exception:
        _REX_AJ = {}
    _REX_X = {"izq": 0.02, "der": 0.98}.get(_REX_AJ.get("posicion"), 0.5)
    _REX_FONDO = "#151228%02x" % int(255 * _REX_AJ.get("opacidad", 95) / 100)
    _REX_TECLA = str(_REX_AJ.get("tecla", {}).get("n", "Insert"))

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
        _REX_CACHE["filtro"] = None
        renpy.restart_interaction()

    _REX_FUERA = set(["main_menu", "_window", "suppress_overlay", "save_name", "default_transition", "mouse_visible", "nvl_variant", "PY2"])
    _REX_CACHE = {"filtro": None, "lista": []}

    def _rex_es_numero(v):
        if isinstance(v, bool):
            return True
        try:
            numeros = (int, float, long)  # Python 2
        except NameError:
            numeros = (int, float)  # Python 3
        return isinstance(v, numeros) and not (isinstance(v, float) and (_rex_math.isnan(v) or _rex_math.isinf(v)))

    def _rex_variables(filtro):
        # Se calcula una vez por búsqueda: antes se recorría todo el store en cada
        # redibujado (60 veces por segundo) y el juego iba a tirones con el menú abierto.
        if _REX_CACHE["filtro"] == filtro:
            return _REX_CACHE["lista"]
        res = []
        try:
            import renpy.store as s
            for k in sorted(list(s.__dict__.keys())):
                if k.startswith("_") or k in _REX_FUERA or k.startswith("gui") or k.startswith("config") or k.startswith("rex_"):
                    continue
                try:
                    v = s.__dict__[k]
                except Exception:
                    continue
                if _rex_es_numero(v) and (not filtro or filtro.lower() in k.lower()):
                    res.append(k)
            if _REX_AJ.get("favoritos", True):
                f = _rex_favoritos()
                res.sort(key=lambda k: (k not in f, k))
            res = res[:300]
        except Exception as e:
            renpy.notify("REX: no pude leer las variables (%s)" % e)
        _REX_CACHE["filtro"] = filtro
        _REX_CACHE["lista"] = res
        return res

    def _rex_valor(k):
        try:
            import renpy.store as s
            return getattr(s, k)
        except Exception:
            return None

    def _rex_sumar(k, n):
        try:
            import renpy.store as s
            v = getattr(s, k)
            if isinstance(v, bool) or not _rex_es_numero(v):
                return
            setattr(s, k, v + n)
        except Exception as e:
            renpy.notify("REX: no se pudo cambiar %s (%s)" % (k, e))
        renpy.restart_interaction()

    def _rex_alternar(k):
        try:
            import renpy.store as s
            setattr(s, k, not getattr(s, k))
        except Exception as e:
            renpy.notify("REX: no se pudo cambiar %s (%s)" % (k, e))
        renpy.restart_interaction()

    def _rex_abrir_cerrar():
        try:
            if renpy.get_screen("rex_menu"):
                renpy.hide_screen("rex_menu")
            else:
                _REX_CACHE["filtro"] = None
                renpy.show_screen("rex_menu")
            renpy.restart_interaction()
        except Exception as e:
            renpy.notify("REX: el menú no se pudo abrir (%s)" % e)

init 999 python:
    try:
        config.keymap["rex_menu"] = [str(_REX_AJ.get("tecla", {}).get("py", "K_INSERT")), "K_F7"]
        config.underlay.append(renpy.Keymap(rex_menu=_rex_abrir_cerrar))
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
    key "K_ESCAPE" action Hide("rex_menu")
    add Solid("#0a0818b0")
    frame:
        xalign _REX_X yalign 0.5 xmaximum _rex_t(810) ymaximum _rex_t(620)
        background Solid(_REX_FONDO)
        padding (24, 18)
        vbox:
            spacing 8
            hbox:
                text "REX · Trucos" size _rex_t(26) color "#b9b0ff"
                null width 20
                text "[_REX_TECLA], F7 o Esc para cerrar" size _rex_t(16) color "#ffffff88" yalign 0.5
            text "Variables del juego (afecto, dinero, días…). Guarda la partida para que los cambios queden." size _rex_t(15) color "#ffffffaa"
            hbox:
                text "Buscar: " size _rex_t(18) yalign 0.5
                input value ScreenVariableInputValue("filtro") length 30 size _rex_t(18) color "#ffffff"
            $ _rex_lista = _rex_variables(filtro)
            $ _rex_fav = _rex_favoritos()
            if not _rex_lista:
                text "No encontré variables con ese nombre." size _rex_t(16) color "#ffb3b3"
            # La barra va aparte: con scrollbars "vertical", en los juegos que no definen su ancho
            # la barra se quedaba con todo el espacio y la lista salía en blanco.
            hbox:
                viewport id "rex_vp":
                    mousewheel True
                    draggable True
                    xsize _rex_t(735)
                    ysize _rex_t(450)
                    vbox:
                        spacing 4
                        for k in _rex_lista:
                            $ v = _rex_valor(k)
                            hbox:
                                spacing 8
                                textbutton ("★" if k in _rex_fav else "☆") action Function(_rex_favorito, k) text_size _rex_t(18) text_font "DejaVuSans.ttf"
                                text k size _rex_t(17) min_width _rex_t(300) xmaximum _rex_t(300)
                                text str(v) size _rex_t(17) min_width _rex_t(100) xmaximum _rex_t(100) color "#ffd166"
                                if isinstance(v, bool):
                                    textbutton ("Sí" if v else "No") action Function(_rex_alternar, k) text_size _rex_t(16)
                                else:
                                    for n in (-10, -1, 1, 10, 100):
                                        textbutton ("%+d" % n) action Function(_rex_sumar, k, n) text_size _rex_t(16)
                vbar value YScrollValue("rex_vp") xsize _rex_t(14) ysize _rex_t(450)
