define config.save_directory = None
define config.has_autosave = False
define config.autosave_on_quit = False
default money = 50
default amor_ana = 2.5
default jugador = None
default bolsa = {}
default lista = []
default apodo = "Ana"
default persistent.puntos = 3
init -5 python:
    class Heroe(object):
        def __init__(self):
            self.nombre = "Reid"
            self.hp = 80
            self.stats = {"fuerza": 7, "affection": 3}
            self.yo = self
init 1000 python:
    import os
    if os.environ.get("REX_SIN"):
        renpy.retain_after_load = lambda: None

    def R(nombre):
        return [r for r, n in _rex_todo("partida") if n == nombre][0]

    def informe(que):
        s = store
        open(os.environ["REX_SALIDA"], "a").write("%s: money=%r aff=%r hp=%r pocion=%r apodo=%r\n" % (que, s.money, s.jugador.stats["affection"], s.jugador.hp, s.bolsa.get("pocion"), str(s.apodo)))

    def paso(n):
        d = os.environ.get("REX_CAPTURA")
        if os.environ.get("REX_MODO") == "cargar":
            informe("cargado"); renpy.quit()
        if n == 1:
            _rex_abrir(); _rex_cerrar()          # foto
            store.money -= 7                      # el «juego» gasta
            store.jugador.stats["affection"] += 2
            _rex_abrir()
            print("diff", [(x[1], x[2], x[3]) for x in _REX_EST["diff"]])
        elif n == 2:
            if d: renpy.screenshot(d)
            _rex_cambiar(R(u"money"), u"money", 999)
            _rex_poner(R(u"jugador › stats › affection"), u"jugador › stats › affection", "50")
            _rex_poner(R(u"jugador › hp"), u"jugador › hp", "33")
            _rex_cambiar(R(u"bolsa › pocion"), u"bolsa › pocion", 9)
            _rex_poner(R(u"apodo") if [1 for r, x in _rex_todo("partida") if x == u"apodo"] else (("v", "apodo"),), u"apodo", "Lisa")
            _rex_sumar(R(u"money"), u"money", 1)
            _rex_deshacer()
            _rex_fijar(R(u"jugador › hp"), u"jugador › hp")
            store.jugador.hp = 1
            _rex_reaplicar()
            print("nombres", [x for r, x in _rex_todo("partida")][:40])
            print("numero", [x for r, x, t in _rex_variables(u"50", "partida")])
            print("cambios", _REX_EST["cambios"])
            informe("antes")
            renpy.save("1-1", "prueba")
            print("tras guardar", _REX_EST["cambios"])
            renpy.quit()

screen paso1():
    zorder 2000
    timer 0.5 action Function(paso, 1)
    timer 1.5 action Function(paso, 2)
screen paso_cargar():
    timer 0.5 action Function(paso, 0)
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
    "medio"
    hide screen clic
    if os.environ.get("REX_MODO") == "cargar":
        show screen paso_cargar
    else:
        show screen paso1
    "dos"
    "tres"
    return
