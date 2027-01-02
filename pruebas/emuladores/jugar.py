# Firmado: CAZU
# Juega de verdad con rex-consola: abre un programa de PS1 y otro de PSP con los motores que baja REX, encuentra y cambia
# un valor en vivo (la pantalla tiene que cambiar de color), guarda y carga el momento, y cierra. Todo en rutas con espacios y ñ.
# Uso: python jugar.py RUTA_DE_REX_CONSOLA CARPETA_DE_TRABAJO [ps1|psp|ps2 …]  (ps2: el motor de android/ps2, con NUCLEO_PS2=ruta)
import io, json, os, struct, subprocess, sys, threading, time, urllib.request, zipfile
from pathlib import Path

EXE, BASE = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve() / 'juegos de ñandú'
WIN = os.name == 'nt'
AQUI = Path(__file__).resolve().parent
LISTA = {'ps1': 'pcsx_rearmed', 'psp': 'ppsspp'}
AMARILLO, AZUL = (0xF0, 0xC0, 0x20), (0x20, 0x40, 0xF0)


def bajar(url):
    for intento in range(4):
        try:
            return zipfile.ZipFile(io.BytesIO(urllib.request.urlopen(url, timeout=60).read()))
        except Exception as e:
            print('reintento', url, e)
            time.sleep(3 * (intento + 1))
    sys.exit('no pude bajar ' + url)


def ps1_exe():
    """Un programa mínimo de PS1: pinta de amarillo mientras 0x80100000 valga 4321; si no, de azul."""
    c = []
    li = lambda r, v: c.extend([0x3C000000 | r << 16 | v >> 16, 0x34000000 | r << 21 | r << 16 | v & 0xFFFF])
    sw = lambda r, b, d: c.append(0xAC000000 | b << 21 | r << 16 | d)
    t0, t1, t2, t3, t4 = 8, 9, 10, 11, 12
    li(t0, 0x1F801810)
    for v in (0x00000000, 0x08000001, 0x05000000, 0x06C60260, 0x07040010, 0x03000000):  # GP1: 320x240, NTSC, encendida
        li(t1, v); sw(t1, t0, 4)
    li(t2, 0x80100000); li(t3, 4321); sw(t3, t2, 0)
    vuelta = len(c)
    c.extend([0x8C000000 | t2 << 21 | t4 << 16, 0])                 # lw t4, 0(t2)
    c.extend([0x14000000 | t4 << 21 | t3 << 16 | 5, 0])             # bne t4, t3, azul
    color = lambda k: 0x02000000 | k[2] << 16 | k[1] << 8 | k[0]
    li(t1, color(AMARILLO)); c.extend([0x10000000 | 3, 0])          # b pintar
    li(t1, color(AZUL)); c.append(0)
    sw(t1, t0, 0)
    for v in (0, 240 << 16 | 320):
        li(t1, v); sw(t1, t0, 0)
    li(t1, 60000)
    c.extend([0x2529FFFF, 0x1520FFFE, 0])                           # esperar
    c.extend([0x08000000 | (0x80010000 + vuelta * 4 >> 2 & 0x3FFFFFF), 0])
    codigo = struct.pack(f'<{len(c)}I', *c).ljust(2048, b'\0')
    cab = bytearray(2048)
    cab[:8] = b'PS-X EXE'
    struct.pack_into('<4I', cab, 0x10, 0x80010000, 0, 0x80010000, len(codigo))
    struct.pack_into('<I', cab, 0x30, 0x801FFF00)
    return bytes(cab) + codigo


def centro(bmp):
    b = Path(bmp).read_bytes()
    ini, ancho, alto, bits = struct.unpack_from('<I', b, 10)[0], *struct.unpack_from('<ii', b, 18), struct.unpack_from('<H', b, 28)[0]
    n = bits // 8
    fila = (ancho * n + 3) & ~3
    p = ini + fila * (abs(alto) // 2) + ancho // 2 * n
    distintos = len({b[i:i + 3] for i in range(ini, ini + fila * abs(alto) - 3, n * 7)})
    return (b[p + 2], b[p + 1], b[p]), distintos


def cerca(a, b):
    return all(abs(x - y) < 24 for x, y in zip(a, b))


class Juego:
    def __init__(s, consola):
        s.d = BASE / consola
        (s.d / 'bios').mkdir(parents=True, exist_ok=True)
        nombre = LISTA.get(consola)
        ext, sis = ('dll', 'windows') if WIN else ('so', 'linux')
        # NUCLEO_PSP: probar el motor propio (PSREX) y no el que se baja.
        propio = os.environ.get('NUCLEO_' + consola.upper())
        nucleo = Path(propio) if propio else BASE / f'{nombre}_libretro.{ext}'
        if not nucleo.exists():
            bajar(f'https://buildbot.libretro.com/nightly/{sis}/x86_64/latest/{nombre}_libretro.{ext}.zip').extract(nucleo.name, BASE)
        if consola == 'psp' and not (s.d / 'bios/PPSSPP').exists():
            bajar('https://buildbot.libretro.com/assets/system/PPSSPP.zip').extractall(s.d / 'bios')
        rom = BASE / {'ps1': 'Prueba ñ.exe', 'psp': 'Banco ñ.pbp', 'ps2': 'Cubos ñ.iso'}[consola]
        if consola == 'ps2': subprocess.run([sys.executable, str(AQUI / '../../android/ps2/banco/disco.py'), str(rom)], check=True)
        else: rom.write_bytes(ps1_exe() if consola == 'ps1' else (AQUI / '../../android/psp/banco/banco.pbp').read_bytes())
        pedido = s.d / 'pedido.json'
        pedido.write_text(json.dumps(dict(nucleo=str(nucleo), datos=str(s.d), id='Prueba ñ', consola=consola, principal=rom.name,
                                          ruta=str(rom), titulo='Prueba ñ', calidad='ahorro', seguir=False)), encoding='utf-8')
        s.p = subprocess.Popen([str(EXE), '--pedido', str(pedido)], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                               stderr=open(s.d / 'ultimo.txt', 'wb'), cwd=s.d)
        s.resp, s.eventos, s.hay = {}, [], threading.Condition()
        threading.Thread(target=s.leer, daemon=True).start()

    def leer(s):
        for l in s.p.stdout:
            try:
                v = json.loads(l.decode('utf-8', 'replace'))
            except ValueError:
                continue
            with s.hay:
                if 'n' in v: s.resp[v['n']] = v
                else: s.eventos.append(v)
                s.hay.notify_all()

    def espera(s, evento, t=60):
        with s.hay:
            ok = s.hay.wait_for(lambda: any(e['evento'] in (evento, 'fin') for e in s.eventos), t)
            e = next((e for e in s.eventos if e['evento'] in (evento, 'fin')), None)
        if not ok or e['evento'] != evento:
            sys.exit(f'esperaba «{evento}» y llegó {e}\n' + (s.d / 'ultimo.txt').read_text(errors='replace')[-1500:])
        return e

    def pide(s, que, **v):
        n = len(s.resp) + 1000
        s.p.stdin.write((json.dumps(dict(n=n, que=que, v=v)) + '\n').encode()); s.p.stdin.flush()
        with s.hay:
            if not s.hay.wait_for(lambda: n in s.resp, 40): sys.exit(f'{que}: no contestó')
            r = s.resp[n]
        if 'error' in r: sys.exit(f'{que}: {r["error"]}')
        return r['ok']

    def foto(s, nombre):
        f = s.d / nombre
        s.pide('foto', ruta=str(f))
        return centro(f)


def probar(consola):
    j = Juego(consola)
    j.espera('listo')
    j.espera('marcha')
    # En un equipo lento la primera imagen tarda: se espera hasta verla, 40 s como mucho.
    limite = time.time() + 40
    while True:
        time.sleep(4)
        color, tonos = j.foto('antes.bmp')
        if (cerca(color, AMARILLO) if consola == 'ps1' else tonos > 3) or time.time() > limite:
            break
    print(consola, 'marcha', j.eventos[-1], 'centro', color, 'tonos', tonos)
    # Un juego tan sencillo tiene que ir a su paso: más lento, el sonido sale cortado.
    va = [e['velocidad'] for e in j.eventos if e['evento'] == 'marcha'][-1]
    assert consola != 'ps2' or va >= 85, f'va al {va} %'
    if consola == 'ps1':
        assert cerca(color, AMARILLO), 'la imagen no es la del juego'
        j.pide('guardar', n=1)
        j.pide('buscar', pide='igual', valor=4321, ancho=4)
        r = j.pide('resultados')
        assert r['cuantos'] == 1, r
        d = r['lista'][0][0]
        j.pide('poner', d=d, ancho=4, valor=999)
        time.sleep(1)
        assert cerca(j.foto('truco.bmp')[0], AZUL), 'el truco no se vio en la pantalla'
        j.pide('cargar', n=1)
        time.sleep(1)
        assert cerca(j.foto('despues.bmp')[0], AMARILLO), 'cargar el momento no volvió atrás'
    else:
        assert tonos > 3, 'la pantalla está vacía'
        j.pide('guardar', n=1); j.pide('cargar', n=1)
    assert j.pide('rapidas')[1] is True
    j.pide('salir')
    assert j.p.wait(20) == 0, 'no cerró bien'
    assert (j.d / 'rapidas').exists()
    print(consola, 'OK')


for c in sys.argv[3:] or ['ps1', 'psp']:
    probar(c)
