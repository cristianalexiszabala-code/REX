# cuarto.py <salida.exe> [0,16,32,16]: el cuarto de prueba de los rayos (android/psp/banco/cuarto.py) para PS1, sin psn00bsdk.
# El programa pasa cada triángulo por el GTE y lo manda al dibujante, como un juego; los triángulos ya van ordenados de
# lejos a cerca. Lo segundo es dónde va la cámara en cada cuadro. Necesita Pillow. Firmado: CAZU
import math, pathlib, struct, sys
g = {}
exec((pathlib.Path(__file__).resolve().parents[2] / "psp/banco/cuarto.py").read_text().split("\nP=[(0,0)")[0], g)
PASO = [int(x) for x in (sys.argv[2] if len(sys.argv) > 2 else "0,0").split(",")]
U = 256; A = .12; co, si = math.cos(A), math.sin(A); H = 208
def vista(p):  # x a la derecha, y abajo, z adentro
    x, y, z = p[0], p[1] * co - p[2] * si - .4, p[1] * si + p[2] * co - 4.2
    return x, -y, -z
def recorta(tri):
    for lado in (lambda p: p[2] - .9, lambda p: p[0] + 2.4 * p[2], lambda p: -p[0] + 2.4 * p[2], lambda p: p[1] + 2.2 * p[2], lambda p: -p[1] + 2.2 * p[2]):
        sale = []
        for i, a in enumerate(tri):
            b = tri[(i + 1) % len(tri)]; da, db = lado(vista(a[0])), lado(vista(b[0]))
            if da >= 0: sale.append(a)
            if (da >= 0) != (db >= 0): k = da / (da - db); sale.append(tuple(tuple(u + (v - u) * k for u, v in zip(m, n)) for m, n in zip(a, b)))
        tri = sale
    return tri
def parte(t, lado):  # los juegos de PS1 parten lo grande: sin eso la textura se tuerce y el orden falla
    d = [sum((x - y) ** 2 for x, y in zip(t[i][0], t[(i + 1) % 3][0])) for i in range(3)]; i = d.index(max(d))
    if d[i] <= lado * lado: return [t]
    a, b, c = t[i], t[(i + 1) % 3], t[(i + 2) % 3]; m = tuple(tuple((x + y) / 2 for x, y in zip(p, q)) for p, q in zip(a, b))
    return parte((a, m, c), lado) + parte((m, b, c), lado)
rgb = lambda c: (c & 255, c >> 8 & 255, c >> 16 & 255)
V = [struct.unpack_from("<Ifff", g["V"], i * 16) for i in range(len(g["V"]) // 16)]
G = [struct.unpack_from("<ffIfff", g["G"], i * 24) for i in range(len(g["G"]) // 24)]
T = [([(tuple(p), (0, 0), rgb(c)) for c, *p in V[i:i + 3]], -1) for i in range(0, len(V), 3) if V[i][2] < 3.1]  # sin el revés del techo, que aquí no hay con qué taparlo
for i in range(0, len(G), 6):  # la textura se repite partiéndola: el piso, en losas de 1
    q = [((x, y, z), (u, v), tuple(k / 2 for k in rgb(c))) for u, v, c, x, y, z in G[i:i + 6]]
    a, b, c, d = q[0], q[1], q[2], q[5]; n = 6 if i == 0 else 1
    m = lambda p, q, k: tuple(tuple(x + (y - x) * k for x, y in zip(u, v)) for u, v in zip(p, q))
    e = lambda s, t, w: (m(m(a, b, s / n), m(d, c, s / n), t / n)[0], w, a[2])
    for s in range(n):
        for t in range(n):
            f = [e(s, t, (0, 63)), e(s + 1, t, (63, 63)), e(s + 1, t + 1, (63, 0)), e(s, t + 1, (0, 0))]
            T += [((f[0], f[1], f[2]), i // 6), ((f[0], f[2], f[3]), i // 6)]
lista = []
for t, tex in T:
    for p in parte(tuple(t), .9):
        r = recorta(list(p))
        for i in range(1, len(r) - 1):
            k = (r[0], r[i], r[i + 1]); dd = [vista(v[0]) for v in k]
            z = sum(v[2] for v in dd) / 3
            lista.append((z, k, tex))
# Lo que está pegado a una pared o al piso va después que ellos, como lo ordena cada juego a mano.
fondo = lambda k: 0 if all(abs(abs(v[0][0]) - 4) < .01 for v in k) or all(v[0][2] < -5.99 for v in k) or all(abs(v[0][1] + 2) < .01 for v in k) or all(v[0][1] > 2.9 for v in k) else 1
lista.sort(key=lambda t: (fondo(t[1]), -t[0]))
BASE = 0x80010000; DATOS = BASE + 0x2000
fx = lambda v: struct.pack("<hhhh", *(int(round(c * U)) for c in v), 0)
dato = b""; n = 0
for _, k, tex in lista:  # 3 puntos de 8 y el dibujo (máx. 9 palabras, las posiciones las pone el GTE)
    c = [tuple(int(x) for x in v[2]) for v in k]; w = lambda v, op=0: v[0] | v[1] << 8 | v[2] << 16 | op << 24
    uv = [int(v[1][0]) | int(v[1][1]) << 8 for v in k]
    if tex < 0: d = [w(c[0], 0x30), 0, w(c[1]), 0, w(c[2]), 0, 0, 0, 0]
    else: d = [w(c[0], 0x34), 0, uv[0], w(c[1]), 0, uv[1] | (10 + tex | 2 << 7) << 16, w(c[2]), 0, uv[2]]
    dato += b"".join(fx(v[0]) for v in k) + struct.pack("<9I3I", *d, 0 if tex < 0 else 1, 0, 0); n += 1
def tx(im, x):
    b = im.tobytes(); o = [0xA0000000, x, 64 << 16 | 64]
    q = [0 if b[i + 3] == 0 else (b[i] >> 3 | b[i + 1] >> 3 << 5 | b[i + 2] >> 3 << 10) or 1 for i in range(0, len(b), 4)]
    return o + [q[i] | q[i + 1] << 16 for i in range(0, 4096, 2)]
t = tx(g["T1"], 640) + tx(g["T2"], 704); texturas = struct.pack(f"<{len(t)}I", *t)
# Un marcador con huecos (una cara) al lado de las barras: entre sus puntos se ve el mundo.
bar = lambda x, y, X, Y, c: [0x60000000 | c, y << 16 | x, (Y - y) << 16 | X - x]
C = []
o = lambda *w: C.extend(w)
def li(r, x): x &= 0xFFFFFFFF; o(0x3C000000 | r << 16 | x >> 16, 0x34000000 | r << 21 | r << 16 | x & 0xFFFF)
lw = lambda r, b, i: o(0x8C000000 | b << 21 | r << 16 | i & 0xFFFF); sw = lambda r, b, i: o(0xAC000000 | b << 21 | r << 16 | i & 0xFFFF); addiu = lambda r, s, i: o(0x24000000 | s << 21 | r << 16 | i & 0xFFFF)
salto = lambda op, a, b, donde: o(op << 26 | a << 21 | b << 16 | (donde - len(C) - 1) & 0xFFFF, 0)  # 4 beq, 5 bne
GP0, GP1, P, N = 16, 17, 18, 19
def manda(r): sw(r, GP0, 0)
def palabras(l):
    for x in l: li(8, x); manda(8)
def listo(bit):  # espera al dibujante
    a = len(C); lw(8, GP1, 0); o(0); li(9, 1 << bit); o(0x01094024); salto(4, 8, 0, a)
def control(reg, v): li(8, v); o(0x48C00000 | 8 << 16 | reg << 11)
li(GP0, 0x1F801810); li(GP1, 0x1F801814)
for x in (0, 0x08000001, 0x06000000 | 608 | 3168 << 12, 0x07000000 | 16 | 256 << 10, 0x05000000, 0x03000000): li(8, x); sw(8, GP1, 0)
li(8, 0x40000000); o(0x40886000); o(0, 0)  # el GTE se enciende en SR
li(P, DATOS + len(dato)); li(N, len(t)); a = len(C); lw(8, P, 0); addiu(P, P, 4); manda(8); addiu(N, N, -1); salto(5, N, 0, a)
m = lambda v: int(round(v * 4096)) & 0xFFFF
# La misma cámara: x igual, y y z al revés y giradas.
R = [[1, 0, 0], [0, -co, si], [0, -si, -co]]
control(0, m(R[0][0]) | m(R[0][1]) << 16); control(1, m(R[0][2]) | m(R[1][0]) << 16); control(2, m(R[1][1]) | m(R[1][2]) << 16); control(3, m(R[2][0]) | m(R[2][1]) << 16); control(4, m(R[2][2]))
control(6, int(.4 * U)); control(7, int(4.2 * U)); control(24, 160 << 16); control(25, 120 << 16); control(26, H)
lazo = len(C)
for k, x0 in enumerate(PASO):
    y0 = 240 * (k & 1)
    control(5, x0)
    palabras([0xE3000000 | y0 << 10, 0xE4000000 | (y0 + 239) << 10 | 319, 0xE5000000 | y0 << 11, 0xE1000400, 0xE2000000, 0xE6000000, 0x02604020, y0 << 16, 240 << 16 | 320])
    li(P, DATOS); li(N, n); a = len(C)
    for i in range(6): o(0xC8000000 | P << 21 | i << 16 | i * 4)  # lwc2 V0..V2
    o(0, 0, 0x4A280030, 0, 0)  # RTPT
    lw(10, P, 60); o(0); salto_tex = len(C); o(0, 0)
    for r, i in ((12, 1), (13, 3), (14, 5)): o(0xE8000000 | P << 21 | r << 16 | 24 + i * 4)
    for i in range(6): lw(8, P, 24 + i * 4); o(0); manda(8)
    fin = len(C); o(0, 0)
    C[salto_tex] = 5 << 26 | 10 << 21 | (len(C) - salto_tex - 1)
    for r, i in ((12, 1), (13, 4), (14, 7)): o(0xE8000000 | P << 21 | r << 16 | 24 + i * 4)
    for i in range(9): lw(8, P, 24 + i * 4); o(0); manda(8)
    C[fin] = 4 << 26 | (len(C) - fin - 1)
    addiu(P, P, 72); addiu(N, N, -1); salto(5, N, 0, a)
    palabras(bar(8, 8, 100, 30, 0x202020) + bar(11, 12, 80, 26, 0x30d040) + bar(253, 205, 312, 229, 0xe0e0e0) + [0xE100010B, 0x64808080, 8 << 16 | 250, 0, 60 << 16 | 60])
    listo(26); li(8, 0x05000000 | y0 << 10); sw(8, GP1, 0)
    # Espera el paso del cuadro leyendo la señal de la consola.
    li(9, 0x1F801070); li(8, 0xFFFFFFFE); sw(8, 9, 0); a = len(C); lw(8, 9, 0); o(0); o(0x31080001); salto(4, 8, 0, a)
o(0x08000000 | (BASE + lazo * 4) >> 2 & 0x3FFFFFF, 0); assert len(C) * 4 <= 0x2000, len(C)
cuerpo = struct.pack(f"<{len(C)}I", *C).ljust(0x2000, b"\0") + dato + texturas; cuerpo += b"\0" * (-len(cuerpo) % 2048)
cab = b"PS-X EXE".ljust(16, b"\0") + struct.pack("<IIII", BASE, 0, BASE, len(cuerpo)) + b"\0" * 16 + struct.pack("<II", 0x801FFF00, 0)
pathlib.Path(sys.argv[1]).write_bytes(cab.ljust(2048, b"\0") + cuerpo); print(n, "triángulos,", len(cuerpo) // 1024, "KB")
