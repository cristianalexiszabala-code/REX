// Logros del celular en Chromium con el Tauri simulado. Uso: node android/pruebas/logros.js [carpeta de capturas]
// Firmado: CAZU
const { chromium } = require('playwright'), http = require('http'), fs = require('fs'), path = require('path');
const RAIZ = path.join(__dirname, '..', 'movil'), FOTOS = process.argv[2];
const TIPO = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.png': 'image/png', '.jpg': 'image/jpeg' };
const ok = (c, t) => { console.log((c ? '✓ ' : '✗ ') + t); if (!c) process.exitCode = 1; };

// Tauri falso. Lo que «entrega el teléfono» vive en sessionStorage para sobrevivir a las recargas.
const FALSO = () => {
  window.__ordenes = [];
  const JUEGOS = [{ id: 'g1', nombre: 'Aventura MZ', motor: 'rpgmaker-mz', bytes: 1e6 }, { id: 'g2', nombre: 'Héroes XP', motor: 'rpgmaker-xp', bytes: 1e6 }];
  window.__TAURI__ = {
    event: { listen: async () => () => {} },
    core: {
      convertFileSrc: x => x,
      invoke: async c => {
        window.__ordenes.push(c);
        if (c === 'logros_leer') {
          if (sessionStorage.getItem('falla')) throw 'sin lector';
          return JSON.parse(sessionStorage.getItem('ratos') || '[]');
        }
        if (c === 'logros_listo') { sessionStorage.setItem('guardadoAntes', localStorage.getItem('rex.logros') ? '1' : ''); return null; }
        if (c === 'celular_evaluar') throw 'sin medir';
        if (c === 'juegos_lista') return JUEGOS;
        if (c === 'juego_abrir') return location.origin + '/blanco/';
        if (c === 'trucos_guardar') { if (sessionStorage.getItem('malo')) throw 'no pude'; return 'hecho'; }
        return null;
      },
    },
  };
  // Avisos vistos, para contar que salga uno solo.
  window.__avisos = [];
  addEventListener('DOMContentLoaded', () => {
    const a = document.querySelector('#aviso');
    if (a) new MutationObserver(() => { if (a.textContent.includes('🏆')) window.__avisos.push(a.textContent); }).observe(a, { childList: true, characterData: true, subtree: true });
  });
};

(async () => {
  const srv = http.createServer((q, r) => {
    const u = decodeURIComponent(q.url.split('?')[0]);
    if (u.startsWith('/blanco/')) { r.writeHead(200, { 'content-type': 'text/html' }); return r.end('<p>juego</p>'); }
    const f = path.join(RAIZ, u === '/' ? 'index.html' : u);
    fs.readFile(f, (e, b) => { r.writeHead(e ? 404 : 200, { 'content-type': TIPO[path.extname(f)] || 'application/octet-stream' }); r.end(b); });
  });
  await new Promise(s => srv.listen(0, '127.0.0.1', s));
  const base = `http://127.0.0.1:${srv.address().port}/`;
  const b = await chromium.launch();
  const errores = [];
  const nueva = async (ancho = 393, alto = 851, antes) => {
    const c = await b.newContext({ viewport: { width: ancho, height: alto }, deviceScaleFactor: 2, serviceWorkers: 'block',
      userAgent: 'Mozilla/5.0 (Linux; Android 14) Chrome/126 Mobile' });
    const p = await c.newPage();
    p.on('pageerror', e => errores.push(e.message));
    await p.clock.install({ time: new Date(2026, 11, 26, 15, 0) });
    await p.addInitScript(FALSO);
    await p.addInitScript(() => localStorage.setItem('rex.tutorial', '1'));
    if (antes) await p.addInitScript(antes);
    await p.goto(base);
    await p.waitForFunction(() => window.REX_LOGROS && window.REX.locales?.().length);
    await p.clock.runFor(2000);
    return p;
  };
  const estado = p => p.evaluate(() => JSON.parse(localStorage.getItem('rex.logros')));
  const tarjeta = p => p.evaluate(() => document.querySelector('#tarjetaLogros').innerText.replace(/\s+/g, ' '));
  const avisos = p => p.evaluate(() => window.__avisos);
  const fin = new Date(2026, 11, 26, 14, 0).getTime();
  const FIFA = { id: 'x', titulo: 'FIFA 12', consola: 'psp', s: 4200, fin, truco: true, guardo: true };
  const ocultar = (p, si) => p.evaluate(si => { Object.defineProperty(document, 'hidden', { configurable: true, get: () => si }); document.dispatchEvent(new Event('visibilitychange')); }, si);

  // 1. Sin datos
  let p = await nueva();
  ok((await tarjeta(p)).includes('0 de 20'), 'sin datos: 0 de 20');

  // 2. FIFA 12 en PSP
  await p.evaluate(r => sessionStorage.setItem('ratos', JSON.stringify([r])), FIFA);
  await p.reload(); await p.waitForFunction(() => window.__ordenes.includes('logros_listo')); await p.clock.runFor(1000);
  let e = await estado(p);
  const quiero = ['fut1', 'guardar', 'h1', 'primero', 'psp', 'truco'];
  ok(JSON.stringify(Object.keys(e.ganados).sort()) === JSON.stringify(quiero), 'FIFA 70 min gana: ' + Object.keys(e.ganados).sort().join(', '));
  let a = await avisos(p);
  ok(a.length === 1 && a[0].includes('6 logros nuevos'), 'un solo aviso: ' + JSON.stringify(a));
  ok(await p.evaluate(() => sessionStorage.getItem('guardadoAntes')) === '1', 'logros_listo se llama después de guardar');

  // 3. Recargar con lo mismo (como si no se hubiera confirmado)
  await p.reload(); await p.waitForFunction(() => window.__ordenes.includes('logros_listo')); await p.clock.runFor(2000);
  e = await estado(p);
  ok(e.seg.total === 4200 && e.partidas === 1 && !(await avisos(p)).length, 'recargar no suma dos veces ni repite el aviso');

  if (FOTOS) {
    await p.locator('#tarjetaLogros').scrollIntoViewIfNeeded();
    await p.screenshot({ path: FOTOS + '/tarjeta_393x851.png' });
    await p.locator('#tarjetaLogros button').click(); await p.clock.runFor(600); await p.waitForTimeout(500);
    await p.screenshot({ path: FOTOS + '/hoja_393x851.png' });
    const h = await nueva(851, 393, `if (!sessionStorage.getItem('ratos')) sessionStorage.setItem('ratos', ${JSON.stringify(JSON.stringify([FIFA]))})`);
    await h.clock.runFor(4000);
    await h.locator('#tarjetaLogros').scrollIntoViewIfNeeded();
    await h.screenshot({ path: FOTOS + '/tarjeta_851x393.png' });
    await h.locator('#tarjetaLogros button').click(); await h.clock.runFor(600); await h.waitForTimeout(500);
    await h.screenshot({ path: FOTOS + '/hoja_851x393.png' });
  }

  // 4. logros_leer falla
  p = await nueva(393, 851, () => sessionStorage.setItem('falla', '1'));
  ok((await tarjeta(p)).includes('0 de 20') && !await p.evaluate(() => window.__ordenes.includes('logros_listo')), 'logros_leer que falla no rompe la página');

  // 5. Visor: solo cuenta lo visible
  p = await nueva();
  await p.evaluate(() => window.REX.jugar('g1'));
  await p.waitForFunction(() => document.body.classList.contains('jugando'));
  await p.clock.runFor(200000); await ocultar(p, true);
  await p.clock.runFor(1000000); await ocultar(p, false);
  await p.clock.runFor(150000);
  await p.evaluate(() => { // salir de verdad: ⋯ › Salir › confirmar
    document.querySelector('#visorBotones [data-v="salir"]').click();
    [...document.querySelectorAll('dialog[open] [data-a]')].find(x => x.dataset.a !== 'cerrar').click();
  });
  await p.clock.runFor(5000);
  e = await estado(p);
  const s = e.seg.telefono;
  ok(s >= 349 && s <= 355 && e.juegos['telefono:g1'].t === 'Aventura MZ', 'visor suma solo lo visible: ' + s.toFixed(1) + ' s');
  ok((await avisos(p)).length === 1 && !!e.ganados.primero, 'aviso al salir del juego: ' + JSON.stringify(await avisos(p)));

  // XP fuera del visor: tope de 60 min
  await p.evaluate(() => localStorage.setItem('rex.logros.sale', JSON.stringify({ id: 'g2', t: Date.now() - 5 * 3600e3, n: 'Héroes XP' })));
  await p.reload(); await p.waitForFunction(() => window.REX_LOGROS); await p.clock.runFor(2000);
  e = await estado(p);
  ok(Math.round(e.juegos['telefono:g2'].s) === 3600 && !await p.evaluate(() => localStorage.getItem('rex.logros.sale')), 'juego fuera del visor: tope de 60 min y se borra');

  // 6. Madden no es fútbol
  p = await nueva(393, 851, `sessionStorage.setItem('ratos', ${JSON.stringify(JSON.stringify([{ ...FIFA, titulo: 'Madden NFL 12 (Football)' }]))})`);
  e = await estado(p);
  ok(e.futbol === 0 && !e.ganados.fut1 && e.seg.total === 4200, 'Madden NFL no cuenta como fútbol');

  // 7. Estado dañado
  for (const malo of ['{no', '[1,2]', '{"seg":7,"juegos":{"a":null},"dias":[1],"ganados":{"zz":"x"},"vistos":{},"porAvisar":5}']) {
    p = await nueva(393, 851, `localStorage.setItem('rex.logros', ${JSON.stringify(malo)})`);
    ok((await tarjeta(p)).includes('0 de 20'), 'rex.logros dañado no rompe: ' + malo.slice(0, 20));
  }

  // 8. El inv envuelto deja pasar resultado y error
  p = await nueva();
  const r = await p.evaluate(async () => { // misma línea que telefono.js y rex-play.js
    const inv = c => window.__TAURI__.core.invoke(c).then(r => { window.REX_LOGROS?.hecho(c); return r; });
    const bien = await inv('trucos_guardar'); sessionStorage.setItem('malo', '1');
    return [bien, await inv('trucos_guardar').catch(e => e), JSON.parse(localStorage.getItem('rex.logros')).trucos];
  });
  ok(r.join() === 'hecho,no pude,1', 'inv: mismo resultado, mismo error y solo cuenta lo que salió bien: ' + r.join());

  ok(!errores.length, 'sin errores de página ' + errores.join(' | '));
  await b.close(); srv.close();
})();
