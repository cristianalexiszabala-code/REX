// Con el PC apagado, el aviso sale una vez al día aunque se entre y salga de la app; lo que se toca sí avisa.
//   node android/pruebas/aviso_sin_pc.js
const { chromium } = require('playwright');
const http = require('http'), fs = require('fs'), path = require('path');
// Por http y no file://: con file:// Chromium a veces pierde localStorage al recargar.
const raiz = path.join(__dirname, '../movil'), mime = { js: 'text/javascript', css: 'text/css', html: 'text/html' };
const srv = http.createServer((q, r) => { const f = path.join(raiz, q.url === '/' ? 'index.html' : q.url.split('?')[0]);
  fs.readFile(f, (e, d) => { r.writeHead(e ? 404 : 200, { 'content-type': mime[f.split('.').pop()] || 'image/png' }); r.end(d || ''); }); }).listen(0);
let mal = 0; const ok = (b, t) => { console.log(b ? '  bien:' : '  FALLA:', t); if (!b) mal++; };
(async () => {
  const b = await chromium.launch(), p = await b.newPage({ userAgent: 'Mozilla/5.0 (Linux; Android 11; Mobile)' });
  p.on('pageerror', e => ok(false, e.stack));
  await p.addInitScript(() => {
    if (window.top !== window) return; // el marco del juego
    localStorage.setItem('rex.tutorial', '1'); localStorage.setItem('rex.idioma-elegido', '1');
    if (!sessionStorage.getItem('listo')) { sessionStorage.setItem('listo', '1'); localStorage.setItem('rex.pc', JSON.stringify({ base: 'http://127.0.0.1:9', llave: 'x', nombre: 'MI-PC' })); }
    window.__TAURI__ = { core: { invoke: async c => c === 'buscar_pc' ? { mi_ip: '1', encontrados: [] } : /lista$/.test(c) ? [] : null }, event: { listen: async () => () => {} } };
    window.AVISOS = [];
    addEventListener('DOMContentLoaded', () => new MutationObserver(() => { const a = document.querySelector('#aviso'); if (/ver/.test(a.className) && /PC/.test(a.textContent)) AVISOS.push(a.textContent); }).observe(document.querySelector('#aviso'), { attributes: true, attributeFilter: ['class'] }));
  });
  const url = `http://127.0.0.1:${srv.address().port}/`;
  const cuantos = () => p.evaluate(() => AVISOS.splice(0).length), volver = async () => { await p.evaluate(() => document.dispatchEvent(new Event('visibilitychange'))); await p.waitForTimeout(1300); };
  await p.goto(url); await p.waitForTimeout(3500);
  ok(await cuantos() === 1, 'avisa la primera vez');
  for (let i = 0; i < 4; i++) await volver();
  ok(await cuantos() === 0, 'volver a la app 4 veces no avisa más');
  await p.reload(); await p.waitForTimeout(3500);
  ok(await cuantos() === 0, 'cerrar y abrir la app el mismo día no avisa');
  ok(/No llego al PC/.test(await p.textContent('#recientes')), 'la pestaña Jugar explica por qué está vacía');
  ok(/mal/.test(await p.getAttribute('#pcNombre', 'class')), 'el nombre del PC sigue en rojo');
  await p.evaluate(() => refrescar(true)); await p.waitForTimeout(1500);
  ok(await cuantos() === 1, 'si lo pide la persona, sí avisa');
  await p.evaluate(() => localStorage.setItem('rex.sinpc.aviso', 'ayer')); await volver();
  ok(await cuantos() === 1, 'al día siguiente avisa otra vez');
  await b.close(); process.exit(mal ? 1 : 0);
})();
