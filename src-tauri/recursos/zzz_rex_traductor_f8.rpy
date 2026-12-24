# Corrector de frases de REX para Ren'Py: pulsa F8 (o F6) jugando. Lo pone y lo quita REX.
# Autor: CAZU. No cambia ningún archivo del juego: guarda lo corregido en game/rex_correcciones.json.
# Va aparte del traductor: si falla en un Ren'Py raro, la traducción sigue funcionando.

init 999 python:
    import json as _rex_json
    import os as _rex_os
    import renpy.game as _rex_game

    _REX_F8_AJ = {}
    _REX_F8_DATOS = {}
    _REX_F8_BASE = {}

    def _rex_f8_leer(nombre):
        try:
            f = open(_rex_os.path.join(config.gamedir, nombre), "rb")
            try:
                return _rex_json.loads(f.read().decode("utf-8-sig"))
            finally:
                f.close()
        except Exception:
            return None

    try:
        _REX_F8_AJ.update(_rex_json.loads('{}'))
        _REX_F8_BASE.update(_REX_TR)
        _REX_F8_DATOS.update(_rex_f8_leer("rex_corregir.json") or {})
        _rex_f8_hechas = _rex_f8_leer("rex_correcciones.json") or {}
        for _rex_c in _rex_f8_hechas.get("lista", []):
            try:
                _REX_TR[_rex_c["o"]] = _rex_c["t"]
                _rex_anotados.add(_rex_c["t"])
            except Exception:
                pass
    except Exception:
        pass

    _REX_F8_TECLA = str(_REX_F8_AJ.get("tecla", "K_F8"))

    def _rex_f8_tx(es, en):
        return es if _REX_F8_DATOS.get("destino", "es") in ("es", "pt") else en

    # Para mostrar un texto tal cual: sin etiquetas (las llaves se doblan).
    def _rex_f8_crudo(t):
        return t.replace("{", "{{")

    # Etiquetas {…} en orden y variables […] del texto. None si algo quedó abierto.
    def _rex_f8_firma(s):
        etiquetas, variables, i = [], [], 0
        while i < len(s):
            c = s[i]
            if c == "{" or c == "[":
                if s[i + 1:i + 2] == c:
                    i += 2
                    continue
                cierre = "}" if c == "{" else "]"
                nivel, j = 0, i
                while j < len(s):
                    if s[j] == c:
                        nivel += 1
                    elif s[j] == cierre:
                        nivel -= 1
                        if not nivel:
                            break
                    j += 1
                if nivel:
                    return None
                (etiquetas if c == "{" else variables).append(s[i:j + 1])
                i = j + 1
                continue
            i += 1
        return (etiquetas, sorted(variables))

    # t = None: volver a como estaba. Se anota (t = a) por si REX ya la había guardado en su memoria.
    def _rex_f8_guardar(o, t):
        ruta = _rex_os.path.join(config.gamedir, "rex_correcciones.json")
        previo = _rex_f8_leer("rex_correcciones.json")
        if previo is None and _rex_os.path.exists(ruta):
            # Dañado: se aparta en vez de pisarlo.
            _rex_f8_mover(ruta, ruta + ".bak")
        lista = [c for c in (previo or {}).get("lista", []) if c.get("o") != o]
        a = _REX_F8_BASE.get(o, o)
        lista.append({"o": o, "a": a, "t": a if t is None else t})
        datos = {"origen": _REX_F8_DATOS.get("origen", ""), "destino": _REX_F8_DATOS.get("destino", ""), "lista": lista}
        f = open(ruta + ".tmp", "wb")
        try:
            f.write(_rex_json.dumps(datos, indent=1).encode("ascii"))
        finally:
            f.close()
        _rex_f8_mover(ruta + ".tmp", ruta)
        if t is not None:
            _REX_TR[o] = t
            _rex_anotados.add(t)
        elif o in _REX_F8_BASE:
            _REX_TR[o] = _REX_F8_BASE[o]
        else:
            _REX_TR.pop(o, None)

    def _rex_f8_mover(de, a):
        if hasattr(_rex_os, "replace"):
            _rex_os.replace(de, a)
        else:
            if _rex_os.path.exists(a):
                _rex_os.remove(a)
            _rex_os.rename(de, a)

    def _rex_f8_corregida(o):
        return _REX_TR.get(o, o) != _REX_F8_BASE.get(o, o)

    def _rex_f8_filas():
        filas = []
        for cola in (_REX_VISTOS, _REX_VISTOS_PANTALLA):
            for o in reversed(list(cola)):
                if o not in filas and any(c.isalpha() for c in o):
                    filas.append(o)
        return filas[:40]

    _REX_F8_CAJA = _rex_cola()

    def _rex_f8_escrito(t):
        _REX_F8_CAJA.clear()
        _REX_F8_CAJA.append(t)

    def _rex_f8_editar(o):
        texto, aviso = _REX_TR.get(o, o), ""
        while True:
            _rex_f8_escrito(texto)
            r = renpy.call_screen("rex_corregir_frase", o, texto, aviso, _rex_f8_corregida(o))
            if not isinstance(r, tuple):
                return False
            if r == ("volver",):
                nuevo = None
            else:
                nuevo = (_REX_F8_CAJA[0] if _REX_F8_CAJA else "").strip()
                texto = nuevo
                if not nuevo:
                    aviso = _rex_f8_tx("Escribe algo antes de guardar.", "Write something before saving.")
                    continue
                firma = _rex_f8_firma(nuevo)
                if firma is None or firma != _rex_f8_firma(_REX_TR.get(o, o)):
                    aviso = _rex_f8_tx("No lo guardé: las etiquetas {…} y los nombres […] deben quedar iguales que antes.", "Not saved: {…} tags and […] names must stay as they were.")
                    continue
            try:
                _rex_f8_guardar(o, nuevo)
            except Exception as e:
                aviso = _rex_f8_tx("No pude guardar: ", "Could not save: ") + str(e)
                continue
            return True

    def _rex_f8_sesion():
        cambiadas = []
        while True:
            filas = _rex_f8_filas()
            i = renpy.call_screen("rex_corregir_lista", filas)
            if not isinstance(i, int) or isinstance(i, bool):
                return cambiadas
            if _rex_f8_editar(filas[i]):
                cambiadas.append(filas[i])

    def _rex_f8_abrir():
        if _REX_F8_ABIERTO:
            return
        cambiadas = []
        _REX_F8_ABIERTO.append(True)
        try:
            # Contexto aparte: el juego espera donde estaba.
            cambiadas = renpy.invoke_in_new_context(_rex_f8_sesion)
        except getattr(_rex_game, "CONTROL_EXCEPTIONS", ()):
            raise
        except Exception as e:
            renpy.notify("REX: %s" % _rex_f8_crudo(str(e)).replace("[", "[["))
        finally:
            _REX_F8_ABIERTO.clear()
        if cambiadas:
            _rex_f8_refrescar(cambiadas)
        renpy.restart_interaction()

    # Vuelve a pintar la frase actual retrocediendo al comienzo de ESTE paso (0 puntos atrás:
    # no deshace elecciones ni repite efectos).
    def _rex_f8_refrescar(cambiadas):
        try:
            ahora = any(o in _REX_VISTOS and _rex_es_de_ahora(o) for o in cambiadas)
            if ahora and renpy.context_nesting_level() == 0 and not main_menu:
                renpy.rollback(force=True, checkpoints=0, greedy=False)
        except getattr(_rex_game, "CONTROL_EXCEPTIONS", ()):
            raise
        except Exception:
            pass
        renpy.notify(_rex_f8_tx("Guardado. Si no cambia ya, se verá la próxima vez que salga.", "Saved. If it doesn't change now, you'll see it next time."))

    try:
        config.keymap["rex_corregir"] = [_REX_F8_TECLA]
        config.underlay.append(renpy.Keymap(rex_corregir=_rex_f8_abrir))
    except Exception:
        pass

screen rex_corregir_lista(filas):
    modal True
    zorder 2000
    key "game_menu" action Return("cerrar")
    key _REX_F8_TECLA action Return("cerrar")
    $ tam = max(16, config.screen_height // 36)
    $ ancho = int(config.screen_width * .8)
    add Solid("#000c")
    frame:
        background Solid("#17132e")
        padding (20, 16)
        xalign .5
        yalign .5
        xsize ancho
        ysize int(config.screen_height * .86)
        vbox:
            spacing 10
            hbox:
                spacing 30
                text _rex_f8_tx("REX · Corregir traducción: elige la frase", "REX · Fix translation: pick a line") font "DejaVuSans.ttf" size tam color "#fff" substitute False
                textbutton "✕":
                    action Return("cerrar")
                    text_font "DejaVuSans.ttf"
                    text_size tam
                    text_color "#ffd479"
            if not filas:
                text _rex_f8_tx("Todavía no ha salido ninguna frase.", "No line has appeared yet.") font "DejaVuSans.ttf" size tam color "#a9a0d8" substitute False
            hbox:
                spacing 8
                viewport:
                    id "rex_vp"
                    mousewheel True
                    draggable True
                    xsize ancho - 80
                    vbox:
                        spacing 8
                        for i, o in enumerate(filas):
                            button:
                                action Return(i)
                                background Solid("#201a40")
                                hover_background Solid("#3b2f86")
                                xfill True
                                padding (12, 8)
                                vbox:
                                    text _rex_f8_crudo(_REX_TR.get(o, o)) font "DejaVuSans.ttf" size tam color "#fff" substitute False
                                    text _rex_f8_crudo(o) font "DejaVuSans.ttf" size tam - 4 color "#a9a0d8" substitute False
                vbar:
                    value YScrollValue("rex_vp")
                    xsize 14

screen rex_corregir_frase(o, texto, aviso, corregida):
    modal True
    zorder 2000
    key "game_menu" action Return("cerrar")
    key "input_enter" action Return(("guardar",))
    key _REX_F8_TECLA action Return("cerrar")
    $ tam = max(16, config.screen_height // 36)
    $ ancho = int(config.screen_width * .8)
    add Solid("#000c")
    frame:
        background Solid("#17132e")
        padding (20, 16)
        xalign .5
        yalign .4
        xsize ancho
        vbox:
            spacing 12
            text _rex_f8_tx("Original:", "Original:") font "DejaVuSans.ttf" size tam - 4 color "#a9a0d8" substitute False
            text _rex_f8_crudo(o) font "DejaVuSans.ttf" size tam color "#fff" substitute False
            text _rex_f8_tx("Traducción (deja igual las {etiquetas} y los [nombres]):", "Translation (keep {tags} and [names] as they are):").replace("{", "{{") font "DejaVuSans.ttf" size tam - 4 color "#a9a0d8" substitute False
            frame:
                background Solid("#0f0c22")
                padding (10, 8)
                xfill True
                input:
                    default texto
                    changed _rex_f8_escrito
                    exclude ""
                    length 4000
                    font "DejaVuSans.ttf"
                    size tam
                    color "#fff"
            if aviso:
                text _rex_f8_crudo(aviso) font "DejaVuSans.ttf" size tam - 2 color "#ffd479" substitute False
            hbox:
                spacing 30
                textbutton _rex_f8_tx("Guardar", "Save"):
                    action Return(("guardar",))
                    text_font "DejaVuSans.ttf"
                    text_size tam
                    text_color "#7ee0a0"
                if corregida:
                    textbutton _rex_f8_tx("Volver a como estaba", "Restore"):
                        action Return(("volver",))
                        text_font "DejaVuSans.ttf"
                        text_size tam
                        text_color "#ffd479"
                textbutton _rex_f8_tx("Cancelar", "Cancel"):
                    action Return("cerrar")
                    text_font "DejaVuSans.ttf"
                    text_size tam
                    text_color "#a9a0d8"
