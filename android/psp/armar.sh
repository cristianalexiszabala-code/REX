#!/usr/bin/env bash
# Compila el «PSP de REX»: PPSSPP en una versión fija, con los cambios de parches/. Firmado: CAZU
#   armar.sh <carpeta de trabajo> <arm64-v8a|x86_64|linux|windows> <salida.zip o .so>
# «windows» se corre en Windows, dentro de MSYS2, y usa el compilador de Visual Studio como libretro.
# Necesita cmake, ninja y, para celular, ANDROID_NDK_HOME.
set -euo pipefail
# Fija a propósito: el PPSSPP que se baja de libretro cambia cada día y nadie lo prueba antes con REX.
VERSION=bd751b9e7060618a7f9747385ca2afaaafc69e48
AQUI=$(cd "$(dirname "$0")" && pwd); T=$1; ABI=$2; SALE=$(realpath -m "$3"); F=$T/ppsspp
if [ ! -f "$F/.rex-listo" ]; then
  rm -rf "$F"; mkdir -p "$F"; cd "$F"
  git init -q; git remote add origin https://github.com/hrydgard/ppsspp
  for i in 1 2 3; do git fetch -q --depth 1 origin "$VERSION" && break; [ $i = 3 ] && exit 1; sleep $((i * 20)); done
  git checkout -q FETCH_HEAD
  for i in 1 2 3; do git submodule update -q --init --recursive --depth 1 --jobs 8 ext assets libretro && break; [ $i = 3 ] && exit 1; sleep $((i * 20)); done
  cp "$AQUI"/../luz/*.h GPU/Common/
  for p in "$AQUI"/parches/*.patch; do tr -d "\r" < "$p" | git apply --whitespace=nowarn; done
  touch .rex-listo
fi
if [ "$ABI" = windows ]; then
  make -C "$F/libretro" platform=windows_msvc2019_desktop_x64 -j"$(nproc)"
  D=$(mktemp -d); cp "$F/libretro/ppsspp_libretro.dll" "$D/rexpsp_libretro.dll"
  rm -f "$SALE"; (cd "$D" && zip -q -9 "$SALE" rexpsp_libretro.dll); ls -l "$SALE"; exit
fi
M=(-S "$F" -B "$T/$ABI" -G Ninja -Wno-dev -DCMAKE_BUILD_TYPE=Release -DLIBRETRO=ON -DHEADLESS=OFF)
if [ "$ABI" != linux ]; then
  # c++_static: no hay que llevar otra biblioteca. 16384: los Android nuevos con páginas de 16 KB.
  M+=(-DCMAKE_TOOLCHAIN_FILE="$ANDROID_NDK_HOME/build/cmake/android.toolchain.cmake" -DANDROID_ABI="$ABI" -DANDROID_PLATFORM=android-24
      -DANDROID_STL=c++_static -DANDROID_SUPPORT_FLEXIBLE_PAGE_SIZES=ON -DCMAKE_SHARED_LINKER_FLAGS="-Wl,-z,max-page-size=16384")
fi
cmake "${M[@]}"; ninja -C "$T/$ABI"
SO=$(find "$T/$ABI" -name 'ppsspp_libretro*.so' | head -1)
if [ "$ABI" = linux ]; then cp "$SO" "$SALE"; exit; fi
D=$(mktemp -d); LLVM=$(echo "$ANDROID_NDK_HOME"/toolchains/llvm/prebuilt/*/bin)
"$LLVM/llvm-strip" --strip-unneeded -o "$D/rexpsp_libretro_android.so" "$SO"
"$LLVM/llvm-readelf" -d "$D/rexpsp_libretro_android.so" | grep NEEDED
"$LLVM/llvm-readelf" --dyn-syms "$D/rexpsp_libretro_android.so" | grep ' retro_run$' >/dev/null  # sin -q: cerraría la tubería y el error 74 tumbaría esto
rm -f "$SALE"; (cd "$D" && zip -q -9 "$SALE" rexpsp_libretro_android.so); ls -l "$SALE"
