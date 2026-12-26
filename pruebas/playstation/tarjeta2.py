#!/usr/bin/env python3
"""Escribir en tarjetas de PS2, comprobado con otro programa (mymc, dominio público: pip install mymcplusplus).
mymc crea la tarjeta con dos partidas, REX mete las suyas y mymc las lee y revisa la tarjeta. Firmado: CAZU
Uso: python3 tarjeta2.py [carpeta de mymcplusplus]"""
import os, subprocess, sys, tempfile
if len(sys.argv) > 1: sys.path.insert(0, sys.argv[1])
from mymcplusplus import ps2mc
AQUI = os.path.dirname(os.path.abspath(__file__))

def abrir(p, crear=None):
    f = open(p, "w+b" if crear else "r+b")
    return f, (ps2mc.ps2mc(f, True, crear) if crear else ps2mc.ps2mc(f))

def leer(mc, r):
    f = mc.open(r, "rb"); b = f.read(); f.close(); return b

for ecc in (True, False):
    d = tempfile.mkdtemp()
    p = os.path.join(d, "vieja.ps2")
    f, mc = abrir(p, (ecc, 512, 16, 16384))
    antes = {}
    for n in ("BASLUS-21328", "BESLES-5"):
        mc.mkdir("/" + n)
        for a, tam in (("uno.dat", 70001), ("icon.sys", 964)):
            b = os.urandom(tam); antes[f"/{n}/{a}"] = b
            g = mc.open(f"/{n}/{a}", "wb"); g.write(b); g.close()
    mc.close(); f.close()
    subprocess.run(["cargo", "test", "-q", "--release", "--manifest-path", os.path.join(AQUI, "../../android/rex-movil/ps1/Cargo.toml"), "tarjeta2"],
                   env={**os.environ, "REX_PS2": p, "REX_PS2_SALE": d}, check=True)
    # Lo que hace «Partidas al día solas»: PC → celular → PC.
    subprocess.run(["cargo", "test", "-q", "--lib", "--manifest-path", os.path.join(AQUI, "../../android/rex-movil/src-tauri/Cargo.toml"), "ps2_del_pc"],
                   env={**os.environ, "REX_PS2": p}, check=True)
    f, mc = abrir(os.path.join(d, "nueva.ps2"))
    for r, b in antes.items(): assert leer(mc, r) == b, r
    x = lambda n, s: bytes((i * 31 + s) & 255 for i in range(n))
    assert leer(mc, "/BASLUS-00008X/b.bin") == x(300000, 8) and leer(mc, "/BASLUS-00008X/vacio") == b""
    assert leer(mc, "/BASLUS-00003X/BASLUS-00003X") == x(500001, 9) and leer(mc, "/BASLUS-00004X/poco") == x(5, 7)
    assert mc.check(), "mymc encontró errores"
    # Que mymc pueda seguir usándola.
    g = mc.open("/BASLUS-00004X/otro", "wb"); g.write(b"hola"); g.close()
    mc.rmdir("/BASLUS-00003X"); assert mc.check()
    mc.close(); f.close()
    print("ecc" if ecc else "sin ecc", "OK")
