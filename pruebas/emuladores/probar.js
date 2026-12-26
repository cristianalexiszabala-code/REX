// Página «Emuladores». Uso: node pruebas/emuladores/probar.js [carpeta-para-capturas]
const { chromium } = require('playwright');
const path = require('path'), assert = require('assert');
const URL_ = 'file://' + path.resolve(__dirname, '../../ui/index.html');
const capturas = process.argv[2];

// Pasa el comienzo de 3 pasos (nombre, juegos, qué hacer).
async function entrar(p) {
  const apodo = p.locator('.rxp-capa input[placeholder*=apodo], .rxp-capa #rx3p-nom');
  if (await apodo.count()) await apodo.first().fill('Prueba');
  for (let i = 0; i < 6 && await p.locator('.rxp-capa .rxp-btn').count(); i++) {
    await p.evaluate(() => { const c = document.querySelector('.rxp-capa'); c.querySelector('[data-meta][aria-pressed="false"]') && !c.querySelector('[data-meta][aria-pressed="true"]') && c.querySelector('[data-meta]').click(); });
    await p.evaluate(() => { const c = document.querySelector('.rxp-capa'); (c?.querySelector('.rx3p-pie .rxp-btn') || c?.querySelector('.rxp-btn'))?.click(); });
    await p.waitForTimeout(500);
  }
}

async function abrir(nav, errores, { vacia = false, tam = { width: 1280, height: 800 }, idioma = 'es' } = {}) {
  const ctx = await nav.newContext({ viewport: tam });
  await ctx.addInitScript(({ vacia, idioma }) => {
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
      emuladores_lista: () => [['pcsx2', 'PCSX2', 'BIOS de tu PS2.', true, ''], ['rpcs3', 'RPCS3', 'Firmware oficial de PS3.', false, ''], ['shadps4', 'shadPS4 (experimental)', 'Juegos volcados.', false, 'EXPERIMENTAL'], ['kyty', 'Kyty (muy experimental)', 'Solo Windows.', false, 'MUY EXPERIMENTAL'], ['ppsspp', 'PPSSPP', 'Nada: no pide BIOS.', false, '']]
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
    window.__TAURI__ = { core: { invoke: async (c, a) => { window.__llamadas.push([c, a]); if (R[c]) return R[c](a || {}); throw 'sin simular'; } }, event: { listen: async () => () => {} }, dialog: { open: async o => (o.directory ? '/juegos/nueva' : '/juegos/suelto.iso') } };
  }, { vacia, idioma });
  const p = await ctx.newPage();
  p.on('pageerror', e => errores.push(String(e)));
  p.on('dialog', d => { errores.push('cuadro inesperado: ' + d.message()); d.dismiss(); });
  p.on('console', m => m.type() === 'error' && !/ERR_FILE_NOT_FOUND|Failed to load resource|sin simular/.test(m.text()) && errores.push(m.text()));
  await p.goto(URL_); await p.waitForTimeout(900);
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
  await p.waitForFunction(() => window.__llamadas.some(x => x[0] === 'emulador_jugar'));
  assert.deepStrictEqual((await llamo(p, 'emulador_jugar'))[0], { id: 'pcsx2', juego: '/juegos/Dragon Ball Z Budokai Tenkaichi 3.iso' });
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
