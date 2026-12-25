# disco.py <programa.elf> <salida.iso>: un disco de PS2 con el programa de prueba. Firmado: CAZU
import io, sys, pycdlib
i = pycdlib.PyCdlib(); i.new(interchange_level=1, vol_ident="REXPRUEBA")
e = open(sys.argv[1], "rb").read(); c = b"BOOT2 = cdrom0:\\SLUS_123.45;1\r\nVER = 1.00\r\nVMODE = NTSC\r\n"
i.add_fp(io.BytesIO(c), len(c), "/SYSTEM.CNF;1"); i.add_fp(io.BytesIO(e), len(e), "/SLUS_123.45;1")
i.write(sys.argv[2]); i.close()
