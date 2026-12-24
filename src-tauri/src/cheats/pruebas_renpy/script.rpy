define config.save_directory = None
define config.has_autosave = False
define config.autosave_on_quit = False
default money = 50
default nunca = 5
default amor_ana = 2.5
default conocido = False
default jugador = None
default bolsa = {}
default lista = []
default grande = 0
init python:
    import os, sys
    class Heroe(object):
        def __init__(self):
            self.nombre = "Reid"
            self.hp = 80
            self.stats = {"fuerza": 7, "suerte": 300}
    class Obj2(renpy.store.object):
        def __init__(self): self.precio = 70000
    def informe():
        s = store
        t = repr((s.money, s.amor_ana, s.conocido, s.jugador.hp, s.jugador.stats["suerte"], dict(s.bolsa), [i.precio for i in s.lista], s.grande))
        open(os.environ["REX_SALIDA"], "a").write(t + "\n")
    def paso():
        if os.environ.get("REX_MODO") == "guardar":
            renpy.save("1-1", "prueba"); informe(); renpy.quit()
        else:
            informe(); renpy.quit()
screen espera():
    timer 0.3 action Function(paso)
screen clic():
    timer 0.3 repeat True action Return(True)
screen confirm(message, yes_action, no_action):
    timer 0.1 action yes_action
label splashscreen:
    if os.environ.get("REX_MODO") == "cargar":
        $ renpy.load("1-1")
    return
label main_menu:
    return
label start:
    show screen clic
    $ jugador = Heroe()
    "uno"
    $ bolsa["pocion"] = 3
    $ lista.append(Obj2())
    $ grande = 2**40
    $ conocido = True
    $ amor_ana += 1
    $ jugador.hp -= 10
    "ya"
    hide screen clic
    $ money += 5
    show screen espera
    "dos"
    "tres"
    return
