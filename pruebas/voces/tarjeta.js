// La tarjeta «Subtítulos para las voces» con Tauri simulado. Uso: node pruebas/voces/tarjeta.js [carpeta-para-capturas]
const { chromium } = require('playwright');
const path = require('path'), assert = require('assert');
const URL_ = 'file://' + path.resolve(__dirname, '../../ui/index.html');
const capturas = process.argv[2];

async function abrir(nav, errores, { ancho = 1280, tema = 'neon' } = {}) {
  const ctx = await nav.newContext({ viewport: { width: ancho, height: 900 }, userAgent: 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) Edg/140' });
  await ctx.addInitScript(tema => {
    localStorage.setItem('rex-idioma-elegido', '1'); localStorage.setItem('rex.linux.avisoVisto', '1');
    localStorage.setItem('rex.tutorial', '{"pc":1,"cel":1,"que":1}'); sessionStorage.setItem('rex-saludo', '1');
    localStorage.setItem('rex-pref', JSON.stringify({ tema })); if (!localStorage.getItem('rex-voces')) localStorage.setItem('rex-voces', '{"origen":"ja"}');
    const E = window.__voces = { disponible: true, encendido: false, viendo: false, modelos: { ja: false, en: true, doblaje: false }, descargando: null };
    const oyentes = {};
    window.__cfg = [];
    window.__emitir = (n, payload) => oyentes[n]?.({ payload });
    const R = {
      biblioteca_listar: () => [],
      pantalla_estado: () => ({ disponible: true, encendido: false, lectores: ['en', 'es'] }),
      voces_estado: () => JSON.parse(JSON.stringify(E)),
      voces_encender: a => { window.__cfg.push(a.cfg); E.encendido = true; },
      voces_apagar: () => { E.encendido = false; },
      voces_borrar: a => { E.modelos[a.idioma] = false; },
      voces_probar: a => { window.__probada = a; },
      voces_repartir: () => { window.__repartidas = (window.__repartidas || 0) + 1; },
      voces_descargar: a => new Promise((bien, mal) => {
        E.descargando = a.idioma;
        window.__terminar = error => { E.descargando = null; if (!error) E.modelos[a.idioma] = true; error ? mal(error) : bien(); };
      }),
    };
    window.__TAURI__ = { core: { invoke: async (c, a) => { if (R[c]) return R[c](a); throw 'sin simular'; } }, event: { listen: async (n, f) => { oyentes[n] = f; return () => {}; } } };
  }, tema);
  const p = await ctx.newPage();
  p.on('pageerror', e => errores.push(String(e)));
  p.on('console', m => m.type() === 'error' && !/ERR_FILE_NOT_FOUND|Failed to load resource|sin simular/.test(m.text()) && errores.push(m.text()));
  await p.goto(URL_); await p.waitForTimeout(900);
  // Pasa el comienzo de 3 pasos.
  const apodo = p.locator('.rxp-capa input[placeholder*=apodo], .rxp-capa #rx3p-nom');
  if (await apodo.count()) await apodo.first().fill('Prueba');
  for (let i = 0; i < 6 && await p.locator('.rxp-capa .rxp-btn').count(); i++) {
    await p.evaluate(() => { const c = document.querySelector('.rxp-capa'); c?.querySelector('[data-meta][aria-pressed="false"]') && !c.querySelector('[data-meta][aria-pressed="true"]') && c.querySelector('[data-meta]').click(); });
    await p.evaluate(() => { const c = document.querySelector('.rxp-capa'); (c?.querySelector('.rx3p-pie .rxp-btn') || c?.querySelector('.rxp-btn'))?.click(); });
    await p.waitForTimeout(500);
  }
  await p.keyboard.press('Escape'); await p.waitForTimeout(1500);
  await p.evaluate(() => { window.RexRecorrido?.cerrar?.(); ir('traducir'); });
  await p.waitForSelector('#rvTarjeta');
  await p.waitForTimeout(500);
  return p;
}

(async () => {
  const nav = await chromium.launch(), errores = [];
  for (const [ancho, tema] of [[1280, 'neon'], [900, 'neon'], [1280, 'suave'], [900, 'suave']]) {
    const p = await abrir(nav, errores, { ancho, tema });
    const t = p.locator('#rvTarjeta'), on = t.locator('[data-on]');
    const foto = async n => { if (capturas) { await p.waitForTimeout(400); await t.screenshot({ path: path.join(capturas, `${n}-${ancho}-${tema === 'neon' ? 'oscuro' : 'claro'}.png`) }); } };
    assert(await p.evaluate(() => document.getElementById('rpTarjeta').nextElementSibling.id === 'rvTarjeta'), 'no quedó debajo de la de pantalla');
    // sin modelo (japonés de entrada)
    assert(await on.isDisabled()); assert(await t.locator('[data-falta]').isVisible()); assert(await t.locator('[data-ram]').isVisible());
    await foto('1-sin-modelo');
    await t.locator('[data-falta] [data-bajar]').click();
    await p.evaluate(() => __emitir('voces-descarga', { idioma: 'ja', hechos: 2e8, total: 489184595, fase: 'bajando' }));
    assert.strictEqual(await t.locator('[data-falta] [data-avance-txt]').textContent(), '200 / 489 MB');
    await foto('2-bajando');
    await p.evaluate(() => __terminar('La descarga se cortó: sin red'));
    await t.locator('[data-falta] [data-error]').waitFor();
    assert.strictEqual(await t.locator('[data-falta] [data-bajar]').textContent(), 'Reintentar');
    await foto('3-error');
    await t.locator('[data-falta] [data-bajar]').click(); await p.evaluate(() => __terminar());
    await t.locator('[data-borrar]').waitFor();
    assert(!await t.locator('[data-falta]').isVisible() && !await on.isDisabled());
    await foto('4-lista');
    await on.click();
    await p.waitForFunction(() => __voces.encendido);
    assert.deepStrictEqual(await p.evaluate(() => { const c = __cfg.at(-1); return [c.origen, c.destino, c.atajo.n, c.arriba, c.original, c.proveedor.tipo]; }), ['ja', 'es', 'Alt+V', false, false, 'local']);
    assert(!await t.locator('[data-borrar]').isVisible());
    await foto('5-encendida');
    // cambiar opciones encendido
    await t.locator('[data-p="arriba"]').selectOption('si');
    await t.locator('[data-original]').click();
    await t.locator('[data-cambiar]').click(); await p.keyboard.press('Control+Shift+K');
    await p.waitForFunction(() => __cfg.at(-1).atajo.n.includes('K'));
    assert.deepStrictEqual(await p.evaluate(() => [__cfg.at(-1).arriba, __cfg.at(-1).original]), [true, true]);
    // a un idioma sin modelo: se apaga
    await p.evaluate(() => { __voces.modelos.en = false; });
    await t.locator('[data-borrar]').count();
    await on.click(); await p.waitForFunction(() => !__voces.encendido);
    assert.strictEqual(await p.evaluate(() => JSON.parse(localStorage.getItem('rex-voces')).original), true);
    assert(!JSON.stringify(await p.evaluate(() => localStorage.getItem('rex-voces'))).includes('clave'));
    // doblaje: sin la voz bajada se sigue con subtítulos; al bajarla empieza a doblar solo
    await t.locator('[data-p="origen"]').selectOption('ja');
    await on.click(); await p.waitForFunction(() => __voces.encendido);
    assert(!await t.locator('[data-doblaje]').isVisible());
    await t.locator('[data-doblar]').click();
    assert(await t.locator('[data-falta-voz]').isVisible() && await t.locator('[data-probar]').isDisabled());
    assert.strictEqual(await p.evaluate(() => __cfg.at(-1).doblar), false);
    assert((await t.locator('[data-ram]').textContent()).includes('1,3 GB'));
    await foto('6-doblaje-sin-voz');
    await t.locator('[data-falta-voz] [data-bajar]').click();
    await p.evaluate(() => __emitir('voces-descarga', { idioma: 'doblaje', hechos: 5e7, total: 157055483, fase: 'bajando' }));
    assert.strictEqual(await t.locator('[data-falta-voz] [data-avance-txt]').textContent(), '50 / 157 MB');
    await p.evaluate(() => __terminar('La descarga se cortó: sin red'));
    await t.locator('[data-falta-voz] [data-error]').waitFor();
    await t.locator('[data-falta-voz] [data-bajar]').click(); await p.evaluate(() => __terminar());
    await p.waitForFunction(() => __cfg.at(-1).doblar === true);
    assert.deepStrictEqual(await p.evaluate(() => { const c = __cfg.at(-1); return [c.voz, c.juego, c.sin_subtitulos]; }), ['auto', 30, false]);
    await t.locator('[data-p="voz"]').selectOption('9');
    await t.locator('[data-juego]').fill('5');
    await t.locator('[data-subtitulos]').click();
    await p.waitForFunction(() => __cfg.at(-1).sin_subtitulos === true);
    assert.deepStrictEqual(await p.evaluate(() => [__cfg.at(-1).voz, __cfg.at(-1).juego]), ['9', 5]);
    await t.locator('[data-probar]').click();
    assert.deepStrictEqual(await p.evaluate(() => __probada), { voz: '9', destino: 'es' });
    await t.locator('[data-repartir]').click();
    assert.strictEqual(await p.evaluate(() => __repartidas), 1);
    await foto('7-doblando');
    // en chino no se puede doblar
    await t.locator('[data-p="destino"]').selectOption('zh-Hans');
    await p.waitForFunction(() => __cfg.at(-1).destino === 'zh-Hans');
    assert(await t.locator('[data-doblar]').isDisabled() && await t.locator('[data-nohabla]').isVisible());
    assert.strictEqual(await p.evaluate(() => __cfg.at(-1).doblar), false);
    assert(await p.evaluate(() => document.getElementById('rvTarjeta').scrollWidth <= document.getElementById('rvTarjeta').clientWidth), 'se sale de ancho');
    await p.context().close();
  }
  assert.deepStrictEqual(errores, []);
  await nav.close(); console.log('OK');
})().catch(e => { console.error(e.message || e); process.exit(1); });
