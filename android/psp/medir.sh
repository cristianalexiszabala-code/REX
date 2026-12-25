#!/usr/bin/env bash
# medir.sh núcleo.so… : la escena de banco/ con cada núcleo, por OpenGL y por Vulkan, sin pantalla. Firmado: CAZU
set -u; C=$(cd "$(dirname "$0")/../rex-movil/ps1" && pwd)/target/release/examples/correr
export CONSOLA=psp EGL_PLATFORM=surfaceless VENTANA=1
uname -m; nproc; mal=0
for v in 1 2 3; do for s in "$@"; do for g in opengl vulkan; do
  AJUSTES="{\"rex_grafica\":\"$g\"}" timeout 120 "$C" "$s" /tmp/j/banco.pbp 300 /tmp/o.ppm ahorro > /tmp/s.txt 2>&1 || mal=1
  echo "$v $g $(basename "$s"): $(grep -o '300 cuadros en [^,]*' /tmp/s.txt || { tail -5 /tmp/s.txt; }) · $(grep -o 'rápida .*' /tmp/s.txt)"
done; done; done
exit $mal
