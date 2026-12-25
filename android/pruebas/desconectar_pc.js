// Desconectar el celular del PC a mano y volver con un toque.   node android/pruebas/desconectar_pc.js [captura.png]
const { chromium } = require('playwright');
const http = require('http'), fs = require('fs'), path = require('path');
const raiz = path.join(__dirname, '../movil'), mime = { js: 'text/javascript', css: 'text/css', html: 'text/html' };
const srv = http.createServer((q, r) => { const f = path.join(raiz, q.url === '/' ? 'index.html' : q.url.split('?')[0]);
  fs.readFile(f, (e, d) => { r.writeHead(e ? 404 : 200, { 'content-type': mime[f.split('.').pop()] || 'image/png' }); r.end(d || ''); }); }).listen(0);
let mal = 0; const ok = (b, t) => { console.log(b ? '  bien:' : '  FALLA:', t); if (!b) mal++; };
(async () => {
  const b = await chromium.launch(), p = await b.newPage({ viewport: { width: 390, height: 844 }, deviceScaleFactor: 2, userAgent: 'Mozilla/5.0 (Linux; Android 14; Mobile)' });
  p.on('pageerror', e => ok(false, e.stack));
  let pedidos = 0; p.on('request', r => { if (r.url().includes(':9/')) pedidos++; });
  await p.addInitScript(() => {
    if (window.top !== window) return;
    localStorage.setItem('rex.tutorial', '1'); localStorage.setItem('rex.idioma-elegido', '1');
    if (!sessionStorage.listo) { sessionStorage.listo = 1; localStorage.setItem('rex.pc', JSON.stringify({ base: 'http://127.0.0.1:9', llave: 'x', nombre: 'MI-PC' })); }
    window.BUSCAR = 0; const j = [{ id: 'a', nombre: 'Juego', motor: 'html', bytes: 1e6, agregado: 1 }];
    window.__TAURI__ = { core: { invoke: async c => c === 'buscar_pc' ? (window.BUSCAR++, { mi_ip: '1', encontrados: [] }) : c === 'juegos_lista' ? j : /lista$/.test(c) ? [] : null }, event: { listen: async () => () => {} } };
  });
  await p.goto(`http://127.0.0.1:${srv.address().port}/`); await p.waitForTimeout(2500);
  const pc = k => p.evaluate(k => JSON.parse(localStorage.getItem(k) || 'null')?.nombre || '', k), espera = ms => p.waitForTimeout(ms);
  ok(await p.isVisible('[data-pc="fuera"]'), 'unido, el botón «Desconectar del PC» está en Teléfono');
  if (process.argv[2]) await p.locator('#tarjetaPC').screenshot({ path: process.argv[2] });
  await p.click('[data-pc="fuera"]'); await p.click('dialog[open] [data-a="cerrar"]');
  ok(await pc('rex.pc') === 'MI-PC', 'cerrar la pregunta no desconecta');
  await p.click('[data-pc="fuera"]'); await p.click('dialog[open] [data-a="si"]'); await espera(1500);
  ok(await pc('rex.pc') === '' && await p.textContent('#pcNombre') === 'Sin PC', 'queda desconectado');
  if (process.argv[2]) await p.locator('#tarjetaPC').screenshot({ path: process.argv[2].replace('.png', '_2.png') });
  pedidos = 0; await p.evaluate(() => { BUSCAR = 0; localStorage.removeItem('rex.sinpc.aviso'); document.dispatchEvent(new Event('visibilitychange')); dispatchEvent(new Event('online')); }); await espera(5000);
  ok(pedidos === 0 && await p.evaluate(() => BUSCAR) === 0, 'ya no llama ni busca al PC');
  ok(!/PC/.test(await p.textContent('#aviso')) || await p.evaluate(() => !document.querySelector('#aviso').className), 'ni avisa');
  await p.reload(); await espera(2500);
  ok(pedidos === 0 && await p.isVisible('.local[data-id="a"]') && await p.isVisible('[data-pc="volver"]'), 'al reabrir sigue desconectado, con sus juegos y «Conectar otra vez»');
  await p.click('[data-pc="volver"]'); await espera(1500);
  ok(await pc('rex.pc') === 'MI-PC' && await pc('rex.pc.antes') === '' && pedidos > 0, 'vuelve con un toque, sin PIN');
  ok(await p.isVisible('#pestanas [data-ir="jugar"]') && await p.isVisible('[data-pc="fuera"]'), 'y salen otra vez las pestañas del PC');
  await p.click('#pcNombre'); await p.click('dialog[open] [data-a="fuera"]', { timeout: 20000 }); await p.click('dialog[open] [data-a="si"]');
  ok(await pc('rex.pc') === '', 'también se desconecta tocando el nombre del PC');
  await b.close(); process.exit(mal ? 1 : 0);
})();
