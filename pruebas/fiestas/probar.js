// Fiestas por país y mundiales (PC y celular). Uso: node pruebas/fiestas/probar.js [carpeta-para-capturas]
const { chromium } = require('playwright');
const fs = require('fs'), path = require('path'), http = require('http'), assert = require('assert');
const URL_ = 'file://' + path.resolve(__dirname, '../../ui/index.html');
const capturas = process.argv[2];
const src = fs.readFileSync(path.join(__dirname, '../ajustes/probar.js'), 'utf8');
eval(src.slice(src.indexOf('async function nuevaPagina'), src.indexOf('const foto =')));
const foto = async (p, n) => { if (capturas) { await p.waitForTimeout(900); await p.screenshot({ path: path.join(capturas, n + '.png') }); } };

// [fecha, país, lo que toca]. «XX» = no dijo su país: solo mundiales.
const TABLA = [
  // Año Nuevo cruza de año y le gana a la Navidad
  ['2026-12-29', 'CO', 'navidad'], ['2026-12-30', 'CO', 'anio'], ['2027-01-02', 'XX', 'anio'], ['2027-01-03', 'CO', 'navidad'], ['2027-01-07', 'CO', ''], ['2026-11-30', 'CO', ''], ['2026-12-01', 'CO', 'navidad'],
  // Velitas: del país, por encima de la Navidad
  ['2026-12-06', 'CO', 'navidad'], ['2026-12-07', 'CO', 'velitas'], ['2026-12-08', 'CO', 'velitas'], ['2026-12-09', 'CO', 'navidad'], ['2026-12-07', 'XX', 'navidad'], ['2026-12-07', 'US', 'navidad'],
  // Carnaval: de sábado a martes antes de Ceniza
  ...[['2026-02-13', 'valentin'], ['2026-02-14', 'barranquilla'], ['2026-02-17', 'barranquilla'], ['2026-02-18', ''], ['2027-02-05', ''], ['2027-02-06', 'barranquilla'], ['2027-02-09', 'barranquilla'], ['2027-02-10', 'valentin'], ['2028-02-26', 'barranquilla'], ['2028-02-29', 'barranquilla'], ['2028-03-01', '']].map(([f, q]) => [f, 'CO', q]),
  // 20 de julio
  ...[2026, 2027, 2028].flatMap(a => [[`${a}-07-16`, 'CO', ''], [`${a}-07-17`, 'CO', 'indep-co'], [`${a}-07-20`, 'CO', 'indep-co'], [`${a}-07-21`, 'CO', '']]),
  // Amor y Amistad: tercer sábado de septiembre (19 en 2026, 18 en 2027, 16 en 2028)
  ...[['2026-09-13', ''], ['2026-09-14', 'amor-co'], ['2026-09-20', 'amor-co'], ['2026-09-21', ''], ['2027-09-12', ''], ['2027-09-13', 'amor-co'], ['2027-09-19', 'amor-co'], ['2027-09-20', ''], ['2028-09-10', ''], ['2028-09-11', 'amor-co'], ['2028-09-17', 'amor-co'], ['2028-09-18', '']].map(([f, q]) => [f, 'CO', q]),
  ['2026-09-19', 'XX', ''], ['2026-07-20', '', ''],
  // Mundiales: para todos, con o sin país
  ...['CO', 'XX', 'PE'].flatMap(p => [['2026-02-09', p, ''], ['2026-02-10', p, 'valentin'], ['2026-10-23', p, ''], ['2026-10-24', p, 'halloween'], ['2026-10-31', p, 'halloween'], ['2026-11-01', p, '']]),
  ['2026-02-14', 'CO', 'barranquilla'], ['2026-02-14', 'VE', 'carnaval-ve'], ['2026-02-14', 'AR', 'valentin'],
  // Estados Unidos (cuarto jueves de noviembre: 26 en 2026, 25 en 2027, 23 en 2028)
  ...[2026, 2027, 2028].flatMap(a => [[`${a}-07-01`, 'US', 'indep-us'], [`${a}-07-04`, 'US', 'indep-us'], [`${a}-07-05`, 'US', ''], [`${a}-06-30`, 'US', '']]),
  ...[['2026-11-22', ''], ['2026-11-23', 'gracias-us'], ['2026-11-29', 'gracias-us'], ['2026-11-30', ''], ['2027-11-22', 'gracias-us'], ['2027-11-28', 'gracias-us'], ['2027-11-29', ''], ['2028-11-20', 'gracias-us'], ['2028-11-26', 'gracias-us'], ['2028-11-27', '']].map(([f, q]) => [f, 'US', q]),
  // Venezuela, Perú y Argentina
  ...[2026, 2027, 2028].flatMap(a => [[`${a}-07-01`, 'VE', ''], [`${a}-07-02`, 'VE', 'indep-ve'], [`${a}-07-05`, 'VE', 'indep-ve'], [`${a}-07-06`, 'VE', ''],
    [`${a}-06-19`, 'PE', ''], [`${a}-06-20`, 'PE', 'inti'], [`${a}-06-24`, 'PE', 'inti'], [`${a}-06-25`, 'PE', ''], [`${a}-07-24`, 'PE', ''], [`${a}-07-25`, 'PE', 'patrias-pe'], [`${a}-07-29`, 'PE', 'patrias-pe'], [`${a}-07-30`, 'PE', ''],
    [`${a}-05-21`, 'AR', ''], [`${a}-05-22`, 'AR', 'mayo-ar'], [`${a}-05-25`, 'AR', 'mayo-ar'], [`${a}-05-26`, 'AR', ''], [`${a}-07-05`, 'AR', ''], [`${a}-07-06`, 'AR', 'indep-ar'], [`${a}-07-09`, 'AR', 'indep-ar'], [`${a}-07-10`, 'AR', '']]),
];
const ACENTOS = { navidad: '#d62f33', anio: '#e2ac27', velitas: '#f0a020', barranquilla: '#ffcf00', 'indep-co': '#fcd116', 'amor-co': '#c2266a',
  valentin: '#c81e4a', halloween: '#ff8a1f', 'indep-us': '#c1272d', 'gracias-us': '#e07b22', 'carnaval-ve': '#8a3ffc', 'indep-ve': '#ffcc00', inti: '#f2b01e', 'patrias-pe': '#c8102e', 'mayo-ar': '#74acdf' };
const DIAS = { anio: '2026-12-31', velitas: '2026-12-07', barranquilla: '2027-02-07', 'indep-co': '2027-07-19', 'amor-co': '2027-09-18',
  valentin: '2027-02-12', halloween: '2027-10-30', 'indep-us': '2027-07-04', 'gracias-us': '2027-11-25', 'carnaval-ve': '2027-02-07', 'indep-ve': '2027-07-03', inti: '2027-06-24', 'patrias-pe': '2027-07-28', 'mayo-ar': '2027-05-25', 'indep-ar': '2027-07-09' };
const PAIS = { 'indep-us': 'US', 'gracias-us': 'US', 'carnaval-ve': 'VE', 'indep-ve': 'VE', inti: 'PE', 'patrias-pe': 'PE', 'mayo-ar': 'AR', 'indep-ar': 'AR' };

const poner = (p, f, pais) => p.evaluate(([f, pais]) => { localStorage.setItem('rex.navidad.fecha', f); const q = window.RexPremios?.perfil?.(); if (q && pais !== undefined) q.pais = pais; window.RexNavidad.aplicar(); }, [f, pais]);
const estado = p => p.evaluate(() => ({ id: window.RexFiestas.activa()?.id || '', rxn: document.body.classList.contains('rxn'), rxf: document.body.classList.contains('rxf'),
  acento: getComputedStyle(document.body).getPropertyValue('--accent').trim(), gorro: window.RexCompanero?.gorroActual() }));
const ajustar = async (p, x) => { await p.evaluate(x => window.RexAjustar(x), x); await p.waitForTimeout(500); };
const ir = async (p, pag) => { await p.evaluate(pag => window.ir(pag), pag); await p.waitForTimeout(900); };
const animadas = p => p.evaluate(() => [...document.querySelectorAll('.rxf-luces .rxf-a, .rxf-cae .rxf-1, .rxf-figura .rxf-a')].map(e => { const c = getComputedStyle(e); return c.animationName === 'none' ? 'no' : c.animationPlayState; }));
const desborda = p => p.evaluate(() => { const d = document.documentElement, c = document.querySelector('.contenido'), l = document.querySelector('.lateral');
  return [d.scrollWidth - innerWidth, d.scrollHeight - innerHeight, c ? c.scrollWidth - c.clientWidth : 0, l ? l.scrollHeight - l.clientHeight : 0].map(n => n > 1); });
// Con el PC cargado, una capa que todavía está entrando sobresale un momento: solo cuenta si sigue así.
const desborde = async p => { let r; for (let k = 0; k < 8; k++) { r = await desborda(p); if (!r.includes(true)) break; await p.waitForTimeout(400); } return r; };
const premios = p => p.evaluate(() => { const e = window.RexPremios.estado(); return { h: e.h, comun: e.cajas.comun, rara: e.cajas.rara, fiestas: Object.keys(e.fiestas).sort(), tengo: Object.keys(e.tengo).sort() }; });

async function pc(nav) {
  const errores = [];
  const p = await abrir(nav, errores);
  await ir(p, 'inicio');
  for (const [f, pais, quiero] of TABLA) {
    const sale = await p.evaluate(([f, pais]) => { localStorage.setItem('rex.navidad.fecha', f); window.RexPremios.perfil().pais = pais; return window.RexFiestas.cual({}); }, [f, pais]);
    assert.strictEqual(sale, quiero, `${f} ${pais}: salió «${sale}»`);
  }
  // País elegido en Ajustes, a mano y apagado
  const cual = (f, x) => p.evaluate(([f, x]) => { localStorage.setItem('rex.navidad.fecha', f); window.RexPremios.perfil().pais = 'XX'; return window.RexFiestas.cual(x); }, [f, x]);
  assert.strictEqual(await cual('2026-12-07', { 'fie.pais': 'CO' }), 'velitas');
  assert.strictEqual(await cual('2026-07-20', { 'fie.pais': 'mundo' }), '');
  assert.strictEqual(await cual('2026-03-03', { 'fie.modo': 'velitas' }), 'velitas');
  assert.strictEqual(await cual('2026-12-24', { 'fie.modo': 'no' }), '');
  assert.strictEqual(await cual('2026-12-24', { 'nav.modo': 'no' }), '');
  assert.strictEqual(await cual('2026-03-03', { 'nav.modo': 'si' }), 'navidad');
  assert.strictEqual(await cual('2026-12-31', { 'nav.modo': 'no' }), 'anio');

  // Relevos sin reiniciar, con sus colores
  for (const f of ['2026-12-06', '2026-12-07', '2026-12-09', '2026-12-29', '2026-12-30', '2027-01-03', '2027-01-08']) {
    await poner(p, f, 'CO'); const e = await estado(p), id = TABLA.find(t => t[0] === f && t[1] === 'CO')?.[2] ?? '';
    assert.strictEqual(e.id, id, f); assert.deepStrictEqual([e.rxn, e.rxf], [id === 'navidad', !!id && id !== 'navidad'], f + ' capas');
    if (id) assert.strictEqual(e.acento, ACENTOS[id], f + ' color');
    else assert(!Object.values(ACENTOS).includes(e.acento), f + ' quedó el color de la fiesta: ' + e.acento);
  }
  // Cambiar el país del perfil cambia la decoración
  await poner(p, '2026-12-07', 'XX'); assert.strictEqual((await estado(p)).id, 'navidad');
  // …con el selector de verdad del centro de cuentas
  const elegirPais = async k => { await p.evaluate(() => document.querySelector('#btnCentro').click()); const sel = p.locator('.rxp-centro select.rxp-sel').filter({ has: p.locator('option[value="CO"]') });
    await sel.selectOption(k); await p.waitForTimeout(900); const e = await estado(p); await p.keyboard.press('Escape'); await p.waitForTimeout(600); return e; };
  assert.strictEqual((await elegirPais('CO')).id, 'velitas', 'elegir Colombia en el centro de cuentas no cambia nada');
  assert.strictEqual((await elegirPais('XX')).id, 'navidad');
  await elegirPais('CO');

  // Cada fiesta: saludo, contraste, gorro, sin desborde, pausa
  for (const [id, f] of Object.entries(DIAS)) {
    await poner(p, f, PAIS[id] || 'CO'); await ir(p, 'inicio');
    const e = await estado(p); assert.strictEqual(e.id, id); assert(e.gorro && e.gorro !== 'papa', id + ' sin gorro: ' + e.gorro);
    assert(await p.evaluate(() => window.RexCompanero.dibujoGorro(window.RexCompanero.gorroActual()) !== null), id + ' el gorro no se dibuja');
    assert.strictEqual(await p.locator('#pag-inicio .rxf-saludo:visible').count(), 1, id + ' sin saludo');
    assert(await p.locator('.rxf-figura').isVisible(), id + ' sin figura');
    assert.deepStrictEqual(await desborde(p), [false, false, false, false], id + ' se desborda');
    const c = await p.evaluate(() => window.RexFiestas.activa().colores);
    for (const [a, b] of [[c.accent, c.on], [c.accentM, '#0b0714']]) assert(await p.evaluate(([a, b]) => window.RexColores.contraste(a, b) >= 4.5, [a, b]), `${id}: ${a} con ${b} no se lee`);
    await foto(p, `pc-${id}`);
  }
  await poner(p, '2026-12-07', 'CO');
  assert((await animadas(p)).every(a => a === 'running'), 'no se mueve: ' + await animadas(p));
  await p.evaluate(() => window.RexNavidad.juego(true));
  assert((await animadas(p)).every(a => a === 'paused'), 'con un juego abierto no se para');
  await p.evaluate(() => window.RexNavidad.juego(false));
  await ajustar(p, { 'anim.reducir': 'si' }); assert((await animadas(p)).every(a => a === 'no'), 'sin animaciones');
  await ajustar(p, { 'anim.reducir': 'juegos', 'nav.nieve': false, 'nav.colores': false });
  assert(!await p.locator('.rxf-cae').isVisible(), 'sigue cayendo');
  assert.notStrictEqual((await estado(p)).acento, ACENTOS.velitas, 'colores apagados');
  await ajustar(p, { 'nav.nieve': true, 'nav.colores': true, 'fie.modo': 'no' });
  let e = await estado(p); assert.deepStrictEqual([e.id, e.rxf, e.rxn, e.gorro], ['', false, false, '']);
  await ajustar(p, { 'fie.modo': 'barranquilla' }); assert.strictEqual((await estado(p)).id, 'barranquilla');
  await ajustar(p, { 'fie.modo': 'auto' }); await poner(p, '2026-12-07', 'CO');
  // Quitarse el gorro vale solo para esa fiesta
  await p.evaluate(() => window.RexCompanero.ponerGorro(''));
  assert.strictEqual((await estado(p)).gorro, '');
  await poner(p, '2026-12-31'); assert.strictEqual((await estado(p)).gorro, 'gala');
  await p.evaluate(() => { window.RexPremios.estado().gorro = ''; });

  // Regalo: solo por fecha real, una vez, ni con doble clic ni recargando
  await poner(p, '2026-03-03', 'CO'); await ajustar(p, { 'fie.modo': 'velitas' });
  assert.strictEqual(await p.locator('.rxf-regalo').count(), 0, 'una fiesta a mano no regala: ' + await p.evaluate(() => JSON.stringify([window.RexFiestas.hoy().toDateString(), window.RexFiestas.regaloPendiente()?.clave, document.querySelector('.rxf-regalo')?.parentElement.outerHTML.slice(0, 600)])));
  await ajustar(p, { 'fie.modo': 'auto' }); await poner(p, '2026-12-07', 'CO'); await ir(p, 'inicio');
  assert(await p.locator('.rxf-regalo:visible').count(), 'no sale el botón del regalo'); await foto(p, 'pc-regalo-boton');
  const antes = await premios(p);
  await p.evaluate(() => { const b = document.querySelector('.rxf-regalo'); b.click(); b.click(); window.RexFiestas.abrirRegalo(); });
  let d = await premios(p);
  assert.deepStrictEqual([d.comun - antes.comun, d.fiestas], [1, ['velitas-2026']]);
  assert(d.tengo.includes('g.vela') && d.tengo.includes('farolito'), 'faltan las cosas: ' + d.tengo);
  assert.strictEqual(await p.locator('.rxf-velo').count(), 1, 'más de una ventana'); await foto(p, 'pc-regalo-velitas');
  await p.locator('.rxf-botones button', { hasText: 'Ponérselo' }).click();
  assert.strictEqual((await estado(p)).gorro, 'vela'); assert.strictEqual(await p.locator('.rxf-regalo').count(), 0);
  await p.waitForTimeout(900); await p.reload(); await p.waitForFunction(() => window.RexPremios?.estado()); await p.waitForTimeout(2500); await p.keyboard.press('Escape'); await ir(p, 'inicio'); await poner(p, '2026-12-07', 'CO');
  assert.strictEqual(await p.locator('.rxf-regalo').count(), 0, 'se cobra otra vez al recargar');
  // Año Nuevo: 31 dic y 1 ene son el mismo regalo; al año siguiente ya tiene las cosas y van huellas
  await poner(p, '2026-12-31', 'CO'); await p.evaluate(() => window.RexFiestas.cobrar());
  await poner(p, '2027-01-01', 'CO'); assert.strictEqual(await p.evaluate(() => window.RexFiestas.cobrar()), null, 'dos regalos de Año Nuevo');
  await poner(p, '2027-12-07', 'CO'); const otra = await p.evaluate(() => window.RexFiestas.cobrar());
  assert.deepStrictEqual([otra.objetos, otra.huellas], [[], 120]);
  // Cada fiesta regala cosas que existen y se dibujan
  await poner(p, '2027-09-18', 'CO'); await p.evaluate(() => window.RexCasita.cargar());
  assert.deepStrictEqual(await p.evaluate(() => window.RexFiestas.FIESTAS.flatMap(f => f.regalo.objetos).filter(id => { const o = window.RexPremios.OBJETOS[id];
    return !o || !(id.startsWith('g.') ? window.RexCompanero.dibujoGorro(id.slice(2)) : window.RexCasitaDibujos.dibujo(id, o.tipo, 3)); })), [], 'regalos sin dibujo');
  // Lo que falta dice en qué fiesta se regala y no cuenta para «Casa llena»
  assert(await p.evaluate(() => Object.values(window.RexPremios.OBJETOS).filter(o => o.fiesta).every(o => !o.caja)), 'un regalo sale de las cajas');
  await poner(p, '2027-09-18', 'CO'); await p.evaluate(() => window.RexFiestas.abrirRegalo()); await foto(p, 'pc-regalo-amor'); await p.keyboard.press('Escape');
  await ir(p, 'casita'); await p.evaluate(() => [...document.querySelectorAll('button')].find(b => b.textContent.trim().startsWith('Cajas'))?.click()); await p.waitForTimeout(600);
  assert(await p.evaluate(() => [...document.querySelectorAll('.cas-col [title]')].some(x => x.title.includes('se regala en'))), 'la colección no dice de dónde salen');
  await p.evaluate(() => document.querySelector('.cas-col [title*="se regala en"]')?.scrollIntoView({ block: 'center' })); await foto(p, 'pc-coleccion');
  await ir(p, 'ajustes'); await p.waitForSelector('.rxa-mods'); await p.fill('.rxa-bus input', 'fiestas');
  assert(await p.locator('[data-fila="fie.modo"]').isVisible() && await p.locator('[data-fila="fie.pais"]').isVisible(), 'Ajustes no encuentra Fiestas');
  await foto(p, 'pc-ajustes');
  await ir(p, 'inicio'); await p.setViewportSize({ width: 1024, height: 640 });
  for (const [id, f] of Object.entries(DIAS)) { await poner(p, f, PAIS[id] || 'CO'); assert.deepStrictEqual(await desborde(p), [false, false, false, false], f + ' a 1024x640'); }
  await foto(p, 'pc-1024');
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
    const ctx = await nav.newContext({ viewport: { width: w, height: h }, hasTouch: true, isMobile: true, deviceScaleFactor: 1, timezoneId: 'America/Bogota' });
    await ctx.addInitScript(() => { if (!localStorage.getItem('rex.navidad.fecha')) localStorage.setItem('rex.navidad.fecha', '2026-12-07'); localStorage.setItem('rex.tutorial', '{"pc":1,"cel":1,"que":1}'); localStorage.setItem('rex-idioma-elegido', '1'); });
    const p = await ctx.newPage();
    p.on('pageerror', e => errores.push(String(e)));
    await p.goto(`http://localhost:${srv.address().port}/index.html`); await p.waitForTimeout(1500);
    await foto(p, `cel-${n}-conectar`);
    await p.evaluate(() => { document.querySelector('#conectar').hidden = true; document.querySelector('#app').hidden = false; document.querySelectorAll('dialog[open]').forEach(d => d.close()); });
    await p.waitForTimeout(600);
    assert.strictEqual((await estado(p)).id, 'velitas', 'la zona de Bogotá no dio Velitas');
    assert(await p.locator('#barra .rxf-luces').isVisible() && await p.locator('.rxf-saludo:visible').count() === 1, 'faltan luces o saludo');
    assert(await p.evaluate(() => document.documentElement.scrollWidth <= innerWidth + 1), 'se desborda el celular');
    await foto(p, `cel-${n}-velitas`);
    for (const f of ['2026-12-09', '2026-12-07', '2026-12-31', '2027-01-08']) {
      await poner(p, f); const e = await estado(p), id = { '2026-12-09': 'navidad', '2026-12-07': 'velitas', '2026-12-31': 'anio', '2027-01-08': '' }[f];
      assert.strictEqual(e.id, id, 'cel ' + f);
      if (id && id !== 'navidad') assert.strictEqual(e.acento, await p.evaluate(() => window.RexFiestas.activa().colores.accentM), 'cel color ' + f);
      if (!id) assert(!Object.values(ACENTOS).includes(e.acento), 'cel quedó el color: ' + e.acento);
      if (id === 'anio') await foto(p, `cel-${n}-anio`);
    }
    await poner(p, '2026-12-07'); await p.evaluate(() => document.body.classList.add('jugando'));
    assert(!await p.locator('#barra .rxf-luces').isVisible() && !await p.locator('.rxf-cae').isVisible(), 'jugando no se quita');
    await p.evaluate(() => document.body.classList.remove('jugando'));
    await p.evaluate(() => window.RexMovilAjustes.abrir());
    await p.selectOption('dialog [data-k="pais"]', 'mundo'); assert.strictEqual((await estado(p)).id, 'navidad', 'solo mundiales');
    await p.selectOption('dialog [data-k="pais"]', 'auto'); await p.click('dialog [data-k="navidad"]');
    assert.strictEqual((await estado(p)).id, '', 'el interruptor no la quita');
    await p.click('dialog [data-k="navidad"]'); await p.click('dialog [data-k="ahorro"]');
    assert(!await p.locator('.rxf-cae').isVisible() && await p.locator('#barra .rxf-luces').isVisible(), 'ahorro de batería');
    await ctx.close();
  }
  srv.close();
  assert.deepStrictEqual(errores, [], 'errores (celular)');
}

(async () => {
  const nav = await chromium.launch();
  await pc(nav); await celular(nav);
  console.log('OK Fiestas');
  await nav.close();
})().catch(e => { console.error(e.message); process.exit(1); });
