# Menú de trucos de REX para Ren'Py. Pulsa Insert (o F7) dentro del juego.
# Lo instala y lo quita REX (botón «Quitar menú»). No cambia ningún otro archivo del juego.
# Autor: CAZU · v2 (estable). Funciona en Ren'Py 6.99.12 o más nuevo (Python 2 y 3).
# Reglas para que nunca cierre el juego: todo va dentro de try/except y lo que no
# existe en versiones viejas de Ren'Py se comprueba antes de usarlo.

init -10 python:
    import math as _rex_math

    _REX_FUERA = set(["main_menu", "_window", "suppress_overlay", "save_name", "default_transition", "mouse_visible", "nvl_variant"])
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
                    if len(res) >= 300:
                        break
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
        config.keymap["rex_menu"] = ["K_INSERT", "K_F7"]
        config.underlay.append(renpy.Keymap(rex_menu=_rex_abrir_cerrar))
    except Exception:
        pass

    def rex_pista(*args):
        try:
            renpy.notify("REX: pulsa Insert o F7 para abrir el menú de trucos")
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
        xalign 0.5 yalign 0.5 xmaximum 760 ymaximum 620
        background Solid("#151228f2")
        padding (24, 18)
        vbox:
            spacing 8
            hbox:
                text "REX · Trucos" size 26 color "#b9b0ff"
                null width 20
                text "Insert, F7 o Esc para cerrar" size 16 color "#ffffff88" yalign 0.5
            text "Variables del juego (afecto, dinero, días…). Guarda la partida para que los cambios queden." size 15 color "#ffffffaa"
            hbox:
                text "Buscar: " size 18 yalign 0.5
                input value ScreenVariableInputValue("filtro") length 30 size 18 color "#ffffff"
            $ _rex_lista = _rex_variables(filtro)
            if not _rex_lista:
                text "No encontré variables con ese nombre." size 16 color "#ffb3b3"
            viewport:
                scrollbars "vertical"
                mousewheel True
                ysize 450
                vbox:
                    spacing 4
                    for k in _rex_lista:
                        $ v = _rex_valor(k)
                        hbox:
                            spacing 8
                            text k size 17 xsize 300
                            text str(v) size 17 xsize 110 color "#ffd166"
                            if isinstance(v, bool):
                                textbutton ("Sí" if v else "No") action Function(_rex_alternar, k) text_size 16
                            else:
                                for n in (-10, -1, 1, 10, 100):
                                    textbutton ("%+d" % n) action Function(_rex_sumar, k, n) text_size 16
