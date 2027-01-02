#!/bin/bash
# Ray tracing en juegos de PC con DirectX 9, en Linux con wine: todas las formas de dibujar de examples/escena3d9.rs, con y sin
# REX. Uso: rayos9.sh carpeta-con-escena3d9.exe-y-rex_gancho9.dll. Pide wine y una pantalla (xvfb-run). Si se compila con
# mingw, que no sea con Rust 1.101: su enlazador estropea las variables de cada hilo en las .dll (con MSVC no pasa). CAZU
set -euo pipefail
T=$(realpath "$1"); S=$PWD/dx-salida9; J=$(mktemp -d); mkdir -p "$S" "$J/rex_hd"
# El traductor de sombreadores de wine no llega a DirectX 9: se prueba con el de Microsoft, que viene en este paquete de PyPI.
curl -sfL --retry 4 -o "$J/p.zip" https://files.pythonhosted.org/packages/66/61/23013c3c37c638fc9f364880fde2e1d0c2306c4d07c2e0c2a606796debee/ogre_python-14.6.6-cp312-cp312-win_amd64.whl
echo "45935f8e05a96526cb11c48e83963c4da6185f2a5f502b46186124f5425b41e3  $J/p.zip" | sha256sum -c -
python3 -I -c "import sys,zipfile; open(sys.argv[2],'wb').write(zipfile.ZipFile(sys.argv[1]).read('ogre_python.libs/d3dcompiler_47.dll'))" "$J/p.zip" "$J/d3dcompiler_47.dll"
cp "$T/escena3d9.exe" "$J/"; cd "$J"
correr() { env -i HOME="$J" PATH="$PATH" DISPLAY="$DISPLAY" XAUTHORITY="${XAUTHORITY:-}" WINEPREFIX="$J/pfx" WINEDLLOVERRIDES="d3d9=n,b;d3dcompiler_47=n;mscoree=;mshtml=" WINEDEBUG=-all LIBGL_ALWAYS_SOFTWARE=1 timeout 180 wine escena3d9.exe "$1" "$2" "$3"; }
for m in directo copia reves arma propia reinicio ex plano sinmarcas cielo muestras; do
  rm -f d3d9.dll rex_hd/*
  correr "sin_$m.ppm" 1 $m > reg.txt 2>&1 || { cat reg.txt; echo "la escena no abre ni sin REX ($m)"; exit 1; }
  cp "$T/rex_gancho9.dll" d3d9.dll; echo nivel=3 > rex_hd/rayos.txt
  correr "con_$m.ppm" 10 $m > reg.txt 2>&1 || { cat reg.txt; echo "se cerró con los rayos ($m)"; exit 1; }
  cat reg.txt; cp "sin_$m.ppm" "con_$m.ppm" "$S/"
  python3 -I - "$m" "sin_$m.ppm" "con_$m.ppm" rex_hd/rayos_estado.txt reg.txt <<'P'
import re, sys
m, a, b, e, r = sys.argv[1:]
W, H = 960, 540
a, b = (open(f, "rb").read()[-W * H * 3:] for f in (a, b))
e, r = open(e).read(), open(r, errors="replace").read()
def cambio(x0, y0, x1, y1):
    v = [abs(a[k] - b[k]) for y in range(y0, y1, 3) for x in range(x0, x1, 3) for k in [(y * W + x) * 3 + 1]]
    return sum(v) / len(v)
todo, marcas = cambio(0, 0, W, H), cambio(30, 20, 234, 38) + cambio(748, 464, 930, 508)
print(f"DirectX 9 {m}: cambia {todo:.2f}, marcadores {marcas:.2f}, {' '.join(e.split())}")
mal = []
if not re.search(r"al cerrar: 0\b", r): mal.append("dejó cosas sin soltar")
if m in ("plano", "muestras"):
    if todo > 0.01: mal.append("cambió algo que no debía")
    if m == "muestras" and "antialias=1" not in e: mal.append("no avisó del antialias")
else:
    if todo < 2: mal.append("no se notó la luz")
    if m != "sinmarcas" and marcas > 0: mal.append("tocó los marcadores")
    if "piso=1" not in e: mal.append("no encontró el piso")
if mal: sys.exit(f"{m}: " + ", ".join(mal))
P
done
rm -rf "$J"
