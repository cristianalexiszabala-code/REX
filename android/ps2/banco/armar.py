# armar.py <salida.bin>: arma el arranque libre de prueba (arranque.s) del tamaño que espera el motor de PS2.
# Necesita clang, ld.lld y llvm-objcopy. Firmado: CAZU
import pathlib, struct, subprocess, sys, tempfile
aqui = pathlib.Path(__file__).resolve().parent
version = b"0100PC20261227"  # «P»: así reconoce el motor un arranque libre
with tempfile.TemporaryDirectory() as d:
    t = pathlib.Path(d)
    # La lista de lo que hay adentro: RESET (el programa), ROMDIR (esta lista) y ROMVER (la versión).
    # RESET ocupa 4 KB y la lista va después, como en cualquier otra.
    subprocess.run(["clang", "--target=mipsel-linux-gnu", "-march=mips3", "-mabi=32", "-mno-abicalls", "-c", aqui / "arranque.s", "-o", t / "a.o"], check=True)
    subprocess.run(["ld.lld", "-Ttext=0xBFC00000", "-e", "_start", t / "a.o", "-o", t / "a.elf"], check=True)
    subprocess.run(["llvm-objcopy", "-O", "binary", "-j", ".text", t / "a.elf", t / "a.bin"], check=True)
    a = (t / "a.bin").read_bytes()
assert len(a) <= 4096
fila = lambda n, l: struct.pack("<10sHI", n, 0, l)
lista = fila(b"RESET", 4096) + fila(b"ROMDIR", 64) + fila(b"ROMVER", len(version)) + bytes(16)
rom = (a.ljust(4096, b"\0") + lista + version).ljust(4 << 20, b"\0")
pathlib.Path(sys.argv[1]).write_bytes(rom)
