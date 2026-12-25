# rar.py <archivo> <salida.rar> [clave]: un .rar 4 sin comprimir, con clave si se da, para las pruebas. Firmado: CAZU
import hashlib, os, struct, subprocess, sys, zlib
d = open(sys.argv[1], "rb").read(); n = os.path.basename(sys.argv[1]).encode()
bloque = lambda b: struct.pack("<H", zlib.crc32(b) & 0xffff) + b
datos, marcas, sal = d, 0x8000, b""
if len(sys.argv) > 3:
    sal = b"REXPRUEB"; marcas |= 0x404
    base = sys.argv[3].encode("utf-16le") + sal; h = hashlib.sha1(); iv = b""
    for i in range(0x40000):
        h.update(base + struct.pack("<I", i)[:3])
        if i % 0x4000 == 0: iv += h.digest()[19:]
    k = struct.pack("<4I", *struct.unpack(">4I", h.digest()[:16]))
    datos = subprocess.run(["openssl", "enc", "-aes-128-cbc", "-nopad", "-K", k.hex(), "-iv", iv.hex()], input=d + bytes(-len(d) % 16), stdout=subprocess.PIPE, check=True).stdout
with open(sys.argv[2], "wb") as f:
    f.write(b"Rar!\x1a\x07\0" + bloque(b"s\0\0\x0d\0" + bytes(6)))
    f.write(bloque(struct.pack("<BHHIIBIIBBHI", 0x74, marcas, 32 + len(n) + len(sal), len(datos), len(d), 2, zlib.crc32(d), 0x50210000, 29, 0x30, len(n), 32) + n + sal) + datos)
    f.write(bloque(b"\x7b\0\x40\x07\0"))
