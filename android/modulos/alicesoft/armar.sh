#!/usr/bin/env bash
# Arma alicesoft-web.zip: xsystem4 (GPL-2.0+) compilado para el navegador con los cambios de REX.
#   bash armar.sh <carpeta de trabajo> <salida.zip>
# Necesita git, cmake, ninja, flex y bison. Todo va fijado a una versión exacta. Firmado: CAZU
set -euo pipefail
aqui="$(cd "$(dirname "$0")" && pwd)"; trabajo="$1"; salida="$(realpath -m "$2")"
EMSDK=3.1.24
export CMAKE_POLICY_VERSION_MINIMUM=3.5 # CMake 4 ya no acepta los guiones de este Emscripten sin esto
traer() { mkdir -p "$3" && git -C "$3" init -q && git -C "$3" fetch -q --depth 1 "https://github.com/$1" "$2" && git -C "$3" checkout -q FETCH_HEAD; }
mkdir -p "$trabajo" && cd "$trabajo"
[ -d emsdk ] || git clone -q --depth 1 https://github.com/emscripten-core/emsdk
(cd emsdk && ./emsdk install "$EMSDK" >/dev/null && ./emsdk activate "$EMSDK" >/dev/null)
source emsdk/emsdk_env.sh 2>/dev/null
traer nunuhara/xsystem4 5d7336a6eee927b63833bbba4c40316360238f35 motor
git -C motor submodule update -q --init --depth 1 subprojects/libsys4
traer libjpeg-turbo/libjpeg-turbo f29eda648547b36aa594c4116c7764a6c8a079b9 libjpeg-turbo # 3.0.4
traer webmproject/libwebp 845d5476a866141ba35ac133f856fa62f0b7445f libwebp # 1.4.0
traer recp/cglm 1796cc5ce298235b615dc7a4750b8c3ba56a05dd cglm # 0.9.4
python3 -I "$aqui/parches.py" motor
W=(); for x in ANIM_UTILS CWEBP DWEBP GIF2WEBP IMG2WEBP VWEBP WEBPINFO WEBPMUX EXTRAS; do W+=("-DWEBP_BUILD_$x=OFF"); done
emcmake cmake -S libjpeg-turbo -B jt -G Ninja -DCMAKE_BUILD_TYPE=Release -DWITH_SIMD=0 -DENABLE_SHARED=0 -DSIZE_T=4 >/dev/null
emcmake cmake -S libwebp -B wp -G Ninja -DCMAKE_BUILD_TYPE=Release "${W[@]}" >/dev/null
ninja -C jt turbojpeg-static && ninja -C wp webp
emcmake cmake -S "$aqui" -B sale -G Ninja -DCMAKE_BUILD_TYPE=Release -DMOTOR="$PWD/motor" -DDEPS="$PWD" >/dev/null
ninja -C sale
rm -rf paquete && mkdir paquete
cp sale/xsystem4.js sale/xsystem4.wasm sale/xsystem4.data paquete/
cp motor/COPYING paquete/LICENSE-xsystem4.txt
cp motor/fonts/VL-Gothic-Regular.license paquete/LICENSE-VL-Gothic.txt
cp "$aqui/LEEME.txt" paquete/
rm -f "$salida" && (cd paquete && zip -9 -q -r "$salida" .)
sha256sum "$salida"
