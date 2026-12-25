"""Arma un juego Ren'Py grande de prueba, como lo baja un jugador: .zip con renpy/ y game/ (.rpyc y un .rpa).
Base: the_question del SDK. Uso: python3 crear.py carpeta_del_sdk salida.zip [fondos personajes dialogos]
Firmado: CAZU"""
import os, random, shutil, subprocess, sys, zipfile, zlib, pickle
from concurrent.futures import ProcessPoolExecutor
import numpy as np
from PIL import Image, ImageChops, ImageDraw

# Le cuenta a la prueba (window.REXP, dentro de la página del juego) en qué pantalla va y qué texto muestra.
AVISADOR = '''init 999 python:
    import json, time
    rex_prueba_antes = [0.0]
    def rex_prueba():
        if time.time() - rex_prueba_antes[0] < 0.5:
            return
        rex_prueba_antes[0] = time.time()
        try:
            import emscripten
        except ImportError:
            return
        d = {"menu": renpy.get_screen("main_menu") is not None,
             "texto": getattr(renpy.store, "_last_say_what", None) or "",
             "focos": [[f.x, f.y, f.w, f.h] for f in renpy.display.focus.focus_list if f.x is not None][:40],
             "ancho": config.screen_width, "alto": config.screen_height, "t": time.time()}
        emscripten.run_script("window.REXP=" + json.dumps(d))
    config.periodic_callbacks.append(rex_prueba)
'''

def imagen(a):
    sal, i, tipo = a
    r = np.random.default_rng(i + (1000 if tipo == "s" else 0))
    w, h = (1920, 1080) if tipo == "b" else (900, 1080)
    c = Image.fromarray(r.integers(0, 255, (27, 48 if tipo == "b" else 24, 3), dtype=np.uint8)).resize((w, h), Image.BICUBIC)
    n = Image.fromarray(r.integers(0, 40, (h // 2, w // 2, 3), dtype=np.uint8)).resize((w, h), Image.BILINEAR)
    c = ImageChops.add(c, n)
    if tipo == "b":
        d = ImageDraw.Draw(c)
        d.rectangle((860, 440, 1060, 640), fill=(255, 255, 255))
        d.text((900, 500), str(i), fill=(0, 0, 0), font_size=80)
        c.save(f"{sal}/images/bg/fondo{i}.jpg", quality=88)
    else:
        m = Image.new("L", (w, h), 0)
        ImageDraw.Draw(m).ellipse((150, 60, 750, 1400), fill=255)
        c.putalpha(m)
        c.save(f"{sal}/images/ch/chica{i}.png", compress_level=1)

def guiones(sal, nb, ns, nl):
    r = random.Random(1)
    pal = "casa perro luna noche corazon verdad camino ciudad amiga libro tiempo ventana musica secreto promesa".split()
    with open(sal + "/script.rpy", "w") as f:
        f.write('define e = Character("Eva")\ndefault puntos = 0\nlabel start:\n    jump cap0\n')
    porcap = 500
    caps = max(1, nl // porcap)
    b = s = 0
    for c in range(caps):
        with open(f"{sal}/cap{c}.rpy", "w") as f:
            f.write(f'label cap{c}:\n    play music "audio/tema{c % 8}.ogg"\n')
            for l in range(porcap):
                if l % 4 == 0:
                    f.write(f"    scene fondo{b % nb} with dissolve\n    show chica{s % ns} at left\n    show chica{(s + 7) % ns} at right\n")
                    b += 1
                    s += 1
                if l % 10 == 5:
                    f.write("    $ puntos += 1\n")
                f.write('    e "%d.%d %s"\n' % (c, l, " ".join(r.choice(pal) for _ in range(r.randint(8, 22)))))
            f.write(f"    jump cap{(c + 1) % caps}\n")

def empaquetar_rpa(game):
    """Mete images/ y audio/ en game/archivo.rpa (RPA-3.0) y borra los sueltos."""
    llave = 0x42424242
    indice = {}
    with open(game + "/archivo.rpa", "wb") as f:
        f.write(b"RPA-3.0 %016x %08x\n" % (0, llave))
        for carpeta in ("images", "audio"):
            for d, _, archivos in sorted(os.walk(os.path.join(game, carpeta))):
                for a in sorted(archivos):
                    p = os.path.join(d, a)
                    with open(p, "rb") as o:
                        datos = o.read()
                    nombre = os.path.relpath(p, game).replace(os.sep, "/")
                    indice[nombre] = [(f.tell() ^ llave, len(datos) ^ llave, b"")]
                    f.write(datos)
        fin = f.tell()
        f.write(zlib.compress(pickle.dumps(indice, 2)))
        f.seek(0)
        f.write(b"RPA-3.0 %016x %08x\n" % (fin, llave))
    for carpeta in ("images", "audio"):
        shutil.rmtree(os.path.join(game, carpeta))

def main():
    sdk, salida = sys.argv[1], sys.argv[2]
    nb, ns, nl = (int(x) for x in sys.argv[3:6]) if len(sys.argv) > 3 else (120, 60, 30000)
    nombre = os.path.splitext(os.path.basename(salida))[0]
    proyecto = os.path.join(os.path.dirname(os.path.abspath(salida)), "arma", nombre)
    game = os.path.join(proyecto, "game")
    shutil.rmtree(proyecto, ignore_errors=True)
    shutil.copytree(os.path.join(sdk, "the_question", "game"), game,
                    ignore=shutil.ignore_patterns("*.rpyc", "cache", "saves", "script.rpy", "images", "testcases.rpy", "tl"))
    for d in ("images/bg", "images/ch", "audio"):
        os.makedirs(os.path.join(game, d), exist_ok=True)
    with ProcessPoolExecutor() as p:
        list(p.map(imagen, [(game, i, "b") for i in range(nb)] + [(game, i, "s") for i in range(ns)]))
    guiones(game, nb, ns, nl)
    with open(game + "/rexprueba.rpy", "w") as f:
        f.write(AVISADOR)
    for t in range(8):
        subprocess.run(["ffmpeg", "-v", "error", "-y", "-f", "lavfi", "-i", f"sine=frequency={220 + 40 * t}:duration=200",
                        "-c:a", "libvorbis", "-b:a", "192k", f"{game}/audio/tema{t}.ogg"], check=True)
    subprocess.run([os.path.join(sdk, "renpy.sh"), proyecto, "compile"], check=True,
                   env=dict(os.environ, SDL_VIDEODRIVER="dummy", SDL_AUDIODRIVER="dummy"))
    for d, _, archivos in os.walk(game):
        for a in archivos:
            if a.endswith(".rpy"):
                assert os.path.isfile(os.path.join(d, a + "c")), "no compiló " + a
                os.remove(os.path.join(d, a))
    shutil.rmtree(os.path.join(game, "saves"), ignore_errors=True)
    empaquetar_rpa(game)
    shutil.copytree(os.path.join(sdk, "renpy"), os.path.join(proyecto, "renpy"), ignore=shutil.ignore_patterns("*.pyx", "*.pxd"))
    with zipfile.ZipFile(salida, "w", zipfile.ZIP_DEFLATED, compresslevel=1) as z:
        for d, _, archivos in os.walk(proyecto):
            for a in archivos:
                p = os.path.join(d, a)
                z.write(p, os.path.join(nombre, os.path.relpath(p, proyecto)),
                        zipfile.ZIP_STORED if a.endswith(".rpa") else None)
    shutil.rmtree(proyecto)
    print(salida, os.path.getsize(salida) >> 20, "MB")

if __name__ == "__main__":
    main()
