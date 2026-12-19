"""Saca del SDK de Ren'Py lo que Ren'Py Web necesita dentro de game.zip (como el lanzador al exportar web):
main.py (= renpy.py) y renpy/ sin los .py: Ren'Py 8 con los .pyc de Python 3.12 subidos un nivel,
Ren'Py 7 (Python 2) con sus .pyo.
Uso: python3 armar_motor.py renpy-X-sdk.zip carpeta_salida   (CAZU, para REX)"""
import sys, zipfile, os

sdk, salida = sys.argv[1], sys.argv[2]
SUF = ".cpython-312.pyc"
n = 0
with zipfile.ZipFile(sdk) as z:
    nombres = set(z.namelist())
    py3 = any(x.endswith(SUF) for x in nombres)
    raiz = next(x for x in z.namelist() if x.endswith("/renpy.py") and x.count("/") == 1).split("/")[0] + "/"
    for nombre in z.namelist():
        if not nombre.startswith(raiz) or nombre.endswith("/"):
            continue
        rel = nombre[len(raiz):]
        if rel == "renpy.py":
            destino = "main.py"
        elif rel.startswith("renpy/"):
            if rel.endswith(".py") and (py3 or nombre + "o" in nombres):
                continue
            if "__pycache__/" in rel:
                if not rel.endswith(SUF):
                    continue
                destino = rel[: -len(SUF)].replace("__pycache__/", "") + ".pyc"
            else:
                destino = rel
        else:
            continue
        p = os.path.join(salida, destino)
        os.makedirs(os.path.dirname(p) or ".", exist_ok=True)
        with open(p, "wb") as f:
            f.write(z.read(nombre))
        n += 1
assert os.path.isfile(os.path.join(salida, "main.py")) and any(os.path.isfile(os.path.join(salida, "renpy/__init__." + e)) for e in ("pyc", "pyo")), "faltan piezas"
print(n, "archivos")
