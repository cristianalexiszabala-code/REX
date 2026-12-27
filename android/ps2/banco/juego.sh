#!/bin/bash
# juego.sh <carpeta de ps2dev>: compila el juego libre de prueba en juego/; el disco lo arma disco.py. ps2dev sale de
# github.com/ps2dev/ps2dev (Releases). Firmado: CAZU
set -euo pipefail
cd "$(dirname "$0")"; S=$1/ps2sdk; mkdir -p juego
"$1/ee/bin/mips64r5900el-ps2-elf-gcc" -s -D_EE -G0 -O2 -I"$S/ee/include" -I"$S/common/include" -I"$S/samples/draw/cube" -L"$S/ee/lib" -T"$S/ee/startup/linkfile" \
  juego.c -o juego/SLUS_123.45 -Wl,-zmax-page-size=128 -laudsrv -lcdvd -ldraw -lgraph -lmath3d -lpacket -ldma -lm -lpatches
cp "$S/iop/irx/freesd.irx" juego/LIBSD.IRX; cp "$S/iop/irx/audsrv.irx" juego/AUDSRV.IRX; cp "$S/LICENSE" juego/LICENCIA_PS2SDK.txt
