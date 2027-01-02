# cuarto.py <carpeta> [0,0.06,0.12,0.06]: el cuarto de prueba de los rayos (el de android/psp/banco/cuarto.py) para PS2, sin
# ps2dev: escribe el programa y los dibujos ya hechos. Lo segundo es dónde va la cámara en cada cuadro. Después,
# disco.py <salida.iso> <carpeta>. Necesita Pillow. Las barras de encima son «marcadores»: no deben cambiar. Firmado: CAZU
import math, pathlib, struct, sys
aqui = pathlib.Path(__file__).resolve().parent; g = {}
exec((aqui.parents[1] / "psp/banco/cuarto.py").read_text().split("\nP=[(0,0)")[0], g)
PASO = [float(x) for x in (sys.argv[2] if len(sys.argv) > 2 else "0,0").split(",")]
W, H = 640, 448; FB = (0, 140); ZB = 280; TX = (420 * 32, 420 * 32 + 64); cam = math.cos(.12), math.sin(.12); t = 1 / math.tan(math.radians(30))
ad = lambda r, v: struct.pack("<QQ", v & (1 << 64) - 1, r)
def punto(p, x0):
    x, y, z = p[0] + x0, p[1] * cam[0] - p[2] * cam[1] - .4, p[1] * cam[1] + p[2] * cam[0] - 4.2
    return x, y, z
LADOS = (lambda p: -p[2] - .5, lambda p: p[0] - 3 * p[2], lambda p: -p[0] - 3 * p[2], lambda p: p[1] - 3 * p[2], lambda p: -p[1] - 3 * p[2])
def recorta(tri):  # contra el plano de cerca y lo que cabe en el GS, como hace cada juego
    for lado in LADOS:
        sale = []
        for i, a in enumerate(tri):
            b = tri[(i + 1) % len(tri)]; da, db = lado(a[0]), lado(b[0])
            if da >= 0: sale.append(a)
            if (da >= 0) != (db >= 0): k = da / (da - db); sale.append(tuple(tuple(u + (v - u) * k for u, v in zip(m, n)) for m, n in zip(a, b)))
        tri = sale
    return tri
def vertice(p, uv, c, textura):
    q = 1 / -p[2]; x, y = 2048 + p[0] * t * .75 * q * W / 2, 2048 - p[1] * t * q * H / 2; z = int((2 ** 24 - 1) * .5 * q)
    f = lambda v: struct.unpack("<I", struct.pack("<f", v))[0]
    r = ad(1, c[0] | c[1] << 8 | c[2] << 16 | 0x80 << 24 | f(q) << 32)
    if textura: r += ad(2, f(uv[0] * q) | f(uv[1] * q) << 32)
    return r + ad(5, max(0, min(65535, int(x * 16))) | max(0, min(65535, int(y * 16))) << 16 | z << 32)
V = [struct.unpack_from("<Ifff", g["V"], i * 16) for i in range(len(g["V"]) // 16)]
G = [struct.unpack_from("<ffIfff", g["G"], i * 24) for i in range(len(g["G"]) // 24)]
def dibuja(tris, x0, textura):
    o = b""
    for tri in tris:
        r = recorta([(punto(p, x0), uv, c) for p, uv, c in tri])
        for i in range(1, len(r) - 1): o += b"".join(vertice(p, uv, [int(k) for k in c], textura) for p, uv, c in (r[0], r[i], r[i + 1]))
    return o
def parte(a, b, c, d, n):  # un cuadrado en n x n, que es como vienen los pisos
    m = lambda p, q, k: tuple(tuple(x + (y - x) * k for x, y in zip(u, v)) for u, v in zip(p, q))
    e = lambda i, j: m(m(a, b, i / n), m(d, c, i / n), j / n)
    for i in range(n):
        for j in range(n): yield e(i, j), e(i + 1, j), e(i + 1, j + 1); yield e(i, j), e(i + 1, j + 1), e(i, j + 1)
rgb = lambda c: (c & 255, c >> 8 & 255, c >> 16 & 255)
solidos = [[((x, y, z), (0, 0), rgb(c)) for c, x, y, z in V[i:i + 3]] for i in range(0, len(V), 3)]
q = [((x, y, z), (u, v), tuple(k / 2 for k in rgb(c))) for u, v, c, x, y, z in G]
piso, reja = list(parte(q[0], q[1], q[2], q[5], 8)), list(parte(q[6], q[7], q[8], q[11], 4))
def barra(x, y, X, Y, c): return ad(1, c) + ad(5, (2048 - 320 + x) * 16 | (2048 - 224 + y) * 16 << 16) + ad(5, (2048 - 320 + X) * 16 | (2048 - 224 + Y) * 16 << 16)
def lista(k, x0):
    o = ad(0x4C, FB[k] | 10 << 16) + ad(0x4E, ZB | 1 << 24) + ad(0x18, (2048 - 320) * 16 | (2048 - 224) * 16 << 32) + ad(0x40, (W - 1) << 16 | (H - 1) << 48)
    o += ad(0x1A, 1) + ad(0x46, 1) + ad(0x45, 0) + ad(0x3B, 0x80 << 32) + ad(0x47, 3 << 15 | 1 << 16 & 0) + ad(0x08, 0) + ad(0x14, 1 << 5 | 1 << 6)
    o += ad(0x47, 1 << 16 | 1 << 17) + ad(0, 6) + barra(0, 0, W, H, 0x604020) + ad(0x47, 1 << 16 | 2 << 17)
    o += ad(0, 3 | 1 << 3) + dibuja(solidos, x0, False)
    tex = lambda i: ad(0x06, TX[i] | 1 << 14 | 6 << 26 | 6 << 30 | 1 << 34)
    o += tex(0) + ad(0, 3 | 1 << 3 | 1 << 4) + dibuja(piso, x0, True)
    o += tex(1) + ad(0x47, 1 | 5 << 1 | 0x40 << 4 | 1 << 16 | 2 << 17) + ad(0, 3 | 1 << 3 | 1 << 4) + dibuja(reja, x0, True)
    o += ad(0x4E, ZB | 1 << 24 | 1 << 32) + ad(0x47, 1 << 16 | 1 << 17) + ad(0, 6)
    o += barra(16, 16, 200, 56, 0x202020) + barra(21, 23, 160, 49, 0x30d040) + barra(506, 382, 624, 428, 0xe0e0e0)
    return o
def etiquetas(o):
    n = len(o) // 16; s = b""
    for i in range(0, n, 30000): m = min(30000, n - i); s += struct.pack("<QQ", m | (1 << 15 if i + m == n else 0) | 1 << 60, 14) + o[i * 16:(i + m) * 16]
    return s
sube = b""
for i, im in enumerate((g["T1"], g["T2"])):
    d = bytes(x // 2 + 1 if k % 4 == 3 and x else x for k, x in enumerate(im.tobytes()))
    sube += struct.pack("<QQ", 4 | 1 << 60, 14) + ad(0x50, TX[i] << 32 | 1 << 48) + ad(0x51, 0) + ad(0x52, 64 | 64 << 32) + ad(0x53, 0) + struct.pack("<QQ", 1024 | 1 << 15 | 2 << 58, 0) + d
BASE, DATOS = 0x100000, 0x101000
partes = [sube] + [etiquetas(lista(k & 1, x)) for k, x in enumerate(PASO)]; donde = []; dato = b""
for p in partes: donde.append((DATOS + len(dato), len(p) // 16)); dato += p
C = []
def li(r, x): C.extend([0x3C000000 | r << 16 | x >> 16 & 0xFFFF, 0x34000000 | r << 21 | r << 16 | x & 0xFFFF])
sw = lambda r, b, o: C.append(0xAC000000 | b << 21 | r << 16 | o); lw = lambda r, b, o: C.append(0x8C000000 | b << 21 | r << 16 | o)
def sd(x, d): li(9, d); li(8, x & 0xFFFFFFFF); li(10, x >> 32); C.extend([0x0000003C | 10 << 16 | 10 << 11, 0x0000003C | 8 << 16 | 8 << 11, 0x0000003E | 8 << 16 | 8 << 11, 0x01485025 & 0 | 0x00000025 | 10 << 21 | 8 << 16 | 8 << 11, 0xFC000000 | 9 << 21 | 8 << 16])
def espera(dir, bit, vale):  # hasta que el bit valga eso
    li(9, dir); lw(8, 9, 0); C.extend([0x31080000 | bit, (0x1500 if vale == 0 else 0x1100) << 16 | 0xFFFD, 0])
def manda(d, n): li(9, 0x1000A000); li(8, d); sw(8, 9, 0x10); li(8, n); sw(8, 9, 0x20); li(8, 0x101); sw(8, 9, 0); espera(0x1000A000, 0x100, 0)
li(4, 1); li(5, 2); li(6, 0); li(3, 2); C.append(0x0000000C)  # SetGsCrt
li(9, 0x1000E000); li(8, 1); sw(8, 9, 0)
sd(0x8066, 0x12000000); sd(636 | 50 << 12 | 3 << 23 | 2559 << 32 | 447 << 44, 0x120000A0)
manda(*donde[0]); lazo = len(C)
for k in range(len(PASO)):
    manda(*donde[k + 1]); sd(8, 0x12001000); espera(0x12001000, 8, 8); sd(FB[k & 1] | 10 << 9, 0x12000090)
C.extend([0x08000000 | (BASE + lazo * 4) >> 2, 0]); assert len(C) * 4 <= 0x1000
cuerpo = struct.pack(f"<{len(C)}I", *C).ljust(0x1000, b"\0") + dato
elf = b"\x7fELF\1\1\1".ljust(16, b"\0") + struct.pack("<HHIIIIIHHHHHH", 2, 8, 1, BASE, 52, 0, 0x20924001, 52, 32, 1, 40, 0, 0)
elf += struct.pack("<8I", 1, 0x1000, BASE, BASE, len(cuerpo), len(cuerpo), 7, 0x1000)
d = pathlib.Path(sys.argv[1]); d.mkdir(parents=True, exist_ok=True); (d / "SLUS_123.45").write_bytes(elf.ljust(0x1000, b"\0") + cuerpo); print(len(cuerpo) // 1024, "KB")
