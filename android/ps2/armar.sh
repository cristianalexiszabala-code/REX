#!/usr/bin/env bash
# Compila el motor de PS2 sin BIOS de REX: Play! en una versión fija, con los cambios de parches/. Firmado: CAZU
#   armar.sh <carpeta de trabajo> <arm64-v8a|x86_64|linux|windows> <salida.zip o .so>
# Necesita cmake y ninja; para celular, ANDROID_NDK_HOME; «windows» se corre en Windows (Git Bash) con Visual Studio.
set -euo pipefail
# Fija a propósito, como la de PSP: solo se cambia después de probarla con banco/juego.
VERSION=fcca0c4ad8dc6cbc4f182194a067247a9c564f7c
AQUI=$(cd "$(dirname "$0")" && pwd); T=$1; ABI=$2; SALE=$3; case $SALE in /*|?:*) ;; *) SALE=$PWD/$SALE ;; esac; F=$T/play
if [ ! -f "$F/.rex-listo" ]; then
  rm -rf "$F"; mkdir -p "$F"; cd "$F"
  git init -q; git config core.autocrlf false; git remote add origin https://github.com/jpd002/Play-
  for i in 1 2 3; do git fetch -q --depth 1 origin "$VERSION" && break; [ $i = 3 ] && exit 1; sleep $((i * 20)); done
  git checkout -q FETCH_HEAD
  for i in 1 2 3; do git -c core.autocrlf=false submodule update -q --init --recursive --depth 1 --jobs 8 deps && break; [ $i = 3 ] && exit 1; sleep $((i * 20)); done
  cp "$AQUI"/../luz/*.h Source/gs/GSH_OpenGL/
  for p in "$AQUI"/parches/*.patch; do git apply --whitespace=nowarn "$p"; done
  touch .rex-listo
fi
M=(-S "$F" -B "$T/$ABI" -Wno-dev -DCMAKE_BUILD_TYPE=Release -DBUILD_LIBRETRO_CORE=ON -DBUILD_PLAY=OFF -DBUILD_TESTS=OFF)
if [ "$ABI" = windows ]; then
  # MultiThreaded: no pide instalar nada de Microsoft.
  cmake "${M[@]}" -A x64 -DCMAKE_POLICY_DEFAULT_CMP0091=NEW -DCMAKE_MSVC_RUNTIME_LIBRARY=MultiThreaded
  cmake --build "$T/$ABI" --config Release --target play_libretro --parallel -- -v:m -clp:ErrorsOnly
  D=$(mktemp -d); cp "$T/$ABI/Source/ui_libretro/Release/play_libretro.dll" "$D/rexps2_libretro.dll"
  rm -f "$SALE"; (cd "$D" && 7z a -tzip -mx9 "$SALE" rexps2_libretro.dll > /dev/null); ls -l "$SALE"; exit
fi
if [ "$ABI" != linux ]; then
  M+=(-DCMAKE_TOOLCHAIN_FILE="$ANDROID_NDK_HOME/build/cmake/android.toolchain.cmake" -DANDROID_ABI="$ABI" -DANDROID_PLATFORM=android-24
      -DANDROID_STL=c++_static -DANDROID_SUPPORT_FLEXIBLE_PAGE_SIZES=ON -DCMAKE_SHARED_LINKER_FLAGS="-Wl,-z,max-page-size=16384")
fi
cmake -G Ninja "${M[@]}"; ninja -C "$T/$ABI" play_libretro
SO=$(find "$T/$ABI" -name 'play_libretro*.so' | head -1)
if [ "$ABI" = linux ]; then cp "$SO" "$SALE"; exit; fi
D=$(mktemp -d); LLVM=$(echo "$ANDROID_NDK_HOME"/toolchains/llvm/prebuilt/*/bin); S=$D/rexps2_libretro_android.so
"$LLVM/llvm-strip" --strip-unneeded -o "$S" "$SO"
"$LLVM/llvm-readelf" -d "$S" | grep NEEDED
# REX le pasa Java por este nombre; sin él se cerraría al arrancar. (Sin -q: cerraría la tubería y tumbaría esto.)
for n in retro_run _ZN9Framework7CJavaVM9SetJavaVMEP7_JavaVM; do "$LLVM/llvm-readelf" --dyn-syms "$S" | grep " $n\$" > /dev/null; done
rm -f "$SALE"; (cd "$D" && zip -q -9 "$SALE" rexps2_libretro_android.so); ls -l "$SALE"
