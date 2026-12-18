# Traductor de REX para Ren'Py. Lo pone y lo quita REX (Traducir > Aplicar / Deshacer).
# Autor: CAZU. No cambia ningún archivo del juego: solo lee este y dos .json de la carpeta game/.
# 1) Si falta rex_textos.json, lo escribe con todos los diálogos y opciones del juego
#    (sirve aunque el juego solo traiga .rpyc o .rpa).
# 2) Si existe rex_traduccion.json, cambia cada diálogo/opción por su traducción al mostrarse.
# Funciona en Ren'Py 6.99.12 o más nuevo (Python 2 y 3). Todo va dentro de try/except:
# si algo falla, el juego sigue en su idioma original y nunca se cierra.

init 999 python:
    import json as _rex_json
    import os as _rex_os
    import renpy.ast as _rex_ast
    import renpy.game as _rex_game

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
                textos.append(nodo.what)
            elif isinstance(nodo, _rex_ast.Menu):
                for item in nodo.items:
                    textos.append(item[0])
            for t in textos:
                if t and t not in vistos:
                    vistos.add(t)
                    lista.append(t)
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
