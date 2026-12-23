# Juega solo y anota en testigo.jsonl lo que se ve. Lo usa la prueba automática de REX. CAZU
init 1500 python:
    import json as _tj, os as _to
    _t_estado = {"n": 0, "listo": False}

    def _t_anotar(que, valor):
        with open(_to.path.join(config.basedir, "testigo.jsonl"), "ab") as f:
            f.write((_tj.dumps({"que": que, "valor": valor}) + "\n").encode("ascii"))

    def _t_callback(event, interact=True, **kw):
        # Lo que de verdad quedó escrito en el cuadro de diálogo.
        if event == "show_done" and interact:
            w = renpy.get_widget("say", "what")
            quien = renpy.get_widget("say", "who")
            _t_anotar("dialogo", "".join(w.text) if w else None)
            if quien is not None:
                _t_anotar("nombre", "".join(quien.text))
            _t_estado["n"] += 1
            if _t_estado["n"] == 12:
                renpy.save("1-1", "testigo")
                _t_anotar("guardada", renpy.can_load("1-1"))
                if renpy.has_screen("rex_menu"):
                    _rex_abrir_cerrar()
                    _t_anotar("menu", bool(renpy.get_screen("rex_menu")))
                    _rex_abrir_cerrar()
                _t_anotar("listo", True)
    config.all_character_callbacks.append(_t_callback)

    _t_menu_real = menu
    def menu(items, *a, **k):
        _t_anotar("opciones", [renpy.substitute(config.say_menu_text_filter(i[0]) if config.say_menu_text_filter else i[0]) for i in items])
        for i in items:
            if i[1] is not None:
                return getattr(i[1], "value", i[1])

    def _t_avanzar():
        if _t_estado["n"] < 12:
            renpy.queue_event("dismiss")
    config.periodic_callbacks.append(_t_avanzar)

# Sin menú principal: entra directo a la historia.
label main_menu:
    $ _t_anotar("titulo", config.name)
    return
