// Controles a gusto (pantalla de consola, de PC, panel y primera vez). Uso: node pruebas/controles/probar.js [capturas]
const { chromium } = require('playwright');
const path = require('path'), assert = require('assert');
const raiz = path.resolve(__dirname, '../..');
const URL_ = 'file://' + raiz + '/ui/index.html', PANEL = 'file://' + raiz + '/ui/emu-panel.html';
const D = require(raiz + '/ui/modulos/rex-controles-datos.js');
const capturas = process.argv[2];

// 1. Ninguna plantilla deja un botón sin tecla, ni repite la misma en dos cosas que no sean moverse.
for (const c of Object.keys(D.NOMBRES)) {
  for (const con of ['teclado', 'raton', 'mando']) for (const id of D.estilosDe(c, con)) {
    const p = D.plantilla(c, id), mapa = con === 'mando' ? p.mando : p.teclas;
    for (const a of con === 'mando' ? [...D.CRUZ, ...D.BOTONES[c]] : D.acciones(c)) {
      assert(mapa[a]?.length, `${c}/${id}: ${a} sin tecla`);
      assert(mapa[a].length <= 2 && mapa[a].every(x => (con === 'mando' ? /^Pad\d+$/.test(x) : D.conocida(x) && !D.RESERVADAS.includes(x))), `${c}/${id}: ${a} = ${mapa[a]}`);
    }
    const de = {};
    for (const [a, l] of Object.entries(mapa)) for (const x of l) (de[x] ||= []).push(a.replace(/^li_/, ''));
    for (const [x, l] of Object.entries(de)) assert(new Set(l).size === 1, `${c}/${id}: ${x} en ${l}`);
  }
}
for (const e of Object.values(D.PC)) for (const [a, b] of Object.entries(e.reglas)) assert(D.conocidaPc(a) && D.conocidaPc(b) && !/^Pad/.test(b));
assert(D.estilosDe('nds', 'raton').length === 0, 'DS sin ratón');

async function abrir(nav, errores, { tam = { width: 1280, height: 720 }, url = URL_, idioma = 'es', preguntar = false, abierto = null } = {}) {
  const ctx = await nav.newContext({ viewport: tam });
  await ctx.addInitScript(({ idioma, preguntar, abierto }) => {
    localStorage.setItem('rex-idioma-elegido', '1'); localStorage.setItem('rex-idioma', idioma); localStorage.setItem('rex.linux.avisoVisto', '1');
    localStorage.setItem('rex.tutorial', '{"pc":1,"cel":1,"que":1}'); sessionStorage.setItem('rex-saludo', '1');
    if (!preguntar) for (const c of ['ps1', 'psp', 'snes', 'gba']) localStorage.setItem('rex.controles.preguntado.' + c, '1');
    window.__llamadas = [];
    const G = window.__guardado = {};
    const j = (id, consola, nombre) => ({ id, consola, nombre, ruta: '/juegos/' + nombre + '.iso', bytes: 1e9, serie: '', propio: false, existe: true, ultima_vez: 0 });
    const juegos = [j('ps1-1', 'ps1', 'Crash Bandicoot'), j('psp-1', 'psp', 'FIFA 14'), j('ps2-1', 'ps2', 'God of War'), j('a1', 'snes', 'Mario World')];
    const bib = () => ({ carpetas: [], juegos });
    const pc = { id: 'pc-1', nombre: 'Mi RPG', motor: 'RPG Maker MZ', carpeta: '/g', exe: '/g/Game.exe', minutos_jugados: 0, favorito: false, acelerador: 'normal', tecnologias: [] };
    const R = {
      controles_leer: a => G[a.clave] ?? null, controles_guardar: a => { if (a.perfil == null) delete G[a.clave]; else G[a.clave] = JSON.parse(JSON.stringify(a.perfil)); },
      apk_pc_estado: () => ({ windows: true, emuladores: [], juegos: [], scrcpy: false }), biblioteca_listar: () => [pc], pantalla_estado: () => ({ disponible: false }), descargas_en_curso: () => [],
      consola_nucleos: () => ['snes9x', 'mgba'].map(id => ({ id, consola: id, extensiones: [], bios: false, instalado: true })),
      emuladores_lista: () => [], emu_biblioteca: bib, emu_buscar: bib, emu_arte: () => ({ icono: '', fondo: '' }), emu_sinopsis: () => null,
      emu_editar: () => bib(), consola_jugar: () => null, emu_abierto: () => abierto, emu_panel: () => null, emu_orden: a => (a.que === 'rapidas' ? [false, false, false] : null),
      emu_motor: a => ({ dentro: true, listo: true, propio: null, emulador: '', opciones: [] }), emu_recuerdo: () => null, emu_jugar: () => null,
      juego_version: () => null,
    };
    window.__TAURI__ = { core: { invoke: async (c, a) => { window.__llamadas.push([c, a]); if (R[c]) return R[c](a || {}); throw 'sin simular'; } }, event: { listen: async () => () => {} }, dialog: { open: async () => null } };
  }, { idioma, preguntar, abierto });
  const p = await ctx.newPage();
  p.on('pageerror', e => errores.push(String(e)));
  p.on('console', m => m.type() === 'error' && !/ERR_FILE_NOT_FOUND|Failed to load resource|sin simular/.test(m.text()) && errores.push(m.text()));
  await p.goto(url); await p.waitForTimeout(900);
  if (url !== URL_) return p;
  const apodo = p.locator('.rxp-capa input[placeholder*=apodo], .rxp-capa #rx3p-nom');
  if (await apodo.count()) await apodo.first().fill('Prueba');
  for (let i = 0; i < 6 && await p.locator('.rxp-capa .rxp-btn').count(); i++) {
    await p.evaluate(() => { const c = document.querySelector('.rxp-capa'); c?.querySelector('[data-meta][aria-pressed="false"]') && !c.querySelector('[data-meta][aria-pressed="true"]') && c.querySelector('[data-meta]').click(); });
    await p.evaluate(() => { const c = document.querySelector('.rxp-capa'); (c?.querySelector('.rx3p-pie .rxp-btn') || c?.querySelector('.rxp-btn'))?.click(); });
    await p.waitForTimeout(500);
  }
  await p.keyboard.press('Escape'); await p.waitForTimeout(1500);
  await p.evaluate(() => { window.RexRecorrido?.cerrar?.(); ir('emuladores'); });
  await p.waitForSelector('.emuTabs');
  return p;
}
const guardado = p => p.evaluate(() => window.__guardado);
const foto = async (p, n) => { if (capturas) { await p.waitForTimeout(500); await p.screenshot({ path: path.join(capturas, n + '.png') }); } };
const kbd = (p, a) => p.textContent(`.rxc-capa [data-acc="${a}"] .rxc-poner kbd`);
/** Nada se sale de su sitio ni queda cortado. */
const sinCortes = (p, sel = '.rxc') => p.evaluate(sel => [...[...document.querySelectorAll('.rxc-caja')].filter(c => { const r = c.getBoundingClientRect(), d = c.closest('dialog')?.getBoundingClientRect(); return c.scrollWidth > c.clientWidth + 1 || (d && (r.left < d.left - 1 || r.right > d.right + 1)); }).map(() => 'la ventana se sale'), ...[...document.querySelectorAll(sel + ' *')].filter(e => e.offsetParent && e.closest('svg') === null && !['SELECT', 'INPUT'].includes(e.tagName) && e.scrollWidth > e.clientWidth + 2 && getComputedStyle(e).display !== 'inline').map(e => e.tagName + '.' + e.className + ' «' + e.textContent.trim().slice(0, 30) + '»')], sel);

(async () => {
  const nav = await chromium.launch(), errores = [];
  let p = await abrir(nav, errores);

  // Desde la ficha de PS1: estilo, tecla con choque, clic como tecla, por juego y por consola.
  await p.click('.emuTabs [data-tab="ps1"]');
  await p.click('.emuJuego[data-id="ps1-1"]');
  await p.click('.emuFicha [data-a="controles"]');
  await p.waitForSelector('.emuFicha .rxc-mando');
  await foto(p, 'consola_teclado_720');
  await p.click('.rxc-capa [data-con="raton"]');
  assert.strictEqual(await kbd(p, 'cuadrado'), 'Clic izq');
  await p.click('.rxc-capa [data-id="disparos"]');
  assert.strictEqual(await kbd(p, 'r1'), 'Clic izq');
  await p.click('.rxc-capa [data-con="teclado"]');
  assert.strictEqual(await kbd(p, 'equis'), 'K', 'fútbol');
  await p.click('.rxc-capa [data-f="p-equis"]');
  await p.waitForSelector('.rxc-captura');
  await foto(p, 'consola_esperando');
  await p.keyboard.press('KeyL'); // era de círculo: se intercambian
  assert.strictEqual(await kbd(p, 'equis'), 'L');
  assert.strictEqual(await kbd(p, 'circulo'), 'K');
  assert(/se cambiaron/.test(await p.textContent('.rxc-nota')));
  await p.click('.rxc-capa [data-f="p-arriba"]'); await p.keyboard.press('KeyT');
  assert.strictEqual(await kbd(p, 'li_arriba'), 'T', 'la cruz y la palanca van juntas');
  await p.click('.rxc-capa [data-f="p-equis"]'); await p.keyboard.press('F5');
  assert(/es de REX/.test(await p.textContent('.rxc-nota')));
  await p.click('.rxc-capa [data-f="p-equis"]'); await p.keyboard.press('Escape');
  assert.strictEqual(await p.locator('.rxc-captura').count(), 0);
  assert.strictEqual(await p.locator('.rxc-capa').count(), 1, 'Esc solo cancela la espera');
  // Un clic como tecla: pasa a teclado y ratón.
  await p.click('.rxc-capa [data-f="p-circulo"]');
  await p.mouse.click(30, 300, { button: 'right' });
  assert.strictEqual(await kbd(p, 'circulo'), 'Clic der');
  assert.strictEqual(await p.getAttribute('.rxc-capa [data-con="raton"]', 'aria-pressed'), 'true');
  assert.strictEqual(await p.locator('.emuFicha[open]').count(), 1, 'el clic no cerró la ficha');
  await p.click('.rxc-capa [data-f="q-circulo"]');
  assert.strictEqual(await kbd(p, 'circulo'), 'sin tecla');
  // Pruébalo.
  await p.keyboard.down('KeyL');
  assert(await p.locator('.rxc-capa [data-acc="equis"].on').count(), 'se enciende');
  await p.keyboard.up('KeyL');
  assert.strictEqual(await p.locator('.rxc-capa [data-acc="equis"].on').count(), 0);
  // Cerrar con cambios avisa.
  await p.keyboard.press('Escape');
  await p.waitForSelector('.rxc-salir');
  await p.click('.rxc-capa [data-x="seguir"]');
  await p.click('.rxc-capa [data-x="solo"][data-v="1"]');
  await p.click('.rxc-capa [data-x="guardar"]');
  await p.waitForSelector('text=✓ Guardado');
  let g = await guardado(p);
  assert.deepStrictEqual(Object.keys(g), ['juego:ps1-1']);
  assert.deepStrictEqual([g['juego:ps1-1'].con, g['juego:ps1-1'].teclas.equis], ['raton', ['KeyL']]);
  await p.click('.rxc-capa [data-x="solo"][data-v=""]');
  await p.click('.rxc-capa [data-x="guardar"]');
  await p.waitForFunction(() => window.__guardado['consola:ps1'] && !window.__guardado['juego:ps1-1']);
  await p.click('.rxc-capa [data-x="siempre"]');
  await p.waitForFunction(() => Object.keys(window.__guardado).length === 0);
  await p.waitForSelector('text=Volvieron los de siempre');
  assert.strictEqual(await kbd(p, 'equis'), 'Z');
  await p.click('.rxc-capa [data-con="mando"]');
  assert.strictEqual(await kbd(p, 'equis'), '🎮 A');
  assert.deepStrictEqual(await sinCortes(p), [], 'textos cortados (mando)');
  await foto(p, 'consola_mando_720');
  await p.click('.rxc-capa [data-con="raton"]');
  assert.deepStrictEqual(await sinCortes(p), [], 'textos cortados (ratón)');
  for (const [w, h] of [[1280, 720], [1920, 1080]]) {
    await p.setViewportSize({ width: w, height: h });
    await p.evaluate(() => { document.querySelector('.rxc-caja').scrollTop = 0; });
    await foto(p, `consola_arriba_${h}`);
    await p.evaluate(() => document.querySelector('.rxc-mando').scrollIntoView({ block: 'center' }));
    await foto(p, `consola_mando_dibujo_${h}`);
    await p.evaluate(() => { document.querySelector('.rxc-caja').scrollTop = 1e6; });
    await foto(p, `consola_abajo_${h}`);
  }
  await p.setViewportSize({ width: 1280, height: 720 });
  await p.click('.rxc-capa [data-r="0"]');
  await p.click('.rxc-capa [data-x="salir"]');
  assert.strictEqual(await p.locator('.rxc-capa').count(), 0);
  await p.keyboard.press('Escape');

  // La franja de clásicas deja elegir la consola, y las teclas que dice son las de verdad.
  await p.click('.emuTabs [data-tab="cl"]');
  await p.click('.emuFranja [data-a="controles"]');
  await p.waitForSelector('.rxc-capa [data-x="consola"]');
  await p.click('.rxc-capa [data-c="nds"]');
  await p.waitForFunction(() => document.querySelector('.rxc-medio b')?.textContent === 'DS');
  assert.strictEqual(await p.locator('.rxc-capa [data-con="raton"]').count(), 0, 'DS sin ratón');
  await p.click('.rxc-capa [data-c="snes"]');
  await p.waitForFunction(() => document.querySelector('.rxc-medio b')?.textContent === 'SNES');
  await p.click('.rxc-capa [data-id="peleas"]');
  await p.click('.rxc-capa [data-x="guardar"]');
  await p.click('.rxc-capa [data-r="0"]');
  await p.click('.emuFiltro [data-c="snes"]');
  await p.waitForFunction(() => /B: J/.test(document.querySelector('.emuFranja [data-teclas]')?.textContent || ''));

  // Juego de PC.
  await p.evaluate(() => ir('biblioteca'));
  await p.waitForTimeout(600);
  await p.evaluate(() => abrirDetalle('pc-1'));
  await p.click('#detControles');
  await p.waitForSelector('.rxc-capa .rxc-teclado');
  assert.strictEqual(await p.locator('.rxc-capa .rxc-estilo em').count(), 3, 'los de RPG van marcados');
  await p.click('.rxc-capa [data-id="rpg_wasd"]');
  await p.click('.rxc-capa [data-f="a-KeyW"]'); await p.keyboard.press('Escape'); // Esc vale como destino
  await p.click('.rxc-capa [data-x="agregar"]'); await p.keyboard.press('KeyF'); await p.keyboard.press('ControlLeft');
  await p.click('.rxc-capa [data-f="de-KeyF"]'); await p.keyboard.press('KeyG');
  await p.click('.rxc-capa [data-f="q-KeyQ"]');
  assert.deepStrictEqual(await sinCortes(p), [], 'textos cortados (PC)');
  await foto(p, 'pc_720');
  await p.click('.rxc-capa [data-x="guardar"]');
  await p.waitForSelector('text=✓ Guardado');
  g = (await guardado(p))['pc:pc-1'];
  assert.deepStrictEqual([g.activo, g.reglas.KeyW, g.reglas.KeyG, g.reglas.KeyF, g.reglas.KeyQ, g.reglas.Raton0], [true, 'Escape', 'ControlLeft', undefined, undefined, 'Enter']);
  await p.setViewportSize({ width: 1920, height: 1080 });
  await foto(p, 'pc_1080');
  await p.evaluate(() => { document.querySelector('.rxc-caja').scrollTop = 1e6; });
  await foto(p, 'pc_abajo_1080');
  await p.context().close();

  // La primera vez se pregunta una sola vez.
  p = await abrir(nav, errores, { preguntar: true });
  await p.click('.emuTabs [data-tab="cl"]');
  await p.click('.emuJuego[data-id="a1"]');
  await p.click('.emuFicha .emuJugar');
  await p.waitForSelector('.rxc-primera');
  await foto(p, 'primera_vez');
  await p.click('.rxc-primera [data-v="teclado"]');
  await p.waitForFunction(() => window.__llamadas.some(x => x[0] === 'consola_jugar'));
  assert.strictEqual((await guardado(p))['consola:snes'].plantilla, 'futbol');
  const [j] = await p.evaluate(() => window.__llamadas.filter(x => x[0] === 'consola_jugar').map(x => x[1]));
  assert.deepStrictEqual([j.consola, j.juego], ['snes', 'a1']);
  await p.evaluate(() => { delete window.__guardado['consola:snes']; });
  await p.click('.emuFicha .emuJugar');
  await p.waitForFunction(() => window.__llamadas.filter(x => x[0] === 'consola_jugar').length === 2);
  assert.strictEqual(await p.locator('.rxc-primera').count(), 0, 'nunca más');
  await p.context().close();

  // El panel del juego: se guarda solo.
  p = await abrir(nav, errores, { url: PANEL, tam: { width: 470, height: 760 }, abierto: { consola: 'ps1', id: 'ps1-1', titulo: 'Crash', serie: '', dentro: true, segundos: 0 } });
  await p.click('[data-tab="controles"]');
  await p.waitForSelector('.rxc-mando');
  await p.click('.rxc [data-con="raton"]');
  await p.waitForFunction(() => window.__guardado['consola:ps1']?.plantilla === 'accion');
  assert.strictEqual(await p.locator('.rxc [data-x="guardar"]').count(), 0);
  assert(await p.evaluate(() => document.documentElement.scrollWidth <= innerWidth && document.querySelector('main').scrollWidth <= document.querySelector('main').clientWidth + 1), 'sin barra de lado');
  assert.deepStrictEqual(await sinCortes(p), [], 'textos cortados (panel)');
  await foto(p, 'panel_controles');
  await p.evaluate(() => document.querySelector('.rxc-mando').scrollIntoView());
  await foto(p, 'panel_controles_dibujo');
  await p.click('[data-tab="ayuda"]');
  await p.waitForSelector('text=Clic izq');
  await p.context().close();

  await nav.close();
  assert.deepStrictEqual(errores, [], errores.join('\n'));
  console.log('Controles: todo bien');
})().catch(e => { console.error(e); process.exit(1); });
