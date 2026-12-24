# Traductor de REX para Ren'Py. Lo pone y lo quita REX (Traducir > Aplicar / Deshacer).
# Autor: CAZU. No cambia ningún archivo del juego: solo lee este y dos .json de la carpeta game/.
# 1) Si falta rex_textos.json, lo escribe con todos los diálogos y opciones del juego
#    (sirve aunque el juego solo traiga .rpyc o .rpa).
# 2) Si existe rex_traduccion.json, cambia cada diálogo/opción por su traducción al mostrarse,
#    y también los textos de pantallas, botones y nombres (config.replace_text).
# 3) Mientras se juega, anota en rex_pantallas.txt los textos de pantallas que aún no tienen
#    traducción, para que REX los traduzca la próxima vez.
# Funciona en Ren'Py 6.99.12 o más nuevo (Python 2 y 3). Todo va dentro de try/except:
# si algo falla, el juego sigue en su idioma original y nunca se cierra.

init 999 python:
    import json as _rex_json
    import os as _rex_os
    import renpy.ast as _rex_ast
    import renpy.game as _rex_game
    import renpy.character as _rex_char
    import renpy.store as _rex_store
    try:
        from ast import literal_eval as _rex_literal
    except Exception:
        _rex_literal = None
    try:
        _rex_cadena = basestring
    except NameError:
        _rex_cadena = str

    # Para el corrector (F8, zzz_rex_traductor_f8.rpy): los originales vistos hace poco.
    # deque: Ren'Py no los guarda en la partida ni los deshace al retroceder.
    from collections import deque as _rex_cola
    _REX_VISTOS = _rex_cola(maxlen=40)
    _REX_VISTOS_PANTALLA = _rex_cola(maxlen=40)
    _REX_F8_ABIERTO = _rex_cola()

    # Ren'Py pasa por el filtro también las frases que aún no salen (las adelanta):
    # solo cuenta la del paso que se está ejecutando.
    def _rex_es_de_ahora(texto):
        try:
            nodo = _rex_game.script.lookup(_rex_game.context().current)
        except Exception:
            return True
        if isinstance(nodo, _rex_ast.Say):
            return nodo.what == texto
        if isinstance(nodo, _rex_ast.Menu):
            return any(i[0] == texto for i in nodo.items)
        return True

    def _rex_visto(cola, texto):
        try:
            if _REX_F8_ABIERTO or renpy.predicting() or (cola is _REX_VISTOS and not _rex_es_de_ahora(texto)):
                return
            if texto in cola:
                cola.remove(texto)
            cola.append(texto)
        except Exception:
            pass

    def _rex_ruta(nombre):
        return _rex_os.path.join(config.gamedir, nombre)

    def _rex_volcar():
        vistos = set()
        lista = []
        for nodo in _rex_game.script.all_stmts:
            archivo = (getattr(nodo, "filename", "") or "").replace("\\", "/")
            # tl/ = traducciones que ya trae el juego; renpy/common = textos del motor.
            if "/tl/" in "/" + archivo or archivo.startswith("renpy/") or "/common/" in archivo:
                continue
            textos = []
            if isinstance(nodo, _rex_ast.Say):
                # "Quien" "texto": el nombre escrito tal cual también se ve en pantalla.
                quien = getattr(nodo, "who", None)
                if isinstance(quien, _rex_cadena) and quien[:1] in ("'", '"') and _rex_literal:
                    try:
                        textos.append(_rex_literal(quien))
                    except Exception:
                        pass
                textos.append(nodo.what)
            elif isinstance(nodo, _rex_ast.Menu):
                for item in nodo.items:
                    textos.append(item[0])
            for t in textos:
                if isinstance(t, _rex_cadena) and t and t not in vistos:
                    vistos.add(t)
                    lista.append(t)
        # Nombres de los personajes (Character("Nombre")).
        try:
            for v in list(_rex_store.__dict__.values()):
                n = getattr(v, "name", None)
                if isinstance(v, _rex_char.ADVCharacter) and isinstance(n, _rex_cadena) and n and n not in vistos:
                    vistos.add(n)
                    lista.append(n)
        except Exception:
            pass
        f = open(_rex_ruta("rex_textos.json"), "wb")
        try:
            f.write(_rex_json.dumps(lista).encode("ascii"))
        finally:
            f.close()

    try:
        if not _rex_os.path.exists(_rex_ruta("rex_textos.json")):
            _rex_volcar()
    except Exception:
        pass

    try:
        if _rex_os.path.exists(_rex_ruta("rex_traduccion.json")):
            _rex_f = open(_rex_ruta("rex_traduccion.json"), "rb")
            try:
                _REX_TR = _rex_json.loads(_rex_f.read().decode("utf-8"))
            finally:
                _rex_f.close()
            _rex_filtro_previo = config.say_menu_text_filter

            def _rex_filtro(texto):
                _rex_visto(_REX_VISTOS, texto)
                try:
                    texto = _REX_TR.get(texto, texto)
                except Exception:
                    pass
                if _rex_filtro_previo is not None:
                    texto = _rex_filtro_previo(texto)
                return texto

            config.say_menu_text_filter = _rex_filtro
    except Exception:
        pass

    # Pantallas, botones y nombres: traduce lo que tenga traducción y anota lo que falte.
    try:
        _REX_TR
    except NameError:
        _REX_TR = {}
    _rex_anotados = set(_REX_TR.values())
    _rex_reemplazo_previo = config.replace_text

    def _rex_anotar(texto):
        try:
            if texto in _rex_anotados or len(texto) > 400 or not any(c.isalpha() for c in texto):
                return
            _rex_anotados.add(texto)
            f = open(_rex_ruta("rex_pantallas.txt"), "ab")
            try:
                f.write((_rex_json.dumps(texto) + "\n").encode("ascii"))
            finally:
                f.close()
        except Exception:
            pass

    def _rex_reemplazar(texto):
        # Con el corrector abierto se muestran los originales: no se traducen ni se anotan.
        if _REX_F8_ABIERTO:
            return texto
        try:
            nuevo = _REX_TR.get(texto)
            if nuevo is not None:
                _rex_visto(_REX_VISTOS_PANTALLA, texto)
            if nuevo is None:
                _rex_anotar(texto)
            else:
                texto = nuevo
        except Exception:
            pass
        if _rex_reemplazo_previo is not None:
            texto = _rex_reemplazo_previo(texto)
        return texto

    config.replace_text = _rex_reemplazar
