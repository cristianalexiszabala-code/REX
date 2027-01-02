// Página «Emuladores». Uso: node pruebas/emuladores/probar.js [carpeta-para-capturas]
const { chromium } = require('playwright');
const path = require('path'), assert = require('assert');
const URL_ = 'file://' + path.resolve(__dirname, '../../ui/index.html');
const PANEL = 'file://' + path.resolve(__dirname, '../../ui/emu-panel.html');
const capturas = process.argv[2];

// Pasa el comienzo de 3 pasos (nombre, juegos, qué hacer).
async function entrar(p) {
  const apodo = p.locator('.rxp-capa input[placeholder*=apodo], .rxp-capa #rx3p-nom');
  if (await apodo.count()) await apodo.first().fill('Prueba');
  for (let i = 0; i < 6 && await p.locator('.rxp-capa .rxp-btn').count(); i++) {
    await p.evaluate(() => { const c = document.querySelector('.rxp-capa'); c?.querySelector('[data-meta][aria-pressed="false"]') && !c.querySelector('[data-meta][aria-pressed="true"]') && c.querySelector('[data-meta]').click(); });
    await p.evaluate(() => { const c = document.querySelector('.rxp-capa'); (c?.querySelector('.rx3p-pie .rxp-btn') || c?.querySelector('.rxp-btn'))?.click(); });
    await p.waitForTimeout(500);
  }
}

async function abrir(nav, errores, { vacia = false, tam = { width: 1280, height: 800 }, idioma = 'es', url = URL_, abierto, sinPcsx2 = false, viejo = false } = {}) {
  const ctx = await nav.newContext({ viewport: tam });
  await ctx.addInitScript(({ vacia, idioma, abierto, sinPcsx2, viejo }) => {
    if (viejo) localStorage.setItem('prueba.emu', JSON.stringify({ abierto: null, faltaMotor: false, listo: true, propio: true, viejo: true }));
    if (abierto !== undefined) localStorage.setItem('prueba.emu', JSON.stringify({ abierto, faltaMotor: false, listo: true, seguir: false }));
    localStorage.setItem('rex-idioma-elegido', '1'); localStorage.setItem('rex-idioma', idioma); localStorage.setItem('rex.linux.avisoVisto', '1');
    localStorage.setItem('rex.tutorial', '{"pc":1,"cel":1,"que":1}'); sessionStorage.setItem('rex-saludo', '1');
    window.__llamadas = [];
    // Carátulas de mentira dibujadas aquí mismo.
    const arte = (a, b, w = 280, h = 400) => { const c = document.createElement('canvas'); c.width = w; c.height = h; const x = c.getContext('2d'); const g = x.createLinearGradient(0, 0, w, h); g.addColorStop(0, a); g.addColorStop(1, b); x.fillStyle = g; x.fillRect(0, 0, w, h); x.fillStyle = '#fff'; x.beginPath(); x.arc(w / 2, h * .38, h * .18, 0, 7); x.fill(); x.fillRect(w * .15, h * .72, w * .7, h * .07); return c.toDataURL(); };
    const j = (id, consola, nombre, gb, mas = {}) => ({ id, consola, nombre, ruta: '/juegos/' + nombre + '.iso', bytes: gb * 1e9, serie: id.startsWith('ps') ? 'SLUS-' + id.slice(-5) : '', propio: false, existe: true, ultima_vez: 0, ...mas });
    let juegos = vacia ? [] : [
      j('ps2-10001', 'ps2', 'FIFA 14', 3.9, { ultima_vez: 200 }), j('ps2-10002', 'ps2', 'Dragon Ball Z Budokai Tenkaichi 3', 4.3), j('ps2-10003', 'ps2', 'Carreras de medianoche', 2.1),
      j('ps2-10004', 'ps2', 'God of War II', 7.9), j('ps2-10005', 'ps2', 'Shadow of the Colossus', 1.6, { existe: false }), j('ps2-10006', 'ps2', '<img src=x onerror=alert(1)>', 1.1),
      j('ps1-20001', 'ps1', 'Crash Bandicoot', .6), j('psp-30001', 'psp', 'God of War Chains of Olympus', 1.4), j('ps3-40001', 'ps3', 'FIFA 19', 18),
      j('a1', 'snes', 'Mario World', .002), j('a2', 'gba', 'Metroid Fusion', .008), j('a3', '', 'disco sin marca', .7),
    ];
    let carpetas = vacia ? [] : ['D:\\Juegos\\Consolas'];
    const bib = () => ({ carpetas, juegos: juegos.map(x => ({ ...x })) });
    const sin = {};
    const R = {
      apk_pc_estado: () => ({ windows: true, emuladores: [], juegos: [], scrcpy: false }),
      biblioteca_listar: () => [], pantalla_estado: () => ({ disponible: false }), descargas_en_curso: () => [],
      consola_nucleos: () => ['fceumm', 'snes9x', 'gambatte', 'mgba', 'genesis_plus_gx', 'swanstation', 'melondsds'].map(id => ({ id, consola: id, extensiones: [], bios: id === 'swanstation', instalado: id === 'snes9x' })),
      emuladores_lista: () => [['pcsx2', 'PCSX2', 'BIOS de tu PS2.', !sinPcsx2, ''], ['rpcs3', 'RPCS3', 'Firmware oficial de PS3.', false, ''], ['shadps4', 'shadPS4 (experimental)', 'Juegos volcados.', false, 'EXPERIMENTAL'], ['kyty', 'Kyty (muy experimental)', 'Solo Windows.', false, 'MUY EXPERIMENTAL'], ['ppsspp', 'PPSSPP', 'Nada: no pide BIOS.', false, '']]
        .map(([id, nombre, necesita, instalado, experimental]) => ({ id, nombre, necesita, experimental, instalado, juegos: [], abre_solo: id !== 'shadps4', version: instalado ? 'v2.6' : null, manual: false, propio: false, carpeta: '' })),
      emu_biblioteca: bib, emu_buscar: bib,
      emu_carpeta: a => { carpetas = a.quitar ? carpetas.filter(c => c !== a.ruta) : [...carpetas, a.ruta]; if (!a.quitar) juegos = [j('ps2-90001', 'ps2', 'Juego de la carpeta nueva', 2)]; return bib(); },
      emu_agregar: a => { juegos.push(j('ps2-90002', 'ps2', 'Agregado', 1, { ruta: a.ruta })); return bib(); },
      emu_editar: a => { const x = juegos.find(y => y.id === a.id); if (a.nombre) x.nombre = a.nombre; if (a.consola) x.consola = a.consola; if (a.oculto) juegos = juegos.filter(y => y !== x); if (a.jugado) x.ultima_vez = 999; return bib(); },
      emu_arte: a => ({ icono: ['ps2-10001', 'ps2-10002', 'psp-30001', 'ps3-40001'].includes(a.id) ? arte(a.id.endsWith('1') ? '#d33' : '#db3', '#163') : '', fondo: a.id === 'psp-30001' ? arte('#248', '#c63', 960, 400) : '' }),
      emu_sinopsis: a => sin[a.id] || (a.buscar ? (sin[a.id] = { texto: 'En un reino olvidado, una joven aprendiz de cartógrafa descubre un mapa que se dibuja solo. '.repeat(6), fuente: 'Wikipedia', enlace: '' }) : null),
      emu_sinopsis_guardar: a => (sin[a.id] = { texto: a.texto, fuente: 'mia', enlace: '' }),
      emu_detectar: () => [{ id: 'ppsspp', nombre: 'PPSSPP', carpeta: 'C:\\Emus\\PPSSPP', carpetas: [], juegos: ['D:\\psp\\uno.iso'] }],
      emulador_ubicar: () => null, emulador_jugar: () => null, consola_jugar: () => null, consola_bajar: () => null,
    };
    // ---- juego abierto y panel (emu_juego.rs simulado) ----
    const E = window.__emu = JSON.parse(localStorage.getItem('prueba.emu') || 'null') || { abierto: null, faltaMotor: true, listo: false, seguir: true };
    const opciones = [['res', 'Resolución', [['1', 'Original'], ['2', 'Doble'], ['4', 'Cuádruple']], '1', '2', '4'], ['salto', 'Salto de cuadros', [['0', 'No'], ['1', 'Sí']], '1', '0', '0']]
      .map(([id, nombre, v, ahorro, equilibrado, bonito]) => ({ id, nombre, explica: 'Cómo se ve en tu celular.', ayuda: '', valores: v.map(([v, t]) => ({ v, t })), ahorro, equilibrado, bonito }));
    let trucos = [{ nombre: 'Mi truco <img src=x onerror=alert(2)>', codigo: '800A1234 03E7', activo: false }], rapidas = [false, true, false, false, false, false], buscado = null;
    const listas = [{ nombre: 'Infinite Health', grupo: '', nota: '', codigo: '1 1', fps: false, pide: 0, tema: 1, opcion: '', juego: '', maestro: '' }, { nombre: '<img src=x onerror=alert(3)>', grupo: '', nota: '', codigo: '2 2', fps: false, pide: 0, tema: 2, opcion: '', juego: '', maestro: '' }];
    const ORDENES = {
      pausa: () => null, rapido: () => null, llena: () => null, salir: () => null, antes: () => null, ajustes: () => null, conectar: () => ({ titulo: E.abierto.titulo, id: 'x', aviso: '' }), fps: () => ({ fps: 30 }),
      rapidas: () => rapidas, discos: () => ({ puesto: 0, cuantos: 2 }), guardar: v => { rapidas[v.n] = true; }, cargar: () => null, borrar_rapida: v => { rapidas[v.n] = false; }, disco: () => null, reiniciar: () => null,
      opciones: () => opciones.map(o => ({ ...o, hoy: o.equilibrado })), opcion: () => ({ aviso: '' }),
      trucos: () => trucos.map(t => ({ ...t })), trucos_poner: v => { trucos = v; }, hay_antes: () => ({ si: true }), volver_antes: () => null, listas: () => ({ lista: listas, de: 'DuckStation' }),
      resultados: () => buscado || { empezada: false, cuantos: 0, lista: [] },
      buscar: v => { buscado = !buscado ? { empezada: true, cuantos: 40, lista: [] } : { empezada: true, cuantos: 2, lista: [[100, 90, 2], [200, 90, 4]] }; return buscado; },
      buscar_nuevo: () => { buscado = null; }, poner: () => null, codigo: v => ({ codigo: `30${v.d} ${v.valor}` }),
    };
    Object.assign(R, {
      emu_abierto: () => E.abierto, emu_panel: () => null, emu_orden: a => { if (!E.abierto) throw 'SIN_JUEGO'; if (!ORDENES[a.que]) throw 'orden sin simular: ' + a.que; return ORDENES[a.que](a.v); },
      emu_motor: a => ({ dentro: ['ps1', 'psp', 'ps2'].includes(a.consola), listo: E.listo, propio: a.consola === 'psp' ? !!E.propio : null, viejo: a.consola === 'psp' && !!E.viejo, nombre: a.consola === 'ps2' ? 'PS2REX' : null, emulador: '', opciones }),
      emu_motor_bajar: a => { E.listo = true; E.faltaMotor = E.viejo = false; if (a.propio != null) E.propio = a.propio; },
      emu_recuerdo: () => ({ calidad: null, ajustes: null, seguir: E.seguir }),
      emu_jugar: a => { if (E.faltaMotor && !a.juego.aparte) throw 'FALTA_MOTOR'; E.abierto = { consola: 'ps1', id: 'ps1-20001', serie: '', titulo: 'Crash Bandicoot', dentro: true, segundos: 0 }; },
    });
    // ---- comprimidos y partidas guardadas ----
    let soltar = null, guardado = 500;
    Object.assign(R, {
      emu_sacar: a => {
        if (a.ruta.includes('lento')) return new Promise((ok, mal) => { soltar = () => mal('Cancelado'); window.__emitir({ hechos: 40, total: 100, nombre: 'lento.7z' }, 'emu-sacar'); });
        if (!a.clave) throw 'clave:pide';
        if (a.clave !== 'abc') throw 'clave:mala';
        return '/juegos/secreto/disco.iso';
      },
      emu_sacar_cancelar: () => soltar?.(),
      emu_texturas: () => !!window.__hd, emu_texturas_poner: () => { window.__hd = true; return 3; }, emu_texturas_quitar: () => { window.__hd = false; },
      guardadas_lista: () => [{ cual: '|BASLUS-1', titulo: 'Partida <img src=x onerror=alert(5)>', nombre: 'BASLUS-20001', bytes: 8192, fecha: 1700000000, protegida: false, borrada: false }],
      guardadas_copias: () => [{ copia: 'a', fecha: 1690000000 }], guardadas_volver: () => null, guardadas_traer: () => ({ traidas: 2, saltadas: 1 }),
      guardadas_buscar: a => ({ cuantos: 1, lista: [{ d: 16, valor: a.valor, tipo: 2 }] }), guardadas_cambiar: a => { guardado = a.cambios[0].valor; },
    });
    const oyentes = [];
    window.__emitir = (payload, nombre = 'emu') => oyentes.filter(x => x[0] === nombre).forEach(x => x[1]({ payload }));
    window.__TAURI__ = { core: { invoke: async (c, a) => { window.__llamadas.push([c, a]); if (R[c]) return R[c](a || {}); throw 'sin simular'; } }, event: { listen: async (n, f) => { oyentes.push([n, f]); return () => {}; } }, dialog: { open: async o => (o.directory ? '/juegos/nueva' : window.__elegir || '/juegos/suelto.iso') } };
  }, { vacia, idioma, abierto, sinPcsx2, viejo });
  const p = await ctx.newPage();
  p.on('pageerror', e => errores.push(String(e)));
  p.on('dialog', d => { errores.push('cuadro inesperado: ' + d.message()); d.dismiss(); });
  p.on('console', m => m.type() === 'error' && !/ERR_FILE_NOT_FOUND|Failed to load resource|sin simular/.test(m.text()) && errores.push(m.text()));
  await p.goto(url); await p.waitForTimeout(900);
  if (url !== URL_) return p;
  await entrar(p);
  await p.keyboard.press('Escape');
  await p.waitForTimeout(1500);
  await p.evaluate(() => { window.RexRecorrido?.cerrar?.(); ir('emuladores'); });
  await p.waitForSelector('.emuTabs');
  return p;
}
const foto = async (p, n) => { if (capturas) { await p.waitForTimeout(600); await p.screenshot({ path: path.join(capturas, n + '.png') }); } };
const llamo = (p, c) => p.evaluate(c => window.__llamadas.filter(x => x[0] === c).map(x => x[1]), c);
const tab = (p, t) => p.click(`.emuTabs [data-tab="${t}"]`);

(async () => {
  const nav = await chromium.launch(), errores = [];
  let p = await abrir(nav, errores);
  await tab(p, 'ps2');
  await p.waitForSelector('.emuUltimo');
  assert.strictEqual(await p.locator('.emuRejilla').first().locator('.emuJuego').count(), 7, 'seis de PS2 y el último');
  assert.strictEqual(await p.locator('.emuRejilla img[src="x"]').count(), 0, 'el nombre se escribe, no se ejecuta');
  assert(await p.locator('.emuFranja .emuListo').count(), 'PCSX2 listo');
  assert.strictEqual(await p.textContent('.emuTabs [data-tab="ps2"] small'), '6');
  await foto(p, 'pc_rejilla');

  // Ficha: abre, pide permiso para la sinopsis, la busca y se cierra con Esc.
  await p.click('.emuJuego:not(.emuUltimo)[data-id="ps2-10002"]');
  await p.waitForSelector('.emuFicha[open] [data-s="buscar"]');
  assert.strictEqual((await llamo(p, 'emu_sinopsis')).filter(a => a.buscar).length, 0, 'sin permiso no busca');
  assert.strictEqual(await p.getAttribute('.emuExtra', 'data-id'), 'ps2-10002');
  await p.click('[data-s="buscar"]');
  await p.waitForSelector('.emuTexto');
  await foto(p, 'pc_ficha');
  assert(await p.evaluate(() => { const r = document.querySelector('.emuFicha').getBoundingClientRect(); return Math.abs(r.left - (innerWidth - r.right)) < 4; }), 'la ficha va centrada');
  await p.click('.emuFicha .emuJugar');
  await p.waitForFunction(() => window.__llamadas.some(x => x[0] === 'emu_jugar'));
  // La primera vez falta el motor: se simula que PS2 abre igual.
  assert.strictEqual((await llamo(p, 'emu_jugar'))[0].juego.ruta, '/juegos/Dragon Ball Z Budokai Tenkaichi 3.iso');
  await p.waitForFunction(() => window.__llamadas.some(x => x[0] === 'emu_editar' && x[1].jugado));
  await p.evaluate(() => { window.__emu.abierto = null; });
  await p.click('.emuOpciones > summary');
  await p.fill('.emuNombre input', 'Tenkaichi 3');
  await p.click('.emuNombre button');
  await p.waitForFunction(() => document.querySelector('.emuFicha h2')?.textContent === 'Tenkaichi 3');
  await p.keyboard.press('Escape');
  assert.strictEqual(await p.locator('.emuFicha').count(), 0, 'Esc cierra la ficha');
  assert(await p.locator('#pag-emuladores.visible').count(), 'sigue en la página');

  // Recuerda la consola y filtra las clásicas.
  await tab(p, 'cl');
  await p.waitForSelector('.emuFiltro');
  await p.click('.emuFiltro [data-c="gba"]');
  assert.strictEqual(await p.locator('.emuRejilla').first().locator('.emuJuego').count(), 1);
  assert(await p.locator('.emuFranja [data-a="bajar-nucleo"]').count(), 'falta el núcleo de GBA');
  assert.strictEqual(await p.evaluate(() => localStorage.getItem('rex.emu.consola')), 'cl');
  assert(await p.locator('.emuTit').count(), 'los sin consola salen aparte');
  await tab(p, 'ps4');
  assert(await p.locator('.emuAviso').count() && await p.locator('.emuVacia').count(), 'PS4 avisa y está vacía');
  await tab(p, 'ps5');
  assert.strictEqual(await p.locator('.emuRejilla').count(), 0, 'PS5 sin lista');

  // Agregar un juego, y «Juegos de Android» sigue al final.
  await tab(p, 'ps2');
  await p.click('.emuNueva');
  await p.waitForFunction(() => [...document.querySelectorAll('.emuJuego b')].some(b => b.textContent === 'Agregado'));
  assert(await p.evaluate(() => document.getElementById('emuLista').compareDocumentPosition(document.getElementById('apkLista')) & Node.DOCUMENT_POSITION_FOLLOWING));

  // 1100×700 y 1920×1080: nada se sale a lo ancho.
  for (const [w, h] of [[1100, 700], [1920, 1080]]) {
    await p.setViewportSize({ width: w, height: h });
    await p.waitForTimeout(300);
    assert(await p.evaluate(() => [...document.querySelectorAll('#emuLista, #emuLista .emuTabs, #emuLista .emuRejilla')].every(e => e.scrollWidth <= e.clientWidth + 1)), 'se sale a ' + w);
    await foto(p, `pc_rejilla_${w}`);
  }
  await p.context().close();

  // Vacía: dos botones, carpeta y emuladores que ya hay.
  p = await abrir(nav, errores, { vacia: true });
  await tab(p, 'ps2');
  await p.waitForSelector('.emuVacia [data-a="elegir-carpeta"]');
  await foto(p, 'pc_vacia');
  await p.click('.emuVacia [data-a="detectar"]');
  await p.click('[data-a="usar-estos"]');
  await p.waitForFunction(() => window.__llamadas.some(x => x[0] === 'emu_agregar'));
  assert.deepStrictEqual((await llamo(p, 'emulador_ubicar'))[0], { id: 'ppsspp', carpetaUsuario: 'C:\\Emus\\PPSSPP' });
  await p.context().close();
  p = await abrir(nav, errores, { vacia: true });
  await tab(p, 'ps2');
  await p.click('.emuVacia [data-a="elegir-carpeta"]');
  await p.waitForFunction(() => [...document.querySelectorAll('.emuJuego b')].some(b => b.textContent === 'Juego de la carpeta nueva'));
  await p.context().close();

  // PS1 dentro de REX: baja lo que falta, abre con emu_jugar, ofrece el panel y cuenta el tiempo.
  p = await abrir(nav, errores);
  await tab(p, 'ps1');
  await p.waitForSelector('.emuFranja [data-a="bajar-motor"]');
  assert(/sin BIOS/.test(await p.textContent('.emuFranja')));
  await p.click('.emuJuego[data-id="ps1-20001"]');
  await p.waitForSelector('.emuCalidad');
  await p.click('.emuCalidad [data-calidad="bonito"]');
  await p.waitForSelector('.emuCalidad [data-calidad="bonito"].on');
  await p.click('.emuUno > summary');
  await p.selectOption('.emuUno [data-ajuste="salto"]', '1');
  await p.click('.emuFicha [data-x="seguir"]');
  await p.waitForFunction(() => window.__llamadas.filter(x => x[0] === 'emu_jugar').length === 2);
  const [pedido] = (await llamo(p, 'emu_jugar')).slice(-1);
  assert.deepStrictEqual(pedido.juego.ajustes, { res: '4', salto: '1' });
  assert.strictEqual(pedido.juego.calidad, 'bonito'); assert.strictEqual(pedido.juego.seguir, true);
  assert.strictEqual((await llamo(p, 'emu_motor_bajar')).length, 1, 'FALTA_MOTOR baja y reintenta');
  await p.waitForSelector('.emuFicha [data-x="panel"]');
  await p.click('.emuFicha [data-x="panel"]');
  assert.deepStrictEqual((await llamo(p, 'emu_panel'))[0], { mostrar: true });
  await p.click('.emuFicha .emuJugar');
  await p.waitForSelector('text=Ya hay un juego abierto');
  await foto(p, 'ya_abierto');
  await p.click('button:has-text("Cancelar"):visible');
  await p.waitForTimeout(400);
  await p.evaluate(() => { window.__emu.abierto = null; window.__emitir({ evento: 'fin', consola: 'ps1', id: 'ps1-20001', segundos: 7800, error: 'El emulador se cerró solo', abrio: true }); });
  await p.waitForSelector('.emuFallo');
  assert(/2 h 10 min/.test(await p.textContent('.emuJugado')));
  await foto(p, 'ficha_extra');
  await p.context().close();

  // Comprimidos: pide la clave, avisa si es mala, y cancelar no es un fallo.
  p = await abrir(nav, errores);
  await tab(p, 'ps2');
  await p.evaluate(() => { window.__elegir = '/juegos/secreto.rar'; });
  await p.click('.emuNueva');
  await p.fill('.emuSacar input[name=clave]', 'no');
  await foto(p, 'sacar_clave');
  await p.click('.emuSacar form >> text=Abrir');
  await p.waitForSelector('text=Esa clave no abre este archivo');
  await p.check('.emuSacar input[name=ver]');
  assert.strictEqual(await p.getAttribute('.emuSacar input[name=clave]', 'type'), 'text');
  await p.fill('.emuSacar input[name=clave]', 'abc');
  await p.click('.emuSacar form >> text=Abrir');
  await p.waitForFunction(() => window.__llamadas.some(x => x[0] === 'emu_agregar' && x[1].ruta === '/juegos/secreto/disco.iso'));
  assert.strictEqual(await p.locator('.emuSacar').count(), 0);
  assert(!(await p.evaluate(() => JSON.stringify(localStorage) + document.body.textContent)).includes('abc"'), 'la clave no se guarda');
  await p.evaluate(() => { window.__elegir = '/juegos/lento.7z'; });
  const antesDe = (await llamo(p, 'emu_agregar')).length;
  await p.click('.emuNueva');
  await p.waitForFunction(() => document.querySelector('.emuPct')?.textContent === '40 %');
  await p.click('.emuSacar >> text=Cancelar');
  await p.waitForSelector('.emuSacar', { state: 'detached' });
  assert.strictEqual((await llamo(p, 'emu_agregar')).length, antesDe);
  assert(!(await p.textContent('#avisos')).includes('Cancelado'));

  // Partidas guardadas: lista, cambiar un valor y volver a una copia.
  await p.click('.emuJuego[data-id="ps2-10002"]');
  await p.click('.emuFicha [data-x="partidas"]');
  await p.waitForSelector('.emuPartida');
  assert.strictEqual(await p.locator('.emuPartidas img').count(), 0);
  await p.click('.emuPartida');
  await p.fill('.emuPartidas [data-e="valor"]', '500');
  await p.click('.emuPartidas [data-g="ver"]');
  await p.fill('.emuPartidas [data-n="16:2"]', '9999');
  await foto(p, 'ficha_partidas');
  await p.click('.emuPartidas [data-g="guardar"]');
  await p.waitForSelector('text=✓ Guardado. Abre el juego y carga tu partida.');
  assert.deepStrictEqual((await llamo(p, 'guardadas_cambiar'))[0], { juego: { consola: 'ps2', id: 'ps2-10002', serie: 'SLUS-10002', cual: '|BASLUS-1' }, cambios: [{ d: 16, tipo: 2, valor: 9999 }] });
  await p.click('.emuPartidas [data-g="copias"]');
  await p.click('.emuPartidas [data-v="0"]');
  await p.waitForSelector('text=✓ Listo: volvió esa copia');
  assert.strictEqual((await llamo(p, 'guardadas_volver'))[0].copia, 'a');
  assert(await p.evaluate(() => !!document.activeElement.closest('.emuPartidas')), 'el foco no se pierde');
  await p.keyboard.press('Escape');
  await p.waitForSelector('.emuPartidas', { state: 'detached' });
  assert(await p.locator('.emuFicha[open]').count(), 'la ficha sigue');
  await p.context().close();

  // El panel: dentro de REX (PS1), con sus cinco pestañas.
  const panel = async (abierto, idioma = 'es') => {
    const q = await abrir(nav, errores, { idioma, tam: { width: 470, height: 760 }, url: PANEL, abierto });
    return q;
  };
  const DENTRO = { consola: 'ps1', id: 'ps1-20001', serie: 'SLUS-20001', titulo: 'Crash <img src=x onerror=alert(4)>', dentro: true, segundos: 0 };
  p = await panel(DENTRO);
  await p.waitForSelector('.lugar');
  assert.strictEqual(await p.locator('#pestanas [role=tab]').count(), 5);
  assert.strictEqual(await p.locator('img').count(), 0, 'los nombres no se ejecutan');
  assert((await llamo(p, 'emu_orden')).some(a => a.que === 'pausa' && a.v.si), 'pausa al abrir');
  await p.click('[data-lugar="1"] >> text=Guardar');
  assert.strictEqual((await llamo(p, 'emu_orden')).filter(a => a.que === 'guardar').length, 0, 'pisar pide confirmar');
  await p.click('[data-lugar="1"] >> text=¿Pisarlo?');
  await p.click('[data-lugar="2"] >> text=Guardar');
  await p.waitForFunction(() => window.__llamadas.filter(x => x[0] === 'emu_orden' && x[1].que === 'guardar').length === 2);
  await p.evaluate(() => window.__emitir({ evento: 'marcha', fps: 60, velocidad: 100 }));
  assert(/60 FPS/.test(await p.textContent('#marcha')));
  await p.keyboard.press('ArrowDown');
  assert.notStrictEqual(await p.evaluate(() => document.activeElement.tagName), 'BODY', 'foco con flechas');
  await foto(p, 'panel_partida');

  await p.click('[data-tab="trucos"]');
  await p.waitForSelector('text=Mis trucos de este juego');
  await p.waitForSelector('text=Vida infinita (Infinite Health)');
  await foto(p, 'panel_trucos');
  await p.click('label.interruptor >> text=Mi truco');
  await p.waitForFunction(() => window.__llamadas.some(x => x[0] === 'emu_orden' && x[1].que === 'trucos_poner' && x[1].v[0].activo));
  await p.click('[data-receta="Vida infinita"]');
  await p.fill('input[placeholder="Número que ves ahora"]', '100');
  await p.click('button:text-is("Buscar")');
  await p.fill('input[placeholder="Número nuevo"]', '90');
  await p.click('text=Buscar el nuevo');
  await p.click('text=Dejar fijos todos');
  await p.waitForSelector('text=Mis trucos de este juego');
  const fijo = (await llamo(p, 'emu_orden')).filter(a => a.que === 'trucos_poner').pop().v.pop();
  assert.deepStrictEqual([fijo.nombre, fijo.activo, fijo.codigo.split('\n').length], ['Vida infinita', true, 2]);
  assert((await llamo(p, 'emu_orden')).some(a => a.que === 'antes'), 'antes de tocar nada');

  await p.click('[data-tab="ajustes"]');
  await p.click('[data-calidad="ahorro"]');
  await p.waitForSelector('[data-calidad="ahorro"][aria-pressed="true"]');
  assert.deepStrictEqual((await llamo(p, 'emu_orden')).filter(a => a.que === 'ajustes').pop().v, { calidad: 'ahorro', ajustes: { res: '1', salto: '1' } });
  await p.click('summary');
  await foto(p, 'panel_ajustes');
  assert(await p.evaluate(() => document.documentElement.scrollWidth <= innerWidth), 'sin barra de lado');
  const chicas = await p.evaluate(() => [...document.querySelectorAll('body *')].filter(e => e.offsetParent && [...e.childNodes].some(n => n.nodeType === 3 && n.textContent.trim()) && parseFloat(getComputedStyle(e).fontSize) < 14).map(e => e.tagName + ' ' + e.className + ' ' + getComputedStyle(e).fontSize + ' ' + e.textContent.slice(0, 30)));
  assert.deepStrictEqual(chicas, [], 'letra de 14 como mínimo');
  await p.click('[data-tab="ayuda"]');
  await p.waitForSelector('kbd');
  await p.keyboard.press('Escape');
  assert.deepStrictEqual((await llamo(p, 'emu_panel')).pop(), { mostrar: false });
  await p.context().close();

  // Fuera de REX (PS2): tres pestañas, sin pausa; PS4 solo avisa; sin juego lo dice.
  p = await panel({ consola: 'ps2', id: 'ps2-10001', serie: 'SLUS-10001', titulo: 'FIFA 14', dentro: false, segundos: 0 });
  await p.waitForSelector('text=Mis trucos de este juego');
  assert.strictEqual(await p.locator('#pestanas [role=tab]').count(), 3);
  assert((await llamo(p, 'emu_orden')).some(a => a.que === 'conectar'));
  await p.click('[data-tab="ajustes"]');
  await p.click('[data-calidad="bonito"]');
  await p.waitForFunction(() => window.__llamadas.filter(x => x[0] === 'emu_orden' && x[1].que === 'opcion').length === 2);
  await p.context().close();
  p = await panel({ consola: 'ps4', id: 'x', serie: '', titulo: 'Bloodborne', dentro: false, segundos: 0 });
  await p.waitForSelector('text=shadPS4');
  assert.strictEqual(await p.locator('#pestanas [role=tab]').count(), 0);
  await p.context().close();
  p = await panel(null);
  await p.waitForSelector('text=No hay ningún juego de consola abierto.');
  await p.context().close();

  // El panel en inglés: no queda español a la vista.
  p = await panel(DENTRO, 'en');
  const sueltos = new Set();
  for (const t of ['partida', 'trucos', 'ajustes', 'controles', 'ayuda']) {
    await p.click(`[data-tab="${t}"]`);
    await p.waitForTimeout(500);
    if (t === 'ajustes') await p.click('summary');
    for (const x of await p.evaluate(() => [...document.querySelectorAll('body *')].filter(e => e.offsetParent && !e.closest('[data-no-traducir], option, #titulo')).flatMap(e => [...e.childNodes].filter(n => n.nodeType === 3).map(n => n.textContent.trim()))
      .filter(x => /[áéíóúñ¿¡]|\b(el|los|las|del|que|juego|para|una?|con)\b/i.test(x)))) sueltos.add(x);
  }
  // Los nombres de los ajustes vienen del motor (aquí, inventados).
  assert.deepStrictEqual([...sueltos].filter(x => !/Resolución|Salto de cuadros|Cómo se ve|Crash/.test(x)), [], 'sin traducir');
  await p.context().close();

  // PSREX se pone y se quita con un botón; solo en PSP.
  p = await abrir(nav, errores);
  await tab(p, 'ps1');
  await p.click('.emuFranja [data-a="bajar-motor"]');
  await p.waitForSelector('.emuFranja .emuListo');
  assert.strictEqual(await p.locator('[data-a="motor-propio"]').count(), 0);
  await tab(p, 'psp');
  await p.click('.emuFranja [data-a="bajar-motor"]');
  await p.waitForSelector('.emuFranja .emuListo');
  await p.click('.emuFranja .emuMas summary');
  await p.click('.emuFranja [data-a="motor-propio"][data-si]');
  await p.waitForSelector('.emuFranja [data-a="motor-propio"]:not([data-si])', { state: 'attached' });
  assert(/PSREX, el motor/.test(await p.textContent('.emuFranja')));
  await p.click('.emuFranja [data-a="motor-propio"]');
  await p.waitForSelector('.emuFranja [data-a="motor-propio"][data-si]', { state: 'attached' });
  assert.deepStrictEqual((await llamo(p, 'emu_motor_bajar')).map(x => x.propio), [null, null, true, false]);
  await p.context().close();

  // PSREX de una versión anterior: se ofrece actualizarlo.
  p = await abrir(nav, errores, { viejo: true });
  await tab(p, 'psp');
  await p.evaluate(() => { document.querySelector('.emuFranja .emuMas').open = true; });
  await p.click('.emuFranja [data-al-dia]');
  await p.waitForFunction(() => !document.querySelector('.emuFranja [data-al-dia]'));
  assert.deepStrictEqual((await llamo(p, 'emu_motor_bajar')).map(x => x.propio), [true]);
  await p.context().close();

  // PS2 con PCSX2 instalado: abre PCSX2; quitando la marca, PS2REX dentro de REX.
  p = await abrir(nav, errores);
  await tab(p, 'ps2');
  assert(/PCSX2/.test(await p.textContent('.emuFranjaTxt')));
  await p.click('.emuJuego[data-id="ps2-10002"]');
  await p.click('.emuFicha .emuJugar');
  await p.waitForFunction(() => window.__llamadas.some(x => x[0] === 'emu_jugar'));
  assert.strictEqual((await llamo(p, 'emu_jugar'))[0].juego.aparte, true);
  assert.strictEqual((await llamo(p, 'emu_motor_bajar')).length, 0, 'con PCSX2 no baja nada');
  await p.evaluate(() => { window.__emu.abierto = null; });
  await p.click('.emuOpciones > summary');
  assert(await p.isChecked('.emuAparte input'));
  await p.uncheck('.emuAparte input');
  await foto(p, 'pc_ps2_con_pcsx2');
  await p.click('.emuFicha .emuJugar');
  await p.waitForFunction(() => window.__llamadas.filter(x => x[0] === 'emu_jugar').length === 3);
  assert.strictEqual((await llamo(p, 'emu_jugar'))[2].juego.aparte, false);
  assert.strictEqual((await llamo(p, 'emu_motor_bajar'))[0].consola, 'ps2', 'baja PS2REX');
  await p.context().close();

  // PS2 sin PCSX2: se ofrece PS2REX, sin BIOS.
  p = await abrir(nav, errores, { sinPcsx2: true });
  await tab(p, 'ps2');
  await p.waitForSelector('.emuFranja [data-a="bajar-motor"]');
  assert(/PS2REX, sin BIOS. Abre menos juegos que PCSX2/.test(await p.textContent('.emuFranja')));
  await p.click('.emuFranja .emuMas summary');
  assert(await p.locator('.emuFranja [data-a="instalar"][data-e="pcsx2"]').count(), 'PCSX2 sigue a mano');
  await foto(p, 'pc_ps2_sin_pcsx2');
  await p.click('.emuJuego[data-id="ps2-10002"]');
  await p.click('.emuFicha .emuJugar');
  await p.waitForFunction(() => window.__llamadas.filter(x => x[0] === 'emu_jugar').length === 2);
  assert.strictEqual((await llamo(p, 'emu_jugar'))[1].juego.aparte, false);
  assert.strictEqual(await p.locator('.emuAparte').count(), 0);
  await foto(p, 'pc_ps2rex_ficha');
  await p.context().close();

  // Texturas HD: en «Más» de la ficha de un juego de PSP. Ponerlas, jugar con ellas encendidas y quitarlas.
  p = await abrir(nav, errores);
  await tab(p, 'psp');
  await p.click('.emuJuego[data-id="psp-30001"]');
  await p.click('.emuOpciones > summary');
  await p.click('.emuTexturas [data-t="poner"]');
  await p.waitForSelector('.emuTexturas [data-t="quitar"]');
  assert.deepStrictEqual((await llamo(p, 'emu_texturas_poner')).map(x => [x.serie, x.reemplazar]), [['SLUS-30001', false]]);
  assert.strictEqual(await p.evaluate(() => EmuComun.leer('psp-30001').hd), true);
  assert.strictEqual(await p.evaluate(() => EmuComun.valores([{ id: 'texture_replacement', equilibrado: 'disabled' }], EmuComun.leer('psp-30001')).texture_replacement), 'enabled');
  await p.click('.emuTexturas [data-t="quitar"]');
  await p.click('.emuFicha .rxs-capa [data-r="1"]');
  await p.waitForFunction(() => !document.querySelector('.emuTexturas [data-t="quitar"]'));
  assert.strictEqual(await p.evaluate(() => EmuComun.leer('psp-30001').hd), false);
  await p.context().close();

  // En inglés.
  p = await abrir(nav, errores, { idioma: 'en' });
  await tab(p, 'ps2');
  await p.waitForTimeout(600);
  assert(/Add game/.test(await p.textContent('.emuNueva')), 'sin traducir: ' + await p.textContent('.emuNueva'));
  await p.context().close();

  await nav.close();
  assert.deepStrictEqual(errores, [], errores.join('\n'));
  console.log('Emuladores: todo bien');
})().catch(e => { console.error(e); process.exit(1); });
