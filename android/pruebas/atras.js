// El botón atrás de Android dentro de la página (REX_ATRAS): un paso por toque. El de verdad se prueba en renpy/tocar.js.
//   node android/pruebas/atras.js
const { chromium } = require('playwright');
const http = require('http'), fs = require('fs'), path = require('path');
const raiz = path.join(__dirname, '../movil'), mime = { js: 'text/javascript', css: 'text/css', html: 'text/html' };
const srv = http.createServer((q, r) => { const f = path.join(raiz, q.url === '/' ? 'index.html' : q.url.split('?')[0]);
  fs.readFile(f, (e, d) => { r.writeHead(e ? 404 : 200, { 'content-type': mime[f.split('.').pop()] || 'image/png' }); r.end(d || ''); }); }).listen(0);
let mal = 0; const ok = (b, t) => { console.log(b ? '  bien:' : '  FALLA:', t); if (!b) mal++; };
(async () => {
  const b = await chromium.launch(), p = await b.newPage({ userAgent: 'Mozilla/5.0 (Linux; Android 14; Mobile)' });
  p.on('pageerror', e => ok(false, e.stack));
  await p.addInitScript(() => {
    if (window.top !== window) return;
    localStorage.setItem('rex.tutorial', '1'); localStorage.setItem('rex.idioma-elegido', '1');
    const j = [{ id: 'a', nombre: 'Juego', motor: 'html', bytes: 1e6, agregado: 1 }];
    window.__TAURI__ = { core: { invoke: async c => c === 'juegos_lista' ? j : /abrir|url/.test(c) && /juego/.test(c) ? location.origin + '/' : /lista$/.test(c) ? [] : null }, event: { listen: async () => () => {} } };
  });
  await p.goto(`http://127.0.0.1:${srv.address().port}/`); await p.waitForTimeout(2500);
  const atras = () => p.evaluate(() => REX_ATRAS()), vista = () => p.evaluate(() => document.querySelector('.vista.activa').dataset.vista);
  const hojas = () => p.evaluate(() => document.querySelectorAll('dialog[open]').length), espera = ms => p.waitForTimeout(ms);
  await p.evaluate(() => { document.querySelectorAll('dialog[open]').forEach(d => d.close()); REX.ir('trucos'); REX.hoja('<h2>1</h2>', () => {}); REX.hoja('<h2>2</h2>', () => {}); });
  ok(await atras() === 'si' && await hojas() === 1, 'cierra solo la hoja de encima');
  ok(await atras() === 'si' && await hojas() === 0 && await vista() === 'trucos', 'cierra la otra y no cambia de pestaña');
  ok(await atras() === 'si' && await vista() === 'telefono', 'vuelve a Teléfono');
  ok(await atras() === 'si' && /otra vez para salir/.test(await p.textContent('#aviso')), 'en Teléfono avisa');
  ok(await atras() === 'salir', 'el segundo toque sale');
  await atras(); await espera(2700);
  ok(await atras() === 'si', 'dos toques separados no salen');
  await p.evaluate(() => REX.mostrarConectar());
  ok(await atras() === 'si' && await p.evaluate(() => document.querySelector('#conectar').hidden), 'cierra la pantalla de conectar');
  await p.evaluate(() => document.querySelector('.local .jugar').click()); await espera(1500);
  const jugando = () => p.evaluate(() => !document.querySelector('#visor').hidden);
  ok(await jugando(), 'el juego abre');
  await p.evaluate(() => REX.hoja('<h2>Pantalla</h2>', () => {}));
  ok(await atras() === 'si' && await hojas() === 0 && await jugando(), 'jugando, primero cierra la hoja');
  ok(await atras() === 'si' && await jugando() && /salir del juego/.test(await p.textContent('#aviso')), 'jugando, el primer toque no saca');
  ok(await atras() === 'si', 'segundo toque'); await espera(3000);
  ok(!await jugando() && await vista() === 'telefono', 'y sale del juego a la biblioteca');
  await espera(500); ok(await atras() === 'si', 'después sigue pidiendo dos toques para salir de REX');
  await b.close(); process.exit(mal ? 1 : 0);
})();
