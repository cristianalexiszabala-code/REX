// Decoración de Navidad (PC y celular). Uso: node pruebas/navidad/probar.js [carpeta-para-capturas]
const { chromium } = require('playwright');
const fs = require('fs'), path = require('path'), http = require('http'), assert = require('assert');
const URL_ = 'file://' + path.resolve(__dirname, '../../ui/index.html');
const capturas = process.argv[2];
// El mismo arranque que la prueba de Ajustes.
const src = fs.readFileSync(path.join(__dirname, '../ajustes/probar.js'), 'utf8');
eval(src.slice(src.indexOf('async function nuevaPagina'), src.indexOf('const foto =')));

const foto = async (p, n) => { if (capturas) { await p.waitForTimeout(700); await p.screenshot({ path: path.join(capturas, n + '.png') }); } };
const fecha = (p, f) => p.evaluate(f => { localStorage.setItem('rex.navidad.fecha', f); window.RexNavidad.aplicar(); }, f);
const estado = p => p.evaluate(() => {
  const s = e => getComputedStyle(document.querySelector(e));
  return { on: document.body.classList.contains('rxn'), luces: s('.rxn-luces').display, nieve: s('.rxn-nieve').display,
    acento: getComputedStyle(document.body).getPropertyValue('--accent').trim(), gorro: window.RexCompanero?.gorroActual() };
});
const desborde = p => p.evaluate(() => { const d = document.documentElement, c = document.querySelector('.contenido');
  return [d.scrollWidth - innerWidth, d.scrollHeight - innerHeight, c ? c.scrollWidth - c.clientWidth : 0].map(n => n > 1); });
const animadas = p => p.evaluate(() => [...document.querySelectorAll('.rxn-luces .rxn-a, .rxn-nieve .rxn-1, .rxn-arbol .rxn-a')].map(e => { const c = getComputedStyle(e); return c.animationName === 'none' ? 'no' : c.animationPlayState; }));
const ajustar = async (p, x) => { await p.evaluate(x => window.RexAjustar(x), x); await p.waitForTimeout(500); };
const ir = async (p, pag) => { await p.evaluate(pag => window.ir(pag), pag); await p.waitForTimeout(900); };

async function pc(nav) {
  const errores = [];
  const p = await abrir(nav, errores);
  await fecha(p, '2026-12-24'); await ir(p, 'inicio');
  let e = await estado(p);
  assert.deepStrictEqual([e.on, e.luces, e.nieve, e.acento, e.gorro], [true, 'block', 'block', '#d62f33', 'papa'], 'el 24 de diciembre: ' + JSON.stringify(e));
  assert.strictEqual(await p.locator('#pag-inicio .rxn-saludo:visible').innerText(), '¡Feliz Navidad!');
  assert.deepStrictEqual(await desborde(p), [false, false, false], 'se desborda');
  // no recibe clics ni tapa la barra de arriba
  const tapa = await p.evaluate(() => [...document.querySelectorAll('.rxn-capa, .rxn-nieve')].filter(x => getComputedStyle(x).pointerEvents !== 'none').length);
  assert.strictEqual(tapa, 0, 'la decoración recibe clics');
  assert(await p.evaluate(() => window.RexColores.contraste('#d62f33', '#ffffff') >= 4.5), 'la letra de los botones no se lee');
  assert(await p.evaluate(() => document.querySelector('#abrirPaleta').getBoundingClientRect().top >= 33), 'las luces tapan el buscador');
  assert.deepStrictEqual(await animadas(p), ['running', 'running', 'running']);
  await p.evaluate(() => window.RexNavidad.juego(true));
  assert.deepStrictEqual(await animadas(p), ['paused', 'paused', 'paused'], 'con un juego abierto no se para');
  await p.evaluate(() => window.RexNavidad.juego(false));
  await foto(p, '1-inicio-neon');

  // Juegos y un juego, con datos de ejemplo
  await p.evaluate(() => {
    for (const [i, n] of ['Aventura de prueba', 'La isla perdida', 'Granja feliz', 'Torre del mago'].entries()) JUEGOS.push({ id: 'n' + i, nombre: n, carpeta: 'C:/j/' + i, motor: 'RPG Maker MV', ultima_vez: Math.floor(Date.now() / 1000) - i * 90000, minutos_jugados: 90 });
    window.pintarBiblioteca?.();
  });
  await ir(p, 'biblioteca'); await foto(p, '2-juegos');
  await p.evaluate(() => (window.abrirDetalle || window.abrirJuego)?.('n0')); await p.waitForTimeout(900);
  if (!await p.locator('.cab-juego:visible').count()) { await p.locator('#pag-biblioteca .juego, #pag-biblioteca [data-id="n0"]').first().click({ force: true }).catch(() => {}); await p.waitForTimeout(900); }
  await foto(p, '3-un-juego');
  await ir(p, 'ajustes'); await p.waitForSelector('.rxa-mods');
  await p.fill('.rxa-bus input', 'navidad');
  assert(await p.locator('[data-fila="nav.modo"]').isVisible(), 'el buscador de Ajustes no encuentra Navidad');
  await foto(p, '4-ajustes');

  await ajustar(p, { 'nav.modo': 'no' }); e = await estado(p);
  assert.deepStrictEqual([e.on, e.luces, e.nieve, e.gorro], [false, 'none', 'none', ''], '«Nunca»: ' + JSON.stringify(e));
  assert.notStrictEqual(e.acento, '#d62f33');
  await ajustar(p, { 'nav.modo': 'auto' }); await fecha(p, '2026-08-24'); e = await estado(p);
  assert.deepStrictEqual([e.on, e.nieve], [false, 'none'], 'encendida en agosto');
  await ajustar(p, { 'nav.modo': 'si' }); e = await estado(p);
  assert.deepStrictEqual([e.on, e.acento], [true, '#d62f33'], '«Siempre»');
  await fecha(p, '2026-12-24');
  await ajustar(p, { 'nav.modo': 'auto', 'col.paleta': 'oceano', 'ui.acento': '#28b8ff', 'col.acento2': '#3ddcc4', 'col.panel': '#081b2c' }); e = await estado(p);
  assert.strictEqual(e.acento, '#28b8ff', 'pisó la paleta elegida');
  await ajustar(p, { 'col.paleta': 'auto', 'ui.acento': 'auto', 'col.acento2': 'auto', 'col.panel': 'auto', 'nav.colores': false }); e = await estado(p);
  assert.notStrictEqual(e.acento, '#d62f33', 'colores apagados');
  await ajustar(p, { 'nav.colores': true, 'nav.nieve': false, 'nav.luces': 'quietas' }); e = await estado(p);
  assert.deepStrictEqual([e.acento, e.nieve], ['#d62f33', 'none']);
  assert.strictEqual(await p.evaluate(() => getComputedStyle(document.querySelector('.rxn-luces .rxn-a')).animationName), 'none', 'luces quietas');
  await ajustar(p, { 'nav.nieve': true, 'nav.luces': 'suaves', 'anim.reducir': 'si' });
  assert.deepStrictEqual(await animadas(p), ['no', 'no', 'no'], 'sin animaciones');
  await ajustar(p, { 'anim.reducir': 'juegos' });
  // Quitarse el gorro a mano se respeta
  await p.evaluate(() => window.RexCompanero.ponerGorro(''));
  assert.strictEqual((await estado(p)).gorro, '');

  for (const t of ['pop', 'suave']) { await ir(p, 'inicio'); await p.evaluate(t => window.tema(t), t); await p.waitForTimeout(600); assert.strictEqual((await estado(p)).acento, '#d62f33', 'colores en ' + t); await foto(p, '5-inicio-' + t); }
  await p.evaluate(() => window.tema('neon'));
  await p.setViewportSize({ width: 1024, height: 640 }); await ir(p, 'inicio');
  assert.deepStrictEqual(await desborde(p), [false, false, false], 'se desborda a 1024x640');
  const menu = await p.evaluate(() => { const l = document.querySelector('.lateral'); return l.scrollHeight - l.clientHeight; });
  assert(menu <= 1, 'el menú no cabe: ' + menu);
  await foto(p, '6-inicio-1024');
  assert.deepStrictEqual(errores, [], 'errores en la consola (PC)');
}

async function celular(nav) {
  const raiz = path.resolve(__dirname, '../../android/movil');
  const tipos = { '.js': 'text/javascript', '.css': 'text/css', '.html': 'text/html', '.png': 'image/png', '.jpg': 'image/jpeg' };
  const srv = http.createServer((q, r) => {
    const f = path.join(raiz, decodeURIComponent(q.url.split('?')[0]).replace(/\/$/, '/index.html'));
    if (!f.startsWith(raiz) || !fs.existsSync(f)) { r.statusCode = 404; return r.end(); }
    r.setHeader('content-type', tipos[path.extname(f)] || 'application/octet-stream'); fs.createReadStream(f).pipe(r);
  }).listen(0);
  const errores = [];
  for (const [w, h, n] of [[412, 915, 'vertical'], [915, 412, 'horizontal']]) {
    const ctx = await nav.newContext({ viewport: { width: w, height: h }, hasTouch: true, isMobile: true, deviceScaleFactor: 1 });
    await ctx.addInitScript(() => { localStorage.setItem('rex.navidad.fecha', '2026-12-24'); localStorage.setItem('rex.tutorial', '{"pc":1,"cel":1,"que":1}'); localStorage.setItem('rex-idioma-elegido', '1'); });
    const p = await ctx.newPage();
    p.on('pageerror', e => errores.push(String(e)));
    await p.goto(`http://localhost:${srv.address().port}/index.html`); await p.waitForTimeout(1500);
    await foto(p, `7-cel-${n}-conectar`);
    // Sin PC: se muestra la app para ver la barra y el saludo.
    await p.evaluate(() => { document.querySelector('#conectar').hidden = true; document.querySelector('#app').hidden = false; document.querySelectorAll('dialog[open]').forEach(d => d.close()); });
    await p.waitForTimeout(600);
    assert(await p.evaluate(() => document.body.classList.contains('rxn')), 'celular apagado el 24');
    assert(await p.locator('#barra .rxn-luces').isVisible() && await p.locator('.rxn-saludo:visible').count() === 1, 'faltan luces o saludo');
    assert(await p.evaluate(() => document.documentElement.scrollWidth <= innerWidth + 1), 'se desborda el celular');
    const tapa = await p.evaluate(() => document.querySelector('#barra .rxn-luces').getBoundingClientRect().top - document.querySelector('#pcNombre, #barra b').getBoundingClientRect().bottom);
    assert(tapa >= -2, 'las luces tapan la barra: ' + tapa);
    await foto(p, `8-cel-${n}`);
    await p.evaluate(() => document.body.classList.add('jugando'));
    assert(!await p.locator('#barra .rxn-luces').isVisible() && !await p.locator('.rxn-nieve').isVisible(), 'jugando no se quita');
    await p.evaluate(() => document.body.classList.remove('jugando'));
    await p.evaluate(() => window.RexMovilAjustes.abrir());
    await p.click('dialog [data-k="navidad"]');
    assert(!await p.evaluate(() => document.body.classList.contains('rxn')), 'el interruptor no la quita');
    await p.click('dialog [data-k="navidad"]'); await p.click('dialog [data-k="ahorro"]');
    assert(!await p.locator('.rxn-nieve').isVisible() && await p.locator('#barra .rxn-luces').isVisible(), 'ahorro de batería');
    await ctx.close();
  }
  srv.close();
  assert.deepStrictEqual(errores, [], 'errores (celular)');
}

(async () => {
  const nav = await chromium.launch();
  await pc(nav); await celular(nav);
  console.log('OK Navidad');
  await nav.close();
})().catch(e => { console.error(e.message); process.exit(1); });
