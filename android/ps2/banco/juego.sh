#!/bin/bash
# juego.sh <carpeta de ps2dev> <salida.iso>: arma el juego libre de prueba. ps2dev sale de github.com/ps2dev/ps2dev (Releases);
# además hace falta pycdlib (pip). Firmado: CAZU
set -euo pipefail
aqui=$(cd "$(dirname "$0")" && pwd); S=$1/ps2sdk; t=$(mktemp -d); trap 'rm -rf "$t"' EXIT
"$1/ee/bin/mips64r5900el-ps2-elf-gcc" -D_EE -G0 -O2 -I"$S/ee/include" -I"$S/common/include" -I"$S/samples/draw/cube" -L"$S/ee/lib" -T"$S/ee/startup/linkfile" \
  "$aqui/juego.c" -o "$t/j.elf" -Wl,-zmax-page-size=128 -laudsrv -lcdvd -ldraw -lgraph -lmath3d -lpacket -ldma -lm -lpatches
python3 - "$t/j.elf" "$S/iop/irx" "$2" <<'P'
import array, io, sys, pycdlib
i = pycdlib.PyCdlib(); i.new(interchange_level=1, vol_ident="REXPRUEBA")
def pon(n, d): i.add_fp(io.BytesIO(d), len(d), f"/{n};1")
pon("SYSTEM.CNF", b"BOOT2 = cdrom0:\\SLUS_123.45;1\r\nVER = 1.00\r\nVMODE = NTSC\r\n")
pon("SLUS_123.45", open(sys.argv[1], "rb").read())
pon("LIBSD.IRX", open(sys.argv[2] + "/freesd.irx", "rb").read()); pon("AUDSRV.IRX", open(sys.argv[2] + "/audsrv.irx", "rb").read())
pon("ZDATOS.BIN", array.array("I", range(16 << 18)).tobytes())
i.write(sys.argv[3]); i.close()
P
