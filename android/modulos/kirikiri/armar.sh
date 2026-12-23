#!/usr/bin/env bash
# Arma kirikiri-web.zip: Kirikiri SDL2 (MIT) compilado para el navegador con los cambios de REX.
#   bash armar.sh <carpeta de trabajo> <salida.zip>
# Todo va fijado a una versión exacta. Firmado: CAZU
set -euo pipefail
aqui="$(cd "$(dirname "$0")" && pwd)"; trabajo="$1"; salida="$(realpath -m "$2")"
MOTOR=16a55558a7ef7b00cf8ba64db13dffdc5af93271   # github.com/krkrsdl2/krkrsdl2
CAPA=fe6d40e9a1667293ebb053af7f06374b7dac9292    # github.com/krkrsdl2/kag3 (libre: «改変・配布は自由です»)
EMSDK=3.1.24                                     # la misma versión que usa el proyecto original
traer() { mkdir -p "$3" && git -C "$3" init -q && git -C "$3" fetch -q --depth 1 "https://github.com/$1" "$2" && git -C "$3" checkout -q FETCH_HEAD; }
mkdir -p "$trabajo" && cd "$trabajo"
[ -d emsdk ] || git clone -q --depth 1 https://github.com/emscripten-core/emsdk
(cd emsdk && ./emsdk install "$EMSDK" >/dev/null && ./emsdk activate "$EMSDK" >/dev/null)
source emsdk/emsdk_env.sh 2>/dev/null
traer krkrsdl2/krkrsdl2 "$MOTOR" motor
git -C motor submodule update -q --init --recursive --depth 1
traer krkrsdl2/kag3 "$CAPA" capa
python3 -I "$aqui/parches.py" motor
emcmake cmake -S motor -B sale -G Ninja -DCMAKE_BUILD_TYPE=Release -DOPTION_ENABLE_EXTERNAL_PLUGINS=OFF >/dev/null
ninja -C sale krkrsdl2
rm -rf paquete && mkdir -p paquete/rex
cp sale/krkrsdl2.js sale/krkrsdl2.wasm paquete/
cp capa/data/system_polyfill/* paquete/rex/
cp motor/LICENSE paquete/LICENSE-KirikiriSDL2.txt
cp "$aqui/LEEME.txt" paquete/
rm -f "$salida" && (cd paquete && zip -9 -q -r "$salida" .)
sha256sum "$salida"
