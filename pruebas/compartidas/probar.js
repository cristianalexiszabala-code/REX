// Traducciones compartidas con Tauri simulado. Uso: node pruebas/compartidas/probar.js [carpeta-para-capturas]
const { chromium } = require('playwright');
const path = require('path'), assert = require('assert');
const URL_ = 'file://' + path.resolve(__dirname, '../../ui/index.html');
const capturas = process.argv[2];
const MALO = '<img src=x onerror="window.__ejecutado=1">';
const e = (id, juego, destino, encaje, extra = {}) => ({ id, publicado_por: 'ana', bytes: 9000, total: 2300, encaje, datos: { juego, version_juego: '1.2', motor: 'RPG Maker MV', origen: 'en', destino, textos: 2140, autor: 'Ana', notas: '', ...extra } });
const LISTA = [e(1, 'Stardew Valley', 'es', 94), e(2, 'Otro juego', 'es', 10), e(3, MALO, 'es', 50, { autor: MALO, notas: MALO, version_juego: MALO }), e(4, 'Stardew Valley', 'fr', 88)];
const JUEGOS = [{ id: 'a', nombre: 'Stardew Valley', motor: 'MonoGame', carpeta: 'C:\\j\\a', exe: 'C:\\j\\a\\g.exe', ultima_vez: 1, minutos_jugados: 10, favorito: false, portada: '', tecnologias: [], acelerador: 'normal', ficha: null }];

// Pasa el comienzo de 3 pasos (nombre, juegos, qué hacer).
async function entrar(p) {
  const apodo = p.locator('.rxp-capa input[placeholder*=apodo], .rxp-capa #rx3p-nom');
  if (await apodo.count()) await apodo.first().fill('Prueba');
  for (let i = 0; i < 6 && await p.locator('.rxp-capa .rxp-btn').count(); i++) {
    // Con clics del DOM: las tarjetas se mueven al entrar y Playwright las ve «inestables».
    await p.evaluate(() => { const c = document.querySelector('.rxp-capa'); c?.querySelector('[data-meta][aria-pressed="false"]') && !c.querySelector('[data-meta][aria-pressed="true"]') && c.querySelector('[data-meta]').click(); });
    await p.evaluate(() => { const c = document.querySelector('.rxp-capa'); (c?.querySelector('.rx3p-pie .rxp-btn') || c?.querySelector('.rxp-btn'))?.click(); });
    await p.waitForTimeout(500);
  }
}

async function abrir(nav, errores, { lista = LISTA, vieja = false, sinRed = false, ancho = 1280, escala = 1 } = {}) {
  const ctx = await nav.newContext({ viewport: { width: ancho, height: 800 }, deviceScaleFactor: escala, userAgent: 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) Edg/140' });
  await ctx.addInitScript(({ juegos, lista, vieja, sinRed }) => {
    localStorage.setItem('rex-idioma-elegido', '1'); localStorage.setItem('rex.linux.avisoVisto', '1');
    localStorage.setItem('rex.tutorial', '{"pc":1,"cel":1,"que":1}'); sessionStorage.setItem('rex-saludo', '1');
    window.__llamadas = [];
    // Sin carpeta no hay «encaje», igual que en REX.
    const R = {
      biblioteca_listar: () => juegos,
      traduccion_analizar: () => ({ motor: 'RPG Maker MV', lineas: 3000, unicas: 2300, ya_traducidas: 0, respaldo: false, muestras: ['Hello'], partes: [], saltados: [] }),
      compartidas_lista: a => { if (sinRed) throw 'No pude abrir la biblioteca de traducciones. Revisa tu conexión.'; return { vieja, entradas: lista.map(x => ({ ...x, encaje: a.carpeta ? x.encaje : null })) }; },
      compartidas_bajar: () => ({ puestas: 2000, ya: 40, faltan: 260, descartadas: 0, origen: 'en', destino: 'es' }),
      traduccion_aplicar: () => 'Aplicada', traduccion_deshacer: () => 'Quitada', compartidas_olvidar: () => 2000, compartidas_ver: () => null,
      compartidas_preparar: () => ({ total: 2300, datos: { juego: '', version_juego: '1.2', motor: 'RPG Maker MV', origen: 'en', destino: 'es', textos: 2140, herramienta: 'Gemini', autor: '' } }),
      compartidas_guardar: () => ({ ruta: 'C:\\Descargas\\traduccion-stardew-valley-es.json.gz', bytes: 9000, url: 'https://github.com' }),
      compartidas_publicar: () => null,
    };
    window.__TAURI__ = { core: { invoke: async (c, a) => { window.__llamadas.push([c, a]); if (R[c]) return R[c](a); throw 'sin simular'; } }, event: { listen: async () => () => {} }, dialog: { open: async () => juegos[0]?.carpeta } };
  }, { juegos: JUEGOS, lista, vieja, sinRed });
  const p = await ctx.newPage();
  p.on('pageerror', x => errores.push(String(x)));
  p.on('console', m => m.type() === 'error' && !/ERR_FILE_NOT_FOUND|Failed to load resource|sin simular/.test(m.text()) && errores.push(m.text()));
  await p.goto(URL_); await p.waitForTimeout(900);
  await entrar(p);
  await p.keyboard.press('Escape');
  await p.waitForTimeout(1500);
  await p.evaluate(() => { window.RexRecorrido?.cerrar?.(); ir('traducir'); });
  await p.waitForTimeout(500);
  return p;
}
const elegir = p => p.evaluate(c => { trCarpeta = c; llenarJuegosTr(); analizarTraduccion(); }, JUEGOS[0].carpeta);
const nombres = p => p.locator('.rco-fila b').allTextContents();
const pedidas = p => p.evaluate(() => __llamadas.map(x => x[0]));
const sinDesborde = async (p, que) => assert(await p.evaluate(() => [...document.querySelectorAll('.rxd-caja.rpa, .rco-lista, #rpaPanel, body')].every(x => x.scrollWidth <= x.clientWidth + 1)), 'se desborda: ' + que);
const foto = async (p, n) => { if (capturas) { await p.waitForTimeout(400); await p.screenshot({ path: path.join(capturas, n + '.png') }); } };
const si = p => p.locator('.rxd-caja:not(.rpa) button.si').click();

(async () => {
  const nav = await chromium.launch(), errores = [];
  let p = await abrir(nav, errores, { escala: 2 });
  await elegir(p);
  // la línea discreta al analizar
  await p.waitForSelector('#trInfo .rco-pista');
  assert.match(await p.textContent('#trInfo .rco-pista'), /Ya hay una traducción de Ana para este juego/);
  assert.strictEqual(await p.locator('.rxd-fondo').count(), 0, 'no salta ninguna ventana');
  // lista, filtro y textos ajenos
  await p.click('#rcoBuscar'); await p.waitForSelector('.rco-fila');
  assert.strictEqual((await nombres(p)).length, 3, 'solo el idioma de destino');
  assert.deepStrictEqual(await p.locator('.rco-lista h4').allTextContents(), ['Para este juego', 'Las demás']);
  assert.match(await p.textContent('.rco-fila[data-id="1"]'), /2\.140 de 2\.300 textos[\s\S]*Encaja con tu juego/);
  assert.match(await p.textContent('.rco-fila[data-id="3"]'), /Encaja en parte/);
  assert.strictEqual(await p.evaluate(() => [window.__ejecutado, document.querySelectorAll('.rco img, #trInfo img').length].join()), ',0');
  await foto(p, 'compartidas_buscar'); await sinDesborde(p, 'lista');
  await p.selectOption('#rcoIdioma', 'fr'); assert.strictEqual((await nombres(p)).length, 1);
  await p.selectOption('#rcoIdioma', ''); assert.strictEqual((await nombres(p)).length, 4);
  await p.fill('#rcoNombre', 'stardew'); assert.strictEqual((await nombres(p)).length, 2);
  await p.click('.rco-fila[data-id="1"] [data-ver]');
  // encaje bajo: avisa antes de bajar
  await p.fill('#rcoNombre', 'otro'); await p.click('.rco-fila[data-id="2"] [data-usar]');
  await p.locator('.rxd-caja:not(.rpa) button:not(.si)').click();
  assert(!(await pedidas(p)).includes('compartidas_bajar'));
  // bajar y aplicar, en ese orden
  await p.fill('#rcoNombre', 'stardew'); await p.click('.rco-fila[data-id="1"] [data-usar]');
  await p.waitForSelector('#rcoQuitar');
  let l = await pedidas(p);
  assert(l.indexOf('compartidas_bajar') >= 0 && l.indexOf('compartidas_bajar') < l.indexOf('traduccion_aplicar'), l.join());
  await foto(p, 'compartidas_puesta'); await sinDesborde(p, 'resultado');
  await p.click('#rcoQuitar'); await si(p); await p.waitForFunction(() => __llamadas.some(x => x[0] === 'compartidas_olvidar'));
  l = await pedidas(p); assert(l.indexOf('traduccion_deshacer') < l.indexOf('compartidas_olvidar'));
  await p.keyboard.press('Escape');
  // publicar
  await p.evaluate(() => localStorage.removeItem('rex-parche-autor'));
  await p.click('#rcoPublicar'); await p.waitForSelector('#rcoCrear:not([disabled])');
  assert.strictEqual(await p.inputValue('#rcoAutor'), '', 'no se rellena con el perfil');
  assert(await p.locator('#rcoAbrir').isDisabled());
  await p.click('#rcoCrear'); await p.waitForSelector('#rcoAbrir:not([disabled])');
  assert.strictEqual(await p.textContent('#rcoArchivo code'), 'traduccion-stardew-valley-es.json.gz');
  await foto(p, 'compartidas_publicar'); await sinDesborde(p, 'publicar');
  await p.click('#rcoAbrir'); assert((await pedidas(p)).includes('compartidas_publicar'));
  await p.fill('#rcoNotas', 'otra'); assert(await p.locator('#rcoAbrir').isDisabled(), 'si cambia la ficha hay que crear otra vez');
  await p.context().close();

  // sin juego elegido: lo pide antes de usar
  p = await abrir(nav, errores, { ancho: 900 });
  await p.evaluate(() => { trCarpeta = ''; llenarJuegosTr(); });
  await p.click('#rcoBuscar'); await p.waitForSelector('.rco-fila'); await sinDesborde(p, 'lista a 900');
  await p.click('.rco-fila[data-id="1"] [data-usar]'); await p.waitForSelector('#rcoQuitar');
  await sinDesborde(p, 'resultado a 900');
  await p.context().close();

  // vacía, sin red, lista guardada y otro idioma de REX
  for (const [op, texto] of [[{ lista: [] }, 'Todavía no hay traducciones. Publica la primera.'], [{ sinRed: true }, 'Revisa tu conexión'], [{ vieja: true }, 'Lista guardada']]) {
    p = await abrir(nav, errores, op);
    await p.click('#rcoBuscar'); await p.waitForTimeout(400);
    assert((await p.textContent('.rxd-caja.rpa')).includes(texto), texto);
    if (op.sinRed) { await p.keyboard.press('Escape'); await elegir(p); await p.waitForTimeout(500); assert.strictEqual(await p.locator('.rco-pista').count(), 0); }
    await p.context().close();
  }
  p = await abrir(nav, errores);
  await p.evaluate(() => RexIdioma.poner('en'));
  await p.click('#rcoBuscar'); await p.waitForSelector('.rco-fila');
  assert.match(await p.textContent('.rco-fila[data-id="1"]'), /2\.140 of 2\.300 texts/);
  await p.context().close();

  assert.deepStrictEqual(errores, []);
  await nav.close(); console.log('OK');
})().catch(x => { console.error(x.message || x); process.exit(1); });
