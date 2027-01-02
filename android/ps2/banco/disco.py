# disco.py <salida.iso> [carpeta]: el disco del juego libre de prueba, o el de otra carpeta. No necesita nada más que Python. Firmado: CAZU
import array, pathlib, struct, sys
aqui = pathlib.Path(sys.argv[2] if len(sys.argv) > 2 else pathlib.Path(__file__).resolve().parent / "juego")
dos = lambda n, f: struct.pack("<" + f, n) + struct.pack(">" + f, n)
archivos = sorted([(f.name.upper(), f.read_bytes()) for f in aqui.iterdir() if f.suffix != ".txt"] + [("SYSTEM.CNF", b"BOOT2 = cdrom0:\\SLUS_123.45;1\r\nVER = 1.00\r\nVMODE = NTSC\r\n")])
archivos.append(("ZDATOS.BIN", array.array("I", range(16 << 18)).tobytes()))  # cada palabra vale su posición
def entrada(nombre, donde, mide, carpeta):
    n = nombre if isinstance(nombre, bytes) else (nombre + ";1").encode()
    r = bytes([0]) + dos(donde, "I") + dos(mide, "I") + bytes([126, 12, 27, 0, 0, 0, 0]) + bytes([2 if carpeta else 0, 0, 0]) + dos(1, "H") + bytes([len(n)]) + n
    r += b"\0" * (1 - len(n) % 2)
    return bytes([len(r) + 1]) + r
en, raiz, cuerpo = 21, entrada(b"\0", 20, 2048, True) + entrada(b"\1", 20, 2048, True), b""
for n, d in archivos:
    raiz += entrada(n, en, len(d), False); d += b"\0" * (-len(d) % 2048); cuerpo += d; en += len(d) // 2048
tabla = lambda o: bytes([1, 0]) + struct.pack(o + "IH", 20, 1) + b"\0\0"
fecha = b"0" * 16 + b"\0"
pvd = b"\1CD001\1\0" + b"PLAYSTATION".ljust(32) + b"REXPRUEBA".ljust(32) + bytes(8) + dos(en, "I") + bytes(32) + dos(1, "H") * 2 + dos(2048, "H") + dos(10, "I")
pvd += struct.pack("<II", 18, 0) + struct.pack(">II", 19, 0) + entrada(b"\0", 20, 2048, True) + b" " * 623 + fecha * 4 + b"\1\0"
b = lambda x: x.ljust(2048, b"\0")
pathlib.Path(sys.argv[1]).write_bytes(bytes(16 * 2048) + b(pvd) + b(b"\xffCD001\1") + b(tabla("<")) + b(tabla(">")) + b(raiz) + cuerpo)
