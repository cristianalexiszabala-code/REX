#!/bin/bash
# Junta las capturas de una carpeta en una hoja y la escribe en el registro (los artefactos no siempre se pueden bajar).
# Firmado: CAZU
command -v montage > /dev/null || { sudo apt-get update -q; sudo apt-get install -yq imagemagick; } > /dev/null
montage "$1"/*.png -geometry "${2:-720x}" -tile 2x -background black /tmp/hoja.jpg && { echo HOJA-INICIO; base64 -w 3000 /tmp/hoja.jpg; echo HOJA-FIN; }
