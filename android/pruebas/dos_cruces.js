// Las dos cruces del celular en Chromium, con toques de verdad. Uso: node android/pruebas/dos_cruces.js [carpeta de capturas]
// Firmado: CAZU
const { chromium } = require('playwright'), fs = require('fs'), path = require('path');
const MANDO = fs.readFileSync(path.join(__dirname, '..', 'rex-movil', 'src-tauri', 'recursos', 'rex-mando.js'), 'utf8');
const FOTOS = process.argv[2];
const ok = (c, t) => { console.log((c ? '✓ ' : '✗ ') + t); if (!c) process.exitCode = 1; };
const espera = ms => new Promise(r => setTimeout(r, ms));

const VIEJO = () => {
  const B = (id, tipo, x, y, t, k, txt, forma) => ({ id, tipo, x, y, t, k, txt, forma: forma || 'circulo' });
  return [B('cruz', 'cruceta', 15, 76, 150), B('a', 'boton', 88, 74, 74, 'ok', 'A'), B('b', 'boton', 77, 86, 64, 'cancelar', 'B'),
    B('correr', 'boton', 76, 63, 52, 'shift', 'Correr', 'pildora'), B('l', 'boton', 8, 46, 44, 'pagarriba', 'L', 'pildora'), B('r', 'boton', 92, 46, 44, 'pagabajo', 'R', 'pildora'),
    B('menu', 'boton', 92, 9, 40, 'cancelar', '☰', 'cuadro')];
};

(async () => {
  const nav = await chromium.launch();
  async function abrir(w, h, guardado) {
    const c = await nav.newContext({ viewport: { width: w, height: h }, hasTouch: true, isMobile: true, deviceScaleFactor: FOTOS ? 2 : 1 });
    const p = await c.newPage(); p.on('pageerror', e => ok(false, 'error en la página: ' + e.message));
    await p.route('http://j.test/**', r => r.fulfill({ contentType: 'text/html; charset=utf-8', body: `<meta name=viewport content="width=device-width"><body style="margin:0;background:#000;display:grid;place-items:center;height:100vh"><canvas width=816 height=624 style="max-width:100vw;max-height:100vh;background:#345"></canvas>
<script>window.REX_JUEGO={id:'a',motor:'rpgmaker-mz'};window.T=[];window.A=new Set();window.R=[];
addEventListener('keydown',e=>{A.add(e.key);T.push('+'+e.key)},true);addEventListener('keyup',e=>{A.delete(e.key);T.push('-'+e.key)},true);
["touchstart","touchmove","touchend","mousedown","mouseup","click","pointerdown"].forEach(t=>document.addEventListener(t,()=>R.push(t)));</script>` }));
    await p.goto('http://j.test/');
    if (guardado) await p.evaluate(g => localStorage.setItem('rex.mando', JSON.stringify(g)), guardado);
    const cargar = async () => { await p.addScriptTag({ content: MANDO }); await espera(250); };
    await cargar();
    const s = await c.newCDPSession(p);
    const toque = (type, ...pts) => s.send('Input.dispatchTouchEvent', { type, touchPoints: pts.map(([x, y, id]) => ({ x, y, id: id || 0 })) });
    const caja = id => p.evaluate(id => { const r = document.querySelector(`.rxmd-c[data-id="${id}"]`)?.getBoundingClientRect(); return r && { x: r.x, y: r.y, w: r.width, h: r.height, cx: r.x + r.width / 2, cy: r.y + r.height / 2 }; }, id);
    const teclas = () => p.evaluate(() => [...A].sort().join(' '));
    const cfg = () => p.evaluate(() => JSON.parse(RexMando.exportar()));
    const foto = n => FOTOS && p.screenshot({ path: path.join(FOTOS, n + '.png') });
    return { c, p, cargar, toque, caja, teclas, cfg, foto, recargar: async () => { await p.reload(); await cargar(); } };
  }
  const nada = async (j) => {   // ni cortado ni pisado
    const cajas = await j.p.evaluate(() => [...document.querySelectorAll('.rxmd-c')].map(e => { const r = e.getBoundingClientRect(); return { id: e.dataset.id, l: r.left, t: r.top, r: r.right, b: r.bottom }; }));
    const v = j.p.viewportSize(), mal = [];
    cajas.forEach((a, i) => { if (a.l < -.5 || a.t < -.5 || a.r > v.width + .5 || a.b > v.height + .5) mal.push('cortado ' + a.id);
      cajas.slice(i + 1).forEach(b => { if (Math.min(a.r, b.r) - Math.max(a.l, b.l) > 1 && Math.min(a.b, b.b) - Math.max(a.t, b.t) > 1) mal.push(a.id + '/' + b.id); }); });
    return mal;
  };

  // --- toques, flechas y dos dedos
  let j = await abrir(850, 390);
  let pal = await j.caja('pal'), cruz = await j.caja('cruz');
  ok(pal && cruz, 'salen las dos cruces');
  await j.toque('touchStart', [pal.cx + pal.w * .35, pal.cy]); await espera(100);
  ok(await j.teclas() === 'ArrowRight', 'la de movimiento manda flechas');
  await j.toque('touchMove', [pal.cx, pal.cy - pal.h * .35]); await espera(100);
  ok(await j.teclas() === 'ArrowUp', 'arrastrando cambia de flecha');
  await j.toque('touchEnd'); await espera(150);
  ok(await j.teclas() === '', 'al soltar no queda nada');
  ok(await j.p.evaluate(() => R.length === 0), 'ningún toque llega al juego');
  await j.toque('touchStart', [cruz.cx - cruz.w * .35, cruz.cy]); await espera(100);
  ok(await j.teclas() === 'ArrowLeft', 'la normal manda flechas');
  await j.toque('touchEnd'); await espera(150);
  const P = [pal.cx + pal.w * .35, pal.cy, 1], C = [cruz.cx - cruz.w * .35, cruz.cy, 2];
  await j.toque('touchStart', P); await espera(100); await j.toque('touchStart', P, C); await espera(100);
  ok(await j.teclas() === 'ArrowLeft', 'dos dedos contrarios: manda el último');
  await j.toque('touchEnd', C); await espera(150);   // se levanta el de la cruz normal
  ok(await j.teclas() === 'ArrowRight', 'al soltarlo vuelve el que sigue puesto');
  await j.toque('touchEnd'); await espera(150);
  ok(await j.teclas() === '', 'sin teclas pegadas');
  await j.toque('touchStart', P); await espera(100); await j.toque('touchStart', P, C); await espera(100); await j.toque('touchEnd', P); await espera(150);
  ok(await j.teclas() === 'ArrowLeft', 'soltando primero el de abajo sigue la última');
  await j.toque('touchEnd'); await espera(150);
  ok(await j.teclas() === '', 'sin teclas pegadas (otro orden)');
  const lienzo = await j.p.evaluate(() => { const r = document.querySelector('canvas').getBoundingClientRect(); return { l: r.left, r: r.right }; });
  ok(pal.x + pal.w <= lienzo.l + .5 && cruz.x + cruz.w <= lienzo.l + .5 && (await j.caja('a')).x >= lienzo.r - .5, 'acostado con juego 4:3: van en las franjas, sin taparlo');
  await j.foto('1_acostado');

  // --- el menú «Cruces»
  const ver = async () => (await j.p.evaluate(() => [...document.querySelectorAll('.rxmd-c.rxmd-pal,.rxmd-c.rxmd-cruz')].map(e => e.classList.contains('rxmd-pal') ? 'mov' : 'normal').sort().join(' ')));
  const elegir = async q => { await j.p.evaluate(() => { if (!document.querySelector('.rxmd-menu')) RexMando.menu(); document.querySelector('[data-d="cruces"]').open = true; }); await j.p.locator(`[data-cruces="${q}"]`).tap(); await espera(100); };
  for (const [q, sale] of [['palanca', 'mov'], ['cruceta', 'normal'], ['no', ''], ['las2', 'mov normal']]) {
    await elegir(q); ok(await ver() === sale, 'menú ' + q);
    await j.recargar(); ok(await ver() === sale, 'y dura al recargar (' + q + ')');
  }
  await j.p.evaluate(() => RexMando.menu()); await j.foto('3_menu_cruces'); await j.p.evaluate(() => RexMando.menu());
  // borrada a mano: el menú la vuelve a crear sin pisar nada
  await j.p.evaluate(() => { const c = JSON.parse(RexMando.exportar()); c.perfiles['RPG clásico'] = c.perfiles['RPG clásico'].filter(x => x.id !== 'pal'); RexMando.importar(c); });
  await elegir('las2'); ok(await ver() === 'mov normal' && !(await nada(j)).length, 'vuelve a crear la que se borró');
  await j.p.evaluate(() => RexMando.menu());

  // --- WASD y «＋ Cruz»
  await j.p.evaluate(() => RexMando.editar()); await espera(100);
  await j.p.locator('[data-e="masop"]').tap(); await j.p.locator('[data-e="cruceta"]').tap(); await espera(100);
  await j.p.locator('[data-dir="wasd"]').tap(); await espera(100);
  await j.foto('4_editar');
  const extra = (await j.cfg()).perfiles['RPG clásico'].at(-1);
  const encima = id => j.p.evaluate(id => { const r = document.querySelector(`.rxmd-c[data-id="${id}"]`).getBoundingClientRect(); return document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2)?.closest(".rxmd-c")?.dataset.id === id; }, id);
  ok(await encima(extra.id), 'el panel no tapa la cruz que se edita');
  await j.p.locator('[data-e="masop"]').tap(); await j.p.locator('[data-e="lado"]').tap(); await j.toque('touchStart', [360, 150]); await j.toque('touchEnd'); await espera(100);   // y se cierra el panel tocando fuera
  ok(await j.p.evaluate(() => { const b = document.querySelector('.rxmd-barra').getBoundingClientRect(); return b.left >= 0 && b.right <= innerWidth && b.height < 60; }), 'la barra cabe en una fila');
  ok(await encima('l') && await encima('menu'), 'con ⇕ se alcanza lo que tapaba la barra');
  await j.foto('5_barra_abajo');
  await j.p.locator('[data-e="listo"]').tap(); await espera(100);
  const x = await j.caja(extra.id);
  await j.toque('touchStart', [x.cx, x.cy - x.h * .35]); await espera(100);
  ok(extra.tipo === 'cruceta' && await j.teclas() === 'w', 'cruz nueva que manda WASD');
  await j.toque('touchEnd'); await espera(150); ok(await j.teclas() === '', 'y la suelta');

  // --- «donde pongas el dedo»: la otra cruz sigue respondiendo encima de la zona
  await j.p.evaluate(() => RexMando.importar({ flotante: true }));
  cruz = await j.caja('cruz');
  await j.toque('touchStart', [cruz.cx, cruz.cy + cruz.h * .35]); await espera(100);
  ok(await j.teclas() === 'ArrowDown', 'con zona flotante, la cruz normal responde');
  await j.toque('touchEnd'); await espera(150);
  await j.toque('touchStart', [300, 330]); await espera(100); await j.toque('touchMove', [345, 330]); await espera(100);
  ok(await j.teclas() === 'ArrowRight', 'la de movimiento aparece donde cae el dedo');
  await j.toque('touchEnd'); await espera(150);
  await j.c.close();

  // --- arrastrar en vertical no mueve lo acostado
  j = await abrir(400, 850);
  await j.foto('2_vertical');
  await j.p.evaluate(() => RexMando.editar()); await espera(150);
  cruz = await j.caja('cruz');
  await j.toque('touchStart', [cruz.cx, cruz.cy]); await j.toque('touchMove', [cruz.cx + 120, cruz.cy - 100]); await j.toque('touchEnd'); await espera(100);
  const movida = (await j.cfg()).perfiles['RPG clásico'].find(c => c.id === 'cruz');
  ok(movida.x === 13 && movida.y === 38 && movida.v.x > 40, 'en vertical se guarda aparte');
  await j.c.close();

  // --- quien ya tenía algo guardado
  const perfil = async () => (await j.cfg()).perfiles['RPG clásico'];
  j = await abrir(850, 390, { perfiles: { 'RPG clásico': VIEJO(), Mia: VIEJO() } });
  ok((await perfil()).some(c => c.id === 'pal') && (await perfil()).find(c => c.id === 'cruz').x === 13, 'guardado sin cambios: pasa al nuevo');
  ok((await j.cfg()).perfiles.Mia.length === 7, 'los perfiles propios no se tocan');
  await j.c.close();
  const cambiado = VIEJO(); cambiado[0].x = 22; cambiado[1].t = 90;
  j = await abrir(850, 390, { perfiles: { 'RPG clásico': cambiado } });
  let l = await perfil();
  ok(l.length === 8 && l[0].x === 22 && l[1].t === 90 && l[7].tipo === 'palanca' && !(await nada(j)).length, 'guardado cambiado: se respeta y se suma la que falta');
  await elegir('cruceta'); await j.recargar(); ok(await ver() === 'normal', 'si la quita no vuelve');
  await j.c.close();
  j = await abrir(850, 390);
  await j.p.evaluate(g => RexMando.importar(JSON.stringify(g)), { perfiles: { 'RPG clásico': VIEJO() } }); await espera(100);
  ok((await perfil()).some(c => c.id === 'pal') && (await j.cfg()).v === 2, 'también al importar desde el visor');
  await j.c.close();

  // --- tamaños de pantalla
  for (const [w, h] of [[850, 390], [740, 360], [400, 850], [360, 740]]) {
    j = await abrir(w, h); const mal = await nada(j); ok(!mal.length, `${w}×${h} nada cortado ni pisado ${mal}`); await j.c.close();
    j = await abrir(w, h, { perfiles: { 'RPG clásico': VIEJO() }, v: 2 }); const fuera = (await nada(j)).filter(m => m.startsWith('cortado')); ok(!fuera.length, `${w}×${h} lo viejo tampoco sale cortado ${fuera}`); await j.c.close();
  }
  await nav.close();
})();
