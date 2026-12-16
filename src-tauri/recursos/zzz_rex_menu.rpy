# Menú de trucos de REX para Ren'Py. Pulsa Insert dentro del juego.
# Lo instala y lo quita REX (botón «Quitar menú»). No cambia ningún otro archivo del juego.

init -10 python:
    def _rex_variables(filtro):
        import renpy.store as s
        fuera = set(["main_menu", "_window", "suppress_overlay", "save_name", "default_transition", "mouse_visible"])
        res = []
        for k, v in sorted(s.__dict__.items()):
            if k.startswith("_") or k in fuera or k.startswith("gui") or k.startswith("config"):
                continue
            if isinstance(v, bool) or (isinstance(v, (int, float)) and not isinstance(v, bool)):
                if not filtro or filtro.lower() in k.lower():
                    res.append(k)
        return res[:300]

    def _rex_sumar(k, n):
        import renpy.store as s
        setattr(s, k, getattr(s, k) + n)
        renpy.restart_interaction()

    def _rex_alternar(k):
        import renpy.store as s
        setattr(s, k, not getattr(s, k))
        renpy.restart_interaction()

init 999 python:
    config.keymap["rex_menu"] = ["K_INSERT"]
    config.underlay.append(renpy.Keymap(rex_menu=ToggleScreen("rex_menu")))

    def rex_pista():
        renpy.notify("REX: pulsa Insert para abrir el menú de trucos")
    config.start_callbacks.append(rex_pista)

screen rex_menu():
    modal True
    zorder 1000
    default filtro = ""
    key "K_ESCAPE" action Hide("rex_menu")
    add Solid("#0a0818b0")
    frame:
        xalign 0.5 yalign 0.5 xsize 760 ysize 620
        background Solid("#151228f2")
        padding (24, 18)
        vbox:
            spacing 8
            hbox:
                text "REX · Trucos" size 26 color "#b9b0ff"
                null width 20
                text "Insert o Esc para cerrar" size 16 color "#ffffff88" yalign 0.5
            text "Variables del juego (afecto, dinero, días…). Guarda la partida para que los cambios queden." size 15 color "#ffffffaa"
            hbox:
                text "Buscar: " size 18 yalign 0.5
                input value ScreenVariableInputValue("filtro") length 30 size 18 color "#ffffff"
            viewport:
                scrollbars "vertical"
                mousewheel True
                ysize 450
                vbox:
                    spacing 4
                    for k in _rex_variables(filtro):
                        $ v = getattr(store, k)
                        hbox:
                            spacing 8
                            text k size 17 xsize 300
                            text str(v) size 17 xsize 110 color "#ffd166"
                            if isinstance(v, bool):
                                textbutton ("Sí" if v else "No") action Function(_rex_alternar, k) text_size 16
                            else:
                                for n in (-10, -1, 1, 10, 100):
                                    textbutton ("%+d" % n) action Function(_rex_sumar, k, n) text_size 16
