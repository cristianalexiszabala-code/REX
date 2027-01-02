#!/usr/bin/env bash
# Compila el motor de PS1 de REX: PCSX ReARMed (GPL 2.0 o posterior) en una versión fija. Firmado: CAZU
#   armar.sh <carpeta de trabajo> <arm64-v8a|x86_64|linux|windows> <salida.zip o .so>
# Para celular necesita ANDROID_NDK_HOME; «windows» se corre dentro de MSYS2 (MINGW64: gcc, make, zip).
# No pide BIOS: el motor trae su propio arranque. El archivo conserva su nombre: es el mismo motor, probado con REX.
set -euo pipefail
VERSION=e18c57469424764a191275868fa292da5899cb42
AQUI=$(cd "$(dirname "$0")" && pwd); T=$1; ABI=$2; SALE=$(realpath -m "$3"); F=$T/pcsx
if [ ! -f "$F/.rex-listo" ]; then
  rm -rf "$F"; mkdir -p "$F"; cd "$F"
  git init -q; git config core.autocrlf false; git remote add origin https://github.com/libretro/pcsx_rearmed
  for i in 1 2 3; do git fetch -q --depth 1 origin "$VERSION" && break; [ $i = 3 ] && exit 1; sleep $((i * 20)); done
  git checkout -q FETCH_HEAD
  for i in 1 2 3; do git -c core.autocrlf=false submodule update -q --init --recursive --depth 1 --jobs 8 && break; [ $i = 3 ] && exit 1; sleep $((i * 20)); done
  cp -r "$AQUI/rex" rex; cp "$AQUI"/../luz/*.h rex/
  for p in "$AQUI"/parches/*.patch; do tr -d "\r" < "$p" | git apply --whitespace=nowarn; done  # en Windows llega con CRLF
  touch .rex-listo
fi
D=$(mktemp -d)
case $ABI in
  linux) make -C "$F" -f Makefile.libretro platform=unix -j"$(nproc)"; cp "$F/pcsx_rearmed_libretro.so" "$SALE"; exit ;;
  windows) make -C "$F" -f Makefile.libretro platform=win -j"$(nproc)"; N=pcsx_rearmed_libretro.dll; strip -o "$D/$N" "$F/$N" ;;
  *)
    "$ANDROID_NDK_HOME/ndk-build" -C "$F/jni" APP_ABI="$ABI" APP_PLATFORM=android-24 NDK_LIBS_OUT="$T/libs" NDK_OUT="$T/obj" -j"$(nproc)"
    N=pcsx_rearmed_libretro_android.so; cp "$T/libs/$ABI/libretro.so" "$D/$N"
    LLVM=$(echo "$ANDROID_NDK_HOME"/toolchains/llvm/prebuilt/*/bin)
    "$LLVM/llvm-readelf" -d "$D/$N" | grep NEEDED
    "$LLVM/llvm-readelf" --dyn-syms "$D/$N" | grep ' retro_run$' > /dev/null
    "$LLVM/llvm-readelf" --dyn-syms "$D/$N" | grep ' retro_rex_luz$' > /dev/null ;;
esac
rm -f "$SALE"; (cd "$D" && zip -q -9 "$SALE" "$N"); ls -l "$SALE"
