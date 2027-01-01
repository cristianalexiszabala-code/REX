// Regalo de lanzamiento (PC y celular). Uso: node pruebas/lanzamiento/probar.js [carpeta-para-capturas]
const { chromium } = require('playwright');
const fs = require('fs'), path = require('path'), http = require('http'), assert = require('assert');
const URL_ = 'file://' + path.resolve(__dirname, '../../ui/index.html');
const capturas = process.argv[2];
const src = fs.readFileSync(path.join(__dirname, '../ajustes/probar.js'), 'utf8');
eval(src.slice(src.indexOf('async function nuevaPagina'), src.indexOf('const foto =')));
const foto = async (p, n) => { if (capturas) { await p.waitForTimeout(900); await p.screenshot({ path: path.join(capturas, n + '.png') }); } };

const plazo = (p, fecha, inicio = '2027-02-01', dias = 30) => p.evaluate(([fecha, inicio, dias]) => {
  localStorage.setItem('rex.navidad.fecha', fecha); localStorage.setItem('rex.lanzamiento', JSON.stringify({ inicio, dias })); }, [fecha, inicio, dias]);
const visto = p => p.evaluate(() => ({ ventana: document.querySelectorAll('.rxl-velo').length, boton: document.querySelectorAll('.rxl-regalo').length, aviso: document.querySelectorAll('.rxl-aviso').length,
  fondo: window.RexFondos?.lista.some(f => f.id === 'despegue'), ajuste: window.RexAjustes.catalogo.find(a => a.k === 'fondo.id').ops.some(o => o[0] === 'despegue'),
  paleta: window.RexAjustes.catalogo.find(a => a.k === 'col.paleta').ops.some(o => o[0] === 'despegue'), tarjeta: document.querySelectorAll('[data-escena="despegue"]').length,
  objetos: Object.values(window.RexPremios.OBJETOS).filter(o => o.lanzamiento).map(o => o.id), titulo: window.RexPremios.TITULOS.some(t => t.id === 'tripulacion') }));
const NADA = { ventana: 0, boton: 0, aviso: 0, fondo: false, ajuste: false, paleta: false, tarjeta: 0, objetos: [], titulo: false };
const entrar = async p => { await p.waitForFunction(() => window.RexPremios?.estado(), null, { timeout: 90000 }); await p.waitForTimeout(2500); await p.evaluate(() => { window.RexRecorrido?.cerrar?.(); window.ir('inicio'); }); };
const recargar = async p => { await p.waitForTimeout(900); await p.reload(); await entrar(p); };

async function pc(nav) {
  const errores = [];
  const p = await abrir(nav, errores);
  await p.evaluate(() => window.ir('inicio'));
  // Apagado: sin fecha no se ve nada
  await p.waitForTimeout(4000);
  assert.deepStrictEqual(await visto(p), NADA, 'sin fecha se ve algo');

  // Fechas: día anterior no, primero y último sí, siguiente no; mal escritas = apagado
  const q = async (fecha, inicio, dias) => { await plazo(p, fecha, inicio, dias); return p.evaluate(() => window.RexLanzamiento.quedan()); };
  assert.deepStrictEqual([await q('2027-01-31'), await q('2027-02-01'), await q('2027-03-02'), await q('2027-03-03')], [-1, 29, 0, -1]);
  for (const [i, d] of [['', 30], ['2027-2-1', 30], ['2027-02-30', 30], ['ayer', 30], ['2027-02-01', 0], ['2027-02-01', -3], ['2027-02-01', 'x']])
    assert.strictEqual(await q('2027-02-01', i, d), -1, `${i} ${d} no quedó apagado`);

  // Sale sola una vez; «Después» y Escape no cobran
  await plazo(p, '2027-02-01');
  await p.waitForSelector('.rxl-ventana .rxl-si', { timeout: 15000 });
  assert.strictEqual(await p.evaluate(() => document.activeElement.className), 'rxl-b rxl-si', 'el foco no quedó dentro');
  await foto(p, 'pc-cerrada');
  await p.keyboard.press('Escape');
  let v = await visto(p);
  assert.deepStrictEqual([v.ventana, v.boton, v.fondo, v.titulo], [0, 1, false, false]);
  assert.strictEqual(await p.evaluate(() => window.RexLanzamiento.tiene()), false);
  await recargar(p); await p.waitForTimeout(5000);
  v = await visto(p); assert.deepStrictEqual([v.ventana, v.boton, v.aviso], [0, 1, 0], 'volvió a salir sola');
  await foto(p, 'pc-boton');

  // Recordatorio: una sola vez con 3 días o menos
  await plazo(p, '2027-02-27'); await p.waitForSelector('.rxl-aviso', { timeout: 12000 }); await foto(p, 'pc-recordatorio');
  await p.locator('.rxl-aviso .rxl-x').click(); await p.waitForTimeout(5000);
  assert.strictEqual((await visto(p)).aviso, 0);
  await recargar(p); await p.waitForTimeout(5000);
  assert.strictEqual((await visto(p)).aviso, 0, 'el recordatorio salió dos veces');

  // Cobrar: dos veces da uno
  await plazo(p, '2027-02-01');
  const logros = await p.evaluate(() => window.RexPremios.LOGROS.map(l => l.lleva(window.RexPremios.perfil())));
  await p.evaluate(() => { const b = document.querySelector('.rxl-regalo'); b.click(); b.click(); window.RexLanzamiento.abrir(); });
  await p.waitForSelector('.rxl-ventana .rxl-si');
  assert.strictEqual(await p.locator('.rxl-velo').count(), 1, 'más de una ventana');
  await p.locator('.rxl-ventana .rxl-si').click();
  assert.strictEqual(await p.locator('.rxl-ficha').count(), 6);
  await foto(p, 'pc-abierta');
  const e = await p.evaluate(() => { const e = window.RexPremios.estado(); return { t: e.lanzamiento.t, tengo: Object.keys(e.tengo).sort() }; });
  assert(e.t && ['cohete', 'cuadrodespegue', 'g.casco'].every(id => e.tengo.includes(id)), 'faltan cosas: ' + e.tengo);
  assert.strictEqual(await p.evaluate(() => window.RexLanzamiento.cobrar()), null, 'se cobra dos veces');
  assert.deepStrictEqual(await p.evaluate(() => window.RexPremios.LOGROS.map(l => l.lleva(window.RexPremios.perfil()))), logros, 'cambiaron los logros');

  // Ponérmelo todo
  await p.locator('.rxl-ventana .rxl-si').click(); await p.waitForTimeout(1500);
  const puesto = () => p.evaluate(() => ({ fondo: window.RexAjustes.v['fondo.id'], paleta: window.RexAjustes.v['col.paleta'], gorro: window.RexCompanero.gorroActual(), titulo: window.RexPremios.titulo(),
    acento: getComputedStyle(document.body).getPropertyValue('--accent').trim() }));
  const listo = { fondo: 'despegue', paleta: 'despegue', gorro: 'casco', titulo: 'Primera tripulación', acento: '#ff7a3d' };
  assert.deepStrictEqual(await puesto(), listo);
  v = await visto(p);
  assert.deepStrictEqual([v.ventana, v.boton, v.fondo, v.ajuste, v.paleta, v.tarjeta, v.titulo], [0, 0, true, true, true, 1, true]);
  await foto(p, 'pc-puesto');
  await p.evaluate(() => window.ir('casita')); await p.waitForTimeout(1500); await foto(p, 'pc-casita');

  // Reabrir con el fondo puesto lo mantiene; al terminar el plazo se conserva
  await recargar(p);
  assert.deepStrictEqual(await puesto(), listo, 'al reabrir se perdió');
  assert.strictEqual(await p.evaluate(() => window.RexFondos && document.querySelectorAll('[data-escena="despegue"]').length), 1);
  await plazo(p, '2027-06-01'); await p.waitForTimeout(3500);
  v = await visto(p); assert.deepStrictEqual([v.fondo, v.titulo, v.objetos.length], [true, true, 3], 'se perdió al acabar el plazo');

  // 200 cajas normales nunca dan nada del lanzamiento
  await plazo(p, '2027-02-02');
  assert.deepStrictEqual(await p.evaluate(() => { const P = window.RexPremios, e = P.estado(), sale = [];
    for (let i = 0; i < 200; i++) { const k = ['comun', 'rara', 'epica'][i % 3]; e.cajas[k] = 1; const r = P.abrir(k); if (r.objeto?.lanzamiento) sale.push(r.objeto.id); } return sale; }), []);

  // Otro perfil no lo tiene: ni fondo ni paleta; y cobra el suyo, uno solo
  const otro = await p.evaluate(() => {
    const k = Object.keys(localStorage).find(k => /perfil/i.test(k) && (localStorage.getItem(k) || '').includes('"perfiles"'));
    if (!k) return null;
    const d = JSON.parse(localStorage.getItem(k)), uno = d.perfiles[0], dos = JSON.parse(JSON.stringify(uno));
    Object.assign(dos, { id: 'otro', nombre: 'Otro', pais: 'CO' }); delete dos.premios; dos.prefs.fondo = 'agujero'; dos.prefs.intro = false;
    d.perfiles.push(dos); d.ultimo = 'otro'; localStorage.setItem(k, JSON.stringify(d));
    Storage.prototype.setItem = () => {}; // que REX no lo pise al cerrarse
    return uno.id;
  });
  assert(otro, 'no encontré los perfiles guardados');
  await recargar(p); await p.waitForTimeout(4000); await p.keyboard.press('Escape');
  v = await visto(p);
  assert.strictEqual(await p.evaluate(() => window.RexPremios.perfil().id), 'otro');
  assert.deepStrictEqual([v.fondo, v.ajuste, v.paleta, v.tarjeta, v.titulo], [false, false, false, 0, false], 'otro perfil ve el regalo');
  assert.notStrictEqual((await puesto()).fondo, 'despegue'); assert.notStrictEqual(await p.evaluate(() => window.RexPremios.perfil().prefs.fondo), 'despegue');
  assert(await p.evaluate(() => !!window.RexLanzamiento.cobrar() && window.RexLanzamiento.cobrar() === null), 'el segundo perfil no cobra uno');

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
  const ctx = await nav.newContext({ viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true, deviceScaleFactor: 1, timezoneId: 'America/Bogota' });
  await ctx.addInitScript(() => { localStorage.setItem('rex.tutorial', '{"pc":1,"cel":1,"que":1}'); localStorage.setItem('rex-idioma-elegido', '1'); });
  const p = await ctx.newPage();
  p.on('pageerror', e => errores.push(String(e)));
  await p.goto(`http://localhost:${srv.address().port}/index.html`); await p.waitForTimeout(5000);
  const ver = () => p.evaluate(() => ({ ventana: document.querySelectorAll('.rxl-velo').length, boton: document.querySelectorAll('.rxl-regalo').length, fondo: window.RexMovilDiseno.FONDOS.some(f => f[0] === 'despegue') }));
  assert.deepStrictEqual(await ver(), { ventana: 0, boton: 0, fondo: false }, 'celular sin fecha');
  await p.evaluate(() => { document.querySelector('#conectar').hidden = true; document.querySelector('#app').hidden = false; document.body.classList.add('jugando'); });
  await plazo(p, '2027-02-01'); await p.waitForTimeout(5000);
  assert.strictEqual((await ver()).ventana, 0, 'salió con un juego abierto');
  await p.evaluate(() => document.body.classList.remove('jugando'));
  await p.waitForSelector('.rxl-ventana .rxl-si', { timeout: 12000 });
  assert.strictEqual(await p.locator('.rxl-ficha').count(), 2); await foto(p, 'cel-cerrada');
  await p.locator('.rxl-botones .rxl-b', { hasText: 'Después' }).click();
  assert.deepStrictEqual(await ver(), { ventana: 0, boton: 2, fondo: false });
  await p.reload(); await p.waitForTimeout(5000);
  assert.strictEqual((await ver()).ventana, 0, 'volvió a salir sola');
  await p.evaluate(() => { document.querySelector('#conectar').hidden = true; document.querySelector('#app').hidden = false; window.RexLanzamiento.abrir(); });
  await p.locator('.rxl-ventana .rxl-si').click(); await foto(p, 'cel-abierta');
  await p.locator('.rxl-botones .rxl-si').click(); await p.waitForTimeout(1200);
  const puesto = () => p.evaluate(() => [document.body.dataset.fondo, getComputedStyle(document.body).getPropertyValue('--accent').trim()]);
  assert.deepStrictEqual(await puesto(), ['despegue', '#ff7a3d']);
  await foto(p, 'cel-puesto');
  await p.reload(); await p.waitForTimeout(2500);
  assert.deepStrictEqual(await puesto(), ['despegue', '#ff7a3d'], 'al reabrir se perdió');
  assert.deepStrictEqual(await ver(), { ventana: 0, boton: 0, fondo: true });
  await ctx.close(); srv.close();
  assert.deepStrictEqual(errores, [], 'errores (celular)');
}

(async () => {
  const copias = ['ui/modulos', 'android/movil', 'src-tauri/movil'].map(d => fs.readFileSync(path.join(__dirname, '../..', d, 'rex-lanzamiento.js'), 'utf8'));
  assert(copias[0] === copias[1] && copias[0] === copias[2], 'las 3 copias no son iguales');
  assert(copias[0].includes('inicio: ""'), 'el regalo no nace apagado');
  const nav = await chromium.launch();
  await pc(nav); await celular(nav);
  console.log('OK Lanzamiento');
  await nav.close();
})().catch(e => { console.error(e.stack); process.exit(1); });
