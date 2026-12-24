#!/bin/sh
# Uso: renpy.sh <SDK de Ren'Py> <menú ya preparado .rpy> <carpeta vacía>. Guarda, carga y compara.
set -e
AQUI=$(cd "$(dirname "$0")" && pwd)
export SDL_AUDIODRIVER=dummy
for modo in con sin; do
  J="$3/$modo"; mkdir -p "$J/game"; cp "$AQUI/prueba.rpy" "$2" "$J/game/"
  export REX_SALIDA="$J/salida.txt" REX_CAPTURA="$J/menu.png"
  [ $modo = sin ] && export REX_SIN=1 || unset REX_SIN
  REX_MODO=guardar xvfb-run -a "$1/renpy.sh" "$J" run
  REX_MODO=cargar xvfb-run -a "$1/renpy.sh" "$J" run
  echo "== $modo retain_after_load =="; cat "$J/salida.txt"
done
