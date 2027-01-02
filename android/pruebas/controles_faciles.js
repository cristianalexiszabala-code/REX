// Controles fáciles del celular: menú con «Volver» y «Salir», elegir mando, «atrás» y las hojas de la app.
//   node android/pruebas/controles_faciles.js [carpeta de capturas]   · Firmado: CAZU
const { chromium } = require('playwright'), http = require('http'), fs = require('fs'), path = require('path');
const MANDO = fs.readFileSync(path.join(__dirname, '..', 'rex-movil', 'src-tauri', 'recursos', 'rex-mando.js'), 'utf8');
const FOTOS = process.argv[2];
const ok = (c, t) => { console.log((c ? '✓ ' : '✗ ') + t); if (!c) process.exitCode = 1; };
const espera = ms => new Promise(r => setTimeout(r, ms));
const movil = (w, h) => ({ viewport: { width: w, height: h }, hasTouch: true, isMobile: true, deviceScaleFactor: FOTOS ? 2 : 1 });
const foto = (p, n) => FOTOS && p.screenshot({ path: path.join(FOTOS, n + '.png') });
const visible = (p, sel) => p.evaluate(s => { const e = document.querySelector(s); if (!e) return false; const r = e.getBoundingClientRect();
  return r.width > 0 && r.top >= 0 && r.bottom <= innerHeight && r.right <= innerWidth && e.contains(document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2)); }, sel);

(async () => {
  const nav = await chromium.launch();
  // ---------- el menú de controles, dentro del visor (iframe) ----------
  async function abrir(w, h) {
    const c = await nav.newContext(movil(w, h)), p = await c.newPage();
    p.on('pageerror', e => ok(false, 'error en la página: ' + e.message));
    await p.route('http://j.test/**', r => {
      const u = r.request().url();
      r.fulfill({ contentType: 'text/html; charset=utf-8', body: u.endsWith('/juego')
        ? `<meta name=viewport content="width=device-width"><body style="margin:0;background:#000;display:grid;place-items:center;height:100vh"><canvas width=816 height=624 style="max-width:100vw;max-height:100vh;background:#345"></canvas>
<script>window.REX_JUEGO={id:'a',motor:'rpgmaker-mz'};window.R=[];["touchstart","touchend","mousedown","click","pointerdown"].forEach(t=>document.addEventListener(t,()=>R.push(t)));</script><script>${MANDO}</script>`
        : `<meta name=viewport content="width=device-width"><body style="margin:0"><script>window.M=[];addEventListener('message',e=>M.push(e.data))</script><iframe src="/juego" style="border:0;width:100vw;height:100vh"></iframe>` });
    });
    await p.goto('http://j.test/'); await espera(600);
    let f = p.frames()[1];
    const toca = async s => { await f.locator(s).tap(); await espera(120); };
    const cfg = () => f.evaluate(() => JSON.parse(RexMando.exportar()));
    const menu = () => f.evaluate(() => !!document.querySelector('.rxmd-menu'));
    const abre = async () => { if (!await menu()) await f.evaluate(() => RexMando.menu()); await espera(80); };
    const ultimo = op => p.evaluate(op => M.filter(m => m.op === op).pop(), op);
    return { c, p, toca, cfg, menu, abre, ultimo, get f() { return f; }, releer: () => (f = p.frames()[1]) };
  }
  for (const [w, h] of [[360, 800], [800, 360]]) {
    const j = await abrir(w, h), t = `${w}×${h} `;
    await j.abre(); await foto(j.p, `panel_${w}x${h}`);
    ok((await j.ultimo('panel'))?.abierto === true, t + 'avisa que hay algo abierto');
    await j.f.evaluate(() => { document.querySelectorAll('.rxmd-menu details').forEach(d => d.open = true); document.querySelector('.rxmd-cuerpo').scrollTop = 9999; });
    ok(await visible(j.f, '[data-m="volver"]') && await visible(j.f, '[data-m="salir"]'), t + 'al fondo del panel siguen «Volver» y «Salir»');
    await j.toca('[data-m="volver"]'); ok(!await j.menu() && (await j.ultimo('panel')).abierto === false, t + '«Volver» cierra');
    await j.abre(); await j.f.evaluate(() => R.length = 0);
    await j.p.touchscreen.tap(w - 6, h / 2); await espera(200);
    ok(!await j.menu() && await j.f.evaluate(() => R.length === 0), t + 'tocar fuera cierra y no llega al juego');
    await j.abre(); await j.toca('[data-m="salir"]');
    ok((await j.ultimo('salir'))?.preguntar === true && !await j.menu(), t + '«Salir» le pide a la app que pregunte');
    await j.abre(); await j.toca('[data-perfil="Una mano"]');
    ok((await j.cfg()).porJuego.a === 'Una mano' && await j.menu(), t + 'un toque cambia de mando y el panel sigue');
    ok(await j.f.evaluate(() => /Palanca grande/.test(document.querySelector('.rxmd-menu').textContent) && /Cruz y un botón/.test(document.querySelector('.rxmd-menu').textContent)), t + 'nombres claros');
    await j.c.close();
  }
  { // borrar uno propio, cancelar tras cambiar de mando y «atrás» paso a paso
    const j = await abrir(800, 360);
    await j.f.evaluate(() => { const c = JSON.parse(RexMando.exportar()); c.perfiles.Mio = c.perfiles['Una mano']; c.porJuego = { a: 'Mio', b: 'Mio' }; RexMando.importar(c); });
    await j.abre(); ok(await j.f.evaluate(() => document.querySelectorAll('[data-borrarp]').length === 1), 'solo los propios tienen 🗑');
    await j.toca('[data-borrarp="Mio"]'); await j.toca('[data-no]'); ok(!!(await j.cfg()).perfiles.Mio, '«No» lo deja');
    await j.toca('[data-borrarp="Mio"]'); await j.toca('[data-si="Mio"]');
    let c = await j.cfg(); ok(!c.perfiles.Mio && !c.porJuego.a && !c.porJuego.b, 'borrado, y los juegos que lo usaban quedan sin él');
    await j.p.reload(); await espera(600); j.releer();
    ok(await j.f.evaluate(() => !JSON.parse(RexMando.exportar()).perfiles.Mio), 'no revive al volver a abrir');
    await j.f.evaluate(() => RexMando.editar()); await espera(150);
    const antes = JSON.stringify((await j.cfg()).perfiles), puesto = await j.f.evaluate(() => RexMando.perfil());
    await foto(j.p, 'edicion_800x360');
    await j.f.locator('[data-e="perfil"]').selectOption('Una mano'); await j.f.locator('[data-e="mas"]').tap();
    await j.f.locator('[data-e="cancelar"]').tap(); await espera(120);
    ok(JSON.stringify((await j.cfg()).perfiles) === antes && await j.f.evaluate(() => RexMando.perfil()) === puesto, '«Cancelar» devuelve mandos y cuál estaba');
    ok(await j.f.evaluate(() => document.querySelector('.rxmd-aviso').textContent === 'Sin cambios'), 'y dice «Sin cambios»');
    await j.abre(); await j.toca('[data-m="editar"]');
    await j.f.evaluate(() => document.querySelector('.rxmd-c[data-id="a"]').dispatchEvent(new PointerEvent('pointerdown', { bubbles: true, clientX: 1, clientY: 1 })));
    await j.f.evaluate(() => dispatchEvent(new PointerEvent('pointerup')));
    const paso = () => j.f.evaluate(() => [RexMando.atras(), !!document.querySelector('.rxmd-prop'), !!document.querySelector('.rxmd-barra'), !!document.querySelector('.rxmd-menu')].map(Number).join(''));
    ok(await paso() === '1010', 'atrás 1: cierra las propiedades');
    ok(await paso() === '1001', 'atrás 2: sale de editar y vuelve al panel');
    ok(await paso() === '1000', 'atrás 3: cierra el panel');
    ok(await paso() === '0000', 'atrás 4: ya no hay nada');
    await j.f.evaluate(() => RexMando.teclado(true)); ok((await j.ultimo('panel')).abierto === true && await paso() === '1000', 'atrás cierra el teclado');
    await j.c.close();
  }
  // ---------- las hojas de la app ----------
  const raiz = path.join(__dirname, '../movil'), mime = { js: 'text/javascript', css: 'text/css', html: 'text/html' };
  const srv = http.createServer((q, r) => { const f = path.join(raiz, q.url === '/' ? 'index.html' : q.url.split('?')[0]);
    fs.readFile(f, (e, d) => { r.writeHead(e ? 404 : 200, { 'content-type': mime[f.split('.').pop()] || 'image/png' }); r.end(d || ''); }); }).listen(0);
  for (const [w, h] of [[360, 640], [800, 360]]) {
    const c = await nav.newContext(Object.assign({ userAgent: 'Mozilla/5.0 (Linux; Android 14; Mobile)' }, movil(w, h))), p = await c.newPage(), t = `app ${w}×${h} `;
    p.on('pageerror', e => ok(false, e.stack));
    await p.addInitScript(() => {
      if (window.top !== window) return;
      localStorage.setItem('rex.tutorial', '1'); localStorage.setItem('rex.idioma-elegido', '1');
      const j = [{ id: 'a', nombre: 'Juego', motor: 'html', bytes: 1e6, agregado: 1 }];
      window.__TAURI__ = { core: { invoke: async c => c === 'juegos_lista' ? j : /abrir|url/.test(c) && /juego/.test(c) ? location.origin + '/' : /lista$/.test(c) ? [] : null }, event: { listen: async () => () => {} } };
    });
    await p.goto(`http://127.0.0.1:${srv.address().port}/`); await p.waitForTimeout(2500);
    await p.evaluate(() => document.querySelectorAll('dialog[open]').forEach(d => d.close()));
    const hojas = () => p.evaluate(() => document.querySelectorAll('dialog[open]').length);
    const alFondo = () => p.evaluate(() => [...document.querySelectorAll('dialog[open] > .tarjeta')].forEach(t => t.scrollTop = 9999));
    const volver = () => p.locator('dialog[open]').last().locator('[data-volver]').tap().then(() => espera(150));
    await p.locator('#rxaAjustes').tap(); await espera(350); await alFondo();
    ok(await visible(p, 'dialog[open] [data-volver]'), t + 'Ajustes al fondo: «‹ Volver» a la vista'); await foto(p, `ajustes_${w}x${h}`);
    await p.locator('[data-a="estilo"]').tap(); await espera(350);
    ok(await hojas() === 2, t + 'Fondo y estilo se abre encima'); await volver(); ok(await hojas() === 1, t + 'y «Volver» regresa a Ajustes');
    await volver(); ok(await hojas() === 0, t + '«Volver» cierra Ajustes');
    if (w === 360) {
      await p.evaluate(() => document.querySelector('.local .jugar').click()); await espera(1500);
      const jugando = () => p.evaluate(() => !document.querySelector('#visor').hidden);
      await p.evaluate(() => REX.hoja('<h2>Pantalla</h2>', () => {})); await espera(300);
      ok(await visible(p, 'dialog[open] [data-salirj]'), t + 'jugando, las hojas tienen «Salir»');
      await p.locator('[data-salirj]').tap(); await espera(300);
      ok(await hojas() === 1 && await p.evaluate(() => /¿Salir del juego/.test(document.querySelector('dialog[open]').textContent)), t + '«Salir» pregunta antes');
      await volver(); ok(await jugando(), t + '«Volver» sigue en el juego');
      // Con el menú de controles abierto, «atrás» no cuenta para salir.
      const dice = abierto => p.evaluate(a => dispatchEvent(new MessageEvent('message', { origin: location.origin, data: { rex: true, op: 'panel', abierto: a } })), abierto);
      await dice(true); await p.evaluate(() => { REX_ATRAS(); REX_ATRAS(); }); await espera(2500);
      ok(await jugando(), t + 'dos «atrás» con el panel abierto no sacan del juego');
      await dice(false); await p.evaluate(() => REX_ATRAS()); ok(await jugando(), t + 'ya cerrado, el primero tampoco');
      await p.evaluate(() => REX_ATRAS()); await espera(3000); ok(!await jugando(), t + 'el segundo sale');
    }
    await c.close();
  }
  { // Página propia de XP/VX (sin visor): el «atrás» de Android cierra el panel antes de irse.
    const p = await nav.newPage({ hasTouch: true }); await p.route('http://x.test/**', r => r.fulfill({ contentType: 'text/html', body: '<body><button id=salir>x</button>' }));
    await p.goto('http://x.test/'); await p.addScriptTag({ content: MANDO }); await p.evaluate(() => RexMando.menu());
    ok(await p.evaluate(() => REX_ATRAS() === 'si' && !document.querySelector('.rxmd-menu') && REX_ATRAS() === ''), 'XP/VX: «atrás» cierra el panel y después sale'); await p.close();
  }
  srv.close(); await nav.close();
})().catch(e => { console.error(e); process.exit(1); });
