# rar.py <archivo> <salida.rar>: un .rar 4 sin comprimir, para las pruebas. Firmado: CAZU
import os, struct, sys, zlib
d = open(sys.argv[1], "rb").read(); n = os.path.basename(sys.argv[1]).encode()
bloque = lambda b: struct.pack("<H", zlib.crc32(b) & 0xffff) + b
with open(sys.argv[2], "wb") as f:
    f.write(b"Rar!\x1a\x07\0" + bloque(b"s\0\0\x0d\0" + bytes(6)))
    f.write(bloque(struct.pack("<BHHIIBIIBBHI", 0x74, 0x8000, 32 + len(n), len(d), len(d), 2, zlib.crc32(d), 0x50210000, 20, 0x30, len(n), 32) + n) + d)
    f.write(bloque(b"\x7b\0\x40\x07\0"))
