// Ventana del juego (ficha y ajuste general). Uso: node pruebas/ventana/probar.js [carpeta-para-capturas]
const { chromium } = require('playwright');
const path = require('path'), assert = require('assert');
(async () => {
  const nav = await chromium.launch();
  const ctx = await nav.newContext({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: 2, userAgent: 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) Edg/140' });
  await ctx.addInitScript(() => {
    localStorage.setItem('rex-idioma-elegido', '1'); sessionStorage.setItem('rex-saludo', '1');
    localStorage.setItem('rex.tutorial', '{"pc":1,"cel":1,"que":1}');
    const juego = { id: 'a', nombre: 'Prueba RPG', carpeta: 'C:/j', exe: 'C:/j/Game.exe', motor: 'RPG Maker MV', acelerador: 'normal', tecnologias: [], minutos_jugados: 0 };
    window.pedidos = [];
    window.__TAURI__ = { core: { invoke: async (c, a) => {
      if (c === 'biblioteca_listar') return [{ ...juego }];
      if (c === 'biblioteca_editar') { window.pedidos.push(a.tecnologias); if (a.tecnologias) juego.tecnologias = a.tecnologias; return { ...juego }; }
      if (c === 'ventana_general') { window.pedidos.push(a.modo); return null; }
      throw 'sin ' + c;
    } }, event: { listen: async () => () => {}, emit: async () => {} } };
  });
  const p = await ctx.newPage();
  await p.goto('file://' + path.resolve(__dirname, '../../ui/index.html'));
  await p.waitForTimeout(2500);
  await p.evaluate(async () => {
    document.querySelectorAll('.rxp-capa, .rxb, .rxc').forEach(e => e.remove());
    JUEGOS = await window.__TAURI__.core.invoke('biblioteca_listar'); abrirDetalle('a'); ir('rendimiento');
  });
  await p.waitForSelector('#detVentana [data-ven="llena"]');
  const pulsar = v => p.evaluate(async v => { document.querySelector(`#detVentana [data-ven="${v}"]`).click(); await new Promise(r => setTimeout(r, 300)); return [window.pedidos.at(-1), document.querySelector('#detVentana .on')?.dataset.ven]; }, v);
  assert.deepEqual(await pulsar('llena'), [['ventana_llena'], 'llena']);
  if (process.argv[2]) { await p.waitForTimeout(700); await p.screenshot({ path: path.join(process.argv[2], 'ventana.png') }); }
  assert.deepEqual(await pulsar('centro'), [['ventana_centro'], 'centro']);
  assert.deepEqual(await pulsar(''), [[], '']);
  // Con Magpie solo se puede centrar, y no se pierde la tecnología.
  await p.evaluate(async () => { await editarJuego('a', { tecnologias: ['magpie'] }); });
  assert.equal(await p.locator('#detVentana [data-ven]:disabled').count(), 2);
  assert.deepEqual(await pulsar('centro'), [['magpie', 'ventana_centro'], 'centro']);
  await p.evaluate(async () => { await RexAjustar({ 'jg.ventana': 'llena' }); });
  assert.equal(await p.evaluate(() => window.pedidos.at(-1)), 'ventana_llena');
  await nav.close();
  console.log('OK');
})().catch(e => { console.error(e); process.exit(1); });
